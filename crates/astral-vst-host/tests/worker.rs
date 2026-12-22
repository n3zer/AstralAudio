#![cfg(windows)]
use astral_vst_host::{
    client::{Client, ClientError},
    protocol::*,
};
use std::{path::PathBuf, time::Duration};

const BIN: &str = env!("CARGO_BIN_EXE_astral-vst-host");
const LIMIT: Duration = Duration::from_secs(10);

fn load(path: PathBuf) -> Request {
    Request::Load {
        path,
        class_id: None,
        sample_rate: 48000,
        block_size: 256,
    }
}

fn slot(path: PathBuf) -> astral_plugin_host::preset::PresetSlot {
    astral_plugin_host::preset::PresetSlot::new(&astral_plugin_host::PluginInfo {
        format: astral_plugin_host::PluginFormat::Vst3,
        id: String::new(),
        name: "Test".into(),
        vendor: String::new(),
        path,
    })
}

#[test]
fn sandbox_load_errors() {
    use astral_vst_host::insert::{Error, Insert};
    let binary = std::path::Path::new(BIN);
    let mut preset = slot(binary.with_file_name("absent-plugin.vst3"));
    assert!(matches!(
        Insert::load(
            &binary.with_file_name("absent-worker.exe"),
            &mut preset,
            48000,
            256
        ),
        Err(Error::Spawn { .. })
    ));
    assert!(
        matches!(Insert::load(binary,&mut preset,48000,256),Err(Error::Worker(e)) if e.contains("load_failed"))
    );
    assert_eq!(preset.name, "Test");
}

#[test]
#[ignore = "requires ASTRAL_PRO_Q4 pointing to a trusted Pro-Q 4 VST3"]
fn sandbox_pro_q_insert() -> Result<(), Box<dyn std::error::Error>> {
    use astral_engine::AudioPlugin;
    use astral_vst_host::insert::Insert;
    let mut preset = slot(
        PathBuf::from(std::env::var_os("ASTRAL_PRO_Q4").ok_or("missing ASTRAL_PRO_Q4")?)
            .canonicalize()?,
    );
    let mut insert = Insert::load(BIN.as_ref(), &mut preset, 48000, 256)?;
    let state = insert.get_state()?;
    assert!(!state.component_state.is_empty());
    insert.set_param(3, 0.75)?;
    assert_eq!(insert.get_param(3)?, 0.75);
    insert.set_state(&state.component_state, state.controller_state.as_deref())?;
    let signal: [f32; 256] =
        std::array::from_fn(|i| 0.2 * (std::f32::consts::TAU * i as f32 / 32.).sin());
    let mut peak = 0_f32;
    for _ in 0..128 {
        let (mut l, mut r) = (signal, signal);
        let before = insert.bypass_count();
        insert.process(&mut l, &mut r);
        if insert.bypass_count() == before {
            for sample in l.into_iter().chain(r) {
                assert!(sample.is_finite());
                peak = peak.max(sample.abs());
            }
        } else {
            assert_eq!((l, r), (signal, signal));
        }
    }
    println!(
        "{}: latency {}, bypassed {}/128, peak {peak}",
        preset.name,
        insert.latency_samples(),
        insert.bypass_count()
    );
    assert!(peak > 1e-5);
    Ok(())
}

#[test]
#[ignore = "requires ASTRAL_PRO_Q4 pointing to a trusted Pro-Q 4 VST3"]
fn crash_and_reload() -> Result<(), Box<dyn std::error::Error>> {
    use astral_engine::AudioPlugin;
    use astral_vst_host::insert::{Health, Insert};
    use std::{process::Command, thread, time::Instant};
    let mut preset = slot(
        PathBuf::from(std::env::var_os("ASTRAL_PRO_Q4").ok_or("missing ASTRAL_PRO_Q4")?)
            .canonicalize()?,
    );
    let mut plugin = Insert::load(BIN.as_ref(), &mut preset, 48000, 256)?;
    let handle = plugin.handle();
    let original = handle.cached_state().ok_or("initial cache missing")?;
    plugin.set_param(3, 0.75)?;
    for _ in 0..8 {
        plugin.process(&mut [0.1; 256], &mut [-0.1; 256]);
    }
    let deadline = Instant::now() + LIMIT;
    let cached = loop {
        let current = handle.cached_state().ok_or("cache lost")?;
        if current != original {
            break current;
        }
        if Instant::now() >= deadline {
            return Err("edit was not captured".into());
        }
        thread::sleep(Duration::from_millis(30));
    };
    assert_eq!(handle.health(), Health::Ok);
    assert!(
        Command::new("taskkill.exe")
            .args(["/F", "/PID", &handle.pid().to_string()])
            .status()?
            .success()
    );
    let deadline = Instant::now() + Duration::from_secs(4);
    while handle.health() == Health::Ok {
        if Instant::now() >= deadline {
            return Err("worker exit went undetected".into());
        }
        thread::sleep(Duration::from_millis(20));
    }
    assert!(matches!(handle.health(),Health::Crashed{reason} if !reason.is_empty()));
    for _ in 0..8 {
        let (mut l, mut r) = ([0.125; 256], [-0.25; 256]);
        plugin.process(&mut l, &mut r);
        assert_eq!((l, r), ([0.125; 256], [-0.25; 256]));
    }
    let failed = handle.reload(
        std::path::Path::new(BIN)
            .with_file_name("no-helper.exe")
            .as_path(),
        &preset,
        48000,
        256,
    )?;
    assert_eq!(handle.health(), Health::Reloading);
    assert!(failed.finish().is_err());
    assert!(matches!(handle.health(),Health::Crashed{reason} if reason.contains("no-helper")));
    let reload = handle.reload(BIN.as_ref(), &preset, 48000, 256)?;
    assert_eq!(handle.health(), Health::Reloading);
    let mut fresh = reload.finish()?;
    assert_ne!(fresh.handle().pid(), handle.pid());
    assert_eq!(fresh.handle().health(), Health::Ok);
    assert_eq!(fresh.get_state()?, *cached);
    assert_eq!(fresh.get_param(3)?, 0.75);
    for _ in 0..32 {
        fresh.process(&mut [0.1; 256], &mut [-0.1; 256]);
    }
    assert!(fresh.bypass_count() < 32);
    println!(
        "Restored {} bytes, {} bypasses after reload",
        cached.component_state.len(),
        fresh.bypass_count()
    );
    Ok(())
}

