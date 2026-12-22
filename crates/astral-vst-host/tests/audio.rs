#![cfg(windows)]
use astral_vst_host::{
    protocol::Request,
    shm::{AudioClient, ParamChange, Render, Worker},
};
use std::{
    io::{self, Read},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

#[test]
fn polling_timeout_stays_dry() -> io::Result<()> {
    let (mut audio, _) = AudioClient::create_polling(48000, 256)?;
    for i in 1..=2 {
        let mut left = [0.; 256];
        let mut right = [0.; 256];
        assert!(!audio.process_block(
            [&[1.; 256], &[-1.; 256]],
            [&mut left, &mut right],
            256,
            Duration::ZERO
        ));
        assert_eq!((left, right), ([1.; 256], [-1.; 256]));
        assert_eq!(audio.bypass_count(), i);
    }
    Ok(())
}

#[test]
fn unresponsive_worker() -> io::Result<()> {
    let (mut audio, _) = AudioClient::create(48000, 256)?;
    let mut l = [0.; 256];
    let mut r = [0.; 256];
    let start = Instant::now();
    assert!(!audio.process_block(
        [&[1.; 256], &[-1.; 256]],
        [&mut l, &mut r],
        256,
        Duration::from_secs(10)
    ));
    let elapsed = start.elapsed();
    println!("Unresponsive worker: {elapsed:?}");
    assert!(elapsed < Duration::from_secs_f64(256. / 48000.));
    assert_eq!((l, r), ([1.; 256], [-1.; 256]));
    assert_eq!(audio.bypass_count(), 1);
    Ok(())
}

#[test]
fn echo_worker() -> io::Result<()> {
    let Ok(json) = std::env::var("ASTRAL_ECHO_ATTACH") else {
        return Ok(());
    };
    let request: Request = serde_json::from_str(&json)?;
    let mut gain = 0.;
    let _worker = Worker::attach(&request, 48000, 256, move |left, right, edits| {
        for edit in edits {
            gain = edit.value as f32;
        }
        left[0] *= gain;
        right[0] *= gain;
        Render::Processed
    })?;
    io::stdin().read_exact(&mut [0]).or_else(|e| {
        if e.kind() == io::ErrorKind::UnexpectedEof {
            Ok(())
        } else {
            Err(e)
        }
    })
}

#[test]
fn round_trip() -> io::Result<()> {
    let (mut audio, request) = AudioClient::create(48000, 256)?;
    let mut child = Command::new(std::env::current_exe()?)
        .args(["--exact", "echo_worker"])
        .env("ASTRAL_ECHO_ATTACH", serde_json::to_string(&request)?)
        .stdin(Stdio::piped())
        .spawn()?;
    assert!(audio.push_param(ParamChange { id: 1, value: 0.5 }));
    let mut times = Vec::with_capacity(1000);
    let mut l = [0.; 256];
    let mut r = [0.; 256];
    let deadline = Instant::now() + Duration::from_secs(3);
    while times.len() < 1000 && Instant::now() < deadline {
        let start = Instant::now();
        if audio.process_block(
            [&[1.; 256], &[-1.; 256]],
            [&mut l, &mut r],
            256,
            Duration::from_millis(4),
        ) {
            times.push(start.elapsed());
            assert_eq!((l[0], r[0], l[255], r[255]), (0.5, -0.5, 1., -1.));
        } else {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    assert!(child.wait()?.success());
    assert_eq!(times.len(), 1000);
    times.sort_unstable();
    println!(
        "Stereo 48k/256, 1000 successful IPC blocks: median {:?}, p95 {:?}, p99 {:?}, bypasses including startup {}",
        times[500],
        times[950],
        times[990],
        audio.bypass_count()
    );
    Ok(())
}
