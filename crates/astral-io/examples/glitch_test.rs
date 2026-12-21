use astral_engine::{
    FxChain,
    mixer::{BusId, ChannelId, MixerGraph, Route},
};
use astral_io::{
    live::{CableRoutes, InputSource, LiveStream, OutputSource},
    shm::v2::{self, CABLE_COUNT, SAMPLE_RATE},
};
use cpal::{
    BufferSize, SampleRate, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::{
    f32::consts::{PI, TAU},
    fs::File,
    io::{BufWriter, Seek, Write},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    thread::sleep,
    time::{Duration, Instant},
};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
const USAGE: &str =
    "glitch_test [--seconds 180] [--pairs 1:4,2:5,3:6] [--wav first.wav] [--events events.csv]";
const HZ: [u32; CABLE_COUNT] = [440, 900, 1700, 610, 1200, 2100, 2600, 3000];
const AMP: f32 = 0.2;
type Frame = [f32; 2];

fn pairs(spec: &str) -> Result<Vec<(u8, u8)>> {
    let mut pairs = Vec::new();
    for item in spec.split(',') {
        let (a, b) = item.split_once(':').ok_or(USAGE)?;
        let (a, b) = (a.parse::<u8>()?, b.parse::<u8>()?);
        if !(1..=CABLE_COUNT as u8).contains(&a)
            || !(1..=CABLE_COUNT as u8).contains(&b)
            || pairs.iter().any(|&(x, y)| x == a || y == b)
        {
            return Err("use endpoints 1..8 once per direction".into());
        }
        pairs.push((a, b));
    }
    Ok(pairs)
}

fn mixer(pairs: &[(u8, u8)]) -> Result<LiveStream> {
    let mut routes = CableRoutes::default();
    for (i, &(a, b)) in pairs.iter().enumerate() {
        routes.bind(a - 1, ChannelId(i).into(), true)?;
        routes.bind(b - 1, BusId::Output(i).into(), true)?;
    }
    let n = pairs.len();
    Ok(LiveStream::start_with_cables(
        256,
        vec![InputSource::None; n],
        vec![],
        vec![OutputSource::None; n],
        routes,
        |rate, block| {
            let chains = || {
                (0..n)
                    .map(|_| FxChain::new(vec![], rate, block))
                    .collect::<std::result::Result<Vec<_>, _>>()
            };
            let (mut ui, graph) = MixerGraph::new(chains()?, chains()?)?;
            ui.route((0..n).map(|i| Route::new(i, i)).collect())?;
            Ok((ui, graph))
        },
    )?)
}

fn device(devices: impl Iterator<Item = cpal::Device>, role: &str, id: u8) -> Result<cpal::Device> {
    let names = [
        format!("Astral Virtual {role} {id}"),
        format!("AstralAudio Virtual Cable {id}"),
    ];
    devices
        .into_iter()
        .find(|d| {
            d.name()
                .is_ok_and(|name| names.iter().any(|s| name.starts_with(s)))
        })
        .ok_or_else(|| format!("missing Astral {role} {id}").into())
}

fn endpoints(
    a: u8,
    b: u8,
    hz: u32,
    failed: &Arc<AtomicBool>,
) -> Result<([cpal::Stream; 2], rtrb::Consumer<Frame>)> {
    let host = cpal::default_host();
    let out = device(host.output_devices()?, "Output", a)?;
    let input = device(host.input_devices()?, "Mic", b)?;
    let cfg = StreamConfig {
        sample_rate: SampleRate(SAMPLE_RATE),
        channels: 2,
        buffer_size: BufferSize::Default,
    };
    let table: [f32; 4800] = std::array::from_fn(|i| {
        AMP * (TAU * ((i as u32 * hz) % SAMPLE_RATE) as f32 / SAMPLE_RATE as f32).sin()
    });
    let mut wave = table.into_iter().cycle();
    // Only a sticky failure bit crosses threads, with no associated payload.
    let error = || {
        let flag = Arc::clone(failed);
        move |_| flag.store(true, Relaxed)
    };
    let render = out.build_output_stream(
        &cfg,
        move |data: &mut [f32], _| {
            for (frame, x) in data.as_chunks_mut::<2>().0.iter_mut().zip(&mut wave) {
                frame.fill(x);
            }
        },
        error(),
        None,
    )?;
    let (mut tx, rx) = rtrb::RingBuffer::new(SAMPLE_RATE as usize * 3);
    let overflow = Arc::clone(failed);
    let capture = input.build_input_stream(
        &cfg,
        move |data: &[f32], _| {
            for &frame in data.as_chunks::<2>().0 {
                if tx.push(frame).is_err() {
                    overflow.store(true, Relaxed);
                    break;
                }
            }
        },
        error(),
        None,
    )?;
    Ok(([render, capture], rx))
}

#[derive(Default)]
struct Signal {
    frames: u64,
    zeros: u64,
    runs: u64,
    jumps: u64,
    mismatches: u64,
    prev: Option<Frame>,
    peak: f32,
    events: Vec<(u64, &'static str)>,
}
impl Signal {
    fn sample(&mut self, f: Frame, limit: f32) {
        self.peak = self.peak.max(f[0].abs());
        if f == [0.; 2] {
            self.zeros += 1;
            // An isolated zero can be a normal sine crossing.
            if self.zeros == 2 {
                self.runs += 1;
                self.events.push((self.frames - 1, "dropout"));
            }
        } else {
            self.zeros = 0;
        }
        if !f.iter().all(|x| x.is_finite())
            || self
                .prev
                .is_some_and(|p| (p[0] - f[0]).abs() > limit || (p[1] - f[1]).abs() > limit)
        {
            self.jumps += 1;
            self.events.push((self.frames, "jump"));
        }
        if (f[0] - f[1]).abs() > 0.0001 {
            self.mismatches += 1;
            self.events.push((self.frames, "stereo"));
        }
        self.prev = Some(f);
        self.frames += 1;
    }
}
fn slope(hz: u32) -> f32 {
    // Maximum adjacent sine difference plus PCM quantization headroom.
    2. * AMP * (PI * hz as f32 / SAMPLE_RATE as f32).sin() + 0.0001
}

#[derive(Default)]
struct Timing {
    last: Option<Duration>,
    sum: Duration,
    max: Duration,
    at: Duration,
    gaps: u32,
    xruns: u64,
    events: Vec<(Duration, u32)>,
}
impl Timing {
    fn observe(&mut self, now: Duration, beats: u32, xruns: u32) {
        if beats != 0
            && let Some(last) = self.last.replace(now)
        {
            let gap = now - last;
            self.sum += gap;
            self.gaps += 1;
            if gap > self.max {
                self.max = gap;
                self.at = now;
            }
        }
        if xruns != 0 {
            self.xruns += u64::from(xruns);
            self.events.push((now, xruns));
        }
    }
}

fn wav_header(file: &mut BufWriter<File>, frames: u64) -> Result {
    let bytes = u32::try_from(frames * 4)?;
    file.rewind()?;
    file.write_all(b"RIFF")?;
    file.write_all(&bytes.checked_add(36).ok_or("WAV too long")?.to_le_bytes())?;
    file.write_all(b"WAVEfmt \x10\0\0\0\x01\0\x02\0")?;
    file.write_all(&SAMPLE_RATE.to_le_bytes())?;
    file.write_all(&(SAMPLE_RATE * 4).to_le_bytes())?;
    file.write_all(b"\x04\0\x10\0data")?;
    file.write_all(&bytes.to_le_bytes())?;
    file.flush()?;
    Ok(())
}

fn main() -> Result {
    let mut seconds = 180u32;
    let mut routes = pairs("1:4,2:5,3:6")?;
    let mut wav = None;
    let mut events = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--seconds" => seconds = args.next().ok_or(USAGE)?.parse()?,
            "--pairs" => routes = pairs(&args.next().ok_or(USAGE)?)?,
            "--wav" => wav = Some(args.next().ok_or(USAGE)?),
            "--events" => events = Some(args.next().ok_or(USAGE)?),
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => return Err(USAGE.into()),
        }
    }
    if seconds == 0 || wav.is_some() && (seconds > 22368 || wav == events) {
        return Err(USAGE.into());
    }
    let mut mixer = mixer(&routes)?;
    let failed = Arc::new(AtomicBool::default());
    let mut streams = Vec::new();
    let mut tracks = Vec::new();
    let mut used = [false; CABLE_COUNT];
    for (i, &(a, b)) in routes.iter().enumerate() {
        let (pair, rx) = endpoints(a, b, HZ[i], &failed)?;
        streams.extend(pair);
        tracks.push((rx, Signal::default(), slope(HZ[i])));
        used[usize::from(a - 1)] = true;
        used[usize::from(b - 1)] = true;
    }
    let mut wav = wav.map(File::create).transpose()?.map(BufWriter::new);
    if let Some(file) = &mut wav {
        wav_header(file, 0)?;
    }
    for stream in &streams {
        stream.play()?;
    }
    println!("48000 Hz stereo, 2s warmup + {seconds}s measurement");
    sleep(Duration::from_secs(2));
    for (rx, ..) in &mut tracks {
        for _ in 0..rx.slots() {
            let _ = rx.pop();
        }
    }
    let mut timing: [Timing; CABLE_COUNT] = std::array::from_fn(|_| Timing::default());
    let mut prev = v2::probe()?;
    let start = Instant::now();
    loop {
        sleep(Duration::from_millis(1));
        mixer.diagnostics()?;
        if failed.load(Relaxed) {
            return Err("endpoint error or capture queue overflow, invalid measurement".into());
        }
        let next = v2::probe()?;
        let now = start.elapsed();
        for ((t, s), p) in timing.iter_mut().zip(&next.slots).zip(&prev.slots) {
            t.observe(
                now,
                s.heartbeat.wrapping_sub(p.heartbeat),
                s.xrun_count.wrapping_sub(p.xrun_count),
            );
        }
        prev = next;
        for (i, (rx, signal, limit)) in tracks.iter_mut().enumerate() {
            for _ in 0..rx.slots() {
                let f = rx.pop()?;
                signal.sample(f, *limit);
                if i == 0
                    && let Some(file) = &mut wav
                {
                    for x in f {
                        file.write_all(&((x * 32768.) as i16).to_le_bytes())?;
                    }
                }
            }
        }
        if now >= Duration::from_secs(seconds.into()) {
            break;
        }
    }
    drop(streams);
    drop(mixer);
    if let Some(file) = &mut wav {
        wav_header(file, tracks[0].1.frames)?;
    }
    let mut csv = events.map(File::create).transpose()?.map(BufWriter::new);
    if let Some(file) = &mut csv {
        writeln!(file, "source,seconds,frame,event,count")?;
    }
    let mut glitches = false;
    let mut invalid = false;
    for (i, (&(a, b), (_, s, _))) in routes.iter().zip(&tracks).enumerate() {
        println!(
            "{a}->{b} {}Hz frames={} peak={:.5} dropout_runs={} jumps={} LR={}",
            HZ[i], s.frames, s.peak, s.runs, s.jumps, s.mismatches
        );
        glitches |= !s.events.is_empty();
        invalid |= s.frames.abs_diff(u64::from(seconds) * 48000) > 4800 || s.peak < 0.01;
        for &(frame, kind) in &s.events {
            let time = frame as f64 / 48000.;
            if let Some(file) = &mut csv {
                writeln!(file, "{a}->{b},{time:.9},{frame},{kind},1")?;
            } else {
                println!("  {time:.6}s {kind} frame {frame}");
            }
        }
    }
    for (i, t) in timing.iter().enumerate().filter(|(i, _)| used[*i]) {
        let id = i + 1;
        let gap = if t.gaps == 0 {
            "n/a".into()
        } else {
            format!(
                "{:.3}/{:.3} ms (max ends {:.6}s)",
                t.max.as_secs_f64() * 1000.,
                t.sum.as_secs_f64() * 1000. / f64::from(t.gaps),
                t.at.as_secs_f64()
            )
        };
        println!("Cable {id} xrun_delta={} heartbeat max/avg={gap}", t.xruns);
        for &(time, n) in &t.events {
            if let Some(file) = &mut csv {
                writeln!(file, "{id},{:.9},,xrun,{n}", time.as_secs_f64())?;
            } else {
                println!("  {:.6}s +{n} xrun", time.as_secs_f64());
            }
        }
    }
    if let Some(file) = &mut csv {
        file.flush()?;
    }
    if invalid {
        eprintln!(
            "Warning: weak/missing tone or frame count differs from wall time by over 100 ms. Check capture coverage."
        );
        if !glitches {
            return Err("inconclusive capture".into());
        }
    }
    println!(
        "{}",
        if glitches {
            "GLITCHES detected in digital loop (WASAPI/driver/SHM/mixer)"
        } else {
            "CLEAN digital capture within detector thresholds"
        }
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_quantized_tones_survive_wrap() {
        for hz in HZ {
            let mut signal = Signal::default();
            for n in 0..9600 {
                let x = AMP * (TAU * ((n * hz) % SAMPLE_RATE) as f32 / SAMPLE_RATE as f32).sin();
                let pcm = (x * 32768.).round() / 32768.;
                signal.sample([pcm; 2], slope(hz));
            }
            assert!(signal.events.is_empty());
        }
    }

    #[test]
    fn zero_crossings_runs_and_right_channel_jumps() {
        let mut s = Signal::default();
        for f in [
            [0.; 2],
            [0.01; 2],
            [0.; 2],
            [0.; 2],
            [0.; 2],
            [0., 0.2],
            [0.; 2],
            [0.; 2],
        ] {
            s.sample(f, slope(440));
        }
        assert_eq!((s.runs, s.jumps, s.mismatches), (2, 2, 1));
        assert_eq!(s.events[0], (2, "dropout"));
        assert_eq!(s.events.last(), Some(&(6, "dropout")));
    }

    #[test]
    fn gaps_ignore_idle_polls_and_coalesced_ticks() {
        let mut t = Timing::default();
        for (ms, beats) in [(1, 1), (6, 0), (11, 1), (31, 2)] {
            t.observe(Duration::from_millis(ms), beats, 0);
        }
        assert_eq!(t.max, Duration::from_millis(20));
        assert_eq!(t.sum / t.gaps, Duration::from_millis(15));
    }

    #[test]
    fn reject_invalid_or_duplicate_bindings() {
        for spec in ["", "0:4", "1:9", "1:2,1:3", "2:4,3:4"] {
            assert!(pairs(spec).is_err());
        }
        assert!(pairs("8:1,1:8").is_ok());
    }
}
