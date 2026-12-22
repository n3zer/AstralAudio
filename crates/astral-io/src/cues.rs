//! Synthesized UI sound cues, bounded `.wav` decoding, and a lock-free monitor-only cue player.

use astral_engine::resample::{InvalidRate, StereoResampler};
use rtrb::{Consumer, Producer, RingBuffer};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    f32::consts::TAU,
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
    },
};
use thiserror::Error;

pub const CUE_SAMPLE_RATE: u32 = crate::shm::v2::SAMPLE_RATE;
pub const MAX_CUE_FRAMES: usize = CUE_SAMPLE_RATE as usize * 5;
pub const MAX_CUE_FILE_BYTES: u64 = 16 * 1024 * 1024;
pub const DEFAULT_CUE_VOLUME_DB: f32 = -18.0;
pub const MIN_CUE_VOLUME_DB: f32 = -60.0;
pub const MAX_CUE_VOLUME_DB: f32 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuiltInCue {
    MuteOn,
    MuteOff,
    Toggle,
}

impl BuiltInCue {
    pub const ALL: [Self; 3] = [Self::MuteOn, Self::MuteOff, Self::Toggle];

    const fn index(self) -> usize {
        match self {
            Self::MuteOn => 0,
            Self::MuteOff => 1,
            Self::Toggle => 2,
        }
    }
}

