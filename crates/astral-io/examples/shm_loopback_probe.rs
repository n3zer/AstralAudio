use astral_io::shm::{
    AstralShmClient, CAPACITY, CHANNELS, CLIENT, SAMPLE_RATE, SERVER, ShmSnapshot, probe,
};
use std::error::Error;
use std::f32::consts::TAU;
use std::thread;
use std::time::{Duration, Instant};

const USAGE: &str = "shm_loopback_probe [--mode passthrough|tone] [--seconds N]";

fn report(initial: &ShmSnapshot, end: &ShmSnapshot) {
    println!(
        "{:<20} {:>10} {:>10} {:>10}",
        "Counter", "Initial", "Final", "Delta"
    );
    let row = |name: &str, a: u32, b: u32| {
        println!("{name:<20} {a:>10} {b:>10} {:>10}", b.wrapping_sub(a));
    };
    row(
        "render_write_pos",
        initial.render_write_pos,
        end.render_write_pos,
    );
    row(
        "render_read_pos",
        initial.render_read_pos,
        end.render_read_pos,
    );
    row(
        "capture_write_pos",
        initial.capture_write_pos,
        end.capture_write_pos,
    );
    row(
        "capture_read_pos",
        initial.capture_read_pos,
        end.capture_read_pos,
    );
    row("heartbeat", initial.heartbeat, end.heartbeat);
    row("xrun_count", initial.xrun_count, end.xrun_count);
}

fn fill_tone(samples: &mut [f32], phase: &mut u32) {
    for frame in samples.as_chunks_mut::<CHANNELS>().0 {
        frame.fill(0.12589 * (TAU * *phase as f32 / SAMPLE_RATE as f32).sin());
        *phase = (*phase + 440) % SAMPLE_RATE;
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut tone = false;
    let mut seconds = 5_u32;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--mode" => {
                tone = match args.next().as_deref() {
                    Some("passthrough") => false,
                    Some("tone") => true,
                    _ => return Err(USAGE.into()),
                }
            }
            "--seconds" => seconds = args.next().ok_or(USAGE)?.parse()?,
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => return Err(USAGE.into()),
        }
    }
    if seconds == 0 {
        return Err("--seconds must be positive".into());
    }

    let mode = if tone { "440 Hz tone" } else { "passthrough" };
    println!(r"Opening Global\AstralAudio_Shm_v1 for {seconds}s of {mode}");
    let mut client = AstralShmClient::open()?;
    let initial = probe()?;
    println!("Initial active_flags={}", initial.active_flags);
    if initial.active_flags != (SERVER | CLIENT) {
        return Err("expected active_flags=3".into());
    }

    let mut samples = [0.0; CAPACITY * CHANNELS];
    let mut phase = 0;
    let mut total = 0_u64;
    let mut peak = 0.0_f32;
    let duration = Duration::from_secs(seconds.into());
    let target = u64::from(seconds) * u64::from(SAMPLE_RATE);
    let start = Instant::now();
    while start.elapsed() < duration {
        let free = client.capture_free_frames();
        let frames = if tone {
            // Keep playback draining even when capture is idle.
            client.read_render_frames(&mut samples);
            let count = (target - total).min(free as u64) as usize;
            fill_tone(&mut samples[..count * CHANNELS], &mut phase);
            count
        } else {
            client.read_render_frames(&mut samples[..free * CHANNELS])
        };
        if frames == 0 {
            thread::sleep(Duration::from_millis(1));
            continue;
        }
        let written = client.write_capture_frames(&samples[..frames * CHANNELS]);
        total += written as u64;
        for sample in &samples[..written * CHANNELS] {
            peak = peak.max(sample.abs());
        }
    }

    let end = probe()?;
    drop(client);
    let released = probe();
    report(&initial, &end);
    println!("Frames written to capture: {total}");
    println!("Peak amplitude: {peak} ({:.1} dBFS)", 20.0 * peak.log10());
    let flags = released?.active_flags;
    println!("After drop: active_flags={flags}");
    if flags != SERVER {
        return Err("expected active_flags=1 after drop".into());
    }
    if total == 0 {
        return Err("no frames written to capture".into());
    }
    if end.capture_read_pos == initial.capture_read_pos {
        return Err(
            "capture did not advance. Start recording from the AstralAudio microphone".into(),
        );
    }
    Ok(())
}

#[test]
fn tone_is_continuous_across_batches() {
    let mut samples = [0.0; 1200 * CHANNELS];
    let mut phase = 0;
    for batch in samples.chunks_mut(173 * CHANNELS) {
        fill_tone(batch, &mut phase);
    }
    // 440 Hz completes exactly 11 cycles in 1200 frames at 48 kHz.
    assert_eq!(phase, 0);
    for (i, frame) in samples.as_chunks::<CHANNELS>().0.iter().enumerate() {
        let expected = 0.12589 * (TAU * 11.0 * i as f32 / 1200.0).sin();
        assert!(frame.iter().all(|s| (s - expected).abs() < 1e-5));
    }
}
