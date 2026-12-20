use crate::{autostart, console::*};
use astral_plugin_host::{
    PluginInfo,
    preset::*,
    scan::{Settings, default_paths, inspect, normalize},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::Mutex,
    time::{Duration, Instant},
};
use tauri::{
    AppHandle, Emitter, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent,
    menu::MenuBuilder,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

const AUTOSAVE_DEBOUNCE: Duration = Duration::from_millis(600);

struct Console {
    mixer_open: bool,
    session: SessionPreset,
    audio: Audio,
    settings: Settings,
    index: Vec<PluginInfo>,
    editing: Option<(u32, usize)>,
    last_session_path: Option<PathBuf>,
    dirty_since: Option<Instant>,
}
type Shared = Mutex<Console>;
type Reply = std::result::Result<(), String>;

#[derive(Deserialize)]
enum Drag {
    Channel(usize),
    Plugin(usize),
    Slot(usize, usize),
    Send(usize),
}
#[derive(Deserialize)]
enum Action {
    Drop(Drag, usize, usize),
    Remove(usize, usize),
    Tap(usize, usize),
    Disconnect(usize, usize),
    File(PathBuf, Option<usize>),
    Monitor,
    AddBus,
    AddOutput,
    DeleteBus(usize),
    Rename(usize, String),
    Pin(usize, bool),
    Device(usize, Device),
    InputDevice(usize, Option<String>),
    OutputDevice(usize, Option<String>),
    Fader(usize, Option<usize>, f32, bool),
    Solo(usize, bool),
    Pan(usize, f32),
    Mode(usize, SignalMode),
    SafetyLimiter(bool),
    Mix(usize, usize, f32, bool),
    Save(PathBuf, Option<usize>),
    Locate(usize, usize, PathBuf),
    Scan(Vec<PathBuf>),
}
impl Console {
    fn mark_dirty(&mut self) {
        if self.last_session_path.is_some() {
            self.dirty_since = Some(Instant::now());
        }
    }

    fn take_autosave(&mut self, force: bool) -> Option<(PathBuf, Vec<u8>)> {
        let path = self.last_session_path.as_ref()?;
        let dirty = self.dirty_since?;
        if !force && dirty.elapsed() < AUTOSAVE_DEBOUNCE {
            return None;
        }
        self.dirty_since = None;
        match self.audio.encode_session(&self.session) {
            Ok(bytes) => Some((path.clone(), bytes)),
            Err(err) => {
                eprintln!("Auto-save serialization failed: {err}");
                None
            }
        }
    }

    fn snapshot(&self) -> Value {
        let channels: Vec<_> = self
            .session
            .channels
            .iter()
            .map(|c| {
                // Never serialize large or opaque plugin state into the WebView.
                let slots: Vec<_> = c
                    .chain
                    .slots
                    .iter()
                    .enumerate()
                    .map(|(j, s)| {
                        json!({
                            "name": s.name, "format": s.format,
                            "wet": s.wet_dry, "bypass": s.bypass,
                            "missing": self.audio.missing.contains_key(&(c.id, j)),
                            "editing": self.editing == Some((c.id, j))
                        })
                    })
                    .collect();
                json!({
                    "id": c.id, "role": c.role, "name": c.name,
                    "gain": c.gain, "mute": c.mute, "solo": c.solo, "pan": c.pan,
                    "signal_mode": c.signal_mode,
                    "pinned_right": c.pinned_right,
                    "input_device": c.input_device,
                    "input_missing": self.audio.missing_inputs.contains(&c.id),
                    "output_device": c.output_device,
                    "output_missing": self.audio.missing_outputs.contains(&c.id),
                    "sends": c.sends, "slots": slots,
                    "device": self.audio.devices.get(&c.id).cloned().unwrap_or_default()
                })
            })
            .collect();
        let plugins: Vec<_> = self
            .index
            .iter()
            .map(|p| json!({"name": p.name, "vendor": p.vendor, "format": p.format}))
            .collect();
        let latency = self.audio.live.as_ref().map(|l| {
            compute_latency(
                l.sample_rate,
                l.block_size,
                l.control.pdc_latency_samples().min(u32::MAX as usize) as u32,
            )
        });
        json!({
            "channels": channels, "plugins": plugins,
            "paths": self.settings.plugin_search_paths, "defaults": default_paths(),
            "rate": self.audio.live.as_ref().map(|l| l.sample_rate),
            "latency": latency,
            "start_with_windows": autostart::is_enabled(),
            "safety_limiter": self.settings.safety_limiter
        })
    }

    fn validate(&self, action: &Action) -> Result {
        let s = &self.session;
        let channel_at = |i: usize| s.channels.get(i).ok_or("Channel changed");
        let slot_at = |i, j| channel_at(i)?.chain.slots.get(j).ok_or("Slot changed");
        if let Some((edit_id, _)) = self.editing {
            let deleting_edited = matches!(
                action,
                Action::DeleteBus(i) if s.channels.get(*i).is_some_and(|c| c.id == edit_id)
            );
            if !deleting_edited
                && matches!(
                    action,
                    Action::AddBus
                        | Action::AddOutput
                        | Action::DeleteBus(_)
                        | Action::InputDevice(..)
                        | Action::OutputDevice(..)
                        | Action::File(..)
                        | Action::Drop(Drag::Slot(..) | Drag::Plugin(_), ..)
                        | Action::Remove(..)
                        | Action::Locate(..)
                        | Action::Scan(_)
                        | Action::Save(..)
                )
            {
                return Err("Close the plugin editor to finish applying its state first".into());
            }
        }
        match action {
            Action::Drop(d, i, at) => {
                let c = channel_at(*i)?;
                match d {
                    Drag::Channel(k) | Drag::Send(k) => {
                        channel_at(*k)?;
                    }
                    Drag::Slot(k, j) => {
                        slot_at(*k, *j)?;
                        if *at > c.chain.slots.len() {
                            return Err("Slot changed".into());
                        }
                    }
                    Drag::Plugin(p) => {
                        self.index.get(*p).ok_or("Plugin changed")?;
                        if *at > c.chain.slots.len() {
                            return Err("Slot changed".into());
                        }
                    }
                }
            }
            Action::Remove(i, j) | Action::Locate(i, j, _) | Action::Mix(i, j, ..) => {
                slot_at(*i, *j)?;
            }
            Action::Tap(i, j) | Action::Disconnect(i, j) | Action::Fader(i, Some(j), ..) => {
                channel_at(*i)?.sends.get(*j).ok_or("Send changed")?;
            }
            Action::Fader(i, None, ..)
            | Action::Solo(i, _)
            | Action::Pan(i, _)
            | Action::Mode(i, _)
            | Action::Pin(i, _)
            | Action::DeleteBus(i)
            | Action::Rename(i, _)
            | Action::InputDevice(i, _)
            | Action::OutputDevice(i, _)
            | Action::Device(i, _)
            | Action::File(_, Some(i))
            | Action::Save(_, Some(i)) => {
                channel_at(*i)?;
            }
            _ => {}
        }
        Ok(())
    }
    fn apply(&mut self, action: Action) -> Result {
        self.validate(&action)?;
        let marks_dirty = !matches!(
            action,
            Action::Monitor | Action::Scan(_) | Action::Save(..) | Action::SafetyLimiter(_)
        );
        let s = &mut self.session;
        match action {
            Action::Rename(i, name) => {
                if name.trim().is_empty() {
                    return Err("Enter a channel name".into());
                }
                s.channels[i].name = name.trim().into();
            }
            Action::Pin(i, pinned) => {
                s.channels[i].pinned_right = pinned;
            }
            Action::InputDevice(i, device_id) => {
                let c = &mut s.channels[i];
                if !matches!(c.role, Role::Input | Role::Group) {
                    return Err("Only Input and Bus channels can select an input device".into());
                }
                let normalized = match (c.role, device_id.as_deref()) {
                    (Role::Group, Some("")) => None,
                    _ => device_id,
                };
                let src = channel_input_source(c.role, normalized.as_deref());
                c.device_label = match &src {
                    astral_io::live::InputSource::Default => "Default input".into(),
                    astral_io::live::InputSource::None => {
                        if c.role == Role::Group {
                            String::new()
                        } else {
                            "None".into()
                        }
                    }
                    astral_io::live::InputSource::Device(name) => name.clone(),
                };
                let id = c.id;
                c.input_device = normalized;
                if let Some(stream) = self.audio.live.take() {
                    stream.stop()?;
                    self.audio.start(s)?;
                } else {
                    match src {
                        astral_io::live::InputSource::Device(name) => {
                            let found = astral_io::input_devices()
                                .ok()
                                .is_some_and(|devs| devs.iter().any(|d| d.id == name));
                            if found {
                                self.audio.missing_inputs.remove(&id);
                            } else {
                                self.audio.missing_inputs.insert(id);
                            }
                        }
                        _ => {
                            self.audio.missing_inputs.remove(&id);
                        }
                    }
                }
            }
            Action::OutputDevice(i, device_id) => {
                let c = &mut s.channels[i];
                if c.role != Role::Output {
                    return Err("Only Output channels can select an output device".into());
                }
                // `None` is the canonical System Default binding on disk.
                let normalized = device_id.filter(|d| d != "__default__");
                let src = channel_output_source(c.role, normalized.as_deref());
                c.device_label = output_label(&src);
                let id = c.id;
                c.output_device = normalized;
                if let Some(stream) = self.audio.live.take() {
                    stream.stop()?;
                    self.audio.start(s)?;
                } else if let astral_io::live::OutputSource::Device(name) = src {
                    let found = astral_io::output_devices()
                        .ok()
                        .is_some_and(|devs| devs.iter().any(|d| d.id == name));
                    if found {
                        self.audio.missing_outputs.remove(&id);
                    } else {
                        self.audio.missing_outputs.insert(id);
                    }
                } else {
                    self.audio.missing_outputs.remove(&id);
                }
            }
            Action::Device(i, mut d) => {
                let c = &s.channels[i];
                if c.role == Role::Input {
                    return Err("Inputs cannot be virtual outputs".into());
                }
                d.virtual_device_name = d.virtual_device_name.filter(|v| !v.trim().is_empty());
                if d.expose_as_virtual_device && d.virtual_device_name.is_none() {
                    d.virtual_device_name = Some(c.name.clone());
                }
                self.audio.devices.insert(c.id, d);
            }
            Action::Fader(i, j, gain, mute) => {
                let gain = gain.clamp(0., 2.);
                let c = &mut s.channels[i];
                if let Some(j) = j {
                    let send = &mut c.sends[j];
                    send.gain = gain;
                    send.mute = mute;
                    if let Some(f) = self.audio.sends.get(&(c.id, send.destination)) {
                        f.set_gain(gain);
                        f.set_mute(mute);
                    }
                } else {
                    c.gain = gain;
                    c.mute = mute;
                    if let Some(ctrl) = self.audio.control(s, &s.channels[i]) {
                        ctrl.fader.set_gain(gain);
                        ctrl.fader.set_mute(mute);
                    }
                }
            }
            Action::Solo(i, solo) => {
                s.channels[i].solo = solo;
                if let Some(ctrl) = self.audio.control(s, &s.channels[i]) {
                    ctrl.set_solo(solo);
                }
            }
            Action::Pan(i, pan) => {
                let pan = if pan.is_finite() {
                    pan.clamp(-1.0, 1.0)
                } else {
                    0.0
                };
                s.channels[i].pan = pan;
                if let Some(ctrl) = self.audio.control(s, &s.channels[i]) {
                    ctrl.set_pan(pan);
                }
            }
            Action::SafetyLimiter(enabled) => {
                self.settings.safety_limiter = enabled;
                self.audio.safety_limiter = enabled;
                if let Some(live) = &self.audio.live {
                    live.control.set_safety_limiter(enabled);
                }
                self.settings.persist()?;
            }
            Action::Mode(i, mode) => {
                s.channels[i].signal_mode = mode;
                if let Some(ctrl) = self.audio.control(s, &s.channels[i]) {
                    ctrl.set_mode(channel_mode(mode));
                }
            }
            Action::Mix(i, j, wet, bypass) => {
                let c = &mut s.channels[i];
                let slot = &mut c.chain.slots[j];
                slot.wet_dry = wet.clamp(0., 1.);
                slot.bypass = bypass;
                self.audio.sync_slot((c.id, j), slot);
            }
            Action::Scan(paths) => {
                if paths.iter().any(|p| !p.is_dir()) {
                    return Err("Choose existing directories".into());
                }
                self.settings.plugin_search_paths = paths;
                self.settings.persist()?;
                self.index = self.settings.scan();
                self.audio
                    .refresh(s, &self.index, &(0..s.channels.len()).collect::<Vec<_>>())?;
            }
            Action::Save(path, target) => {
                if let Some(i) = target {
                    s.channels[i].chain.save(&path)?
                } else {
                    self.audio.save(s, &path)?
                }
            }
            Action::Locate(i, j, path) => {
                let slot = &mut self.session.channels[i].chain.slots[j];
                let plugins = inspect(path.canonicalize()?);
                if plugins.is_empty() || plugins[0].format != slot.format {
                    return Err("Select a plugin of the same format".into());
                }
                let info = plugins
                    .iter()
                    .find(|p| p.id == slot.id)
                    .or_else(|| {
                        plugins
                            .iter()
                            .find(|p| normalize(&p.name) == normalize(&slot.name))
                    })
                    .or_else(|| (plugins.len() == 1).then(|| &plugins[0]))
                    .ok_or("Multiple classes in module, no matching plugin")?;
                slot.bind(info);
                self.audio.missing.remove(&(self.session.channels[i].id, j));
                self.audio.publish(&mut self.session, &[i])?;
            }
            Action::Monitor => {
                if let Some(l) = self.audio.live.take() {
                    l.stop()?;
                    self.audio.missing_inputs.clear();
                    self.audio.missing_outputs.clear();
                } else {
                    self.audio.start(s)?;
                }
            }
            Action::AddBus | Action::AddOutput => {
                let id = s
                    .channels
                    .iter()
                    .map(|c| c.id)
                    .max()
                    .unwrap_or_default()
                    .checked_add(1)
                    .ok_or("No free channel ID")?;
                let (role, prefix) = match action {
                    Action::AddOutput => (Role::Output, "Output"),
                    _ => (Role::Group, "Bus"),
                };
                let number = s.channels.iter().filter(|c| c.role == role).count() + 1;
                s.channels
                    .push(channel(id, role, &format!("{prefix} {number}")));
                if let Some(stream) = self.audio.live.take() {
                    stream.stop()?;
                    self.audio.start(s)?;
                }
            }
            Action::DeleteBus(i) => {
                match s.channels[i].role {
                    Role::Group => {}
                    Role::Output => {
                        let outputs = s.channels.iter().filter(|c| c.role == Role::Output);
                        if outputs.count() <= 1 {
                            return Err("Cannot delete the last Output bus".into());
                        }
                    }
                    Role::Input => return Err("Only Bus and Output channels can be deleted".into()),
                }
                if s.channels.len() <= 1 {
                    return Err("Cannot delete the last channel".into());
                }
                let deleted_id = s.channels[i].id;
                if self.editing.is_some_and(|(id, _)| id == deleted_id) {
                    self.audio.end_edit();
                    self.editing = None;
                }
                s.channels.remove(i);
                for ch in &mut s.channels {
                    ch.sends.retain(|send| send.destination != deleted_id);
                }
                self.audio.devices.remove(&deleted_id);
                self.audio.missing_inputs.remove(&deleted_id);
                self.audio.missing_outputs.remove(&deleted_id);
                self.audio.missing.retain(|(id, _), _| *id != deleted_id);
                self.audio
                    .sends
                    .retain(|&(src, dst), _| src != deleted_id && dst != deleted_id);
                if let Some(stream) = self.audio.live.take() {
                    stream.stop()?;
                    self.audio.start(s)?;
                } else {
                    self.audio.route(s)?;
                }
            }
            Action::File(path, target) => {
                if !path
                    .extension()
                    .and_then(|s| s.to_str())
                    .is_some_and(|ext| {
                        ["json", "astral"]
                            .iter()
                            .any(|x| ext.eq_ignore_ascii_case(x))
                    })
                {
                    return Err("Expected .json or .astral".into());
                }
                self.audio.load(s, target, &path, &self.index)?;
            }
            Action::Drop(Drag::Channel(from), to, side) => {
                move_channel(s, from, to, side != 0);
            }
            Action::Drop(Drag::Send(i), to, _) => {
                let dest = s.channels[to].id;
                s.channels[i].sends.push(send(dest));
                if let Err(e) = self.audio.route(s) {
                    s.channels[i].sends.pop();
                    return Err(e);
                }
            }
            Action::Tap(i, j) | Action::Disconnect(i, j) => {
                let old = s.channels[i].sends.clone();
                if matches!(action, Action::Tap(..)) {
                    let tap = &mut s.channels[i].sends[j].tap;
                    *tap = match tap {
                        Tap::Pre => Tap::Post,
                        Tap::Post => Tap::Pre,
                    };
                } else {
                    s.channels[i].sends.remove(j);
                }
                if let Err(e) = self.audio.route(s) {
                    s.channels[i].sends = old;
                    return Err(e);
                }
            }
            Action::Remove(i, j) => {
                s.channels[i].chain.slots.remove(j);
                self.audio.refresh(s, &self.index, &[i])?;
            }
            Action::Drop(payload, i, at) => {
                match payload {
                    Drag::Slot(from, j) => move_slot(s, from, j, i, at),
                    Drag::Plugin(p) => s.channels[i]
                        .chain
                        .slots
                        .insert(at, PresetSlot::new(&self.index[p])),
                    _ => return Ok(()),
                }
                if let Drag::Slot(from, _) = payload
                    && from != i
                {
                    self.audio.refresh(s, &self.index, &[from, i])?;
                } else {
                    self.audio.refresh(s, &self.index, &[i])?;
                }
            }
        }
        if marks_dirty {
            self.mark_dirty();
        }
        Ok(())
    }
}
fn locked(app: &AppHandle) -> std::sync::MutexGuard<'_, Console> {
    app.state::<Shared>()
        .inner()
        .lock()
        .expect("mixer state poisoned")
}
fn notify(app: &AppHandle, error: Option<String>) {
    if let Some(w) = app.get_webview_window("mixer") {
        let _ = w.emit("changed", error);
    }
}
fn flush_session(app: &AppHandle) {
    let pending = locked(app).take_autosave(true);
    if let Some((path, bytes)) = pending
        && let Err(err) = write_atomic(&path, &bytes)
    {
        eprintln!("Auto-save failed ({}): {err}", path.display());
    }
}
#[tauri::command]
fn get_state_snapshot(app: AppHandle) -> Value {
    locked(&app).snapshot()
}
#[tauri::command]
fn get_autostart() -> bool {
    autostart::is_enabled()
}
#[tauri::command]
fn set_autostart(app: AppHandle, enabled: bool) -> Reply {
    autostart::set_enabled(enabled).map_err(|e| e.to_string())?;
    let mut c = locked(&app);
    c.settings.start_with_windows = enabled;
    c.settings.persist().map_err(|e| e.to_string())
}
#[tauri::command]
fn change(app: AppHandle, action: Action) -> Reply {
    let monitor = matches!(action, Action::Monitor);
    let mut c = locked(&app);
    let result = c.apply(action).map_err(|e| e.to_string());
    let wake = monitor || c.dirty_since.is_some();
    drop(c);
    if wake {
        wake_service(&app);
    }
    result
}
#[tauri::command]
fn list_input_devices() -> std::result::Result<Vec<Value>, String> {
    let devices = astral_io::input_devices().map_err(|e| e.to_string())?;
    Ok(devices
        .into_iter()
        .map(|d| {
            json!({
                "id": d.id,
                "name": d.name,
                "is_default": d.is_default,
                "sample_rate": d.sample_rate,
                "channels": d.channels
            })
        })
        .collect())
}
#[tauri::command]
fn set_channel_input(app: AppHandle, i: usize, device_id: Option<String>) -> Reply {
    let mut c = locked(&app);
    let result = c
        .apply(Action::InputDevice(i, device_id))
        .map_err(|e| e.to_string());
    let wake = c.dirty_since.is_some();
    drop(c);
    if wake {
        wake_service(&app);
    }
    result
}
#[tauri::command]
fn list_output_devices() -> std::result::Result<Vec<Value>, String> {
    let devices = astral_io::output_devices().map_err(|e| e.to_string())?;
    Ok(devices
        .into_iter()
        .map(|d| {
            json!({
                "id": d.id,
                "name": d.name,
                "is_default": d.is_default,
                "sample_rate": d.sample_rate,
                "channels": d.channels
            })
        })
        .collect())
}
#[tauri::command]
fn set_channel_output(app: AppHandle, i: usize, device_id: Option<String>) -> Reply {
    let mut c = locked(&app);
    let result = c
        .apply(Action::OutputDevice(i, device_id))
        .map_err(|e| e.to_string());
    let wake = c.dirty_since.is_some();
    drop(c);
    if wake {
        wake_service(&app);
    }
    result
}
#[tauri::command]
fn set_channel_mode(app: AppHandle, i: usize, mode: SignalMode) -> Reply {
    let mut c = locked(&app);
    let result = c.apply(Action::Mode(i, mode)).map_err(|e| e.to_string());
    let wake = c.dirty_since.is_some();
    drop(c);
    if wake {
        wake_service(&app);
    }
    result
}
#[tauri::command]
fn edit(app: AppHandle, i: usize, j: usize) -> Reply {
    let mut c = locked(&app);
    if c.editing.is_some() {
        return Err("An editor is already open".into());
    }
    let channel = c.session.channels.get(i).ok_or("Unknown channel")?;
    let id = channel.id;
    let mut slot = channel.chain.slots.get(j).ok_or("Unknown slot")?.clone();
    if c.audio.missing.contains_key(&(id, j)) {
        return Err("Locate the plugin first".into());
    }
    let (editor, rate, max) = c
        .audio
        .begin_edit((id, j), &mut slot)
        .map_err(|e| e.to_string())?;
    c.editing = Some((id, j));
    drop(c);
    std::thread::spawn(move || {
        let result = editor.run(&mut slot, rate, max).map_err(|e| e.to_string());
        let mut c = locked(&app);
        if c.editing == Some((id, j)) {
            c.audio.end_edit();
            c.editing = None;
        }
        if result.is_ok()
            && let Some(i) = c.session.channels.iter().position(|ch| ch.id == id)
        {
            let dest = &mut c.session.channels[i].chain.slots[j];
            dest.state = slot.state;
            dest.component_state = slot.component_state;
            dest.controller_state = slot.controller_state;
            c.mark_dirty();
        }
        drop(c);
        flush_session(&app);
        notify(&app, result.err());
    });
    Ok(())
}
#[tauri::command]
async fn choose(kind: String) -> Option<PathBuf> {
    let dialog = rfd::AsyncFileDialog::new();
    let preset = || rfd::AsyncFileDialog::new().add_filter("AstralAudio", &["astral", "json"]);
    let file = match kind.as_str() {
        "folder" => dialog.pick_folder().await,
        "plugin" => {
            dialog
                .add_filter("Plugin", &["vst3", "clap"])
                .pick_file()
                .await
        }
        "load" => preset().pick_file().await,
        "save" => preset().set_file_name("Session.astral").save_file().await,
        _ => None,
    }?;
    Some(file.path().to_owned())
}

