//! Headless VM check. Run with --release --example cable_recovery -- 60.
//! Keeps WASAPI endpoints open while a separate mixer process is terminated.
use astral_engine::{
    FxChain,
    mixer::{BusId, ChannelId, MixerGraph, Route},
};
use astral_io::{
    live::{CableRoutes, InputSource, LiveStream, OutputSource},
    shm::v2::{self, Client, ShmError, probe},
};
use cpal::{
    BufferSize, SampleRate, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::{
    process::{Child, Command},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    thread::sleep,
    time::{Duration, Instant},
};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn mixer() -> Result<LiveStream> {
    let mut routes = CableRoutes::default();
    for i in 0..2 {
        routes.bind(i as u8, ChannelId(i).into(), true)?;
        routes.bind(i as u8, BusId::Output(i).into(), true)?;
    }
    Ok(LiveStream::start_with_cables(
        256,
        vec![InputSource::None; 2],
        vec![],
        vec![OutputSource::None; 2],
        routes,
        |rate, n| {
            let chain = || FxChain::new(vec![], rate, n);
            let (mut ui, graph) =
                MixerGraph::new(vec![chain()?, chain()?], vec![chain()?, chain()?])?;
            ui.route(vec![Route::new(0, 0), Route::new(1, 1)])?;
            Ok((ui, graph))
        },
    )?)
}

struct Worker(Child);
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[derive(Default)]
struct Meter {
    frames: AtomicU64,
    signal: AtomicU64,
    wrong: AtomicU64,
    last_bad: AtomicU64,
    error: AtomicBool,
}

impl Meter {
    fn take(&self) -> (u64, u64, u64) {
        (
            self.frames.swap(0, Relaxed),
            self.signal.swap(0, Relaxed),
            self.wrong.swap(0, Relaxed),
        )
    }
}

fn endpoints(id: usize, play: Arc<AtomicBool>, meter: Arc<Meter>) -> Result<[cpal::Stream; 2]> {
    let host = cpal::default_host();
    let name =
        |role: &str| format!("Astral Virtual {role} {id} (AstralAudio Virtual Audio Device)");
    let output = host
        .output_devices()?
        .find(|d| d.name().ok() == Some(name("Output")))
        .ok_or("missing render")?;
    let input = host
        .input_devices()?
        .find(|d| d.name().ok() == Some(name("Mic")))
        .ok_or("missing capture")?;
    let config = StreamConfig {
        sample_rate: SampleRate(48000),
        channels: 2,
        buffer_size: BufferSize::Default,
    };
    let ratio = if id == 1 { 0.5 } else { -0.5 };
    let mut phase = 0;
    let errors = meter.clone();
    let render = output.build_output_stream(
        &config,
        move |data: &mut [f32], _| {
            let gain = if play.load(Relaxed) { 0.2 } else { 0.0 };
            for pair in data.as_chunks_mut::<2>().0 {
                phase = (phase + 1) % 48;
                let x = if phase < 24 { gain } else { -gain };
                *pair = [x, x * ratio];
            }
        },
        move |_| errors.error.store(true, Relaxed),
        None,
    )?;
    let errors = meter.clone();
    let capture = input.build_input_stream(
        &config,
        move |data: &[f32], _| {
            let mut signal = 0;
            let mut wrong = 0;
            for &[l, r] in data.as_chunks::<2>().0 {
                signal += u64::from(l != 0. || r != 0.);
                if !l.is_finite() || !r.is_finite() || (r - l * ratio).abs() > 0.001 {
                    wrong += 1;
                    meter.last_bad.store(
                        (u64::from(l.to_bits()) << 32) | u64::from(r.to_bits()),
                        Relaxed,
                    );
                }
            }
            meter.signal.fetch_add(signal, Relaxed);
            meter.wrong.fetch_add(wrong, Relaxed);
            meter.frames.fetch_add((data.len() / 2) as u64, Relaxed);
        },
        move |_| errors.error.store(true, Relaxed),
        None,
    )?;
    render.play()?;
    capture.play()?;
    Ok([render, capture])
}

fn main() -> Result {
    let arg = std::env::args().nth(1);
    if arg.as_deref() == Some("worker") {
        let _stream = mixer()?;
        sleep(Duration::from_secs(30));
        return Ok(());
    }
    let seconds = arg.map_or(Ok(60), |s| s.parse::<u64>())?;
    let initial = probe()?;
    println!(
        "initial flags={} owner={}",
        initial.pool_flags, initial.owner_pid
    );
    if initial.pool_flags != v2::SERVER {
        return Err("pool already occupied".into());
    }
    let play = Arc::new(AtomicBool::new(true));
    let meters = [Arc::new(Meter::default()), Arc::new(Meter::default())];
    let _a = endpoints(1, play.clone(), meters[0].clone())?;
    let _b = endpoints(2, play.clone(), meters[1].clone())?;
    let mut worker = Worker(
        Command::new(std::env::current_exe()?)
            .arg("worker")
            .spawn()?,
    );
    let deadline = Instant::now() + Duration::from_secs(8);
    while probe()?.owner_pid != worker.0.id()
        || meters.iter().any(|m| m.signal.load(Relaxed) < 24000)
    {
        if worker.0.try_wait()?.is_some() || Instant::now() > deadline {
            println!(
                "startup {:?} {:?}",
                meters.each_ref().map(|m| m.take()),
                &probe()?.slots[..2]
            );
            return Err("worker failed to establish duplex".into());
        }
        sleep(Duration::from_millis(20));
    }
    assert!(matches!(Client::open(), Err(ShmError::Busy)));
    println!(
        "second client rejected, active {:?}",
        meters.each_ref().map(|m| m.take())
    );
    let killed = Instant::now();
    worker.0.kill()?;
    worker.0.wait()?;
    let idle = probe()?;
    println!(
        "exit {:?} flags={} owner={}",
        killed.elapsed(),
        idle.pool_flags,
        idle.owner_pid
    );
    assert_eq!((idle.pool_flags, idle.owner_pid), (v2::SERVER, 0));
    assert!(idle.slots.iter().all(|s| s.command & v2::ENABLED == 0));
    let next = Client::open()?;
    println!("reclaimed after {:?}", killed.elapsed());
    play.store(false, Relaxed);
    // Drain only the pre-termination WASAPI device latency.
    sleep(Duration::from_millis(350));
    for m in &meters {
        m.take();
    }
    sleep(Duration::from_millis(500));
    for m in &meters {
        let (frames, nonzero, _) = m.take();
        println!("disabled frames={frames} nonzero={nonzero}");
        assert!(frames > 10000 && nonzero == 0);
    }
    drop(next);
    let mut stream = mixer()?;
    sleep(Duration::from_millis(750));
    for m in &meters {
        let (frames, nonzero, _) = m.take();
        println!("reconnected frames={frames} nonzero={nonzero}");
        assert!(frames > 10000 && nonzero == 0);
    }
    play.store(true, Relaxed);
    sleep(Duration::from_secs(1));
    for m in &meters {
        m.take();
    }
    let start = probe()?;
    let now = Instant::now();
    for _ in 0..seconds {
        sleep(Duration::from_secs(1));
        stream.diagnostics()?;
        assert_eq!(probe()?.owner_pid, std::process::id());
    }
    let end = probe()?;
    println!("soak {:?}, {} Hz", now.elapsed(), stream.sample_rate);
    let mut passed = true;
    for (i, m) in meters.iter().enumerate() {
        let (frames, signal, wrong) = m.take();
        let slot = &end.slots[i];
        let xruns = slot.xrun_count.wrapping_sub(start.slots[i].xrun_count);
        let beats = slot.heartbeat.wrapping_sub(start.slots[i].heartbeat);
        println!(
            "cable {} frames={frames} signal={signal} wrong={wrong} xruns={xruns} heartbeat_delta={beats}",
            i + 1
        );
        if wrong > 0 {
            let bits = m.last_bad.load(Relaxed);
            println!(
                "last bad pair {:?}",
                (
                    f32::from_bits((bits >> 32) as u32),
                    f32::from_bits(bits as u32)
                )
            );
        }
        passed &= !m.error.load(Relaxed) && beats > 0 && wrong == 0 && signal > seconds * 40000;
    }
    stream.stop()?;
    if !passed {
        return Err("duplex signal check failed".into());
    }
    assert_eq!(probe()?.pool_flags, v2::SERVER);
    Ok(())
}