#[test]
fn early_exit_is_reported() -> Result<(), ClientError> {
    // The Rust test harness rejects --pipe and exits before connecting.
    let result = Client::spawn(std::env::current_exe()?, LIMIT);
    assert!(matches!(result,Err(ClientError::Exited(status)) if !status.success()));
    Ok(())
}

#[test]
fn control_session() -> Result<(), ClientError> {
    let mut client = Client::spawn(BIN, LIMIT)?;
    assert_eq!(
        client.request(&Request::Ping, LIMIT)?,
        Response::Ok(Payload::Pong)
    );
    assert!(
        matches!(client.request(&Request::GetInfo,LIMIT)?,Response::Err{code,..} if code=="not_loaded")
    );
    assert!(
        matches!(client.request(&load("missing-plugin.vst3".into()),LIMIT)?,Response::Err{code,..} if code=="load_failed")
    );
    assert_eq!(
        client.request(&Request::Ping, LIMIT)?,
        Response::Ok(Payload::Pong)
    );
    assert_eq!(client.shutdown()?.code(), Some(0));
    Ok(())
}

#[test]
#[ignore = "requires ASTRAL_PRO_Q4 pointing to a trusted Pro-Q 4 VST3"]
fn pro_q_state() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(std::env::var_os("ASTRAL_PRO_Q4").ok_or("missing ASTRAL_PRO_Q4")?)
        .canonicalize()?;
    let mut client = Client::spawn(BIN, LIMIT)?;
    let mut send = |request| -> Result<Payload, Box<dyn std::error::Error>> {
        match client.request(&request, LIMIT)? {
            Response::Ok(payload) => Ok(payload),
            Response::Err { code, message } => Err(format!("{code}: {message}").into()),
        }
    };
    assert_eq!(send(load(path))?, Payload::Ack);
    let Payload::Info {
        name,
        vendor,
        latency_samples,
        param_count,
        ..
    } = send(Request::GetInfo)?
    else {
        return Err("missing info".into());
    };
    assert!(!name.is_empty() && !vendor.is_empty());
    println!("{vendor} {name}: {latency_samples} samples, {param_count} parameters");
    let Payload::Params(params) = send(Request::ListParams)? else {
        return Err("missing parameters".into());
    };
    assert_eq!(params.len(), param_count);
    assert!(params.iter().any(|p| p.id == 3));
    let Payload::State(bytes) = send(Request::GetState)? else {
        return Err("missing state".into());
    };
    assert!(!bytes.component.is_empty());
    assert_eq!(
        send(Request::SetParam { id: 3, value: 0.75 })?,
        Payload::Ack
    );
    assert_eq!(send(Request::GetParam { id: 3 })?, Payload::Value(0.75));
    assert_eq!(send(Request::SetState { bytes })?, Payload::Ack);
    use astral_vst_host::shm::{AudioClient, ParamChange};
    let (mut audio, attach) = AudioClient::create(48000, 256)?;
    assert_eq!(send(attach)?, Payload::Ack);
    assert_eq!(send(Request::SetParam { id: 3, value: 0.6 })?, Payload::Ack);
    assert!(audio.push_param(ParamChange { id: 3, value: 0.75 }));
    let signal: [f32; 256] =
        std::array::from_fn(|i| 0.2 * (std::f32::consts::TAU * i as f32 / 32.).sin());
    let mut left = [0.; 256];
    let mut right = [0.; 256];
    let mut peak = 0_f32;
    let mut completed = 0;
    for _ in 0..128 {
        if audio.process_block(
            [&signal, &signal],
            [&mut left, &mut right],
            256,
            Duration::from_millis(4),
        ) {
            completed += 1;
            for x in left.iter().chain(&right) {
                assert!(x.is_finite());
                peak = peak.max(x.abs());
            }
        } else {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    println!("Pro-Q completed {completed}/128 blocks, peak {peak}");
    assert!(completed > 0 && peak > 1e-5);
    assert_eq!(send(Request::DetachAudio)?, Payload::Ack);
    assert_eq!(client.shutdown()?.code(), Some(0));
    Ok(())
}