fn show(app: &AppHandle) -> tauri::Result<()> {
    if let Some(w) = app.get_webview_window("mixer") {
        w.unminimize()?;
        return w.set_focus();
    }
    let w = WebviewWindowBuilder::new(app, "mixer", WebviewUrl::default())
        .title("AstralAudio")
        .inner_size(1200., 800.)
        .min_inner_size(680., 540.)
        .build()?;
    locked(app).mixer_open = true;
    wake_service(app);
    let handle = app.clone();
    w.on_window_event(move |event| match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            if let Some(w) = handle.get_webview_window("mixer") {
                let _ = w.destroy();
            }
        }
        WindowEvent::Destroyed => {
            locked(&handle).mixer_open = false;
            wake_service(&handle);
        }
        _ => {}
    });
    Ok(())
}

// Wake only for lifecycle changes. No window or WebView is owned by this worker.
fn wake_service(app: &AppHandle) {
    app.state::<std::thread::Thread>().unpark();
}

fn service(app: AppHandle) {
    let mut last_latency: Option<LatencyInfo> = None;
    loop {
        let mut c = locked(&app);
        let save = c.take_autosave(false);
        let failed = c
            .audio
            .live
            .as_mut()
            .map(|l| l.take_failed_outputs())
            .unwrap_or_default();
        if !failed.is_empty() {
            let console = &mut *c;
            console.audio.mark_failed_outputs(&console.session, &failed);
            if let Some(w) = app.get_webview_window("mixer") {
                let _ = w.emit("changed", Some("Output device disconnected"));
            }
        }
        let wait_save = c
            .dirty_since
            .map(|t| AUTOSAVE_DEBOUNCE.saturating_sub(t.elapsed()));
        let Some(live) = &mut c.audio.live else {
            last_latency = None;
            drop(c);
            if let Some((path, bytes)) = save
                && let Err(err) = write_atomic(&path, &bytes)
            {
                eprintln!("Auto-save failed ({}): {err}", path.display());
            }
            if let Some(wait) = wait_save {
                std::thread::park_timeout(wait);
            } else {
                std::thread::park();
            }
            continue;
        };
        // Retired audio plans still need off-callback collection in tray mode.
        live.control.service();
        let current_latency = Some(compute_latency(
            live.sample_rate,
            live.block_size,
            live.control.pdc_latency_samples().min(u32::MAX as usize) as u32,
        ));
        if !c.mixer_open {
            drop(c);
            if let Some((path, bytes)) = save
                && let Err(err) = write_atomic(&path, &bytes)
            {
                eprintln!("Auto-save failed ({}): {err}", path.display());
            }
            std::thread::park_timeout(Duration::from_millis(250));
            continue;
        };
        let emit_latency = current_latency != last_latency;
        last_latency = current_latency;
        let peaks: Vec<_> = c
            .session
            .channels
            .iter()
            .filter_map(|ch| {
                c.audio
                    .control(&c.session, ch)
                    .map(|ctrl| (ch.id, ctrl.peaks()))
            })
            .collect();
        drop(c);
        if let Some((path, bytes)) = save
            && let Err(err) = write_atomic(&path, &bytes)
        {
            eprintln!("Auto-save failed ({}): {err}", path.display());
        }
        if let Some(w) = app.get_webview_window("mixer") {
            let _ = w.emit("peaks", peaks);
            if emit_latency {
                let _ = w.emit("latency", current_latency);
            }
        }

        std::thread::park_timeout(Duration::from_millis(33));
    }
}
pub fn run(start_minimized: bool) -> Result {
    let settings = Settings::read()?;
    let index = settings.scan();
    let last_session_path = Settings::config_dir()
        .ok()
        .map(|dir| dir.join("last_session.json"));
    let (session, mut audio) = last_session_path.as_deref().map_or_else(
        || (initial(), Audio::default()),
        |p| restore_session(p, &index),
    );
    audio.safety_limiter = settings.safety_limiter;
    let console = Console {
        index,
        settings,
        audio,
        session,
        editing: None,
        mixer_open: false,
        last_session_path,
        dirty_since: None,
    };
    tauri::Builder::default()
        .manage(Mutex::new(console))
        .invoke_handler(tauri::generate_handler![
            get_state_snapshot,
            get_autostart,
            set_autostart,
            list_input_devices,
            set_channel_input,
            list_output_devices,
            set_channel_output,
            change,
            set_channel_mode,
            edit,
            choose
        ])
        .setup(move |app| {
            let handle = app.handle().clone();
            let worker = std::thread::Builder::new()
                .name("mixer-control".into())
                .spawn(move || service(handle))?;
            app.manage(worker.thread().clone());
            let menu = MenuBuilder::new(app)
                .text("show", "Show Mixer")
                .text("monitor", "Monitor Toggle")
                .separator()
                .text("quit", "Quit")
                .build()?;
            TrayIconBuilder::new()
                .icon(
                    app.default_window_icon()
                        .ok_or("Missing tray icon")?
                        .clone(),
                )
                .tooltip("AstralAudio")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        let _ = show(app);
                    }
                    "monitor" => {
                        let error = change(app.clone(), Action::Monitor).err();
                        notify(app, error);
                    }
                    "quit" => {
                        flush_session(app);
                        if let Some(live) = locked(app).audio.live.take() {
                            let _ = live.stop();
                        }
                        app.exit(0);
                    }
                    _ => (),
                })
                .on_tray_icon_event(|tray, event| {
                    if matches!(
                        event,
                        TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        }
                    ) {
                        let _ = show(tray.app_handle());
                    }
                })
                .build(app)?;
            if !start_minimized {
                show(app.handle())?;
            }
            Ok(())
        })
        .build(tauri::generate_context!())?
        .run(|app, event| match event {
            RunEvent::ExitRequested {
                code: None, api, ..
            } => {
                api.prevent_exit();
            }
            RunEvent::Exit => {
                flush_session(app);
            }
            _ => {}
        });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offline() -> Console {
        Console {
            session: initial(),
            audio: Audio::default(),
            settings: Settings::default(),
            index: vec![],
            editing: None,
            mixer_open: false,
            last_session_path: None,
            dirty_since: None,
        }
    }

    #[test]
    fn v1_device_names_and_visual_order_round_trip() -> Result {
        let path = std::env::temp_dir().join(format!("astral-v1-{}.astral", std::process::id()));
        let mut c = offline();
        initial().save(&path)?;
        c.apply(Action::File(path.clone(), None))?;
        assert_eq!(
            c.snapshot()["channels"][1]["device"]["expose_as_virtual_device"],
            false
        );
        c.apply(Action::Rename(2, "OBS Stream".into()))?;
        c.apply(Action::Device(
            2,
            Device {
                expose_as_virtual_device: true,
                virtual_device_name: None,
            },
        ))?;
        c.apply(Action::Device(
            1,
            Device {
                expose_as_virtual_device: true,
                virtual_device_name: Some("Discord Mic".into()),
            },
        ))?;
        c.apply(serde_json::from_value(json!({"Drop":[{"Channel":2},0,0]}))?)?;
        c.apply(Action::Save(path.clone(), None))?;
        let json: Value = serde_json::from_slice(&std::fs::read(&path)?)?;
        assert_eq!(json["schema_version"], 1);
        assert_eq!(json["channels"][0]["virtual_device_name"], "OBS Stream");
        assert_eq!(json["channels"][2]["virtual_device_name"], "Discord Mic");
        assert_eq!(json["channels"][2]["expose_as_virtual_device"], true);
        assert_eq!(json["channels"][1]["sends"][0]["destination"], 3);
        assert_eq!(SessionPreset::load(&path)?, c.session);
        let mut reopened = offline();
        reopened.apply(Action::File(path.clone(), None))?;
        assert_eq!(c.snapshot(), reopened.snapshot());
        std::fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn routing_errors_do_not_mutate_snapshot() -> Result {
        let mut c = offline();
        c.apply(Action::Drop(Drag::Send(2), 1, 0))?;
        c.apply(Action::Tap(2, 0))?;
        c.apply(Action::Fader(2, Some(0), 0.5, true))?;
        let before = c.snapshot();
        assert_eq!(
            before["channels"][2]["sends"][0],
            json!({"gain":0.5,"mute":true,"destination":2,"tap":"Pre"})
        );
        assert!(c.apply(Action::Drop(Drag::Send(1), 0, 0)).is_err());
        assert!(c.apply(Action::Drop(Drag::Send(2), 1, 0)).is_err());
        assert!(c.apply(Action::Remove(4, 8)).is_err());
        assert_eq!(before, c.snapshot());
        Ok(())
    }

    #[test]
    fn missing_slot_blobs_stay_in_rust_and_survive_moves() -> Result {
        let mut c = offline();
        let mut slot = PresetSlot::new(&PluginInfo {
            format: astral_plugin_host::PluginFormat::Vst3,
            name: "Lost".into(),
            vendor: String::new(),
            id: "missing".into(),
            path: "absent.vst3".into(),
        });
        slot.component_state = Some(vec![0, 128, 255]);
        slot.controller_state = Some(vec![23, 0]);
        c.session.channels[0].chain.slots.push(slot.clone());
        c.apply(Action::Mix(0, 0, 0.35, true))?;
        c.apply(Action::Drop(Drag::Slot(0, 0), 1, 0))?;
        slot.wet_dry = 0.35;
        slot.bypass = true;
        let snapshot = c.snapshot();
        let fx = &snapshot["channels"][1]["slots"][0];
        assert_eq!(fx["missing"], true);
        assert!(fx.get("component_state").is_none());
        let path = std::env::temp_dir().join(format!("astral-missing-{}.json", std::process::id()));
        c.apply(Action::Save(path.clone(), None))?;
        assert_eq!(SessionPreset::load(&path)?.channels[1].chain.slots, [slot]);
        std::fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn signal_mode_persists_and_defaults_for_legacy_presets() -> Result {
        let path = std::env::temp_dir().join(format!("astral-mode-{}.astral", std::process::id()));
        let mut c = offline();
        c.apply(Action::Mode(0, SignalMode::Left))?;
        c.apply(Action::Mode(1, SignalMode::Mono))?;
        assert_eq!(c.snapshot()["channels"][0]["signal_mode"], "Left");
        assert_eq!(c.snapshot()["channels"][1]["signal_mode"], "Mono");
        assert_eq!(c.snapshot()["channels"][2]["signal_mode"], "Stereo");
        c.apply(Action::Save(path.clone(), None))?;
        let mut json: Value = serde_json::from_slice(&std::fs::read(&path)?)?;
        assert_eq!(json["channels"][0]["signal_mode"], "Left");
        assert_eq!(json["channels"][1]["signal_mode"], "Mono");
        if let Some(obj) = json["channels"][0].as_object_mut() {
            obj.remove("signal_mode");
        }
        std::fs::write(&path, serde_json::to_vec_pretty(&json)?)?;
        let loaded = SessionPreset::load(&path)?;
        assert_eq!(loaded.channels[0].signal_mode, SignalMode::Stereo);
        assert_eq!(loaded.channels[1].signal_mode, SignalMode::Mono);
        std::fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn autosave_atomic_restore_and_corrupt_fallback() -> Result {
        let dir = std::env::temp_dir().join(format!("astral-autosave-{}", std::process::id()));
        let path = dir.join("last_session.json");
        let _ = std::fs::remove_dir_all(&dir);

        // Missing file falls back to default session.
        let (restored, _) = restore_session(&path, &[]);
        assert_eq!(restored, initial());

        // Atomic write + restore round-trip preserves changes.
        let mut c = offline();
        c.last_session_path = Some(path.clone());
        c.apply(Action::AddBus)?;
        c.apply(Action::Rename(3, "Vox Bus".into()))?;
        c.apply(Action::Mode(0, SignalMode::Right))?;
        c.apply(Action::Fader(0, None, 0.75, true))?;
        assert!(c.dirty_since.is_some());
        let (out_path, bytes) = c.take_autosave(true).ok_or("expected pending autosave")?;
        assert!(c.dirty_since.is_none());
        write_atomic(&out_path, &bytes)?;
        let (restored, _) = restore_session(&path, &[]);
        assert_eq!(restored, c.session);

        // Corrupted JSON falls back cleanly without panicking.
        std::fs::write(&path, b"{not valid json")?;
        let (fallback, _) = restore_session(&path, &[]);
        assert_eq!(fallback, initial());

        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn delete_bus_cleans_sends_and_preserves_order() -> Result {
        let mut c = offline();
        // Add a second bus (id=4, index=3) and wire sends to/from Bus 1 (id=2, index=1).
        c.apply(Action::AddBus)?;
        c.apply(Action::Rename(3, "Keep Bus".into()))?;
        c.apply(Action::Drop(Drag::Send(0), 1, 0))?; // Input -> Bus 1
        c.apply(Action::Drop(Drag::Send(1), 3, 0))?; // Bus 1 -> Keep Bus
        c.apply(Action::Drop(Drag::Send(0), 3, 0))?; // Input -> Keep Bus
        c.apply(Action::Drop(Drag::Send(3), 2, 0))?; // Keep Bus -> Master

        // Essential Input and Master channels cannot be deleted.
        assert!(c.apply(Action::DeleteBus(0)).is_err());
        assert!(c.apply(Action::DeleteBus(2)).is_err());

        // Simulate an open editor on Bus 1 and delete it.
        c.editing = Some((2, 0));
        c.apply(Action::DeleteBus(1))?;
        assert!(c.editing.is_none());

        let ids: Vec<_> = c.session.channels.iter().map(|ch| ch.id).collect();
        assert_eq!(ids, vec![1, 3, 4]);
        assert_eq!(c.session.channels[2].name, "Keep Bus");
        assert!(
            c.session.channels[0]
                .sends
                .iter()
                .all(|s| s.destination != 2)
        );
        assert!(
            c.session.channels[0]
                .sends
                .iter()
                .any(|s| s.destination == 4)
        );
        assert!(
            c.session.channels[2]
                .sends
                .iter()
                .any(|s| s.destination == 3)
        );
        assert!(c.audio.sends.keys().all(|&(src, dst)| src != 2 && dst != 2));
        Ok(())
    }

    #[test]
    fn pinned_right_persists_and_insert_reorder_works() -> Result {
        let path = std::env::temp_dir().join(format!("astral-pin-{}.astral", std::process::id()));
        let mut c = offline();
        // Default Master (Output, index 2) is pinned right; Input and Bus 1 are unpinned.
        assert!(!c.session.channels[0].pinned_right);
        assert!(!c.session.channels[1].pinned_right);
        assert!(c.session.channels[2].pinned_right);

        // Add a second bus (id=4, index=3).
        c.apply(Action::AddBus)?;
        // Pin Bus 2 (index 3) and explicitly unpin Master (index 2).
        c.apply(Action::Pin(3, true))?;
        c.apply(Action::Pin(2, false))?;
        assert!(c.session.channels[3].pinned_right);
        assert!(!c.session.channels[2].pinned_right);

        c.apply(Action::Save(path.clone(), None))?;
        let restored = SessionPreset::load(&path)?;
        assert!(!restored.channels[2].pinned_right);
        assert!(restored.channels[3].pinned_right);
        std::fs::remove_file(path)?;

        // Insert-before / insert-after checks on [1, 2, 3, 4].
        assert_eq!(move_channel_index(4, 0, 2, false), Some(1));
        assert_eq!(move_channel_index(4, 0, 2, true), Some(2));
        assert_eq!(move_channel_index(4, 3, 1, false), Some(1));
        assert_eq!(move_channel_index(4, 3, 1, true), Some(2));
        assert_eq!(move_channel_index(4, 1, 1, false), Some(1));
        assert_eq!(move_channel_index(4, 1, 1, true), Some(1));

        // Dragging unpinned Input (0) before pinned Bus 2 (3) pins it and inserts before.
        c.apply(Action::Drop(Drag::Channel(0), 3, 0))?;
        let ids: Vec<_> = c.session.channels.iter().map(|ch| ch.id).collect();
        assert_eq!(ids, vec![2, 3, 1, 4]);
        assert!(c.session.channels[2].pinned_right);

        // Dragging Bus 1 (id=2, index 0) after Master (id=3, index 1) inserts between Master and Input.
        c.apply(Action::Drop(Drag::Channel(0), 1, 1))?;
        let ids: Vec<_> = c.session.channels.iter().map(|ch| ch.id).collect();
        assert_eq!(ids, vec![3, 2, 1, 4]);
        assert!(!c.session.channels[1].pinned_right);
        Ok(())
    }

    #[test]
    fn input_device_persists_and_missing_device_marks_offline() -> Result {
        let path = std::env::temp_dir().join(format!("astral-input-{}.astral", std::process::id()));
        let mut c = offline();
        // Output (Master) rejects input device assignment.
        assert!(c.apply(Action::InputDevice(2, Some("Mic".into()))).is_err());

        // Selecting an unavailable device succeeds safely and marks input_missing.
        c.apply(Action::InputDevice(
            0,
            Some("__nonexistent_astral_mic__".into()),
        ))?;
        assert_eq!(
            c.snapshot()["channels"][0]["input_device"],
            "__nonexistent_astral_mic__"
        );
        assert_eq!(c.snapshot()["channels"][0]["input_missing"], true);
        assert_eq!(
            channel_input_source(Role::Input, c.session.channels[0].input_device.as_deref()),
            astral_io::live::InputSource::Device("__nonexistent_astral_mic__".into())
        );

        // Bus defaults to None (pure summing bus) and also supports input device binding.
        assert_eq!(
            channel_input_source(Role::Group, c.session.channels[1].input_device.as_deref()),
            astral_io::live::InputSource::None
        );
        c.apply(Action::InputDevice(
            1,
            Some("__nonexistent_bus_mic__".into()),
        ))?;
        assert_eq!(
            c.snapshot()["channels"][1]["input_device"],
            "__nonexistent_bus_mic__"
        );
        assert_eq!(c.snapshot()["channels"][1]["input_missing"], true);

        // Persists across save/load for both Input and Bus.
        c.apply(Action::Save(path.clone(), None))?;
        let restored = SessionPreset::load(&path)?;
        assert_eq!(
            restored.channels[0].input_device.as_deref(),
            Some("__nonexistent_astral_mic__")
        );
        assert_eq!(
            restored.channels[1].input_device.as_deref(),
            Some("__nonexistent_bus_mic__")
        );

        // Explicit None (silent) clears missing flag; Bus normalizes back to None.
        c.apply(Action::InputDevice(0, Some(String::new())))?;
        c.apply(Action::InputDevice(1, Some(String::new())))?;
        assert_eq!(c.snapshot()["channels"][0]["input_missing"], false);
        assert_eq!(c.snapshot()["channels"][1]["input_missing"], false);
        assert_eq!(c.session.channels[1].input_device, None);
        assert_eq!(
            channel_input_source(Role::Input, c.session.channels[0].input_device.as_deref()),
            astral_io::live::InputSource::None
        );
        assert_eq!(
            channel_input_source(Role::Group, c.session.channels[1].input_device.as_deref()),
            astral_io::live::InputSource::None
        );

        // Legacy preset without `input_device` defaults Input->Default and Bus->None.
        let mut json: Value = serde_json::from_slice(&std::fs::read(&path)?)?;
        for idx in [0, 1] {
            if let Some(obj) = json["channels"][idx].as_object_mut() {
                obj.remove("input_device");
            }
        }
        std::fs::write(&path, serde_json::to_vec_pretty(&json)?)?;
        let legacy = SessionPreset::load(&path)?;
        assert_eq!(legacy.channels[0].input_device, None);
        assert_eq!(legacy.channels[1].input_device, None);
        assert_eq!(
            channel_input_source(Role::Input, legacy.channels[0].input_device.as_deref()),
            astral_io::live::InputSource::Default
        );
        assert_eq!(
            channel_input_source(Role::Group, legacy.channels[1].input_device.as_deref()),
            astral_io::live::InputSource::None
        );

        std::fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn output_device_persists_and_missing_device_marks_offline() -> Result {
        use astral_io::live::OutputSource;
        let path =
            std::env::temp_dir().join(format!("astral-output-{}.astral", std::process::id()));
        let mut c = offline();
        // Inputs and Buses reject output device assignment.
        assert!(
            c.apply(Action::OutputDevice(0, Some("Speakers".into())))
                .is_err()
        );
        assert!(
            c.apply(Action::OutputDevice(1, Some("Speakers".into())))
                .is_err()
        );

        // Master defaults to System Default; a second Output bus can be added.
        c.apply(Action::AddOutput)?;
        assert_eq!(c.session.channels[3].role, Role::Output);
        assert_eq!(c.session.channels[3].name, "Output 2");
        assert_eq!(c.snapshot()["channels"][2]["output_device"], Value::Null);
        assert_eq!(
            channel_output_source(Role::Output, None),
            OutputSource::Default
        );

        // An unavailable device is accepted, marked offline, and leaves other outputs alone.
        c.apply(Action::OutputDevice(
            3,
            Some("__nonexistent_astral_headphones__".into()),
        ))?;
        let snap = c.snapshot();
        assert_eq!(
            snap["channels"][3]["output_device"],
            "__nonexistent_astral_headphones__"
        );
        assert_eq!(snap["channels"][3]["output_missing"], true);
        assert_eq!(snap["channels"][2]["output_missing"], false);
        assert_eq!(
            c.session.channels[3].device_label,
            "__nonexistent_astral_headphones__"
        );

        // Explicit None silences the bus and clears the offline flag.
        c.apply(Action::OutputDevice(2, Some(String::new())))?;
        assert_eq!(
            channel_output_source(Role::Output, c.session.channels[2].output_device.as_deref()),
            OutputSource::None
        );

        // Round-trips through the preset file.
        c.apply(Action::Save(path.clone(), None))?;
        let restored = SessionPreset::load(&path)?;
        assert_eq!(restored.channels[2].output_device.as_deref(), Some(""));
        assert_eq!(
            restored.channels[3].output_device.as_deref(),
            Some("__nonexistent_astral_headphones__")
        );

        // Selecting System Default stores `None`.
        c.apply(Action::OutputDevice(2, Some("__default__".into())))?;
        assert_eq!(c.session.channels[2].output_device, None);

        // Legacy presets without `output_device` follow the system default.
        let mut json: Value = serde_json::from_slice(&std::fs::read(&path)?)?;
        for idx in [2, 3] {
            if let Some(obj) = json["channels"][idx].as_object_mut() {
                obj.remove("output_device");
            }
        }
        std::fs::write(&path, serde_json::to_vec_pretty(&json)?)?;
        let legacy = SessionPreset::load(&path)?;
        assert!(legacy.channels.iter().all(|ch| ch.output_device.is_none()));
        assert_eq!(
            channel_output_source(Role::Output, legacy.channels[3].output_device.as_deref()),
            OutputSource::Default
        );
        std::fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn last_output_bus_cannot_be_deleted() -> Result {
        let mut c = offline();
        // Master is the only Output bus.
        assert!(c.apply(Action::DeleteBus(2)).is_err());
        c.apply(Action::AddOutput)?;
        c.apply(Action::Drop(Drag::Send(0), 3, 0))?; // Input -> Output 2
        c.apply(Action::OutputDevice(
            3,
            Some("__nonexistent_astral_monitors__".into()),
        ))?;
        // Extra Output buses delete cleanly along with sends and offline flags.
        c.apply(Action::DeleteBus(3))?;
        assert_eq!(c.session.channels.len(), 3);
        assert!(
            c.session.channels[0]
                .sends
                .iter()
                .all(|s| s.destination != 4)
        );
        assert!(c.audio.missing_outputs.is_empty());
        // With two outputs, either may go; the survivor is then protected.
        c.apply(Action::AddOutput)?;
        c.apply(Action::DeleteBus(2))?;
        let outputs: Vec<_> = c
            .session
            .channels
            .iter()
            .enumerate()
            .filter(|(_, ch)| ch.role == Role::Output)
            .map(|(i, _)| i)
            .collect();
        assert_eq!(outputs.len(), 1);
        assert!(c.apply(Action::DeleteBus(outputs[0])).is_err());
        // Inputs remain undeletable.
        assert!(c.apply(Action::DeleteBus(0)).is_err());
        Ok(())
    }

    #[test]
    fn solo_and_pan_persist_in_snapshot_and_preset() -> Result {
        let path =
            std::env::temp_dir().join(format!("astral-solo-pan-{}.astral", std::process::id()));
        let mut c = offline();
        c.apply(Action::Solo(0, true))?;
        c.apply(Action::Pan(0, -0.65))?;
        c.apply(Action::Pan(1, 2.5))?; // clamps to 1.0
        assert_eq!(c.snapshot()["channels"][0]["solo"], true);
        let snap_pan = c.snapshot()["channels"][0]["pan"]
            .as_f64()
            .ok_or("missing pan")?;
        assert!((snap_pan + 0.65).abs() < 1e-6);
        assert_eq!(c.snapshot()["channels"][1]["pan"], serde_json::json!(1.0));
        c.apply(Action::Save(path.clone(), None))?;
        let restored = SessionPreset::load(&path)?;
        assert!(restored.channels[0].solo);
        assert!((restored.channels[0].pan + 0.65).abs() < 1e-6);
        assert_eq!(restored.channels[1].pan, 1.0);
        std::fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn latency_calculation_and_zero_rate_fallback() {
        // 128 frames @ 48000 Hz = 2.6667 ms; 168 PDC samples = 3.5 ms; total = 6.1667 ms.
        let info = compute_latency(48000, 128, 168);
        assert_eq!(info.sample_rate, 48000);
        assert_eq!(info.buffer_size, 128);
        assert_eq!(info.pdc_latency_samples, 168);
        assert!((info.buffer_latency_ms - 2.666_666_7).abs() < 1e-4);
        assert!((info.pdc_latency_ms - 3.5).abs() < 1e-4);
        assert!((info.total_latency_ms - 6.166_666_7).abs() < 1e-4);

        // Zero sample rate yields finite 0.0 values instead of NaN / Inf.
        let offline = compute_latency(0, 256, 64);
        assert_eq!(offline.buffer_latency_ms, 0.0);
        assert_eq!(offline.pdc_latency_ms, 0.0);
        assert_eq!(offline.total_latency_ms, 0.0);
        assert!(offline.total_latency_ms.is_finite());
    }
}
