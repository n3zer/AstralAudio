#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use astral_engine::mixer::{MixerGraph, Route};
use astral_engine::{AudioPlugin, ChainControl, FxChain, FxSlot};
use astral_io::live::{DurationUs, LiveStream};
use astral_io::{AudioDevice, Direction, default_device, devices};
use astral_plugin_host::{ClapPlugin, PluginFormat, PluginInfo, Vst3Plugin, scan_plugins};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

struct Gain(f32);

impl AudioPlugin for Gain {
    fn prepare(&mut self, _: u32, _: usize) {}
    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        for sample in left.iter_mut().chain(right) {
            *sample *= self.0;
        }
    }
    fn latency_samples(&self) -> usize {
        0
    }
    fn reset(&mut self) {}
}

fn list_devices() {
    for direction in [Direction::Input, Direction::Output] {
        match default_device(direction) {
            Some(device) => match device.name() {
                Ok(name) => println!("Default {direction:?} = {name}"),
                Err(err) => eprintln!("Default {direction:?} name unavailable ({err})"),
            },
            None => println!("No default {direction:?}"),
        }
    }
    let devices = match devices() {
        Ok(devices) => devices,
        Err(err) => {
            eprintln!("Device enumeration failed ({err})");
            return;
        }
    };
    for device in devices {
        println!(
            "{}",
            device
                .name()
                .unwrap_or_else(|err| format!("Unnamed device ({err})"))
        );
        for direction in [Direction::Input, Direction::Output] {
            match device.formats(direction) {
                Ok(formats) => {
                    for format in formats {
                        let frames = format
                            .buffer_frames
                            .map_or_else(|| "unknown".to_owned(), |range| format!("{range:?}"));
                        println!(
                            "  {direction:?}  {} ch  {:?} Hz  buffer {frames} frames",
                            format.channels, format.sample_rates_hz
                        );
                    }
                }
                Err(err) => eprintln!("  {direction:?} unavailable ({err})"),
            }
        }
    }
}

fn smoke() -> Result<(), Box<dyn std::error::Error>> {
    list_devices();

    let (mut ui, mut audio) = ChainControl::new(FxChain::new(vec![], 48000, 64)?);
    ui.publisher().publish(Arc::new(FxChain::new(
        vec![FxSlot::new(Gain(0.5))],
        48000,
        64,
    )?))?;
    ui.flush();
    let mut left = [1., -0.5];
    let mut right = [-1., 0.25];
    audio.process(&mut left, &mut right)?;
    if ui.collect_retired().is_none() || left != [0.5, -0.25] || right != [-0.5, 0.125] {
        return Err("FX verification failed".into());
    }
    println!("Chain swap and stereo gain passed  L {left:?}  R {right:?}");
    Ok(())
}

fn timing(value: Option<DurationUs>) -> String {
    value.map_or_else(
        || "n/a".to_owned(),
        |v| format!("{:.2}/{:.2}/{:.2}", v.min, v.avg, v.max),
    )
}

fn monitor(buffer: u32) -> Result<(), Box<dyn std::error::Error>> {
    let stop = Arc::new(AtomicBool::new(false));
    let signal = Arc::clone(&stop);
    ctrlc::set_handler(move || signal.store(true, Ordering::Relaxed))?;
    let mut stream = LiveStream::start(buffer, || vec![FxSlot::new(Gain(0.5))])?;
    println!(
        "Monitoring {} Hz -> {} Hz, buffer request {:?}, gain 0.5. Press Ctrl+C to stop.",
        stream.input_sample_rate, stream.sample_rate, stream.buffer
    );
    println!("Cumulative callback min/avg/max in microseconds");
    while !stop.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_secs(1));
        let d = stream.diagnostics()?;
        println!(
            "input {} Hz {}  output {} Hz {}  drift {:+} ppm  ring {}/{} frames  underruns {}  overruns {}",
            stream.input_sample_rate,
            timing(d.input_us),
            stream.sample_rate,
            timing(d.output_us),
            d.drift_ppm,
            d.fill,
            stream.capacity,
            d.underruns,
            d.overruns
        );
    }
    stream.stop()?;
    println!("Monitoring stopped.");
    Ok(())
}

