//! Optional duplex ASIO backend built behind `--features asio`.
//!
//! Uses a single ASIO driver callback clock for both input and output and bridges
//! non-48 kHz driver rates through `StereoResampler` so virtual cables stay fixed
//! at 48 kHz stereo internally.

use super::{
    BufferSize, CableRoutes, CaptureSlot, FeedTarget, Frame, InputSource, LiveError, LiveStream,
    MixerControl, MixerGraph, OutputDriver, OutputSource, Playback, RingBuffer, Stats, StripFeed,
    cables, capture, diagnostics,
};
use crate::AudioBackend;
use astral_engine::resample::StereoResampler;
use cpal::{
    SampleFormat, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::sync::Arc;

pub(super) struct AsioWatch {
    device: cpal::Device,
    device_rate: u32,
    block_size: u32,
}

impl AsioWatch {
    /// Polled on the control thread to detect ASIO rate/buffer changes or resets.
    pub(super) fn poll_restart(&self) -> Option<String> {
        let cfg = match self.device.default_output_config() {
            Ok(cfg) => cfg,
            Err(err) => return Some(format!("ASIO driver reset or unavailable: {err}")),
        };
        let rate = cfg.sample_rate().0;
        if rate != self.device_rate {
            return Some(format!(
                "ASIO sample rate changed ({} Hz -> {rate} Hz)",
                self.device_rate
            ));
        }
        if let cpal::SupportedBufferSize::Range { min, max } = cfg.buffer_size()
            && !(*min..=*max).contains(&self.block_size)
        {
            return Some(format!(
                "ASIO buffer size {} outside driver range {min}..={max}",
                self.block_size
            ));
        }
        None
    }
}

struct AsioOutput {
    playback: Playback,
    converter: Option<StereoResampler>,
    mix_buf: Vec<f32>,
    mix_pos: usize,
    device_channels: usize,
}

impl AsioOutput {
    fn render(&mut self, data: &mut [f32], stats: &Stats) {
        let Some(converter) = self.converter.as_mut() else {
            self.playback.render(data, stats);
            return;
        };
        let block = self.playback.block;
        let channels = self.device_channels;
        for frame in data.chunks_exact_mut(channels) {
            let [l, r] = converter
                .next_frame(|| {
                    if self.mix_pos >= block {
                        self.playback.render(&mut self.mix_buf, stats);
                        self.mix_pos = 0;
                    }
                    let idx = self.mix_pos * 2;
                    self.mix_pos += 1;
                    Some([self.mix_buf[idx], self.mix_buf[idx + 1]])
                })
                .unwrap_or_default();
            if channels == 1 {
                frame[0] = (l + r) * 0.5;
            } else {
                frame[0] = l;
                frame[1] = r;
                frame[2..].fill(0.);
            }
        }
    }
}

fn clamp_buffer(preferred: u32, supported: &cpal::SupportedBufferSize) -> (BufferSize, usize) {
    match *supported {
        cpal::SupportedBufferSize::Range { min, max } => {
            let n = preferred.clamp(min, max);
            (BufferSize::Fixed(n), n as usize)
        }
        cpal::SupportedBufferSize::Unknown => (BufferSize::Default, preferred as usize),
    }
}

fn build_input_any(
    device: &cpal::Device,
    cfg: &StreamConfig,
    format: SampleFormat,
    mut tx: rtrb::Producer<Frame>,
    stats: Arc<Stats>,
    mut err_tx: rtrb::Producer<cpal::StreamError>,
    scratch_frames: usize,
) -> Result<cpal::Stream, LiveError> {
    let channels = usize::from(cfg.channels);
    let on_err = move |err| {
        let _ = err_tx.push(err);
    };
    match format {
        SampleFormat::F32 => Ok(device.build_input_stream(
            cfg,
            move |data: &[f32], _| capture(data, channels, &mut tx, &stats),
            on_err,
            None,
        )?),
        SampleFormat::I32 => {
            let mut scratch = vec![0_f32; scratch_frames * channels];
            Ok(device.build_input_stream(
                cfg,
                move |data: &[i32], _| {
                    // Use preallocated scratch if the driver delivers an unexpected block size.
                    let n = data.len().min(scratch.len());
                    for (dst, &src) in scratch[..n].iter_mut().zip(&data[..n]) {
                        *dst = src as f32 / 2_147_483_648.0;
                    }
                    capture(&scratch[..n], channels, &mut tx, &stats);
                },
                on_err,
                None,
            )?)
        }
        SampleFormat::I16 => {
            let mut scratch = vec![0_f32; scratch_frames * channels];
            Ok(device.build_input_stream(
                cfg,
                move |data: &[i16], _| {
                    let n = data.len().min(scratch.len());
                    for (dst, &src) in scratch[..n].iter_mut().zip(&data[..n]) {
                        *dst = f32::from(src) / 32_768.0;
                    }
                    capture(&scratch[..n], channels, &mut tx, &stats);
                },
                on_err,
                None,
            )?)
        }
        other => Err(LiveError::Asio(format!(
            "unsupported ASIO input sample format: {other:?}"
        ))),
    }
}

fn build_output_any(
    device: &cpal::Device,
    cfg: &StreamConfig,
    format: SampleFormat,
    mut output: AsioOutput,
    stats: Arc<Stats>,
    mut err_tx: rtrb::Producer<cpal::StreamError>,
    scratch_frames: usize,
) -> Result<cpal::Stream, LiveError> {
    let channels = usize::from(cfg.channels);
    let on_err = move |err| {
        let _ = err_tx.push(err);
    };
    match format {
        SampleFormat::F32 => Ok(device.build_output_stream(
            cfg,
            move |data: &mut [f32], _| output.render(data, &stats),
            on_err,
            None,
        )?),
        SampleFormat::I32 => {
            let mut scratch = vec![0_f32; scratch_frames * channels];
            Ok(device.build_output_stream(
                cfg,
                move |data: &mut [i32], _| {
                    for dst in data.chunks_mut(scratch.len()) {
                        let n = dst.len();
                        output.render(&mut scratch[..n], &stats);
                        for (o, &s) in dst.iter_mut().zip(&scratch[..n]) {
                            *o = (s.clamp(-1.0, 1.0) * 2_147_483_647.0) as i32;
                        }
                    }
                },
                on_err,
                None,
            )?)
        }
        SampleFormat::I16 => {
            let mut scratch = vec![0_f32; scratch_frames * channels];
            Ok(device.build_output_stream(
                cfg,
                move |data: &mut [i16], _| {
                    for dst in data.chunks_mut(scratch.len()) {
                        let n = dst.len();
                        output.render(&mut scratch[..n], &stats);
                        for (o, &s) in dst.iter_mut().zip(&scratch[..n]) {
                            *o = (s.clamp(-1.0, 1.0) * 32_767.0) as i16;
                        }
                    }
                },
                on_err,
                None,
            )?)
        }
        other => Err(LiveError::Asio(format!(
            "unsupported ASIO output sample format: {other:?}"
        ))),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn start(
    preferred: u32,
    asio_device: Option<&str>,
    sources: Vec<InputSource>,
    group_sources: Vec<InputSource>,
    output_sources: Vec<OutputSource>,
    routes: CableRoutes,
    mut build: impl FnMut(u32, usize) -> Result<(MixerControl, MixerGraph), LiveError>,
) -> Result<LiveStream, LiveError> {
    let host = cpal::host_from_id(cpal::HostId::Asio)
        .map_err(|e| LiveError::Asio(format!("ASIO host unavailable: {e}")))?;
    let mut devices = host
        .devices()
        .map_err(|e| LiveError::Asio(format!("failed to enumerate ASIO drivers: {e}")))?;
    let device = match asio_device.filter(|s| !s.is_empty()) {
        Some(target) => devices
            .find(|d| d.name().ok().as_deref() == Some(target))
            .ok_or_else(|| LiveError::AsioDriverNotFound(target.to_owned()))?,
        None => devices
            .next()
            .ok_or_else(|| LiveError::Asio("no ASIO drivers installed".into()))?,
    };
    let driver_name = device.name().ok();
    let out_supported = device
        .default_output_config()
        .map_err(|e| LiveError::Asio(format!("failed to query ASIO output config: {e}")))?;
    let device_rate = out_supported.sample_rate().0;
    let out_format = out_supported.sample_format();
    let (buffer, block) = clamp_buffer(preferred, out_supported.buffer_size());
    let mut oc: StreamConfig = out_supported.config();
    oc.channels = oc.channels.clamp(1, 2);
    oc.buffer_size = buffer;

    let needs_48k = routes != CableRoutes::default();
    let mixer_rate = if needs_48k {
        crate::shm::v2::SAMPLE_RATE
    } else {
        device_rate
    };
    let scale = diagnostics::calibrate();
    let stats = Arc::new(Stats::default());
    let (control, graph) = build(mixer_rate, block)?;

    let mut errors = Vec::new();
    let mut input_streams = Vec::new();
    let mut captures = Vec::new();
    let mut feeds = Vec::with_capacity(sources.len() + group_sources.len());
    let mut missing_inputs = Vec::new();
    let mut missing_groups = Vec::new();
    let mut first_input_rate = mixer_rate;
    let mut first_capacity = 0usize;

    let has_active_input = sources.iter().any(|s| *s != InputSource::None)
        || group_sources.iter().any(|s| *s != InputSource::None);
    let duplex_cap = if has_active_input {
        match device.default_input_config() {
            Ok(in_supported) => {
                let input_rate = in_supported.sample_rate().0;
                let in_format = in_supported.sample_format();
                let mut ic: StreamConfig = in_supported.config();
                ic.channels = ic.channels.clamp(1, 2);
                ic.buffer_size = buffer;
                let period = (u64::from(block as u32) * u64::from(input_rate))
                    .div_ceil(u64::from(mixer_rate));
                let capacity = (block.max(period as usize) * 8).max(2048);
                let (mut tx, rx) = RingBuffer::new(capacity);
                for _ in 0..capacity / 2 {
                    let _ = tx.push([0.; 2]);
                }
                let (ie, input_errors) = RingBuffer::new(8);
                let stream = build_input_any(
                    &device,
                    &ic,
                    in_format,
                    tx,
                    Arc::clone(&stats),
                    ie,
                    block * 4,
                )?;
                let converter = StereoResampler::new(input_rate, mixer_rate)?;
                captures.push(CaptureSlot {
                    rx,
                    converter,
                    scratch: vec![[0.; 2]; block],
                });
                errors.push(input_errors);
                input_streams.push(stream);
                first_input_rate = input_rate;
                first_capacity = capacity;
                Some(0usize)
            }
            Err(_) => None,
        }
    } else {
        None
    };

    for (i, source) in sources.iter().enumerate() {
        let capture = match source {
            InputSource::None => None,
            InputSource::Default | InputSource::Device(_) => {
                if duplex_cap.is_none() {
                    missing_inputs.push(i);
                }
                duplex_cap
            }
        };
        feeds.push(StripFeed {
            target: FeedTarget::Input(i),
            capture,
        });
    }
    for (i, source) in group_sources.iter().enumerate() {
        let capture = match source {
            InputSource::None => None,
            InputSource::Default | InputSource::Device(_) => {
                if duplex_cap.is_none() {
                    missing_groups.push(i);
                }
                duplex_cap
            }
        };
        feeds.push(StripFeed {
            target: FeedTarget::Group(i),
            capture,
        });
    }

    let outputs: Vec<usize> = output_sources
        .iter()
        .enumerate()
        .filter_map(|(bus, src)| (*src != OutputSource::None).then_some(bus))
        .collect();
    let (mut cables, pool) = cables::pool(block);
    cables.publish(routes, mixer_rate)?;
    let (cue_ctrl, cue_player) = crate::cues::pair(mixer_rate)?;
    let converter = (device_rate != mixer_rate)
        .then(|| StereoResampler::new(mixer_rate, device_rate))
        .transpose()?;
    let playback = Playback {
        cables: pool,
        cues: cue_player,
        cue_scratch: vec![[0.; 2]; block],
        virtual_asio: super::VirtualAsioBridge::try_open(mixer_rate, block),
        captures,
        feeds,
        graph,
        outputs,
        sinks: Vec::new(),
        channels: if converter.is_some() {
            2
        } else {
            usize::from(oc.channels)
        },
        block,
    };
    let asio_output = AsioOutput {
        playback,
        converter,
        mix_buf: vec![0_f32; block * 2],
        mix_pos: block,
        device_channels: usize::from(oc.channels),
    };
    let (oe, output_errors) = RingBuffer::new(8);
    errors.push(output_errors);
    let output_stream = build_output_any(
        &device,
        &oc,
        out_format,
        asio_output,
        Arc::clone(&stats),
        oe,
        block * 4,
    )?;
    for stream in &input_streams {
        stream.play()?;
    }
    output_stream.play()?;

    Ok(LiveStream {
        backend: AudioBackend::Asio,
        asio_device: driver_name,
        asio_watch: Some(AsioWatch {
            device,
            device_rate,
            block_size: block as u32,
        }),
        cables,
        cues: cue_ctrl,
        inputs: input_streams,
        output: OutputDriver::Stream(output_stream),
        sinks: Vec::new(),
        control,
        input_sample_rate: first_input_rate,
        sample_rate: mixer_rate,
        block_size: block as u32,
        buffer,
        capacity: first_capacity,
        missing_inputs,
        missing_groups,
        missing_outputs: Vec::new(),
        stats,
        scale,
        errors,
        sink_errors: Vec::new(),
    })
}