#[derive(Debug, Error)]
pub enum CueError {
    #[error("failed to read cue file: {0}")]
    Io(#[from] std::io::Error),
    #[error("cue file exceeds 16 MiB limit")]
    FileTooLarge,
    #[error("invalid WAV file: {0}")]
    InvalidWav(&'static str),
    #[error("cue exceeds maximum duration of 5 seconds")]
    TooLong,
    #[error("unsupported cue sample rate ({0} Hz)")]
    UnsupportedRate(u32),
    #[error("cue queue is full")]
    QueueFull,
    #[error(transparent)]
    Rate(#[from] InvalidRate),
}

pub type CueClip = Arc<[[f32; 2]]>;

pub fn db_to_linear(db: f32) -> f32 {
    if !db.is_finite() || db <= MIN_CUE_VOLUME_DB {
        return 0.0;
    }
    10_f32.powf(db.clamp(MIN_CUE_VOLUME_DB, MAX_CUE_VOLUME_DB) / 20.0)
}

fn envelope(sample: usize, total: usize, attack: usize, release: usize) -> f32 {
    if total == 0 {
        return 0.0;
    }
    let a = if sample < attack && attack > 0 {
        0.5 - 0.5 * (std::f32::consts::PI * sample as f32 / attack as f32).cos()
    } else {
        1.0
    };
    let rem = total.saturating_sub(sample + 1);
    let r = if rem < release && release > 0 {
        0.5 - 0.5 * (std::f32::consts::PI * rem as f32 / release as f32).cos()
    } else {
        1.0
    };
    a * r
}

fn append_tone(out: &mut Vec<[f32; 2]>, freq_hz: f32, ms: u32, gain: f32, fade_out_ms: u32) {
    let frames = (u64::from(CUE_SAMPLE_RATE) * u64::from(ms) / 1000) as usize;
    let attack = (u64::from(CUE_SAMPLE_RATE) * 5 / 1000) as usize;
    let release = (u64::from(CUE_SAMPLE_RATE) * u64::from(fade_out_ms) / 1000) as usize;
    for i in 0..frames {
        let t = i as f32 / CUE_SAMPLE_RATE as f32;
        let fundamental = (TAU * freq_hz * t).sin();
        let overtone = 0.15 * (TAU * freq_hz * 2.0 * t).sin();
        let env = envelope(i, frames, attack, release);
        let sample = (gain * env * (fundamental + overtone)).clamp(-1.0, 1.0);
        out.push([sample, sample]);
    }
}

/// Deterministically synthesize a subtle 48 kHz stereo UI cue with smooth envelopes.
pub fn synthesize_built_in(cue: BuiltInCue) -> Vec<[f32; 2]> {
    let mut out = Vec::new();
    match cue {
        BuiltInCue::MuteOn => {
            // ~140 ms descending two-tone blip.
            append_tone(&mut out, 587.33, 66, 0.58, 12);
            out.extend(std::iter::repeat_n([0.0, 0.0], 384)); // 8 ms gap
            append_tone(&mut out, 392.00, 66, 0.55, 18);
        }
        BuiltInCue::MuteOff => {
            // ~140 ms ascending two-tone blip.
            append_tone(&mut out, 392.00, 66, 0.55, 12);
            out.extend(std::iter::repeat_n([0.0, 0.0], 384)); // 8 ms gap
            append_tone(&mut out, 587.33, 66, 0.60, 18);
        }
        BuiltInCue::Toggle => {
            // ~80 ms crisp soft single blip.
            append_tone(&mut out, 523.25, 80, 0.58, 22);
        }
    }
    out
}

fn read_u16_le(bytes: &[u8], off: usize) -> Option<u16> {
    let b = bytes.get(off..off + 2)?;
    Some(u16::from_le_bytes([b[0], b[1]]))
}

fn read_u32_le(bytes: &[u8], off: usize) -> Option<u32> {
    let b = bytes.get(off..off + 4)?;
    Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

const KSDATAFORMAT_SUBTYPE_PCM: [u8; 16] = [
    0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71,
];
const KSDATAFORMAT_SUBTYPE_IEEE_FLOAT: [u8; 16] = [
    0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71,
];

#[derive(Clone, Copy)]
enum WavFormat {
    Pcm,
    Float,
}

fn decode_sample(bytes: &[u8], format: WavFormat, bits: u16) -> Option<f32> {
    match (format, bits) {
        (WavFormat::Pcm, 8) => Some((f32::from(*bytes.first()?) - 128.0) / 128.0),
        (WavFormat::Pcm, 16) => {
            Some(f32::from(i16::from_le_bytes([bytes[0], bytes[1]])) / 32_768.0)
        }
        (WavFormat::Pcm, 24) => {
            let v = ((i32::from(bytes[2]) << 24)
                | (i32::from(bytes[1]) << 16)
                | (i32::from(bytes[0]) << 8))
                >> 8;
            Some(v as f32 / 8_388_608.0)
        }
        (WavFormat::Pcm, 32) => Some(
            i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as f32 / 2_147_483_648.0,
        ),
        (WavFormat::Float, 32) => {
            let v = f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            Some(if v.is_finite() {
                v.clamp(-1.0, 1.0)
            } else {
                0.0
            })
        }
        _ => None,
    }
}

/// Decode a mono or stereo PCM/IEEE-float `.wav` buffer and resample to 48 kHz stereo.
pub fn decode_wav_bytes(bytes: &[u8]) -> Result<Vec<[f32; 2]>, CueError> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(CueError::InvalidWav("missing RIFF/WAVE header"));
    }
    let mut offset = 12usize;
    let mut fmt: Option<(WavFormat, u16, u32, u16)> = None;
    let mut data: Option<&[u8]> = None;
    while offset + 8 <= bytes.len() {
        let id = &bytes[offset..offset + 4];
        let size =
            read_u32_le(bytes, offset + 4).ok_or(CueError::InvalidWav("truncated chunk"))? as usize;
        offset += 8;
        let end = offset
            .checked_add(size)
            .ok_or(CueError::InvalidWav("chunk size overflow"))?;
        if end > bytes.len() {
            return Err(CueError::InvalidWav("truncated chunk payload"));
        }
        let payload = &bytes[offset..end];
        if id == b"fmt " {
            if payload.len() < 16 {
                return Err(CueError::InvalidWav("fmt chunk too short"));
            }
            let tag = read_u16_le(payload, 0).ok_or(CueError::InvalidWav("bad format tag"))?;
            let channels = read_u16_le(payload, 2).ok_or(CueError::InvalidWav("bad channels"))?;
            let rate = read_u32_le(payload, 4).ok_or(CueError::InvalidWav("bad sample rate"))?;
            let bits = read_u16_le(payload, 14).ok_or(CueError::InvalidWav("bad bit depth"))?;
            if !(1..=2).contains(&channels) {
                return Err(CueError::InvalidWav("only mono or stereo WAV is supported"));
            }
            if !(8_000..=384_000).contains(&rate) {
                return Err(CueError::UnsupportedRate(rate));
            }
            let kind = match tag {
                1 => WavFormat::Pcm,
                3 => WavFormat::Float,
                0xFFFE => {
                    if payload.len() < 40 {
                        return Err(CueError::InvalidWav("extensible fmt chunk too short"));
                    }
                    let subformat = &payload[24..40];
                    if subformat == KSDATAFORMAT_SUBTYPE_PCM {
                        WavFormat::Pcm
                    } else if subformat == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT {
                        WavFormat::Float
                    } else {
                        return Err(CueError::InvalidWav("unsupported extensible WAV format"));
                    }
                }
                _ => return Err(CueError::InvalidWav("only PCM or float32 WAV is supported")),
            };
            let supported = matches!(
                (kind, bits),
                (WavFormat::Pcm, 8 | 16 | 24 | 32) | (WavFormat::Float, 32)
            );
            if !supported {
                return Err(CueError::InvalidWav("unsupported bit depth"));
            }
            fmt = Some((kind, channels, rate, bits));
        } else if id == b"data" {
            data = Some(payload);
        }
        offset = end.saturating_add(size & 1);
    }
    let (format, channels, rate, bits) = fmt.ok_or(CueError::InvalidWav("missing fmt chunk"))?;
    let payload = data.ok_or(CueError::InvalidWav("missing data chunk"))?;
    let bytes_per_sample = usize::from(bits / 8);
    let frame_bytes = bytes_per_sample * usize::from(channels);
    if frame_bytes == 0 {
        return Err(CueError::InvalidWav("invalid frame size"));
    }
    let src_frames = payload.len() / frame_bytes;
    if src_frames == 0 {
        return Err(CueError::InvalidWav("audio data is empty"));
    }
    let est_out = ((src_frames as u128 * u128::from(CUE_SAMPLE_RATE)) / u128::from(rate)) as usize;
    if est_out > MAX_CUE_FRAMES {
        return Err(CueError::TooLong);
    }
    let mut frames = Vec::with_capacity(src_frames);
    for raw in payload.chunks_exact(frame_bytes) {
        let l = decode_sample(&raw[..bytes_per_sample], format, bits)
            .ok_or(CueError::InvalidWav("corrupt sample"))?;
        let r = if channels == 1 {
            l
        } else {
            decode_sample(&raw[bytes_per_sample..frame_bytes], format, bits)
                .ok_or(CueError::InvalidWav("corrupt sample"))?
        };
        frames.push([l, r]);
    }
    if rate == CUE_SAMPLE_RATE {
        return Ok(frames);
    }
    let mut resampler = StereoResampler::new(rate, CUE_SAMPLE_RATE)?;
    let mut iter = frames.into_iter();
    let mut out = Vec::with_capacity(est_out + 4);
    while let Some(frame) = resampler.next_frame(|| iter.next()) {
        if out.len() >= MAX_CUE_FRAMES {
            return Err(CueError::TooLong);
        }
        out.push(frame);
    }
    Ok(out)
}

pub fn decode_wav_file(path: &Path) -> Result<Vec<[f32; 2]>, CueError> {
    let meta = fs::metadata(path)?;
    if meta.len() > MAX_CUE_FILE_BYTES {
        return Err(CueError::FileTooLarge);
    }
    let bytes = fs::read(path)?;
    decode_wav_bytes(&bytes)
}

/// Control-thread cache for pre-synthesized built-in cues and decoded custom `.wav` files.
pub struct CueCache {
    built_in: [CueClip; 3],
    custom: HashMap<PathBuf, CueClip>,
}

impl Default for CueCache {
    fn default() -> Self {
        Self {
            built_in: BuiltInCue::ALL.map(|c| Arc::from(synthesize_built_in(c))),
            custom: HashMap::new(),
        }
    }
}

impl CueCache {
    pub fn built_in(&self, cue: BuiltInCue) -> CueClip {
        Arc::clone(&self.built_in[cue.index()])
    }

    pub fn load_custom(&mut self, path: &Path) -> Result<CueClip, CueError> {
        if let Some(cached) = self.custom.get(path) {
            return Ok(Arc::clone(cached));
        }
        let decoded: CueClip = Arc::from(decode_wav_file(path)?);
        self.custom.insert(path.to_path_buf(), Arc::clone(&decoded));
        Ok(decoded)
    }
}

pub struct CueControl {
    tx: Producer<CueClip>,
    retired: Consumer<CueClip>,
    enabled: Arc<AtomicBool>,
    gain_bits: Arc<AtomicU32>,
}

impl CueControl {
    pub fn set_config(&self, enabled: bool, volume_db: f32) {
        self.enabled.store(enabled, Relaxed);
        self.gain_bits
            .store(db_to_linear(volume_db).to_bits(), Relaxed);
    }

    pub fn trigger(&mut self, clip: CueClip) -> Result<(), CueError> {
        self.service();
        if !self.enabled.load(Relaxed) {
            return Ok(());
        }
        self.tx.push(clip).map_err(|_| CueError::QueueFull)
    }

    /// Reclaim and drop finished cue `Arc`s off the audio thread.
    pub fn service(&mut self) {
        while self.retired.pop().is_ok() {}
    }
}

pub struct CuePlayer {
    rx: Consumer<CueClip>,
    retired: Producer<CueClip>,
    enabled: Arc<AtomicBool>,
    gain_bits: Arc<AtomicU32>,
    active: Option<(CueClip, usize)>,
    converter: Option<StereoResampler>,
}

pub(super) fn pair(mixer_rate: u32) -> Result<(CueControl, CuePlayer), InvalidRate> {
    let (tx, rx) = RingBuffer::new(4);
    let (retired_tx, retired_rx) = RingBuffer::new(8);
    let enabled = Arc::new(AtomicBool::new(true));
    let gain_bits = Arc::new(AtomicU32::new(
        db_to_linear(DEFAULT_CUE_VOLUME_DB).to_bits(),
    ));
    let converter = (mixer_rate != CUE_SAMPLE_RATE)
        .then(|| StereoResampler::new(CUE_SAMPLE_RATE, mixer_rate))
        .transpose()?;
    Ok((
        CueControl {
            tx,
            retired: retired_rx,
            enabled: Arc::clone(&enabled),
            gain_bits: Arc::clone(&gain_bits),
        },
        CuePlayer {
            rx,
            retired: retired_tx,
            enabled,
            gain_bits,
            active: None,
            converter,
        },
    ))
}

impl CuePlayer {
    #[cfg(test)]
    pub(super) fn noop() -> Self {
        let (_, player) = pair(CUE_SAMPLE_RATE).unwrap_or_else(|_| unreachable!());
        player
    }

    /// Render the active cue into `out` (zeroing `out` first). Zero allocations, locks, or drops.
    pub(super) fn render_block(&mut self, out: &mut [[f32; 2]]) {
        out.fill([0.0, 0.0]);
        if !self.rx.is_empty() {
            // Only replace if the previous Arc can be retired off-thread without dropping here.
            let can_replace = self.active.is_none() || !self.retired.is_full();
            if can_replace && let Ok(next) = self.rx.pop() {
                if let Some((prev, _)) = self.active.take() {
                    let _ = self.retired.push(prev);
                }
                if let Some(conv) = self.converter.as_mut() {
                    conv.reset();
                }
                self.active = Some((next, 0));
            }
        }
        if !self.enabled.load(Relaxed) {
            return;
        }
        let gain = f32::from_bits(self.gain_bits.load(Relaxed));
        let Some((clip, mut pos)) = self.active.take() else {
            return;
        };
        let mut finished = false;
        if let Some(conv) = self.converter.as_mut() {
            for dst in out.iter_mut() {
                if let Some([l, r]) = conv.next_frame(|| {
                    let frame = clip.get(pos).copied()?;
                    pos += 1;
                    Some(frame)
                }) {
                    *dst = [l * gain, r * gain];
                } else {
                    finished = true;
                    break;
                }
            }
        } else {
            for dst in out.iter_mut() {
                let Some(&[l, r]) = clip.get(pos) else {
                    finished = true;
                    break;
                };
                *dst = [l * gain, r * gain];
                pos += 1;
            }
            if pos >= clip.len() {
                finished = true;
            }
        }
        if finished {
            if self.retired.push(clip).is_err() {
                // Keep parked at end until the control thread drains `retired` (never drop here).
                self.active = Some((Arc::from([]), 0));
            }
        } else {
            self.active = Some((clip, pos));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode_pcm16_wav(rate: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
        let data_len = (samples.len() * 2) as u32;
        let block_align = channels * 2;
        let byte_rate = rate * u32::from(block_align);
        let mut out = Vec::with_capacity(44 + data_len as usize);
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + data_len).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&channels.to_le_bytes());
        out.extend_from_slice(&rate.to_le_bytes());
        out.extend_from_slice(&byte_rate.to_le_bytes());
        out.extend_from_slice(&block_align.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_len.to_le_bytes());
        for &s in samples {
            out.extend_from_slice(&s.to_le_bytes());
        }
        out
    }

    #[test]
    fn built_in_cues_are_finite_bounded_and_expected_duration() {
        for (cue, min_ms, max_ms) in [
            (BuiltInCue::MuteOn, 120, 160),
            (BuiltInCue::MuteOff, 120, 160),
            (BuiltInCue::Toggle, 70, 90),
        ] {
            let frames = synthesize_built_in(cue);
            let ms = frames.len() * 1000 / CUE_SAMPLE_RATE as usize;
            assert!(
                (min_ms..=max_ms).contains(&ms),
                "{cue:?} duration {ms} ms outside {min_ms}..={max_ms}"
            );
            let mut peak = 0.0_f32;
            for &[l, r] in &frames {
                assert!(l.is_finite() && r.is_finite());
                assert!(l.abs() <= 1.0 && r.abs() <= 1.0);
                peak = peak.max(l.abs()).max(r.abs());
            }
            assert!(peak > 0.4);
            assert!(frames[0][0].abs() < 1e-4);
            assert!(frames[frames.len() - 1][0].abs() < 1e-4);
        }
    }

    #[test]
    fn wav_decoder_supports_pcm16_resamples_and_rejects_oversized() -> Result<(), CueError> {
        let samples = vec![16384i16; 4410]; // 0.1 s mono at 44.1 kHz
        let wav = encode_pcm16_wav(44100, 1, &samples);
        let decoded = decode_wav_bytes(&wav)?;
        assert_eq!(decoded.len(), 4800);
        assert!(decoded.iter().all(|&[l, r]| l.is_finite() && l == r));

        // 6 seconds at 8 kHz exceeds the 5-second ceiling.
        let too_long = encode_pcm16_wav(8000, 1, &vec![0i16; 48_001]);
        assert!(matches!(
            decode_wav_bytes(&too_long),
            Err(CueError::TooLong)
        ));
        assert!(matches!(
            decode_wav_bytes(b"not a wav"),
            Err(CueError::InvalidWav(_))
        ));
        Ok(())
    }

    #[test]
    fn cue_player_mixes_once_and_stops_at_end() -> Result<(), CueError> {
        let (mut ctrl, mut player) = pair(CUE_SAMPLE_RATE)?;
        ctrl.set_config(true, 0.0);
        let clip: CueClip = Arc::from(vec![[0.5, -0.5]; 5]);
        ctrl.trigger(clip)?;

        let mut block = [[9.0, 9.0]; 4];
        player.render_block(&mut block);
        assert_eq!(block, [[0.5, -0.5]; 4]);

        player.render_block(&mut block);
        assert_eq!(block[0], [0.5, -0.5]);
        assert_eq!(&block[1..], &[[0.0, 0.0]; 3]);

        // Subsequent blocks remain pure silence (no looping).
        player.render_block(&mut block);
        assert_eq!(block, [[0.0, 0.0]; 4]);
        ctrl.service();
        Ok(())
    }
}