fn test_plugin(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let format = PluginFormat::from_path(path).ok_or("Expected a .clap or .vst3 path")?;
    let describe = |info: &PluginInfo, count: usize, latency: usize| {
        println!(
            "[{format}] {} ({}) by {}, {latency} samples latency, {count} parameters",
            info.name, info.id, info.vendor
        );
    };
    let (mut plugin, failed): (Box<dyn AudioPlugin>, _) = match format {
        PluginFormat::Clap => {
            let mut p = ClapPlugin::load(path, None)?;
            p.try_prepare(48000, 256)?;
            describe(p.info(), p.parameters().len(), p.latency_samples());
            let failed = p.failure_flag();
            (Box::new(p), failed)
        }
        PluginFormat::Vst3 => {
            let mut p = Vst3Plugin::load(path, None)?;
            p.try_prepare(48000, 256)?;
            describe(p.info(), p.parameters().len(), p.latency_samples());
            let failed = p.failure_flag();
            (Box::new(p), failed)
        }
    };
    // Exercise delayed output too, bounding work for implausible latency reports.
    let warmup = plugin.latency_samples().min(480_000).div_ceil(256);
    plugin.reset();
    let strip = FxChain::new(vec![FxSlot::from_boxed(plugin)], 48000, 256)?;
    let bus = FxChain::new(vec![], 48000, 256)?;
    let (mut control, mut mixer) = MixerGraph::new(vec![strip], vec![bus])?;
    control.route(vec![Route::new(0, 0)])?;
    let mut peak = 0.0_f32;
    for n in std::iter::repeat_n(256, warmup).chain([256, 128, 64, 1]) {
        let (left, right) = mixer.input(0).ok_or("Missing strip")?;
        left.fill(0.25);
        right.fill(-0.125);
        mixer.process(n)?;
        if failed.load(Ordering::Relaxed) {
            return Err(format!("{format} processing failed").into());
        }
        let (left, right) = mixer.output(0).ok_or("Missing bus")?;
        for sample in left.iter().chain(right) {
            if !sample.is_finite() {
                return Err(format!("Non-finite {format} output").into());
            }
            peak = peak.max(sample.abs());
        }
    }
    println!("Stereo {format} test passed, peak {peak}");
    Ok(())
}

mod app_pool;
mod autostart;
mod bindings;
mod chain;
mod console;
mod mixer;
mod scenes;
#[cfg(windows)]
struct SingleInstanceGuard(windows_sys::Win32::Foundation::HANDLE);

#[cfg(windows)]
impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                windows_sys::Win32::Foundation::CloseHandle(self.0);
            }
        }
    }
}

#[cfg(windows)]
fn acquire_single_instance() -> Result<Option<SingleInstanceGuard>, std::io::Error> {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError},
        System::Threading::CreateMutexW,
    };
    let name: Vec<u16> = "Local\\AstralAudio_SingleInstance"
        .encode_utf16()
        .chain([0])
        .collect();
    // Existence alone enforces single-instance ownership; the OS cleans up on exit/crash.
    let handle = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
    if handle.is_null() {
        return Err(std::io::Error::last_os_error());
    }
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe {
            CloseHandle(handle);
        }
        return Ok(None);
    }
    Ok(Some(SingleInstanceGuard(handle)))
}

#[cfg(not(windows))]
fn acquire_single_instance() -> Result<Option<()>, std::io::Error> {
    Ok(Some(()))
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1).peekable();
    if args.peek().is_none() {
        let Some(_instance) = acquire_single_instance()? else {
            eprintln!("AstralAudio is already running.");
            return Ok(());
        };
        return mixer::run(false);
    }
    if args.len() == 1
        && args
            .peek()
            .is_some_and(|s| matches!(s.as_str(), "--minimized" | "--tray"))
    {
        let Some(_instance) = acquire_single_instance()? else {
            eprintln!("AstralAudio is already running.");
            return Ok(());
        };
        return mixer::run(true);
    }
    if args.peek().is_some_and(|s| {
        matches!(
            s.as_str(),
            "--plugin" | "--open-editor" | "--load-chain" | "--save-chain"
        )
    }) {
        return chain::run(args);
    }
    let mut passthrough = false;
    let mut buffer = None;
    const USAGE: &str = "Usage: astral-app [--minimized | --tray | --list-plugins [PATH] | --test-plugin PATH | --passthrough [--buffer-size FRAMES]]\n       astral-app [--load-chain TRUSTED.json] [--plugin PATH | --open-editor PATH]... [--save-chain FILE.json]";
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--list-plugins" if !passthrough && buffer.is_none() && args.len() <= 1 => {
                let custom = args.next();
                for p in scan_plugins(custom.as_deref().map(Path::new)) {
                    println!("[{}] {}\t{}\t{}", p.format, p.name, p.id, p.path.display());
                }
                return Ok(());
            }
            "--test-plugin" if !passthrough && buffer.is_none() && args.len() == 1 => {
                return test_plugin(Path::new(&args.next().ok_or(USAGE)?));
            }
            "--smoke" => return smoke(),
            "--passthrough" => passthrough = true,
            "--buffer-size" if buffer.is_none() => {
                buffer = Some(args.next().ok_or(USAGE)?.parse::<u32>()?)
            }
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => return Err(USAGE.into()),
        }
    }
    if !passthrough {
        return Err(USAGE.into());
    }
    monitor(buffer.unwrap_or(256))
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            std::process::ExitCode::FAILURE
        }
    }
}
