use super::*;
use astral_io::shm::v2;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::{f32::consts::TAU, thread::sleep, time::Duration};

fn loaded() -> Result<Console> {
    let mut console = offline();
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("scenes/test-3-cables.json");
    console.apply(Action::File(path, None))?;
    Ok(console)
}

#[test]
fn isolated_scene() -> Result {
    let c = loaded()?;
    assert_eq!(c.session.channels.len(), 6);
    for (i, ch) in c.session.channels.iter().enumerate() {
        let d = &c.audio.devices[&ch.id];
        assert_eq!(d.virtual_cable_id, Some(i as u8));
        assert!(d.expose_as_virtual_device && !ch.mute && ch.gain == 1.);
        if i < 3 {
            assert_eq!(ch.input_device.as_deref(), Some(""));
            assert_eq!(ch.sends.len(), 1);
            assert_eq!(ch.sends[0], send(c.session.channels[i + 3].id));
        } else {
            assert_eq!(ch.output_device.as_deref(), Some(""));
            assert!(ch.sends.is_empty());
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires installed AstralAudioVad and exclusive SHM client"]
fn live_three_cables() -> Result {
    let mut c = loaded()?;
    // Exercise the first assignment on an already running hardware clock.
    for i in 0..6 {
        c.apply(Action::Device(i, Device::default()))?;
    }
    c.apply(Action::Engine(true))?;
    c.apply(Action::Device(
        0,
        Device {
            virtual_cable_id: Some(0),
            expose_as_virtual_device: true,
            ..Default::default()
        },
    ))?;
    assert_eq!(c.snapshot()["rate"], 48000);
    c.apply(Action::Engine(false))?;
    let before = v2::probe()?;
    c = loaded()?;
    println!(
        "initial owner {} default {:?}",
        before.owner_pid,
        cpal::default_host()
            .default_output_device()
            .and_then(|d| d.default_output_config().ok())
    );
    c.apply(Action::Engine(true))?;
    let host = cpal::default_host();
    let mut streams = Vec::new();
    let mut recordings = Vec::new();
    let config = cpal::StreamConfig {
        channels: 2,
        sample_rate: cpal::SampleRate(48000),
        buffer_size: cpal::BufferSize::Default,
    };
    let tones = [400., 900., 1700.];
    let mut gates = Vec::new();
    for (i, hz) in tones.into_iter().enumerate() {
        let playback = if i < 2 {
            format!("Astral Virtual Output {}", i + 1)
        } else {
            "AstralAudio Virtual Cable 3".into()
        };
        let mic = format!("AstralAudio Virtual Cable {}", i + 4);
        let out = host
            .output_devices()?
            .find(|d| d.name().is_ok_and(|n| n.contains(&playback)))
            .ok_or(playback)?;
        let input = host
            .input_devices()?
            .find(|d| d.name().is_ok_and(|n| n.contains(&mic)))
            .ok_or(mic)?;
        println!("{} -> {}", out.name()?, input.name()?);
        let tone: [f32; 480] = std::array::from_fn(|k| 0.2 * (TAU * hz * k as f32 / 48000.).sin());
        let muted = Arc::new(AtomicBool::new(false));
        gates.push(Arc::clone(&muted));
        let mut wave = tone.into_iter().cycle();
        streams.push(out.build_output_stream(
            &config,
            move |data: &mut [f32], _| {
                if muted.load(Ordering::Relaxed) {
                    data.fill(0.);
                    return;
                }
                for (frame, sample) in data.as_chunks_mut::<2>().0.iter_mut().zip(&mut wave) {
                    frame.fill(sample);
                }
            },
            |_| {},
            None,
        )?);
        let (mut tx, rx) = rtrb::RingBuffer::new(240000);
        streams.push(input.build_input_stream(
            &config,
            move |data: &[f32], _| {
                for &frame in data.as_chunks::<2>().0 {
                    let _ = tx.push(frame);
                }
            },
            |_| {},
            None,
        )?);
        recordings.push(rx);
    }
    for stream in &streams {
        stream.play()?;
    }
    sleep(Duration::from_secs(1));
    let start = v2::probe()?;
    sleep(Duration::from_secs(2));
    let end = v2::probe()?;
    assert_eq!(end.owner_pid, std::process::id());
    assert_ne!(end.pool_flags & v2::CLIENT, 0);
    for (i, rx) in recordings.iter_mut().enumerate() {
        let samples: Vec<_> = std::iter::from_fn(|| rx.pop().ok())
            .skip(48000)
            .map(|[l, r]| (l + r) * 0.5)
            .collect();
        let rms = (samples.iter().map(|x| x * x).sum::<f32>() / samples.len() as f32).sqrt();
        let levels = tones.map(|hz| {
            samples
                .as_chunks::<480>()
                .0
                .iter()
                .map(|block| {
                    let (mut re, mut im) = (0., 0.);
                    for (j, x) in block.iter().enumerate() {
                        let (s, c) = (TAU * hz * j as f32 / 48000.).sin_cos();
                        re += c * x;
                        im += s * x;
                    }
                    re.hypot(im) / 240.
                })
                .sum::<f32>()
                / (samples.len() / 480) as f32
        });
        println!(
            "mic {} frames {} rms {rms} levels {levels:?}",
            i + 4,
            samples.len()
        );
        assert!(samples.len() > 48000 && rms > 0.01 && levels[i] > 0.01);
        for (j, level) in levels.into_iter().enumerate() {
            assert!(j == i || level < levels[i] * 0.01);
        }
    }
    for (i, s) in end.slots.iter().take(6).enumerate() {
        assert_ne!(before.slots[i].command, s.command);
        assert_eq!(s.command & 1, 1);
        assert_eq!(s.command, if i < 3 { s.render_ack } else { s.capture_ack });
        let old = &start.slots[i];
        assert_eq!(old.command, s.command);
        assert!(
            s.xrun_count.wrapping_sub(old.xrun_count) < 10,
            "frequent xruns on cable {}",
            i + 1
        );
        if i < 3 {
            assert_ne!(old.heartbeat, s.heartbeat);
        } else {
            assert_ne!(old.capture_read_pos, s.capture_read_pos);
        }
        println!(
            "slot {} command {} render {} capture {} heartbeat +{} xruns +{}",
            i + 1,
            s.command,
            s.render_ack,
            s.capture_ack,
            s.heartbeat.wrapping_sub(old.heartbeat),
            s.xrun_count.wrapping_sub(old.xrun_count)
        );
    }
    // A spectral floor alone cannot prove silence. Stop one source at a time
    // while the other two continue, then check both channels after draining.
    for (i, gate) in gates.iter().enumerate() {
        gate.store(true, Ordering::Relaxed);
        sleep(Duration::from_millis(400));
        for (j, rx) in recordings.iter_mut().enumerate() {
            let tail: Vec<_> = std::iter::from_fn(|| rx.pop().ok()).collect();
            let peak = tail
                .iter()
                .rev()
                .take(4800)
                .flatten()
                .fold(0f32, |p, x| p.max(x.abs()));
            println!("muted {} mic {} peak {peak}", i + 1, j + 4);
            assert!(tail.len() >= 4800);
            if i == j {
                assert_eq!(peak, 0.);
            } else {
                assert!(peak > 0.01);
            }
        }
        gate.store(false, Ordering::Relaxed);
    }
    drop(streams);
    c.apply(Action::Engine(false))?;
    assert_eq!(v2::probe()?.owner_pid, 0);
    Ok(())
}
