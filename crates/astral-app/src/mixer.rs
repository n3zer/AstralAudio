use crate::{app_pool::*, autostart, bindings::*, console::*, scenes};
use astral_io::{
    AudioBackend,
    cues::{BuiltInCue, DEFAULT_CUE_VOLUME_DB, MAX_CUE_VOLUME_DB, MIN_CUE_VOLUME_DB},
};
use astral_plugin_host::{
    PluginInfo,
    preset::*,
    scan::{Settings, default_paths, inspect, normalize},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tauri::{
    AppHandle, Emitter, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent,
    menu::{CheckMenuItemBuilder, Menu, MenuBuilder, MenuItemBuilder, SubmenuBuilder},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

/// Linear gain ceiling corresponding to +16 dB (`10^(16/20)`).
pub const MAX_GAIN: f32 = 6.309_573;

const AUTOSAVE_DEBOUNCE: Duration = Duration::from_millis(600);
const DEFAULT_DEVICE_DEBOUNCE: Duration = Duration::from_millis(350);
const TRAY_ID: &str = "main";
const SCENE_MENU_PREFIX: &str = "scene:";

fn default_true() -> bool {
    true
}

fn default_cue_volume_db() -> f32 {
    DEFAULT_CUE_VOLUME_DB
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct AppState {
    #[serde(default)]
    sandbox_vst3: bool,
    #[serde(default = "default_true")]
    monitor_enabled: bool,
    #[serde(default = "default_true")]
    start_engine_on_launch: bool,
    #[serde(default)]
    audio_backend: AudioBackend,
    #[serde(default)]
    asio_device: Option<String>,
    #[serde(default = "default_true")]
    cues_enabled: bool,
    #[serde(default = "default_cue_volume_db")]
    cue_volume_db: f32,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            sandbox_vst3: false,
            monitor_enabled: true,
            start_engine_on_launch: true,
            audio_backend: AudioBackend::Wasapi,
            asio_device: None,
            cues_enabled: true,
            cue_volume_db: DEFAULT_CUE_VOLUME_DB,
        }
    }
}

impl AppState {
    fn load(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    fn save(&self, path: &Path) -> std::io::Result<()> {
        let bytes = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        write_atomic(path, &bytes)
    }
}

struct Console {
    mixer_open: bool,
    session: SessionPreset,
    audio: Audio,
    settings: Settings,
    index: Vec<PluginInfo>,
    editing: Option<(u32, usize)>,
    last_session_path: Option<PathBuf>,
    scenes_dir: Option<PathBuf>,
    active_scene_path: Option<PathBuf>,
    settings_path: Option<PathBuf>,
    app_state_path: Option<PathBuf>,
    app_state: AppState,
    app_pool: AppPool,
    engine_error: Option<String>,
    bindings_path: Option<PathBuf>,
    bindings: BindingsStore,
    learning: Option<BindingTarget>,
    copied_insert: Option<PresetSlot>,
    dirty_since: Option<Instant>,
}
type Shared = Mutex<Console>;
type ManagedHotkeys = Mutex<Option<HotkeyManager>>;
type ManagedMidi = Mutex<Option<MidiManager>>;
type ManagedDefaultWatch = Mutex<Option<astral_io::default_watch::DefaultDeviceWatcher>>;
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
    ReloadInsert(usize, usize),
    SetInsertSidechain {
        channel_idx: usize,
        slot_idx: usize,
        source: Option<u32>,
    },
    Tap(usize, usize),
    Disconnect(usize, usize),
    File(PathBuf, Option<usize>),
    Monitor,
    Engine(bool),
    AudioBackend {
        backend: AudioBackend,
        asio_device: Option<String>,
    },
    CueSettings {
        enabled: bool,
        volume_db: f32,
    },
    SandboxVst3(bool),
    StartEngineOnLaunch(bool),
    AddInput,
    AddBus,
    AddOutput,
    DeleteBus(usize),
    Rename(usize, String),
    Pin(usize, bool),
    ChannelColor(usize, Option<String>),
    Device(usize, Device),
    AppSource(usize, Option<AppSelection>),
    InputDevice(usize, Option<String>),
    OutputDevice(usize, Option<String>),
    OutputFollowMonitor(usize, bool),
    Fader(usize, Option<usize>, f32, bool),
    Solo(usize, bool),
    ChannelFxBypass(usize, bool),
    Pan(usize, f32),
    Mode(usize, SignalMode),
    SafetyLimiter(bool),
    Mix(usize, usize, f32, bool),
    Save(PathBuf, Option<usize>),
    Locate(usize, usize, PathBuf),
    Scan(Vec<PathBuf>),
}
impl Console {
    fn persist_bindings(&self) {
        if let Some(path) = &self.bindings_path
            && let Err(err) = self.bindings.save(path)
        {
            eprintln!("Bindings save failed ({}): {err}", path.display());
        }
    }

    fn binding_action_for_target(
        &self,
        target: &BindingTarget,
        value: Option<u8>,
    ) -> Option<Action> {
        let s = &self.session;
        let ch_index = |id: u32| s.channels.iter().position(|c| c.id == id);
        match target {
            BindingTarget::ChannelMute(id) => {
                let i = ch_index(*id)?;
                let c = &s.channels[i];
                Some(Action::Fader(i, None, c.gain, !c.mute))
            }
            BindingTarget::ChannelSolo(id) => {
                let i = ch_index(*id)?;
                let c = &s.channels[i];
                if c.role == Role::Output {
                    return None;
                }
                Some(Action::Solo(i, !c.solo))
            }
            BindingTarget::ChannelFxBypass(id) => {
                let i = ch_index(*id)?;
                let c = &s.channels[i];
                Some(Action::ChannelFxBypass(i, !c.fx_bypass))
            }
            BindingTarget::ChannelFader(id) => {
                let i = ch_index(*id)?;
                let c = &s.channels[i];
                let cc = value?;
                Some(Action::Fader(i, None, midi_cc_to_fader(cc), c.mute))
            }
            BindingTarget::ChannelPan(id) => {
                let i = ch_index(*id)?;
                let cc = value?;
                Some(Action::Pan(i, midi_cc_to_pan(cc)))
            }
            BindingTarget::SendMute(id, dest) => {
                let i = ch_index(*id)?;
                let (j, send) = s.channels[i]
                    .sends
                    .iter()
                    .enumerate()
                    .find(|(_, send)| send.destination == *dest)?;
                Some(Action::Fader(i, Some(j), send.gain, !send.mute))
            }
            BindingTarget::SendLevel(id, dest) => {
                let i = ch_index(*id)?;
                let (j, send) = s.channels[i]
                    .sends
                    .iter()
                    .enumerate()
                    .find(|(_, send)| send.destination == *dest)?;
                let cc = value?;
                Some(Action::Fader(i, Some(j), midi_cc_to_fader(cc), send.mute))
            }
            BindingTarget::InsertBypass(id, slot_id) => {
                let i = ch_index(*id)?;
                let j = self.audio.slot_index(*id, *slot_id)?;
                let slot = s.channels[i].chain.slots.get(j)?;
                Some(Action::Mix(i, j, slot.wet_dry, !slot.bypass))
            }
            BindingTarget::InsertWet(id, slot_id) => {
                let i = ch_index(*id)?;
                let j = self.audio.slot_index(*id, *slot_id)?;
                let slot = s.channels[i].chain.slots.get(j)?;
                let cc = value?;
                Some(Action::Mix(i, j, midi_cc_to_wet(cc), slot.bypass))
            }
            BindingTarget::ToggleMonitor => Some(Action::Monitor),
            BindingTarget::ToggleSafetyLimiter => {
                Some(Action::SafetyLimiter(!self.settings.safety_limiter))
            }
            BindingTarget::LoadScene(_) => None,
        }
    }

    fn persist_settings(&self) {
        if let Some(path) = &self.settings_path
            && let Err(err) = self.settings.save(path)
        {
            eprintln!("Settings save failed ({}): {err}", path.display());
        }
    }

    fn persist_app_state(&self) {
        if let Some(path) = &self.app_state_path
            && let Err(err) = self.app_state.save(path)
        {
            eprintln!("App state save failed ({}): {err}", path.display());
        }
    }

    fn list_scenes(&self) -> std::result::Result<Vec<String>, String> {
        let Some(dir) = &self.scenes_dir else {
            return Ok(Vec::new());
        };
        scenes::list_scenes(dir)
    }

    fn encode_session_without_auto_cables(&self) -> Result<Vec<u8>> {
        let bytes = self.audio.encode_session(&self.session)?;
        if self.app_pool.is_empty() {
            return Ok(bytes);
        }
        let mut data: Value = serde_json::from_slice(&bytes)?;
        if let Some(channels) = data["channels"].as_array_mut() {
            for (ch, json_ch) in self.session.channels.iter().zip(channels.iter_mut()) {
                if self.app_pool.get(ch.id).is_some() {
                    json_ch["expose_as_virtual_device"] = false.into();
                    json_ch["virtual_cable_id"] = Value::Null;
                    json_ch["virtual_device_name"] = Value::Null;
                }
            }
        }
        Ok(serde_json::to_vec_pretty(&data)?)
    }

    fn release_all_apps(&mut self) {
        for cid in self.app_pool.release_all(&mut WindowsEndpointRouter) {
            self.audio.devices.remove(&cid);
        }
    }

    fn save_scene(&mut self, name: &str) -> Result<String> {
        if self.editing.is_some() {
            return Err("Close the plugin editor to finish applying its state first".into());
        }
        let dir = self
            .scenes_dir
            .as_deref()
            .ok_or("Scenes directory unavailable")?;
        let bytes = self.encode_session_without_auto_cables()?;
        let clean = scenes::save_scene(dir, name, &bytes)?;
        let (_, path) = scenes::scene_path(dir, &clean)?;
        self.settings.active_scene = Some(clean.clone());
        self.active_scene_path = Some(path);
        self.persist_settings();
        Ok(clean)
    }

    fn save_current_scene(&mut self) -> Result<Option<PathBuf>> {
        if self.editing.is_some() {
            return Err("Close the plugin editor to finish applying its state first".into());
        }
        let Some(path) = self.active_scene_path.clone() else {
            return Ok(None);
        };
        if self.app_pool.is_empty() {
            self.audio.save(&self.session, &path)?;
        } else {
            write_atomic(&path, &self.encode_session_without_auto_cables()?)?;
        }
        Ok(Some(path))
    }

    fn create_empty_scene(&mut self, name: &str) -> Result<String> {
        if self.editing.is_some() {
            return Err("Close the plugin editor to finish applying its state first".into());
        }
        let dir = self
            .scenes_dir
            .as_deref()
            .ok_or("Scenes directory unavailable")?;
        // Encode with a default Audio map so prior virtual-device metadata never leaks.
        let bytes = Audio::default().encode_session(&empty_session())?;
        let clean = scenes::save_scene(dir, name, &bytes)?;
        self.load_scene(&clean)
    }

    fn load_scene(&mut self, name: &str) -> Result<String> {
        if self.editing.is_some() {
            return Err("Close the plugin editor to finish applying its state first".into());
        }
        let dir = self
            .scenes_dir
            .as_deref()
            .ok_or("Scenes directory unavailable")?;
        let (clean, path) = scenes::existing_scene_path(dir, name)?;
        self.audio
            .load(&mut self.session, None, &path, &self.index)?;
        let _ = self.app_pool.release_all(&mut WindowsEndpointRouter);
        if self.audio.live.is_none() {
            self.audio.refresh_offline_missing(&self.session);
        }
        self.settings.active_scene = Some(clean.clone());
        self.active_scene_path = Some(path);
        self.persist_settings();
        self.mark_dirty();
        Ok(clean)
    }

    fn duplicate_insert(
        &mut self,
        src_ch: usize,
        src_insert: usize,
        dst_ch: usize,
        dst_insert: Option<usize>,
    ) -> Result<bool> {
        if self.editing.is_some() {
            return Err("Close the plugin editor to finish applying its state first".into());
        }
        let Some(slot) = self
            .session
            .channels
            .get(src_ch)
            .and_then(|c| c.chain.slots.get(src_insert))
            .cloned()
        else {
            return Ok(false);
        };
        let Some(dst) = self.session.channels.get_mut(dst_ch) else {
            return Ok(false);
        };
        let at = dst_insert.map_or(dst.chain.slots.len(), |idx| idx.min(dst.chain.slots.len()));
        self.audio.shift_sources(dst.id, at, true);
        dst.chain.slots.insert(at, slot);
        self.audio.ensure_slot_ids(&self.session);
        self.audio
            .refresh(&mut self.session, &self.index, &[dst_ch])?;
        self.mark_dirty();
        Ok(true)
    }

    fn copy_insert(&mut self, src_ch: usize, src_insert: usize) -> Result<Option<String>> {
        if self.editing.is_some() {
            return Err("Close the plugin editor to finish applying its state first".into());
        }
        let Some(slot) = self
            .session
            .channels
            .get(src_ch)
            .and_then(|c| c.chain.slots.get(src_insert))
            .cloned()
        else {
            return Ok(None);
        };
        let name = slot.name.clone();
        self.copied_insert = Some(slot);
        Ok(Some(name))
    }

    fn paste_insert(&mut self, dst_ch: usize, dst_insert: Option<usize>) -> Result<bool> {
        if self.editing.is_some() {
            return Err("Close the plugin editor to finish applying its state first".into());
        }
        let Some(slot) = self.copied_insert.clone() else {
            return Ok(false);
        };
        let Some(dst) = self.session.channels.get_mut(dst_ch) else {
            return Ok(false);
        };
        let at = dst_insert.map_or(dst.chain.slots.len(), |idx| idx.min(dst.chain.slots.len()));
        self.audio.shift_sources(dst.id, at, true);
        dst.chain.slots.insert(at, slot);
        self.audio.ensure_slot_ids(&self.session);
        self.audio
            .refresh(&mut self.session, &self.index, &[dst_ch])?;
        self.mark_dirty();
        Ok(true)
    }

    fn duplicate_fx_chain(&mut self, src_idx: usize, dst_idx: usize) -> Result<usize> {
        if self.editing.is_some() {
            return Err("Close the plugin editor to finish applying its state first".into());
        }
        if src_idx == dst_idx {
            return Ok(0);
        }
        let Some(src) = self.session.channels.get(src_idx) else {
            return Ok(0);
        };
        if src_idx >= self.session.channels.len() || dst_idx >= self.session.channels.len() {
            return Ok(0);
        }
        if src.chain.slots.is_empty() {
            return Ok(0);
        }
        let cloned = src.chain.slots.clone();
        let count = cloned.len();
        self.session.channels[dst_idx].chain.slots.extend(cloned);
        self.audio.ensure_slot_ids(&self.session);
        self.audio
            .refresh(&mut self.session, &self.index, &[dst_idx])?;
        self.mark_dirty();
        Ok(count)
    }

    fn delete_scene(&mut self, name: &str) -> Result<String> {
        let dir = self
            .scenes_dir
            .as_deref()
            .ok_or("Scenes directory unavailable")?;
        let clean = scenes::delete_scene(dir, name)?;
        let deleted_path = scenes::scene_path(dir, &clean).ok().map(|(_, p)| p);
        if self
            .settings
            .active_scene
            .as_deref()
            .is_some_and(|active| active.eq_ignore_ascii_case(&clean))
        {
            self.settings.active_scene = None;
            self.active_scene_path = None;
            self.persist_settings();
        } else if deleted_path.is_some() && self.active_scene_path == deleted_path {
            self.active_scene_path = None;
        }
        Ok(clean)
    }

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
        match self.encode_session_without_auto_cables() {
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
                        let sandbox=self.audio.live.as_ref().and_then(|_|self.audio.sandbox((c.id,j)));
                        json!({
                            "slot_id": self.audio.slot_id(c.id, j).unwrap_or(0),
                            "name": s.name, "format": s.format,
                            "wet": s.wet_dry, "bypass": s.bypass,
                            "missing": self.audio.missing.contains_key(&(c.id, j)),
                            "sandbox_error": self.audio.missing.get(&(c.id, j)).filter(|e| e.starts_with("Sandbox VST3 load failed:")),
                            "has_sidechain": self.audio.live.is_some() && self.audio.has_sidechain((c.id,j)),
                            "sandboxed": sandbox.is_some() || (self.audio.live.is_none() && self.audio.sandbox_vst3 && s.format==astral_plugin_host::PluginFormat::Vst3),
                            "sidechain_source": self.audio.sidechains.get(&(c.id,j)),
                            "sandbox": sandbox.map(|h|h.health()),
                            "editing": self.editing == Some((c.id, j)) || sandbox.is_some_and(|h|h.editing())
                        })
                    })
                    .collect();
                json!({
                    "id": c.id, "role": c.role, "name": c.name,
                    "gain": c.gain, "mute": c.mute, "solo": c.solo, "fx_bypass": c.fx_bypass, "pan": c.pan,
                    "signal_mode": c.signal_mode,
                    "pinned_right": c.pinned_right,
                    "input_device": c.input_device,
                    "input_missing": self.audio.missing_inputs.contains(&c.id),
                    "output_device": c.output_device,
                    "output_missing": self.audio.missing_outputs.contains(&c.id),
                    "follow_monitor": self.audio.follow_monitor(c.id),
                    "color": c.color,
                    "sends": c.sends, "slots": slots,
                    "device": self.audio.devices.get(&c.id).cloned().unwrap_or_default(),
                    "app_source": self.app_pool.get(c.id)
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
            "engine_running": self.audio.live.is_some(),
            "engine_error": self.audio.live.is_none().then_some(self.engine_error.as_deref()).flatten(),
            "monitor_enabled": self.app_state.monitor_enabled,
            "sandbox_vst3": self.app_state.sandbox_vst3,
            "start_engine_on_launch": self.app_state.start_engine_on_launch,
            "audio_backend": self.app_state.audio_backend,
            "asio_device": self.app_state.asio_device,
            "asio_supported": astral_io::asio_supported(),
            "cues_enabled": self.app_state.cues_enabled,
            "cue_volume_db": self.app_state.cue_volume_db,
            "latency": latency,
            "start_with_windows": autostart::is_enabled(),
            "safety_limiter": self.settings.safety_limiter,
            "active_scene": self.settings.active_scene,
            "active_scene_path": self.active_scene_path,
            "copied_insert": self.copied_insert.as_ref().map(|s| &s.name)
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
                    Action::AddInput
                        | Action::AddBus
                        | Action::AddOutput
                        | Action::DeleteBus(_)
                        | Action::InputDevice(..)
                        | Action::OutputDevice(..)
                        | Action::Device(..)
                        | Action::AppSource(..)
                        | Action::File(..)
                        | Action::Drop(Drag::Slot(..) | Drag::Plugin(_), ..)
                        | Action::Remove(..)
                        | Action::Locate(..)
                        | Action::Scan(_)
                        | Action::Save(..)
                        | Action::Engine(false)
                        | Action::AudioBackend { .. }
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
            Action::SetInsertSidechain {
                channel_idx: i,
                slot_idx: j,
                ..
            }
            | Action::ReloadInsert(i, j)
            | Action::Remove(i, j)
            | Action::Locate(i, j, _)
            | Action::Mix(i, j, ..) => {
                slot_at(*i, *j)?;
            }
            Action::Tap(i, j) | Action::Disconnect(i, j) | Action::Fader(i, Some(j), ..) => {
                channel_at(*i)?.sends.get(*j).ok_or("Send changed")?;
            }
            Action::Fader(i, None, ..)
            | Action::Solo(i, _)
            | Action::ChannelFxBypass(i, _)
            | Action::Pan(i, _)
            | Action::Mode(i, _)
            | Action::Pin(i, _)
            | Action::ChannelColor(i, _)
            | Action::DeleteBus(i)
            | Action::Rename(i, _)
            | Action::InputDevice(i, _)
            | Action::OutputDevice(i, _)
            | Action::OutputFollowMonitor(i, _)
            | Action::Device(i, _)
            | Action::AppSource(i, _)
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
            Action::Monitor
                | Action::Engine(_)
                | Action::AudioBackend { .. }
                | Action::CueSettings { .. }
                | Action::ReloadInsert(..)
                | Action::SandboxVst3(_)
                | Action::StartEngineOnLaunch(_)
                | Action::AppSource(..)
                | Action::Scan(_)
                | Action::Save(..)
                | Action::SafetyLimiter(_)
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
            Action::ChannelColor(i, color) => {
                let next = match color.as_deref() {
                    None | Some("") => None,
                    Some(raw) => {
                        let valid =
                            sanitize_channel_color(Some(raw)).ok_or("Invalid channel color")?;
                        Some(valid)
                    }
                };
                s.channels[i].color = next;
            }
            Action::InputDevice(i, device_id) => {
                if !matches!(s.channels[i].role, Role::Input | Role::Group) {
                    return Err("Only Input and Bus channels can select an input device".into());
                }
                let id = s.channels[i].id;
                let release_err = if self.app_pool.get(id).is_some() {
                    self.audio.set_device(s, id, Device::default())?;
                    self.app_pool.release(id, &mut WindowsEndpointRouter).err()
                } else {
                    None
                };
                let c = &mut s.channels[i];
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
                c.input_device = normalized;
                if self.audio.live.is_some() {
                    self.audio.stop()?;
                    if let Err(err) = self.audio.start(s) {
                        self.engine_error = Some(err.to_string());
                        return Err(err);
                    }
                    self.engine_error = None;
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
                if let Some(err) = release_err {
                    return Err(err.into());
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
                if self.audio.live.is_some() {
                    self.audio.stop()?;
                    if let Err(err) = self.audio.start(s) {
                        self.engine_error = Some(err.to_string());
                        return Err(err);
                    }
                    self.engine_error = None;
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
            Action::OutputFollowMonitor(i, follow) => {
                let c = &s.channels[i];
                if c.role != Role::Output {
                    return Err("Only Output channels can configure Follow Monitor".into());
                }
                self.audio.set_output_follow_monitor(c.id, follow);
            }
            Action::Device(i, mut d) => {
                let c = &s.channels[i];
                d.virtual_device_name = d.virtual_device_name.filter(|v| !v.trim().is_empty());
                if d.expose_as_virtual_device && d.virtual_device_name.is_none() {
                    d.virtual_device_name = Some(c.name.clone());
                }
                let id = c.id;
                d.follow_monitor = self.audio.follow_monitor(id);
                self.audio.set_device(s, id, d)?;
                if self.app_pool.get(id).is_some() {
                    self.app_pool.release(id, &mut WindowsEndpointRouter)?;
                }
            }
            Action::AppSource(i, target) => {
                if s.channels[i].role != Role::Input {
                    return Err("Only Input channels can capture an app".into());
                }
                let id = s.channels[i].id;
                if let Some(app) = target {
                    let cable_id = self
                        .app_pool
                        .plan_assign(id, &app, s, &self.audio.devices)?;
                    let (binding, warning) = self.app_pool.assign_on_cable(
                        id,
                        app,
                        cable_id,
                        &mut WindowsEndpointRouter,
                        |dev| self.audio.set_device(s, id, dev).map_err(|e| e.to_string()),
                    )?;
                    if let Some(msg) = warning {
                        let warning = format!(
                            "Warning: {} is routed to Cable {}, but cleanup of the previous app failed: {msg}",
                            binding.name,
                            binding.cable_id + 1
                        );
                        eprintln!("[app-pool] {warning}");
                        return Err(warning.into());
                    }
                } else {
                    self.audio.set_device(s, id, Device::default())?;
                    self.app_pool.release(id, &mut WindowsEndpointRouter)?;
                }
            }
            Action::Fader(i, j, gain, mute) => {
                let gain = if gain.is_finite() {
                    gain.clamp(0., MAX_GAIN)
                } else {
                    0.
                };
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
            Action::ChannelFxBypass(i, bypassed) => {
                s.channels[i].fx_bypass = bypassed;
                if let Some(ctrl) = self.audio.control(s, &s.channels[i]) {
                    ctrl.set_fx_bypass(bypassed);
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
                    self.audio.save_chain(&s.channels[i], &path)?;
                } else {
                    if self.app_pool.is_empty() {
                        self.audio.save(s, &path)?;
                    } else {
                        write_atomic(&path, &self.encode_session_without_auto_cables()?)?;
                    }
                    self.active_scene_path = Some(path.clone());
                    let matches_active = self
                        .scenes_dir
                        .as_deref()
                        .zip(self.settings.active_scene.as_deref())
                        .and_then(|(dir, name)| scenes::scene_path(dir, name).ok())
                        .is_some_and(|(_, active_path)| active_path == path);
                    if self.settings.active_scene.is_some() && !matches_active {
                        self.settings.active_scene = None;
                        self.persist_settings();
                    }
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
                let next = !self.app_state.monitor_enabled;
                self.app_state.monitor_enabled = next;
                self.audio.set_monitor_enabled(next);
                self.persist_app_state();
            }
            Action::CueSettings { enabled, volume_db } => {
                let clamped = if volume_db.is_finite() {
                    volume_db.clamp(MIN_CUE_VOLUME_DB, MAX_CUE_VOLUME_DB)
                } else {
                    DEFAULT_CUE_VOLUME_DB
                };
                self.app_state.cues_enabled = enabled;
                self.app_state.cue_volume_db = clamped;
                self.audio.set_cue_config(enabled, clamped);
                self.persist_app_state();
            }
            Action::SandboxVst3(enabled) => {
                // Only new instances use this preference. Keep live inserts running.
                self.app_state.sandbox_vst3 = enabled;
                self.audio.sandbox_vst3 = enabled;
                self.persist_app_state();
            }
            Action::StartEngineOnLaunch(enabled) => {
                self.app_state.start_engine_on_launch = enabled;
                self.persist_app_state();
            }
            Action::AudioBackend {
                backend,
                asio_device,
            } => {
                let was_running = self.audio.live.is_some();
                let prev_backend = self.app_state.audio_backend;
                let prev_device = self.app_state.asio_device.clone();
                let normalized = asio_device
                    .filter(|name| !name.trim().is_empty())
                    .or_else(|| prev_device.clone());
                if backend == AudioBackend::Asio && !astral_io::asio_supported() {
                    self.app_state.audio_backend = AudioBackend::Wasapi;
                    self.audio.audio_backend = AudioBackend::Wasapi;
                    self.persist_app_state();
                    return Err(
                        "ASIO support is not enabled in this build (rebuild with --features asio)"
                            .into(),
                    );
                }
                self.app_state.audio_backend = backend;
                self.app_state.asio_device = normalized.clone();
                self.audio.audio_backend = backend;
                self.audio.asio_device = normalized;
                if was_running {
                    self.audio.stop()?;
                    if let Err(err) = self.audio.start(s) {
                        let err_msg = err.to_string();
                        if backend == AudioBackend::Asio {
                            self.app_state.audio_backend = AudioBackend::Wasapi;
                            self.app_state.asio_device = if prev_backend == AudioBackend::Wasapi {
                                prev_device.clone()
                            } else {
                                None
                            };
                            self.audio.audio_backend = AudioBackend::Wasapi;
                            self.audio.asio_device = self.app_state.asio_device.clone();
                            let fallback = self.audio.start(s);
                            self.persist_app_state();
                            return match fallback {
                                Ok(()) => {
                                    self.engine_error = None;
                                    Err(format!("ASIO failed ({err_msg}); fell back to WASAPI")
                                        .into())
                                }
                                Err(fallback_err) => {
                                    self.engine_error = Some(fallback_err.to_string());
                                    Err(format!(
                                        "ASIO failed ({err_msg}); WASAPI fallback also failed: {fallback_err}"
                                    )
                                    .into())
                                }
                            };
                        }
                        self.engine_error = Some(err_msg);
                        return Err(err);
                    }
                    self.engine_error = None;
                }
                self.persist_app_state();
            }
            Action::Engine(enabled) => {
                if enabled {
                    if self.audio.live.is_none() {
                        if let Err(err) = self.audio.start(s) {
                            self.engine_error = Some(err.to_string());
                            return Err(err);
                        }
                        self.engine_error = None;
                    }
                } else {
                    self.audio.stop()?;
                    self.engine_error = None;
                }
            }
            Action::AddInput | Action::AddBus | Action::AddOutput => {
                let id = s
                    .channels
                    .iter()
                    .map(|c| c.id)
                    .max()
                    .unwrap_or_default()
                    .checked_add(1)
                    .ok_or("No free channel ID")?;
                let (role, prefix) = match action {
                    Action::AddInput => (Role::Input, "Input"),
                    Action::AddOutput => (Role::Output, "Output"),
                    _ => (Role::Group, "Bus"),
                };
                let number = s.channels.iter().filter(|c| c.role == role).count() + 1;
                s.channels
                    .push(channel(id, role, &format!("{prefix} {number}")));
                if self.audio.live.is_some() {
                    self.audio.stop()?;
                    if let Err(err) = self.audio.start(s) {
                        self.engine_error = Some(err.to_string());
                        return Err(err);
                    }
                    self.engine_error = None;
                }
            }
            Action::DeleteBus(i) => {
                match s.channels[i].role {
                    Role::Group => {}
                    Role::Input => {
                        let inputs = s.channels.iter().filter(|c| c.role == Role::Input);
                        if inputs.count() <= 1 {
                            return Err("Cannot delete the last Input channel".into());
                        }
                    }
                    Role::Output => {
                        let outputs = s.channels.iter().filter(|c| c.role == Role::Output);
                        if outputs.count() <= 1 {
                            return Err("Cannot delete the last Output bus".into());
                        }
                    }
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
                self.audio
                    .sidechains
                    .retain(|&(id, _), src| id != deleted_id && *src != deleted_id);
                self.audio.devices.remove(&deleted_id);
                self.audio.missing_inputs.remove(&deleted_id);
                self.audio.missing_outputs.remove(&deleted_id);
                self.audio.missing.retain(|(id, _), _| *id != deleted_id);
                self.audio
                    .sends
                    .retain(|&(src, dst), _| src != deleted_id && dst != deleted_id);
                if let Err(err) = self
                    .app_pool
                    .release(deleted_id, &mut WindowsEndpointRouter)
                {
                    eprintln!("{err}");
                }
                if self.audio.live.is_some() {
                    self.audio.stop()?;
                    if let Err(err) = self.audio.start(s) {
                        self.engine_error = Some(err.to_string());
                        return Err(err);
                    }
                    self.engine_error = None;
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
                if target.is_none() {
                    let _ = self.app_pool.release_all(&mut WindowsEndpointRouter);
                    self.settings.active_scene = None;
                    self.active_scene_path = Some(path);
                    self.persist_settings();
                }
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
            Action::SetInsertSidechain {
                channel_idx: i,
                slot_idx: j,
                source,
            } => {
                let key = (s.channels[i].id, j);
                if let Some(id) = source {
                    if id == key.0 {
                        return Err("Choose a different channel for the sidechain".into());
                    }
                    if !s.channels.iter().any(|c| c.id == id) {
                        return Err("Sidechain source no longer exists".into());
                    }
                    if !matches!(
                        s.channels[i].chain.slots[j].format,
                        astral_plugin_host::PluginFormat::Vst3
                            | astral_plugin_host::PluginFormat::Clap
                    ) || (self.audio.live.is_some() && !self.audio.has_sidechain(key))
                    {
                        return Err(
                            "Sidechain requires a VST3 or CLAP insert with an auxiliary input"
                                .into(),
                        );
                    }
                }
                let previous = self.audio.sidechains.remove(&key);
                if let Some(id) = source {
                    self.audio.sidechains.insert(key, id);
                }
                if let Err(err) = self.audio.route(s) {
                    self.audio.sidechains.remove(&key);
                    if let Some(id) = previous {
                        self.audio.sidechains.insert(key, id);
                    }
                    return Err(format!("Cannot set sidechain: {err}. Choose another source or remove the conflicting send.").into());
                }
            }
            Action::ReloadInsert(i, j) => self.audio.reload_insert(&s.channels[i], j)?,
            Action::Remove(i, j) => {
                self.audio.shift_sources(s.channels[i].id, j, false);
                s.channels[i].chain.slots.remove(j);
                self.audio.refresh(s, &self.index, &[i])?;
            }
            Action::Drop(payload, i, at) => {
                match payload {
                    Drag::Slot(from, j) => {
                        let src = s.channels[from].id;
                        let dst = s.channels[i].id;
                        let dest = at.min(s.channels[i].chain.slots.len() - usize::from(from == i));
                        let source = self.audio.sidechains.get(&(src, j)).copied();
                        let moved_slot_id = self.audio.slot_ids.remove(&(src, j));
                        self.audio.shift_sources(src, j, false);
                        self.audio.shift_sources(dst, dest, true);
                        if let Some(sid) = moved_slot_id {
                            self.audio.slot_ids.insert((dst, dest), sid);
                        }
                        move_slot(s, from, j, i, at);
                        if let Some(id) = source {
                            self.audio.sidechains.insert((dst, dest), id);
                            if let Err(e) = self.audio.validate_sources(s) {
                                move_slot(s, i, dest, from, j);
                                let restored_sid = self.audio.slot_ids.remove(&(dst, dest));
                                self.audio.shift_sources(dst, dest, false);
                                self.audio.shift_sources(src, j, true);
                                if let Some(sid) = restored_sid {
                                    self.audio.slot_ids.insert((src, j), sid);
                                }
                                self.audio.sidechains.insert((src, j), id);
                                return Err(e);
                            }
                        }
                    }
                    Drag::Plugin(p) => {
                        self.audio.shift_sources(s.channels[i].id, at, true);
                        s.channels[i]
                            .chain
                            .slots
                            .insert(at, PresetSlot::new(&self.index[p]));
                        self.audio.ensure_slot_ids(s);
                    }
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
fn emit_bindings(app: &AppHandle) {
    let payload = {
        let c = locked(app);
        json!({
            "midi_input": c.bindings.midi_input,
            "bindings": c.bindings.bindings,
            "learning": c.learning,
        })
    };
    if let Some(w) = app.get_webview_window("mixer") {
        let _ = w.emit("bindings-changed", payload);
    }
}
fn sync_hotkeys(app: &AppHandle, bindings: &[Binding]) -> Vec<String> {
    let guard = app
        .state::<ManagedHotkeys>()
        .inner()
        .lock()
        .unwrap_or_else(|p| p.into_inner());
    guard
        .as_ref()
        .map(|mgr| mgr.sync(bindings))
        .unwrap_or_default()
}
fn configure_midi(app: &AppHandle, selected: Option<&str>) {
    let mut guard = app
        .state::<ManagedMidi>()
        .inner()
        .lock()
        .unwrap_or_else(|p| p.into_inner());
    if let Some(mgr) = guard.as_mut() {
        mgr.configure(selected);
    }
}
fn resolve_effective_cue(
    configured: Option<&BindingCue>,
    toggle_on: Option<bool>,
) -> Option<BindingCue> {
    match (configured, toggle_on) {
        (Some(BindingCue::BuiltIn(BuiltInCue::MuteOn)), Some(false)) => {
            Some(BindingCue::BuiltIn(BuiltInCue::MuteOff))
        }
        (Some(cue), _) => Some(cue.clone()),
        (None, _) => None,
    }
}

fn action_toggle_state(action: &Action) -> Option<bool> {
    match action {
        Action::Fader(_, _, _, mute) => Some(*mute),
        Action::Solo(_, solo) => Some(*solo),
        Action::ChannelFxBypass(_, bypassed) => Some(*bypassed),
        Action::Mix(_, _, _, bypassed) => Some(*bypassed),
        Action::SafetyLimiter(enabled) => Some(*enabled),
        _ => None,
    }
}

fn dispatch_binding_target(app: &AppHandle, target: BindingTarget, value: Option<u8>) {
    if let BindingTarget::LoadScene(name) = target {
        let error = load_scene_and_sync(app, &name).err();
        if let Some(err) = &error
            && app.get_webview_window("mixer").is_none()
        {
            eprintln!("Scene load failed ({name}): {err}");
        }
        notify(app, error);
        return;
    }
    let (action, result, wake) = {
        let mut c = locked(app);
        if c.learning.is_some() {
            return;
        }
        let Some(action) = c.binding_action_for_target(&target, value) else {
            return;
        };
        let configured_cue = c
            .bindings
            .bindings
            .iter()
            .find(|b| b.target == target)
            .and_then(|b| b.cue.clone());
        let toggle_on = match target {
            BindingTarget::ToggleMonitor => Some(c.app_state.monitor_enabled),
            _ => action_toggle_state(&action),
        };
        let result = c.apply(action).map_err(|e| e.to_string());
        if result.is_ok()
            && c.audio.cues_enabled
            && c.audio.live.is_some()
            && let Some(cue) = resolve_effective_cue(configured_cue.as_ref(), toggle_on)
        {
            let clip = match cue {
                BindingCue::BuiltIn(b) => Ok(c.audio.cue_cache.built_in(b)),
                BindingCue::Custom(path) => c.audio.cue_cache.load_custom(&path),
            };
            match clip {
                Ok(clip) => {
                    let _ = c.audio.trigger_cue(clip);
                }
                Err(err) => eprintln!("[cues] Failed to load binding cue: {err}"),
            }
        }
        (true, result, c.dirty_since.is_some())
    };
    if !action {
        return;
    }
    if matches!(target, BindingTarget::ToggleMonitor) {
        refresh_tray_menu(app);
    }
    if wake {
        wake_service(app);
    }
    notify(app, result.err());
}
fn handle_midi_event(app: &AppHandle, event: MidiEvent) {
    let (captured, targets) = {
        let mut c = locked(app);
        if let Some(target) = c.learning.take() {
            let label = format_midi_label(event.channel, event.kind, event.number);
            let trigger = BindingTrigger::Midi {
                device: Some(event.device),
                channel: event.channel,
                kind: event.kind,
                number: event.number,
                label,
            };
            c.bindings.set_binding(target, trigger);
            c.persist_bindings();
            (true, Vec::new())
        } else {
            let matched: Vec<BindingTarget> = c
                .bindings
                .bindings
                .iter()
                .filter(|b| midi_trigger_matches(&b.trigger, &event))
                .filter(|b| match b.target {
                    BindingTarget::ChannelFader(_)
                    | BindingTarget::ChannelPan(_)
                    | BindingTarget::SendLevel(_, _)
                    | BindingTarget::InsertWet(_, _) => event.kind == MidiKind::Cc,
                    _ => midi_is_toggle_on(event.kind, event.value),
                })
                .map(|b| b.target.clone())
                .collect();
            (false, matched)
        }
    };
    if captured {
        emit_bindings(app);
        return;
    }
    for target in targets {
        dispatch_binding_target(app, target, Some(event.value));
    }
}
#[tauri::command]
fn list_bindings(app: AppHandle) -> Value {
    let c = locked(&app);
    json!({
        "midi_input": c.bindings.midi_input,
        "bindings": c.bindings.bindings,
        "learning": c.learning,
    })
}
#[tauri::command]
fn set_binding(app: AppHandle, target: BindingTarget, trigger: BindingTrigger) -> Reply {
    let is_hotkey = matches!(trigger, BindingTrigger::Hotkey { .. });
    let hotkey_label = match &trigger {
        BindingTrigger::Hotkey { label, .. } => Some(label.clone()),
        BindingTrigger::Midi { .. } => None,
    };
    let (previous, snapshot) = {
        let mut c = locked(&app);
        let prev = c
            .bindings
            .bindings
            .iter()
            .find(|b| b.target == target)
            .cloned();
        c.learning = None;
        c.bindings.set_binding(target.clone(), trigger);
        c.persist_bindings();
        (prev, c.bindings.bindings.clone())
    };
    if is_hotkey {
        let conflicts = sync_hotkeys(&app, &snapshot);
        if let Some(conflict) = hotkey_label
            .as_deref()
            .and_then(|label| conflicts.into_iter().find(|msg| msg.contains(label)))
        {
            let restored = {
                let mut c = locked(&app);
                if let Some(prev) = previous {
                    c.bindings.set_binding(prev.target, prev.trigger);
                } else {
                    c.bindings.remove_binding(&target);
                }
                c.persist_bindings();
                c.bindings.bindings.clone()
            };
            sync_hotkeys(&app, &restored);
            emit_bindings(&app);
            return Err(conflict);
        }
    }
    emit_bindings(&app);
    Ok(())
}
#[tauri::command]
fn set_binding_cue(app: AppHandle, target: BindingTarget, cue: Option<BindingCue>) -> Reply {
    let mut c = locked(&app);
    if let Some(BindingCue::Custom(ref path)) = cue {
        c.audio
            .cue_cache
            .load_custom(path)
            .map_err(|e| e.to_string())?;
    }
    if !c.bindings.set_binding_cue(&target, cue) {
        return Err("Binding not found".into());
    }
    c.persist_bindings();
    drop(c);
    emit_bindings(&app);
    Ok(())
}
#[tauri::command]
fn preview_cue(app: AppHandle, cue: BindingCue) -> Reply {
    let mut c = locked(&app);
    let clip = match cue {
        BindingCue::BuiltIn(b) => c.audio.cue_cache.built_in(b),
        BindingCue::Custom(path) => c
            .audio
            .cue_cache
            .load_custom(&path)
            .map_err(|e| e.to_string())?,
    };
    c.audio.trigger_cue(clip).map_err(|e| e.to_string())
}
#[tauri::command]
fn remove_binding(app: AppHandle, target: BindingTarget) -> Reply {
    let snapshot = {
        let mut c = locked(&app);
        c.bindings.remove_binding(&target);
        c.persist_bindings();
        c.bindings.bindings.clone()
    };
    sync_hotkeys(&app, &snapshot);
    emit_bindings(&app);
    Ok(())
}
#[tauri::command]
fn clear_all_bindings(app: AppHandle) -> Reply {
    {
        let mut c = locked(&app);
        c.learning = None;
        c.bindings.clear_all();
        c.persist_bindings();
    }
    sync_hotkeys(&app, &[]);
    emit_bindings(&app);
    Ok(())
}
#[tauri::command]
fn list_midi_inputs() -> Vec<String> {
    crate::bindings::list_midi_inputs()
}
#[tauri::command]
fn set_midi_input(app: AppHandle, name: Option<String>) -> Reply {
    let normalized = match name.as_deref() {
        Some("__all__") | None => None,
        Some("") => Some(String::new()),
        Some(other) => Some(other.to_owned()),
    };
    {
        let mut c = locked(&app);
        c.bindings.midi_input = normalized.clone();
        c.persist_bindings();
    }
    configure_midi(&app, normalized.as_deref());
    emit_bindings(&app);
    Ok(())
}
#[tauri::command]
fn start_binding_learn(app: AppHandle, target: BindingTarget) -> Reply {
    locked(&app).learning = Some(target);
    emit_bindings(&app);
    Ok(())
}
#[tauri::command]
fn cancel_binding_learn(app: AppHandle) -> Reply {
    locked(&app).learning = None;
    emit_bindings(&app);
    Ok(())
}
fn release_all_apps(app: &AppHandle) {
    locked(app).release_all_apps();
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
fn build_tray_menu(
    app: &AppHandle,
    scenes: &[String],
    active: Option<&str>,
    monitor_enabled: bool,
) -> tauri::Result<Menu<tauri::Wry>> {
    let mut sub = SubmenuBuilder::new(app, "Scenes");
    if scenes.is_empty() {
        let empty = MenuItemBuilder::with_id("scene_empty", "No saved scenes")
            .enabled(false)
            .build(app)?;
        sub = sub.item(&empty);
    } else {
        for name in scenes {
            let item = CheckMenuItemBuilder::with_id(format!("{SCENE_MENU_PREFIX}{name}"), name)
                .checked(active.is_some_and(|a| a.eq_ignore_ascii_case(name)))
                .build(app)?;
            sub = sub.item(&item);
        }
    }
    let scenes_menu = sub.build()?;
    let monitor_item = CheckMenuItemBuilder::with_id("monitor", "Monitor")
        .checked(monitor_enabled)
        .build(app)?;
    MenuBuilder::new(app)
        .text("show", "Show Mixer")
        .item(&monitor_item)
        .separator()
        .item(&scenes_menu)
        .separator()
        .text("quit", "Quit")
        .build()
}
fn refresh_tray_menu(app: &AppHandle) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    let (scenes, active, monitor_enabled) = {
        let c = locked(app);
        (
            c.list_scenes().unwrap_or_default(),
            c.settings.active_scene.clone(),
            c.app_state.monitor_enabled,
        )
    };
    if let Ok(menu) = build_tray_menu(app, &scenes, active.as_deref(), monitor_enabled) {
        let _ = tray.set_menu(Some(menu));
    }
}
fn load_scene_and_sync(app: &AppHandle, name: &str) -> std::result::Result<(), String> {
    let (result, wake) = {
        let mut c = locked(app);
        let result = c.load_scene(name).map(|_| ()).map_err(|e| e.to_string());
        (result, c.dirty_since.is_some())
    };
    if result.is_ok() {
        flush_session(app);
    }
    if wake {
        wake_service(app);
    }
    refresh_tray_menu(app);
    result
}
#[tauri::command]
fn list_scenes(app: AppHandle) -> std::result::Result<Vec<String>, String> {
    locked(&app).list_scenes()
}
#[tauri::command]
fn save_scene(app: AppHandle, name: String) -> Reply {
    let result = locked(&app)
        .save_scene(&name)
        .map(|_| ())
        .map_err(|e| e.to_string());
    refresh_tray_menu(&app);
    result
}
#[tauri::command]
fn save_current_scene(app: AppHandle) -> std::result::Result<Option<String>, String> {
    locked(&app)
        .save_current_scene()
        .map(|p| p.map(|path| path.to_string_lossy().into_owned()))
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn reveal_scenes_in_explorer(app: AppHandle, name: Option<String>) -> Reply {
    let (scenes_dir, active_path) = {
        let c = locked(&app);
        (c.scenes_dir.clone(), c.active_scene_path.clone())
    };
    let target_path = match name {
        Some(scene) => {
            let dir = scenes_dir
                .as_deref()
                .ok_or("Scenes directory unavailable")?;
            Some(scenes::scene_path(dir, &scene)?.1)
        }
        None => active_path,
    };
    let target = scenes::resolve_explorer_target(scenes_dir.as_deref(), target_path.as_deref())?;
    scenes::open_in_explorer(&target)
}
#[tauri::command]
fn create_empty_scene(app: AppHandle, name: String) -> Reply {
    let (result, wake) = {
        let mut c = locked(&app);
        let result = c
            .create_empty_scene(&name)
            .map(|_| ())
            .map_err(|e| e.to_string());
        (result, c.dirty_since.is_some())
    };
    if result.is_ok() {
        flush_session(&app);
    }
    if wake {
        wake_service(&app);
    }
    refresh_tray_menu(&app);
    result
}
#[tauri::command]
fn load_scene(app: AppHandle, name: String) -> Reply {
    load_scene_and_sync(&app, &name)
}
#[tauri::command]
fn delete_scene(app: AppHandle, name: String) -> Reply {
    let result = locked(&app)
        .delete_scene(&name)
        .map(|_| ())
        .map_err(|e| e.to_string());
    refresh_tray_menu(&app);
    result
}
#[tauri::command]
fn change(app: AppHandle, action: Action) -> Reply {
    let refresh_tray = matches!(action, Action::Monitor | Action::File(_, None));
    let state_change = matches!(action, Action::Monitor | Action::Engine(_));
    let mut c = locked(&app);
    let result = c.apply(action).map_err(|e| e.to_string());
    let wake = state_change || c.dirty_since.is_some();
    drop(c);
    if wake {
        wake_service(&app);
    }
    if refresh_tray && result.is_ok() {
        refresh_tray_menu(&app);
    }
    result
}
#[tauri::command]
fn cable_status() -> std::result::Result<Vec<Value>, String> {
    let slots = astral_io::live::cable_status().map_err(|e| e.to_string())?;
    Ok(slots.iter().map(|s|json!({
        "enabled":s.enabled, "active_flags":s.active_flags, "heartbeat":s.heartbeat, "xrun_count":s.xrun_count
    })).collect())
}

#[tauri::command]
fn list_app_audio_sessions() -> std::result::Result<Vec<Value>, String> {
    let sessions = astral_io::apps::list_app_audio_sessions().map_err(|e| e.to_string())?;
    Ok(sessions
        .into_iter()
        .map(|s| {
            json!({
                "pid": s.pid,
                "name": s.name,
                "exe_path": s.exe_path,
                "persisted_endpoint_id": s.persisted_endpoint_id,
            })
        })
        .collect())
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
const ASIO_DOWNLOAD_URL: &str = "https://github.com/dechamps/FlexASIO/releases";

#[tauri::command]
fn list_asio_drivers() -> Vec<String> {
    astral_io::list_asio_drivers()
}
#[tauri::command]
fn open_asio_download_page() -> std::result::Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", ASIO_DOWNLOAD_URL])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Failed to open browser: {e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = ASIO_DOWNLOAD_URL;
        Err("Opening external URLs is only implemented on Windows".into())
    }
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
fn set_channel_color(app: AppHandle, i: usize, color: Option<String>) -> Reply {
    let mut c = locked(&app);
    let result = c
        .apply(Action::ChannelColor(i, color))
        .map_err(|e| e.to_string());
    let wake = c.dirty_since.is_some();
    drop(c);
    if wake {
        wake_service(&app);
    }
    result
}
#[tauri::command]
fn duplicate_insert(
    app: AppHandle,
    src_ch: usize,
    src_insert: usize,
    dst_ch: usize,
    dst_insert: Option<usize>,
) -> Reply {
    let mut c = locked(&app);
    let result = c
        .duplicate_insert(src_ch, src_insert, dst_ch, dst_insert)
        .map(|_| ())
        .map_err(|e| e.to_string());
    let wake = c.dirty_since.is_some();
    drop(c);
    if wake {
        wake_service(&app);
    }
    result
}
#[tauri::command]
fn copy_insert(app: AppHandle, src_ch: usize, src_insert: usize) -> Reply {
    locked(&app)
        .copy_insert(src_ch, src_insert)
        .map(|_| ())
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn paste_insert(app: AppHandle, dst_ch: usize, dst_insert: Option<usize>) -> Reply {
    let mut c = locked(&app);
    let result = c
        .paste_insert(dst_ch, dst_insert)
        .map(|_| ())
        .map_err(|e| e.to_string());
    let wake = c.dirty_since.is_some();
    drop(c);
    if wake {
        wake_service(&app);
    }
    result
}
#[tauri::command]
fn duplicate_fx_chain(app: AppHandle, src_idx: usize, dst_idx: usize) -> Reply {
    let mut c = locked(&app);
    let result = c
        .duplicate_fx_chain(src_idx, dst_idx)
        .map(|_| ())
        .map_err(|e| e.to_string());
    let wake = c.dirty_since.is_some();
    drop(c);
    if wake {
        wake_service(&app);
    }
    result
}
#[tauri::command]
fn set_channel_fx_bypass(app: AppHandle, i: usize, bypassed: bool) -> Reply {
    let mut c = locked(&app);
    let result = c
        .apply(Action::ChannelFxBypass(i, bypassed))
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
#[cfg(windows)]
fn mixer_hwnd(app: &AppHandle) -> Option<isize> {
    let hwnd = app.get_webview_window("mixer")?.hwnd().ok()?;
    let raw = hwnd.0 as isize;
    (raw != 0).then_some(raw)
}

#[cfg(windows)]
fn allow_foreground(pid: u32) {
    if pid != 0 {
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(pid);
        }
    }
}

#[tauri::command]
fn edit(app: AppHandle, i: usize, j: usize) -> Reply {
    let mut c = locked(&app);
    let channel = c.session.channels.get(i).ok_or("Unknown channel")?;
    let id = channel.id;
    let slot = channel.chain.slots.get(j).ok_or("Unknown slot")?;
    if let Some(active) = c.editing {
        if active == (id, j) {
            let editor = c.audio.editing_editor();
            drop(c);
            if let Some(editor) = editor {
                editor.focus();
            }
            return Ok(());
        }
        return Err("An editor is already open".into());
    }
    if c.audio.missing.contains_key(&(id, j)) {
        return Err("Locate the plugin first".into());
    }
    if c.audio.live.is_some()
        && let Some(handle) = c.audio.sandbox((id, j)).cloned()
    {
        drop(c);
        #[cfg(windows)]
        if !handle.editing() {
            // Grant foreground activation to the worker before it spawns its unowned HWND.
            allow_foreground(handle.pid());
        }
        return handle.toggle_editor().map_err(|e| e.to_string());
    }
    let mut slot = slot.clone();
    let (editor, rate, max) = c
        .audio
        .begin_edit((id, j), &mut slot)
        .map_err(|e| e.to_string())?;
    c.editing = Some((id, j));
    drop(c);
    #[cfg(windows)]
    let owner = mixer_hwnd(&app);
    #[cfg(not(windows))]
    let owner = None;
    std::thread::spawn(move || {
        let result = editor
            .run(&mut slot, rate, max, owner)
            .map_err(|e| e.to_string());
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
        if let Err(err) = &result {
            eprintln!("Plugin editor error: {err}");
        }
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
        "cue" => dialog.add_filter("WAV audio", &["wav"]).pick_file().await,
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
    #[cfg(windows)]
    let owner = w.hwnd().ok().map(|h| h.0 as isize).filter(|&h| h != 0);
    let active_editor = {
        let mut c = locked(app);
        c.mixer_open = true;
        c.audio.editing_editor()
    };
    #[cfg(windows)]
    if let Some(editor) = active_editor {
        editor.set_owner(owner);
    }
    #[cfg(not(windows))]
    let _ = active_editor;
    wake_service(app);
    let handle = app.clone();
    w.on_window_event(move |event| match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            // Detach in-process editor ownership before destroying the mixer window
            // so Windows does not destroy the plugin view behind its control thread.
            #[cfg(windows)]
            {
                let editor = locked(&handle).audio.editing_editor();
                if let Some(editor) = editor {
                    editor.set_owner(None);
                }
            }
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
    use astral_io::default_watch::{DefaultChange, DefaultChangeDebouncer};
    let mut last_latency: Option<LatencyInfo> = None;
    let mut default_debouncer = DefaultChangeDebouncer::new(DEFAULT_DEVICE_DEBOUNCE);
    let mut deferred_default = DefaultChange::NONE;
    loop {
        let incoming_default = app
            .state::<ManagedDefaultWatch>()
            .inner()
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .as_ref()
            .map_or(DefaultChange::NONE, |w| w.take_changes());
        let now = Instant::now();
        if !incoming_default.is_empty() {
            default_debouncer.record(incoming_default, now);
        }
        let mut c = locked(&app);
        let console = &mut *c;
        if let Err(err) = console.audio.service_routes(&console.session) {
            console.engine_error = Some(err.to_string());
        }
        let (changed, dirty) = console.audio.sync_sandboxes(&mut console.session);
        if dirty {
            console.mark_dirty();
        }
        if changed {
            let err = console.audio.take_editor_error();
            if let Some(msg) = &err {
                eprintln!("Plugin editor error: {msg}");
            }
            if let Some(w) = app.get_webview_window("mixer") {
                let _ = w.emit("changed", err);
            }
        }
        if console.audio.live.is_none()
            || !astral_io::should_rebind_on_default_change(console.audio.audio_backend)
        {
            default_debouncer.clear();
            deferred_default = DefaultChange::NONE;
        } else {
            if let Some(ready) = default_debouncer.take_ready(now) {
                deferred_default.merge(ready);
            }
            if !deferred_default.is_empty() {
                if !default_device_rebind_needed(
                    &console.session,
                    &console.audio.devices,
                    deferred_default,
                ) {
                    deferred_default = DefaultChange::NONE;
                } else if console.editing.is_none() {
                    // Defer restart while an in-process plugin editor is open.
                    deferred_default = DefaultChange::NONE;
                    let rebind_result = console
                        .audio
                        .stop()
                        .and_then(|()| console.audio.start(&mut console.session));
                    let notice = match rebind_result {
                        Ok(()) => {
                            console.engine_error = None;
                            "Default audio device changed; audio reconnected".to_owned()
                        }
                        Err(err) => {
                            let msg = format!("Default audio device rebind failed: {err}");
                            console.engine_error = Some(err.to_string());
                            eprintln!("[default-watch] {msg}");
                            msg
                        }
                    };
                    if let Some(w) = app.get_webview_window("mixer") {
                        let _ = w.emit("changed", Some(notice));
                    }
                }
            }
        }
        if console.audio.live.is_some()
            && console.editing.is_none()
            && let Some(reason) = console
                .audio
                .live
                .as_mut()
                .and_then(|l| l.take_restart_needed())
        {
            let rebind_result = console
                .audio
                .stop()
                .and_then(|()| console.audio.start(&mut console.session));
            let notice = match rebind_result {
                Ok(()) => {
                    console.engine_error = None;
                    format!("{reason}; audio restarted")
                }
                Err(err) => {
                    let msg = format!("{reason}; restart failed: {err}");
                    console.engine_error = Some(err.to_string());
                    eprintln!("[audio-backend] {msg}");
                    msg
                }
            };
            if let Some(w) = app.get_webview_window("mixer") {
                let _ = w.emit("changed", Some(notice));
            }
        }
        let save = c.take_autosave(false);
        let failed = c
            .audio
            .live
            .as_mut()
            .map(|l| {
                l.service_cues();
                l.take_failed_outputs()
            })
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
        let wait_default = default_debouncer.remaining(Instant::now());
        let next_wait =
            |cap: Option<Duration>| [wait_save, wait_default, cap].into_iter().flatten().min();
        let Some(live) = &mut c.audio.live else {
            last_latency = None;
            drop(c);
            if let Some((path, bytes)) = save
                && let Err(err) = write_atomic(&path, &bytes)
            {
                eprintln!("Auto-save failed ({}): {err}", path.display());
            }
            if let Some(wait) = next_wait(None) {
                std::thread::park_timeout(wait);
            } else {
                std::thread::park();
            }
            continue;
        };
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
            std::thread::park_timeout(
                next_wait(Some(Duration::from_millis(250))).unwrap_or(Duration::from_millis(250)),
            );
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

        std::thread::park_timeout(
            next_wait(Some(Duration::from_millis(33))).unwrap_or(Duration::from_millis(33)),
        );
    }
}
pub fn run(start_minimized: bool) -> Result {
    let config_dir = Settings::config_dir().ok();
    let app_pool = config_dir.as_ref().map_or_else(AppPool::default, |dir| {
        AppPool::recover(
            dir.join("active_app_routes.json"),
            &mut WindowsEndpointRouter,
        )
    });
    let mut settings = Settings::read()?;
    let index = settings.scan();
    let last_session_path = config_dir.as_ref().map(|dir| dir.join("last_session.json"));
    let scenes_dir = config_dir.as_ref().map(|dir| dir.join("scenes"));
    let settings_path = config_dir.as_ref().map(|dir| dir.join("settings.json"));
    let app_state_path = config_dir.as_ref().map(|dir| dir.join("app_state.json"));
    let app_state = app_state_path
        .as_deref()
        .map(AppState::load)
        .unwrap_or_default();
    let bindings_path = config_dir.as_ref().map(|dir| dir.join("bindings.json"));
    let mut bindings = bindings_path
        .as_deref()
        .map(BindingsStore::load)
        .unwrap_or_default();
    let initial_midi = bindings.midi_input.clone();
    let active_scene_path = match (scenes_dir.as_deref(), settings.active_scene.as_deref()) {
        (Some(dir), Some(active)) => match scenes::existing_scene_path(dir, active) {
            Ok((_, path)) => Some(path),
            Err(_) => {
                settings.active_scene = None;
                None
            }
        },
        _ => None,
    };
    let (mut session, mut audio) = last_session_path.as_deref().map_or_else(
        || (initial(), Audio::default()),
        |p| restore_session(p, &index),
    );
    audio.ensure_slot_ids(&session);
    if bindings.migrate_to_stable_ids(&session.channels, &audio.slot_ids)
        && let Some(path) = &bindings_path
        && let Err(err) = bindings.save(path)
    {
        eprintln!("Bindings migration save failed ({}): {err}", path.display());
    }
    let initial_bindings = bindings.bindings.clone();
    let mut app_state = app_state;
    audio.sandbox_vst3 = app_state.sandbox_vst3;
    audio.audio_backend = app_state.audio_backend;
    audio.asio_device = app_state.asio_device.clone();
    audio.safety_limiter = settings.safety_limiter;
    audio.set_cue_config(app_state.cues_enabled, app_state.cue_volume_db);
    audio.set_monitor_enabled(app_state.monitor_enabled);
    // Start routing and virtual cables automatically regardless of Monitor state.
    let engine_error = if app_state.start_engine_on_launch {
        match audio.start(&mut session) {
            Ok(()) => None,
            Err(err) if app_state.audio_backend == AudioBackend::Asio => {
                eprintln!("ASIO engine failed to start ({err}); falling back to WASAPI");
                app_state.audio_backend = AudioBackend::Wasapi;
                audio.audio_backend = AudioBackend::Wasapi;
                if let Some(path) = &app_state_path {
                    let _ = app_state.save(path);
                }
                match audio.start(&mut session) {
                    Ok(()) => None,
                    Err(fallback_err) => {
                        eprintln!("Audio engine failed to start: {fallback_err}");
                        Some(fallback_err.to_string())
                    }
                }
            }
            Err(err) => {
                eprintln!("Audio engine failed to start: {err}");
                Some(err.to_string())
            }
        }
    } else {
        None
    };
    let initial_scenes = scenes_dir
        .as_deref()
        .and_then(|dir| scenes::list_scenes(dir).ok())
        .unwrap_or_default();
    let initial_active = settings.active_scene.clone();
    let initial_monitor = app_state.monitor_enabled;
    let console = Console {
        index,
        settings,
        audio,
        session,
        editing: None,
        mixer_open: false,
        last_session_path,
        scenes_dir,
        active_scene_path,
        settings_path,
        app_state_path,
        app_state,
        app_pool,
        engine_error,
        bindings_path,
        bindings,
        learning: None,
        copied_insert: None,
        dirty_since: None,
    };
    tauri::Builder::default()
        .manage(Mutex::new(console))
        .manage(Mutex::new(None::<HotkeyManager>))
        .manage(Mutex::new(None::<MidiManager>))
        .manage(Mutex::new(
            None::<astral_io::default_watch::DefaultDeviceWatcher>,
        ))
        .invoke_handler(tauri::generate_handler![
            get_state_snapshot,
            get_autostart,
            set_autostart,
            cable_status,
            list_app_audio_sessions,
            list_input_devices,
            set_channel_input,
            list_asio_drivers,
            open_asio_download_page,
            list_output_devices,
            set_channel_output,
            set_channel_color,
            set_channel_fx_bypass,
            list_scenes,
            save_scene,
            save_current_scene,
            reveal_scenes_in_explorer,
            create_empty_scene,
            load_scene,
            delete_scene,
            list_bindings,
            set_binding,
            set_binding_cue,
            preview_cue,
            remove_binding,
            clear_all_bindings,
            list_midi_inputs,
            set_midi_input,
            start_binding_learn,
            cancel_binding_learn,
            duplicate_insert,
            copy_insert,
            paste_insert,
            duplicate_fx_chain,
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
            let worker_thread = worker.thread().clone();
            match astral_io::default_watch::DefaultDeviceWatcher::start(Some(worker_thread.clone()))
            {
                Ok(watcher) => {
                    *app.state::<ManagedDefaultWatch>()
                        .inner()
                        .lock()
                        .unwrap_or_else(|p| p.into_inner()) = Some(watcher);
                }
                Err(err) => eprintln!("[default-watch] unavailable: {err}"),
            }
            app.manage(worker_thread);
            let hk_handle = app.handle().clone();
            let hotkeys = HotkeyManager::start(Arc::new(move |target| {
                dispatch_binding_target(&hk_handle, target, None);
            }));
            for conflict in hotkeys.sync(&initial_bindings) {
                eprintln!("{conflict}");
            }
            *app.state::<ManagedHotkeys>()
                .inner()
                .lock()
                .unwrap_or_else(|p| p.into_inner()) = Some(hotkeys);
            let midi_handle = app.handle().clone();
            let mut midi = MidiManager::start(Arc::new(move |event| {
                handle_midi_event(&midi_handle, event);
            }));
            midi.configure(initial_midi.as_deref());
            *app.state::<ManagedMidi>()
                .inner()
                .lock()
                .unwrap_or_else(|p| p.into_inner()) = Some(midi);
            let menu = build_tray_menu(
                app.handle(),
                &initial_scenes,
                initial_active.as_deref(),
                initial_monitor,
            )?;
            TrayIconBuilder::with_id(TRAY_ID)
                .icon(
                    app.default_window_icon()
                        .ok_or("Missing tray icon")?
                        .clone(),
                )
                .tooltip("AstralAudio")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| {
                    let id = event.id.as_ref();
                    if let Some(name) = id.strip_prefix(SCENE_MENU_PREFIX) {
                        let error = load_scene_and_sync(app, name).err();
                        if let Some(err) = &error
                            && app.get_webview_window("mixer").is_none()
                        {
                            eprintln!("Scene load failed ({name}): {err}");
                        }
                        notify(app, error);
                        return;
                    }
                    match id {
                        "show" => {
                            let _ = show(app);
                        }
                        "monitor" => {
                            let error = change(app.clone(), Action::Monitor).err();
                            notify(app, error);
                        }
                        "quit" => {
                            release_all_apps(app);
                            flush_session(app);
                            app.state::<ManagedDefaultWatch>()
                                .inner()
                                .lock()
                                .unwrap_or_else(|p| p.into_inner())
                                .take();
                            app.state::<ManagedHotkeys>()
                                .inner()
                                .lock()
                                .unwrap_or_else(|p| p.into_inner())
                                .take();
                            app.state::<ManagedMidi>()
                                .inner()
                                .lock()
                                .unwrap_or_else(|p| p.into_inner())
                                .take();
                            let _ = locked(app).audio.stop();
                            app.exit(0);
                        }
                        _ => (),
                    }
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
                let _ = locked(app).audio.stop();
                release_all_apps(app);
                flush_session(app);
                app.state::<ManagedDefaultWatch>()
                    .inner()
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .take();
                app.state::<ManagedHotkeys>()
                    .inner()
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .take();
                app.state::<ManagedMidi>()
                    .inner()
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .take();
            }
            _ => {}
        });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    mod cable_scene;

    fn offline() -> Console {
        Console {
            session: initial(),
            audio: Audio::default(),
            settings: Settings::default(),
            index: vec![],
            editing: None,
            mixer_open: false,
            last_session_path: None,
            scenes_dir: None,
            active_scene_path: None,
            settings_path: None,
            app_state_path: None,
            app_state: AppState::default(),
            app_pool: AppPool::default(),
            engine_error: None,
            bindings_path: None,
            bindings: BindingsStore::default(),
            learning: None,
            copied_insert: None,
            dirty_since: None,
        }
    }

    fn sidechain_console() -> Console {
        let mut c = offline();
        let vst = PresetSlot::new(&PluginInfo {
            format: astral_plugin_host::PluginFormat::Vst3,
            name: "Compressor".into(),
            vendor: "Test".into(),
            id: "compressor".into(),
            path: "missing.vst3".into(),
        });
        for channel in &mut c.session.channels {
            channel.chain.slots.push(vst.clone());
        }
        c
    }

    fn set_key(channel_idx: usize, source: u32) -> Action {
        Action::SetInsertSidechain {
            channel_idx,
            slot_idx: 0,
            source: Some(source),
        }
    }

    #[test]
    fn legacy_state_and_session_default_to_no_sidechain() -> Result {
        let dir = std::env::temp_dir().join(format!("astral-legacy-sc-{}", std::process::id()));
        let path = dir.join("app_state.json");
        write_atomic(&path, br#"{"monitor_enabled":false}"#)?;
        assert!(!AppState::load(&path).monitor_enabled);
        let session = dir.join("last_session.json");
        sidechain_console().session.save(&session)?;
        let mut c = offline();
        c.audio.load(&mut c.session, None, &session, &[])?;
        assert_eq!(
            c.snapshot()["channels"][0]["slots"][0].get("sidechain_source"),
            Some(&Value::Null)
        );
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }

    #[test]
    fn sidechain_round_trips_and_follows_insert() -> Result {
        let path = std::env::temp_dir().join(format!("astral-sc-{}.json", std::process::id()));
        let mut c = sidechain_console();
        c.apply(serde_json::from_value(
            json!({"SetInsertSidechain":{"channel_idx":0,"slot_idx":0,"source":2}}),
        )?)?;
        c.apply(Action::Drop(Drag::Slot(0, 0), 2, 1))?;
        c.audio.save(&c.session, &path)?;
        let mut restored = offline();
        restored
            .audio
            .load(&mut restored.session, None, &path, &[])?;
        std::fs::remove_file(path)?;
        assert_eq!(
            restored.snapshot()["channels"][2]["slots"][1]["sidechain_source"],
            2
        );
        restored.apply(Action::Remove(2, 0))?;
        assert_eq!(restored.audio.sidechains.get(&(3, 0)), Some(&2));
        restored.apply(Action::SetInsertSidechain {
            channel_idx: 2,
            slot_idx: 0,
            source: None,
        })?;
        assert!(restored.audio.sidechains.is_empty());
        Ok(())
    }

    #[test]
    fn sidechain_feedback_preserves_previous_routes() -> Result {
        let mut c = sidechain_console();
        c.apply(set_key(1, 1))?;
        c.apply(set_key(2, 2))?;
        let before = c.audio.encode_session(&c.session)?;
        assert!(c.apply(set_key(1, 2)).is_err());
        assert!(
            c.apply(set_key(1, 3))
                .unwrap_err()
                .to_string()
                .contains("feedback")
        );
        assert!(c.apply(set_key(0, 3)).is_err()); // Input already sends to Master.
        assert_eq!(before, c.audio.encode_session(&c.session)?);
        Ok(())
    }

    #[test]
    fn sandboxed_sidechain_cycle_rejection_and_persistence() -> Result {
        let path = std::env::temp_dir().join(format!("astral-sc-sbx-{}.json", std::process::id()));
        let mut c = sidechain_console();
        c.audio.sandbox_vst3 = true;

        c.apply(set_key(1, 1))?;
        c.apply(set_key(2, 2))?;
        let before = c.audio.encode_session(&c.session)?;
        assert!(c.apply(set_key(1, 1)).is_ok()); // Updating same valid key stays ok.
        assert!(c.apply(set_key(1, 2)).is_err()); // Self-loop rejected.
        assert!(
            c.apply(set_key(1, 3))
                .unwrap_err()
                .to_string()
                .contains("feedback")
        ); // Mutual cycle rejected.
        assert!(c.apply(set_key(0, 3)).is_err()); // Cycle with ordinary send rejected.
        assert_eq!(before, c.audio.encode_session(&c.session)?);

        c.audio.save(&c.session, &path)?;
        let mut restored = offline();
        restored.audio.sandbox_vst3 = true;
        restored
            .audio
            .load(&mut restored.session, None, &path, &[])?;
        std::fs::remove_file(path)?;
        assert_eq!(
            restored.snapshot()["channels"][1]["slots"][0]["sidechain_source"],
            1
        );
        assert_eq!(
            restored.snapshot()["channels"][2]["slots"][0]["sidechain_source"],
            2
        );
        Ok(())
    }

    #[test]
    fn deleting_sidechain_source_clears_dependents() -> Result {
        let mut c = sidechain_console();
        c.apply(set_key(0, 2))?;
        c.apply(set_key(2, 2))?;
        c.apply(Action::DeleteBus(1))?;
        assert!(c.audio.sidechains.is_empty());
        assert!(c.snapshot()["channels"][1]["slots"][0]["sidechain_source"].is_null());
        Ok(())
    }

    #[test]
    fn clap_sidechain_routing_persists_and_rejects_cycles() -> Result {
        let path = std::env::temp_dir().join(format!("astral-sc-clap-{}.json", std::process::id()));
        let mut c = offline();
        let clap = PresetSlot::new(&PluginInfo {
            format: astral_plugin_host::PluginFormat::Clap,
            name: "Clap Comp".into(),
            vendor: "Test".into(),
            id: "clap.comp".into(),
            path: "missing.clap".into(),
        });
        for channel in &mut c.session.channels {
            channel.chain.slots.push(clap.clone());
        }
        c.apply(set_key(1, 1))?;
        c.apply(set_key(2, 2))?;
        let before = c.audio.encode_session(&c.session)?;
        assert!(c.apply(set_key(1, 2)).is_err());
        assert!(
            c.apply(set_key(1, 3))
                .unwrap_err()
                .to_string()
                .contains("feedback")
        );
        assert!(c.apply(set_key(0, 3)).is_err());
        assert_eq!(before, c.audio.encode_session(&c.session)?);

        c.audio.save(&c.session, &path)?;
        let mut restored = offline();
        restored
            .audio
            .load(&mut restored.session, None, &path, &[])?;
        std::fs::remove_file(path)?;
        assert_eq!(
            restored.snapshot()["channels"][1]["slots"][0]["sidechain_source"],
            1
        );
        assert_eq!(
            restored.snapshot()["channels"][2]["slots"][0]["sidechain_source"],
            2
        );
        Ok(())
    }

    #[test]
    fn duplicate_and_copy_paste_insert_preserve_state_after_source_removed() -> Result {
        let dir = std::env::temp_dir().join(format!("astral-dup-ins-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("session.astral");

        let mut c = offline();
        c.last_session_path = Some(path.clone());

        let mut vst = PresetSlot::new(&PluginInfo {
            format: astral_plugin_host::PluginFormat::Vst3,
            name: "Pro-Q".into(),
            vendor: "Test".into(),
            id: "vst3.proq".into(),
            path: "ProQ.vst3".into(),
        });
        vst.bypass = true;
        vst.wet_dry = 0.63;
        vst.component_state = Some(vec![7, 8, 9, 255]);
        vst.controller_state = Some(vec![1, 2]);
        c.session.channels[0].chain.slots.push(vst.clone());

        // Out-of-bounds indices are safely ignored without panicking.
        assert!(!c.duplicate_insert(99, 0, 1, None)?);
        assert!(!c.duplicate_insert(0, 99, 1, None)?);
        assert!(!c.duplicate_insert(0, 0, 99, None)?);
        assert!(c.copy_insert(0, 99)?.is_none());
        assert!(!c.paste_insert(1, None)?); // empty clipboard
        assert!(c.dirty_since.is_none());

        // Duplicate to another channel (append) leaves source untouched.
        assert!(c.duplicate_insert(0, 0, 1, None)?);
        assert!(c.dirty_since.is_some());
        assert_eq!(c.session.channels[0].chain.slots, vec![vst.clone()]);
        assert_eq!(c.session.channels[1].chain.slots, vec![vst.clone()]);

        // Duplicate onto the same channel right below itself.
        c.dirty_since = None;
        assert!(c.duplicate_insert(0, 0, 0, Some(1))?);
        assert_eq!(c.session.channels[0].chain.slots.len(), 2);
        assert_eq!(c.session.channels[0].chain.slots[1], vst);
        assert!(c.dirty_since.is_some());

        // Copy snapshot survives removing the original source inserts.
        assert_eq!(c.copy_insert(0, 0)?.as_deref(), Some("Pro-Q"));
        assert_eq!(c.snapshot()["copied_insert"], "Pro-Q");
        c.session.channels[0].chain.slots.clear();
        assert!(c.paste_insert(2, None)?);
        assert_eq!(c.session.channels[2].chain.slots, vec![vst.clone()]);

        // Save/load round-trip preserves full state on pasted clone.
        c.apply(Action::Save(path.clone(), None))?;
        let restored = SessionPreset::load(&path)?;
        assert_eq!(restored.channels[2].chain.slots[0], vst);

        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn fx_bypass_persists_defaults_and_toggles() -> Result {
        let dir = std::env::temp_dir().join(format!("astral-fx-bypass-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("session.astral");

        let mut c = offline();
        c.last_session_path = Some(path.clone());

        let mut slot = PresetSlot::new(&PluginInfo {
            format: astral_plugin_host::PluginFormat::Clap,
            name: "Eq".into(),
            vendor: "Test".into(),
            id: "org.test.eq".into(),
            path: "Eq.clap".into(),
        });
        slot.bypass = true;
        c.session.channels[0].chain.slots.push(slot);

        assert_eq!(c.snapshot()["channels"][0]["fx_bypass"], false);

        // Toggle via BindingTarget::ChannelFxBypass (stable channel ID 1) without altering slot bypass.
        let action = c
            .binding_action_for_target(&BindingTarget::ChannelFxBypass(1), None)
            .ok_or("expected action")?;
        c.apply(action)?;
        assert!(c.dirty_since.is_some());
        assert_eq!(c.snapshot()["channels"][0]["fx_bypass"], true);
        assert!(c.session.channels[0].chain.slots[0].bypass);

        // Save/load round-trip preserves fx_bypass and individual slot bypass.
        c.apply(Action::Save(path.clone(), None))?;
        let restored = SessionPreset::load(&path)?;
        assert!(restored.channels[0].fx_bypass);
        assert!(!restored.channels[1].fx_bypass);
        assert!(restored.channels[0].chain.slots[0].bypass);

        // Legacy preset without `fx_bypass` defaults cleanly to false.
        let mut json: Value = serde_json::from_slice(&std::fs::read(&path)?)?;
        if let Some(obj) = json["channels"][0].as_object_mut() {
            obj.remove("fx_bypass");
        }
        std::fs::write(&path, serde_json::to_vec_pretty(&json)?)?;
        let legacy = SessionPreset::load(&path)?;
        assert!(!legacy.channels[0].fx_bypass);

        // Toggle back off leaves individual slot bypass intact.
        let off = c
            .binding_action_for_target(&BindingTarget::ChannelFxBypass(1), None)
            .ok_or("expected action")?;
        c.apply(off)?;
        assert_eq!(c.snapshot()["channels"][0]["fx_bypass"], false);
        assert!(c.session.channels[0].chain.slots[0].bypass);

        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn bindings_resolve_by_stable_channel_id_after_reorder_and_delete() -> Result {
        let mut c = offline();
        // initial(): [id=1 Input, id=2 Bus 1, id=3 Master]
        // Reorder so Input (id=1) moves to index 2.
        c.session.channels.rotate_left(1);
        assert_eq!(c.session.channels[2].id, 1);

        let mute = c
            .binding_action_for_target(&BindingTarget::ChannelMute(1), None)
            .ok_or("expected mute action for channel id 1")?;
        c.apply(mute)?;
        assert!(c.session.channels[2].mute);
        assert!(!c.session.channels[0].mute);

        // Delete Bus 1 (id=2); binding for id=1 still targets Input (now index 1).
        c.apply(Action::DeleteBus(0))?;
        assert_eq!(c.session.channels[1].id, 1);
        let unmute = c
            .binding_action_for_target(&BindingTarget::ChannelMute(1), None)
            .ok_or("expected unmute action after deleting another channel")?;
        c.apply(unmute)?;
        assert!(!c.session.channels[1].mute);

        // Deleted channel ID resolves safely to None.
        assert!(
            c.binding_action_for_target(&BindingTarget::ChannelMute(2), None)
                .is_none()
        );
        Ok(())
    }

    #[test]
    fn send_and_insert_bindings_follow_stable_ids_across_reorder_and_delete() -> Result {
        let dir = std::env::temp_dir().join(format!("astral-slot-ids-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("session.astral");

        let mut c = offline();
        // Send to Bus 1 (dest=2) inserted ahead of existing send to Master (dest=3).
        c.session.channels[0].sends.insert(0, send(2));
        let send_mute = c
            .binding_action_for_target(&BindingTarget::SendMute(1, 3), None)
            .ok_or("expected SendMute for Master (dest=3)")?;
        c.apply(send_mute)?;
        assert!(c.session.channels[0].sends[1].mute);
        assert!(!c.session.channels[0].sends[0].mute);

        // Removing the earlier send (dest=2) keeps SendLevel bound to Master (dest=3).
        c.session.channels[0].sends.remove(0);
        let send_lvl = c
            .binding_action_for_target(&BindingTarget::SendLevel(1, 3), Some(0))
            .ok_or("expected SendLevel for Master after delete")?;
        c.apply(send_lvl)?;
        assert_eq!(c.session.channels[0].sends[0].gain, 0.0);

        // Insert plugins A and B, assign stable slot IDs, and bind InsertBypass/InsertWet to B.
        let make = |name: &str| {
            PresetSlot::new(&PluginInfo {
                format: astral_plugin_host::PluginFormat::Clap,
                name: name.into(),
                vendor: String::new(),
                id: name.into(),
                path: format!("{name}.clap").into(),
            })
        };
        c.session.channels[0].chain.slots = vec![make("A"), make("B")];
        c.audio.ensure_slot_ids(&c.session);
        let slot_a_id = c.audio.slot_id(1, 0).ok_or("missing slot_id A")?;
        let slot_b_id = c.audio.slot_id(1, 1).ok_or("missing slot_id B")?;
        assert_ne!(slot_a_id, slot_b_id);

        // Persist and restore: slot IDs survive round-trip.
        c.audio.save(&c.session, &path)?;
        let mut restored = offline();
        restored
            .audio
            .load(&mut restored.session, None, &path, &[])?;
        assert_eq!(restored.audio.slot_id(1, 0), Some(slot_a_id));
        assert_eq!(restored.audio.slot_id(1, 1), Some(slot_b_id));

        // Insert plugin C ahead of A/B via slot shift and confirm binding still hits B (now index 2).
        c.audio.shift_sources(1, 0, true);
        c.session.channels[0].chain.slots.insert(0, make("C"));
        c.audio.ensure_slot_ids(&c.session);
        assert_eq!(c.audio.slot_index(1, slot_b_id), Some(2));
        let bypass = c
            .binding_action_for_target(&BindingTarget::InsertBypass(1, slot_b_id), None)
            .ok_or("expected InsertBypass for B")?;
        c.apply(bypass)?;
        assert!(c.session.channels[0].chain.slots[2].bypass);
        assert!(!c.session.channels[0].chain.slots[0].bypass);
        assert!(!c.session.channels[0].chain.slots[1].bypass);

        // Move B to index 0 using Drag::Slot: binding stays attached to B.
        c.apply(Action::Drop(Drag::Slot(0, 2), 0, 0))?;
        assert_eq!(c.session.channels[0].chain.slots[0].name, "B");
        let wet = c
            .binding_action_for_target(&BindingTarget::InsertWet(1, slot_b_id), Some(0))
            .ok_or("expected InsertWet for B after move")?;
        c.apply(wet)?;
        assert_eq!(c.session.channels[0].chain.slots[0].wet_dry, 0.0);

        // Remove A (index 2); B stays at 0 and deleted slot A resolves safely to None.
        c.apply(Action::Remove(0, 2))?;
        assert!(
            c.binding_action_for_target(&BindingTarget::InsertBypass(1, slot_a_id), None)
                .is_none()
        );
        assert_eq!(c.audio.slot_index(1, slot_b_id), Some(0));

        let _ = std::fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn duplicate_fx_chain_copies_state_preserves_source_and_ignores_invalid() -> Result {
        let dir = std::env::temp_dir().join(format!("astral-dup-fx-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("session.astral");

        let mut c = offline();
        c.last_session_path = Some(path.clone());

        let mut vst_slot = PresetSlot::new(&PluginInfo {
            format: astral_plugin_host::PluginFormat::Vst3,
            name: "Comp".into(),
            vendor: "Test".into(),
            id: "vst3.comp".into(),
            path: "Comp.vst3".into(),
        });
        vst_slot.bypass = true;
        vst_slot.wet_dry = 0.42;
        vst_slot.component_state = Some(vec![1, 2, 3, 250]);
        vst_slot.controller_state = Some(vec![9, 8, 7]);

        let mut clap_slot = PresetSlot::new(&PluginInfo {
            format: astral_plugin_host::PluginFormat::Clap,
            name: "Reverb".into(),
            vendor: "Test".into(),
            id: "org.test.reverb".into(),
            path: "Reverb.clap".into(),
        });
        clap_slot.bypass = false;
        clap_slot.wet_dry = 0.25;
        clap_slot.state = Some(vec![42, 0, 255]);

        let mut existing_slot = PresetSlot::new(&PluginInfo {
            format: astral_plugin_host::PluginFormat::Clap,
            name: "Limiter".into(),
            vendor: "Test".into(),
            id: "org.test.limiter".into(),
            path: "Limiter.clap".into(),
        });
        existing_slot.wet_dry = 0.8;

        c.session.channels[0]
            .chain
            .slots
            .extend([vst_slot.clone(), clap_slot.clone()]);
        c.session.channels[1]
            .chain
            .slots
            .push(existing_slot.clone());

        // Self-drop, out-of-bounds, and empty-source drops are safe no-ops.
        assert_eq!(c.duplicate_fx_chain(0, 0)?, 0);
        assert_eq!(c.duplicate_fx_chain(0, 99)?, 0);
        assert_eq!(c.duplicate_fx_chain(99, 0)?, 0);
        assert_eq!(c.duplicate_fx_chain(2, 1)?, 0); // channel 2 has an empty chain
        assert_eq!(
            c.session.channels[1].chain.slots,
            vec![existing_slot.clone()]
        );
        assert!(c.dirty_since.is_none());

        // Duplicating appends full cloned slots to target without altering source.
        assert_eq!(c.duplicate_fx_chain(0, 1)?, 2);
        assert!(c.dirty_since.is_some());
        assert_eq!(
            c.session.channels[0].chain.slots,
            vec![vst_slot.clone(), clap_slot.clone()]
        );
        assert_eq!(
            c.session.channels[1].chain.slots,
            vec![existing_slot, vst_slot.clone(), clap_slot.clone()]
        );

        // Save/load round-trip preserves duplicated state independently.
        c.apply(Action::Save(path.clone(), None))?;
        let restored = SessionPreset::load(&path)?;
        assert_eq!(restored.channels[1].chain.slots[1], vst_slot);
        assert_eq!(restored.channels[1].chain.slots[2], clap_slot);

        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn channel_color_persists_defaults_and_rejects_invalid() -> Result {
        let path = std::env::temp_dir().join(format!("astral-color-{}.astral", std::process::id()));
        let mut c = offline();
        c.last_session_path = Some(path.clone());

        assert_eq!(c.snapshot()["channels"][0]["color"], Value::Null);

        // Valid color (case-insensitive) normalizes, exposes in snapshot, and marks dirty.
        c.apply(Action::ChannelColor(0, Some("#4a7ba7".into())))?;
        assert!(c.dirty_since.is_some());
        assert_eq!(c.snapshot()["channels"][0]["color"], "#4A7BA7");

        // Invalid color strings are rejected without mutating state.
        assert!(
            c.apply(Action::ChannelColor(0, Some("#ff00ff".into())))
                .is_err()
        );
        assert!(
            c.apply(Action::ChannelColor(0, Some("red".into())))
                .is_err()
        );
        assert_eq!(c.session.channels[0].color.as_deref(), Some("#4A7BA7"));

        // Save/load round-trip preserves valid color.
        c.apply(Action::Save(path.clone(), None))?;
        let restored = SessionPreset::load(&path)?;
        assert_eq!(restored.channels[0].color.as_deref(), Some("#4A7BA7"));
        assert_eq!(restored.channels[1].color, None);

        // Clearing via None or empty string resets to monochrome default.
        c.apply(Action::ChannelColor(0, Some(String::new())))?;
        assert_eq!(c.snapshot()["channels"][0]["color"], Value::Null);

        // Legacy preset without `color` defaults to None; invalid hex sanitizes to None.
        let mut json: Value = serde_json::from_slice(&std::fs::read(&path)?)?;
        if let Some(obj) = json["channels"][0].as_object_mut() {
            obj.remove("color");
        }
        json["channels"][1]["color"] = json!("url(bad)");
        std::fs::write(&path, serde_json::to_vec_pretty(&json)?)?;
        let legacy = SessionPreset::load(&path)?;
        assert_eq!(legacy.channels[0].color, None);
        assert_eq!(legacy.channels[1].color, None);

        std::fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn create_empty_scene_persists_loads_and_validates() -> Result {
        let dir = std::env::temp_dir().join(format!("astral-empty-scene-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let scenes_dir = dir.join("scenes");
        let settings_path = dir.join("settings.json");

        let mut c = offline();
        c.scenes_dir = Some(scenes_dir.clone());
        c.last_session_path = Some(dir.join("last_session.json"));
        c.settings_path = Some(settings_path);
        c.settings.safety_limiter = false;
        c.audio.safety_limiter = false;

        // Dirty the active session including channel id=1 metadata.
        c.apply(Action::ChannelColor(0, Some("#4A7BA7".into())))?;
        c.apply(Action::Solo(0, true))?;
        c.apply(Action::Pan(0, 0.5))?;
        c.apply(Action::InputDevice(
            0,
            Some("__nonexistent_empty_mic__".into()),
        ))?;
        c.apply(Action::AddBus)?;
        c.audio.devices.insert(
            1,
            Device {
                virtual_cable_id: None,
                expose_as_virtual_device: true,
                virtual_device_name: Some("Stale".into()),
                ..Default::default()
            },
        );
        c.dirty_since = None;

        // Invalid names are rejected without changing session or active_scene.
        let before = c.session.clone();
        assert!(c.create_empty_scene("   ").is_err());
        assert!(c.create_empty_scene("../escape").is_err());
        assert_eq!(c.session, before);
        assert_eq!(c.settings.active_scene, None);
        assert!(c.list_scenes()?.is_empty());

        // Valid empty scene writes, loads, preserves global settings, and clears prior state.
        let name = c.create_empty_scene("Blank")?;
        assert_eq!(name, "Blank");
        assert_eq!(c.settings.active_scene.as_deref(), Some("Blank"));
        assert_eq!(c.list_scenes()?, vec!["Blank"]);
        assert!(c.dirty_since.is_some());
        assert!(!c.settings.safety_limiter);
        assert!(!c.audio.safety_limiter);
        assert!(c.audio.missing_inputs.is_empty());
        assert!(c.audio.missing_outputs.is_empty());
        assert!(
            c.audio
                .devices
                .values()
                .all(|d| !d.expose_as_virtual_device && d.virtual_device_name.is_none())
        );

        let persisted = SessionPreset::load(&scenes_dir.join("Blank.json"))?;
        assert_eq!(persisted, c.session);
        assert_eq!(persisted.channels.len(), 1);
        let master = &persisted.channels[0];
        assert_eq!(master.role, Role::Output);
        assert_eq!(master.name, "Master");
        assert!(master.chain.slots.is_empty());
        assert!(master.sends.is_empty());
        assert_eq!(master.gain, 1.0);
        assert!(!master.mute);
        assert!(!master.solo);
        assert_eq!(master.pan, 0.0);
        assert_eq!(master.color, None);
        assert_eq!(master.output_device, None);

        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn scenes_round_trip_and_delete() -> Result {
        let dir = std::env::temp_dir().join(format!("astral-scenes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let scenes_dir = dir.join("scenes");
        let session_path = dir.join("last_session.json");
        let settings_path = dir.join("settings.json");

        let mut c = offline();
        c.scenes_dir = Some(scenes_dir.clone());
        c.last_session_path = Some(session_path);
        c.settings_path = Some(settings_path.clone());

        assert_eq!(c.list_scenes()?, Vec::<String>::new());
        assert!(c.save_scene("   ").is_err());
        assert!(c.save_scene("../escape").is_err());
        assert!(c.load_scene("missing").is_err());

        // Build scene A with extra Input + Output, devices, solo, pan, and signal_mode.
        c.apply(Action::AddInput)?;
        c.apply(Action::AddOutput)?;
        c.apply(Action::InputDevice(
            3,
            Some("__nonexistent_scene_mic__".into()),
        ))?;
        c.apply(Action::OutputDevice(
            4,
            Some("__nonexistent_scene_hp__".into()),
        ))?;
        c.apply(Action::Solo(3, true))?;
        c.apply(Action::Pan(3, -0.4))?;
        c.apply(Action::Mode(3, SignalMode::Right))?;
        c.apply(Action::Mode(0, SignalMode::Mono))?;
        let scene_a = c.session.clone();
        c.save_scene("Streaming")?;
        assert_eq!(c.settings.active_scene.as_deref(), Some("Streaming"));
        assert_eq!(
            Settings::load(&settings_path)?.active_scene.as_deref(),
            Some("Streaming")
        );

        // Build and save a second scene B so list_scenes sorting is exercised.
        c.apply(Action::AddBus)?;
        c.apply(Action::Mode(0, SignalMode::Left))?;
        c.save_scene("Gaming")?;
        assert_eq!(c.list_scenes()?, vec!["Gaming", "Streaming"]);
        assert_eq!(c.snapshot()["active_scene"], "Gaming");

        // Load scene A back and verify every field round-tripped cleanly.
        c.dirty_since = None;
        c.load_scene("Streaming")?;
        assert_eq!(c.session, scene_a);
        assert_eq!(c.settings.active_scene.as_deref(), Some("Streaming"));
        assert!(c.dirty_since.is_some());
        assert_eq!(c.snapshot()["channels"][3]["input_missing"], true);
        assert_eq!(c.snapshot()["channels"][4]["output_missing"], true);
        assert_eq!(c.snapshot()["channels"][3]["solo"], true);
        let pan = c.snapshot()["channels"][3]["pan"]
            .as_f64()
            .ok_or("missing pan")?;
        assert!((pan + 0.4).abs() < 1e-6);
        assert_eq!(c.snapshot()["channels"][3]["signal_mode"], "Right");
        c.apply(Action::Fader(0, None, MAX_GAIN, false))?;
        assert!((c.session.channels[0].gain - MAX_GAIN).abs() < 1e-6);
        assert!((20.0 * MAX_GAIN.log10() - 16.0).abs() < 1e-4);
        c.apply(Action::Fader(0, None, 99.0, false))?;
        assert_eq!(c.session.channels[0].gain, MAX_GAIN);
        c.apply(Action::Fader(0, None, f32::NAN, false))?;
        assert_eq!(c.session.channels[0].gain, 0.0);
        c.apply(Action::Fader(0, None, 2.0, false))?;
        assert_eq!(c.session.channels[0].gain, 2.0);
        c.apply(Action::Fader(0, None, 1.0, false))?;
        assert_eq!(c.session.channels[0].gain, 1.0);

        // Deleting the active scene removes the file and clears active_scene.
        c.delete_scene("Streaming")?;
        assert_eq!(c.list_scenes()?, vec!["Gaming"]);
        assert_eq!(c.settings.active_scene, None);
        assert_eq!(Settings::load(&settings_path)?.active_scene, None);
        assert!(c.delete_scene("Streaming").is_err());

        // Deleting a non-active scene removes only that file.
        c.load_scene("Gaming")?;
        assert_eq!(c.settings.active_scene.as_deref(), Some("Gaming"));
        c.delete_scene("Gaming")?;
        assert!(c.list_scenes()?.is_empty());
        assert_eq!(c.settings.active_scene, None);
        assert_eq!(c.active_scene_path, None);

        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn save_current_scene_tracks_named_and_file_paths() -> Result {
        let dir = std::env::temp_dir().join(format!("astral-save-current-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let scenes_dir = dir.join("scenes");
        let settings_path = dir.join("settings.json");
        let mut c = offline();
        c.scenes_dir = Some(scenes_dir.clone());
        c.settings_path = Some(settings_path);

        // Fresh/unsaved session prompts Save-As (Ok(None)).
        assert_eq!(c.save_current_scene()?, None);
        assert_eq!(c.snapshot()["active_scene_path"], serde_json::Value::Null);

        // Saving a named scene sets active_scene_path and lets save_current_scene overwrite it.
        c.save_scene("Live")?;
        let live_path = scenes_dir.join("Live.json");
        assert_eq!(c.active_scene_path.as_deref(), Some(live_path.as_path()));
        assert_eq!(
            c.snapshot()["active_scene_path"],
            serde_json::json!(live_path)
        );
        c.apply(Action::Rename(0, "Host Mic".into()))?;
        assert_eq!(c.save_current_scene()?, Some(live_path.clone()));
        assert!(std::fs::read_to_string(&live_path)?.contains("Host Mic"));

        // Save-As to a standalone file updates active_scene_path and clears active_scene.
        let standalone = dir.join("Custom Mix.astral");
        c.apply(Action::Save(standalone.clone(), None))?;
        assert_eq!(c.active_scene_path.as_deref(), Some(standalone.as_path()));
        assert_eq!(c.settings.active_scene, None);
        c.apply(Action::Rename(0, "Updated Mic".into()))?;
        assert_eq!(c.save_current_scene()?, Some(standalone.clone()));
        assert!(std::fs::read_to_string(&standalone)?.contains("Updated Mic"));

        // Loading a standalone file tracks that path for subsequent saves.
        c.active_scene_path = None;
        c.apply(Action::File(standalone.clone(), None))?;
        assert_eq!(c.active_scene_path.as_deref(), Some(standalone.as_path()));
        assert_eq!(c.settings.active_scene, None);

        // Open in-process plugin editor still guards against saving stale plugin state.
        c.editing = Some((c.session.channels[0].id, 0));
        assert!(c.save_current_scene().is_err());

        std::fs::remove_dir_all(&dir)?;
        Ok(())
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
                virtual_cable_id: None,
                expose_as_virtual_device: true,
                virtual_device_name: None,
                ..Default::default()
            },
        ))?;
        c.apply(Action::Device(
            1,
            Device {
                virtual_cable_id: None,
                expose_as_virtual_device: true,
                virtual_device_name: Some("Discord Mic".into()),
                ..Default::default()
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
    fn cable_identity_survives_alias_edits_and_conflicts_are_atomic() -> Result {
        let mut c = offline();
        let device = |index, name: &str| Device {
            virtual_cable_id: Some(index),
            virtual_device_name: Some(name.into()),
            expose_as_virtual_device: true,
            ..Default::default()
        };
        c.apply(Action::Device(0, device(7, "Player")))?;
        c.apply(Action::Device(1, device(7, "Stream")))?;
        c.apply(Action::Device(1, device(7, "Broadcast")))?;
        c.apply(Action::Rename(1, "New bus".into()))?;
        c.apply(Action::Device(2, device(0, "Monitor")))?;
        let before = c.snapshot();
        assert!(c.apply(Action::Device(2, device(7, "Conflict"))).is_err());
        assert!(c.apply(Action::Device(2, device(8, "Invalid"))).is_err());
        assert_eq!(c.snapshot(), before);
        let path = std::env::temp_dir().join(format!("cable-{}.astral", std::process::id()));
        c.audio.save(&c.session, &path)?;
        let (session, audio) = restore_session(&path, &[]);
        assert_eq!(session, c.session);
        assert_eq!(audio.devices[&1].virtual_cable_id, Some(7));
        assert_eq!(audio.devices[&2].virtual_cable_id, Some(7));
        assert_eq!(
            audio.devices[&2].virtual_device_name.as_deref(),
            Some("Broadcast")
        );
        let mut bad: Value = serde_json::from_slice(&std::fs::read(&path)?)?;
        bad["channels"][2]["virtual_cable_id"] = json!(7);
        std::fs::write(&path, serde_json::to_vec(&bad)?)?;
        assert!(c.audio.load(&mut c.session, None, &path, &[]).is_err());
        assert_eq!(c.snapshot(), before);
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
    fn add_persist_and_delete_extra_inputs() -> Result {
        let path =
            std::env::temp_dir().join(format!("astral-add-input-{}.astral", std::process::id()));
        let mut c = offline();
        c.last_session_path = Some(path.clone());

        // Single remaining Input cannot be deleted.
        assert!(c.apply(Action::DeleteBus(0)).is_err());

        // Add two extra Input strips (Input 2 id=4 index=3, Input 3 id=5 index=4).
        c.apply(Action::AddInput)?;
        assert!(c.dirty_since.is_some());
        c.dirty_since = None;
        c.apply(Action::AddInput)?;
        assert!(c.dirty_since.is_some());
        assert_eq!(c.session.channels[3].role, Role::Input);
        assert_eq!(c.session.channels[3].name, "Input 2");
        assert_eq!(c.session.channels[3].device_label, "Default input");
        assert_eq!(c.session.channels[3].input_device, None);
        assert_eq!(c.session.channels[3].signal_mode, SignalMode::Stereo);
        assert!(!c.session.channels[3].pinned_right);
        assert_eq!(c.session.channels[4].name, "Input 3");

        // Configure distinct input devices (including offline) and signal modes.
        c.apply(Action::InputDevice(
            3,
            Some("__nonexistent_astral_mic_2__".into()),
        ))?;
        c.apply(Action::Mode(3, SignalMode::Left))?;
        c.apply(Action::InputDevice(4, Some(String::new())))?;
        c.apply(Action::Mode(4, SignalMode::Mono))?;
        c.apply(Action::Drop(Drag::Send(3), 2, 0))?; // Input 2 -> Master
        c.apply(Action::Drop(Drag::Send(4), 1, 0))?; // Input 3 -> Bus 1

        let snap = c.snapshot();
        assert_eq!(
            snap["channels"][3]["input_device"],
            "__nonexistent_astral_mic_2__"
        );
        assert_eq!(snap["channels"][3]["input_missing"], true);
        assert_eq!(snap["channels"][3]["signal_mode"], "Left");
        assert_eq!(snap["channels"][4]["input_device"], "");
        assert_eq!(snap["channels"][4]["input_missing"], false);
        assert_eq!(snap["channels"][4]["signal_mode"], "Mono");

        // Save and reload preserves all Input strips, input_device, and signal_mode.
        c.apply(Action::Save(path.clone(), None))?;
        let restored = SessionPreset::load(&path)?;
        assert_eq!(restored.channels.len(), 5);
        assert_eq!(restored.channels[3].role, Role::Input);
        assert_eq!(
            restored.channels[3].input_device.as_deref(),
            Some("__nonexistent_astral_mic_2__")
        );
        assert_eq!(restored.channels[3].signal_mode, SignalMode::Left);
        assert_eq!(restored.channels[4].input_device.as_deref(), Some(""));
        assert_eq!(restored.channels[4].signal_mode, SignalMode::Mono);
        std::fs::remove_file(path)?;

        // Deleting Input 2 cleans up its sends and offline flag without disturbing Input 3.
        c.apply(Action::DeleteBus(3))?;
        assert_eq!(c.session.channels.len(), 4);
        assert!(!c.audio.missing_inputs.contains(&4));
        assert!(c.audio.sends.keys().all(|&(src, dst)| src != 4 && dst != 4));
        assert!(c.audio.sends.contains_key(&(5, 2)));

        // Deleting original Input (index 0) works while Input 3 remains, then protects the survivor.
        c.apply(Action::DeleteBus(0))?;
        let inputs: Vec<_> = c
            .session
            .channels
            .iter()
            .enumerate()
            .filter(|(_, ch)| ch.role == Role::Input)
            .map(|(i, _)| i)
            .collect();
        assert_eq!(inputs.len(), 1);
        assert_eq!(c.session.channels[inputs[0]].id, 5);
        assert!(c.apply(Action::DeleteBus(inputs[0])).is_err());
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

    #[test]
    fn sandbox_vst3_is_opt_in_and_persists_independently() -> Result {
        let dir = std::env::temp_dir().join(format!("astral-sandbox-{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        let path = dir.join("app_state.json");
        assert!(!AppState::default().sandbox_vst3);
        std::fs::write(
            &path,
            r#"{"monitor_enabled":false,"start_engine_on_launch":false}"#,
        )?;
        let mut c = offline();
        c.app_state_path = Some(path.clone());
        c.app_state = AppState::load(&path);
        assert_eq!(c.snapshot()["sandbox_vst3"], false);
        c.apply(serde_json::from_str(r#"{"SandboxVst3":true}"#)?)?;
        assert!(c.audio.sandbox_vst3 && c.dirty_since.is_none());
        assert_eq!(c.snapshot()["sandbox_vst3"], true);
        let saved = AppState::load(&path);
        assert!(saved.sandbox_vst3 && !saved.monitor_enabled && !saved.start_engine_on_launch);
        c.apply(Action::SandboxVst3(false))?;
        assert!(!AppState::load(&path).sandbox_vst3);
        std::fs::remove_file(path)?;
        std::fs::remove_dir(dir)?;
        Ok(())
    }

    #[test]
    fn app_state_persists_defaults_and_monitor_toggle() -> Result {
        let dir = std::env::temp_dir().join(format!("astral-app-state-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("app_state.json");

        assert_eq!(AppState::load(&path), AppState::default());
        assert!(AppState::default().monitor_enabled);
        assert!(AppState::default().start_engine_on_launch);

        let mut c = offline();
        c.app_state_path = Some(path.clone());
        assert_eq!(c.snapshot()["monitor_enabled"], true);
        assert_eq!(c.snapshot()["start_engine_on_launch"], true);
        assert_eq!(c.snapshot()["engine_running"], false);

        // Toggling Monitor updates state and persists without dirtying the session.
        c.apply(Action::Monitor)?;
        assert!(c.dirty_since.is_none());
        assert!(!c.app_state.monitor_enabled);
        assert!(!c.audio.monitor_enabled);
        assert_eq!(c.snapshot()["monitor_enabled"], false);
        assert_eq!(
            AppState::load(&path),
            AppState {
                sandbox_vst3: false,
                monitor_enabled: false,
                start_engine_on_launch: true,
                audio_backend: AudioBackend::Wasapi,
                asio_device: None,
                cues_enabled: true,
                cue_volume_db: DEFAULT_CUE_VOLUME_DB,
            }
        );

        // Start-engine-on-launch persists independently.
        c.apply(Action::StartEngineOnLaunch(false))?;
        assert_eq!(c.snapshot()["start_engine_on_launch"], false);
        assert_eq!(
            AppState::load(&path),
            AppState {
                sandbox_vst3: false,
                monitor_enabled: false,
                start_engine_on_launch: false,
                audio_backend: AudioBackend::Wasapi,
                asio_device: None,
                cues_enabled: true,
                cue_volume_db: DEFAULT_CUE_VOLUME_DB,
            }
        );

        // Corrupt or partial state files fall back cleanly to defaults.
        std::fs::write(&path, b"{broken")?;
        assert_eq!(AppState::load(&path), AppState::default());
        std::fs::write(&path, br#"{"monitor_enabled":false}"#)?;
        assert_eq!(
            AppState::load(&path),
            AppState {
                sandbox_vst3: false,
                monitor_enabled: false,
                start_engine_on_launch: true,
                audio_backend: AudioBackend::Wasapi,
                asio_device: None,
                cues_enabled: true,
                cue_volume_db: DEFAULT_CUE_VOLUME_DB,
            }
        );

        // Stopping an already stopped engine succeeds and clears any prior error.
        c.engine_error = Some("temporary error".into());
        c.apply(Action::Engine(false))?;
        assert!(c.engine_error.is_none());
        assert_eq!(c.snapshot()["engine_error"], Value::Null);

        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn cue_settings_and_binding_cue_backwards_compat() -> Result {
        let dir = std::env::temp_dir().join(format!("astral-cues-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;
        let state_path = dir.join("app_state.json");
        let bindings_path = dir.join("bindings.json");

        // Legacy app_state.json without cue fields defaults cleanly.
        std::fs::write(&state_path, r#"{"monitor_enabled":true}"#)?;
        let mut c = offline();
        c.app_state_path = Some(state_path.clone());
        c.app_state = AppState::load(&state_path);
        assert!(c.app_state.cues_enabled);
        assert_eq!(c.app_state.cue_volume_db, DEFAULT_CUE_VOLUME_DB);

        c.apply(Action::CueSettings {
            enabled: false,
            volume_db: -24.0,
        })?;
        assert!(c.dirty_since.is_none());
        let saved = AppState::load(&state_path);
        assert!(!saved.cues_enabled);
        assert_eq!(saved.cue_volume_db, -24.0);
        assert_eq!(c.snapshot()["cues_enabled"], false);
        assert_eq!(c.snapshot()["cue_volume_db"], -24.0);

        // Legacy bindings.json without `cue` parses with `cue: None` and supports updates.
        std::fs::write(
            &bindings_path,
            r#"{"schema_version":2,"bindings":[{"target":{"ChannelMute":1},"trigger":{"Hotkey":{"modifiers":0,"vk_code":77,"label":"M"}}}]}"#,
        )?;
        let mut store = BindingsStore::load(&bindings_path);
        assert_eq!(store.bindings.len(), 1);
        assert_eq!(store.bindings[0].cue, None);
        assert!(store.set_binding_cue(
            &BindingTarget::ChannelMute(1),
            Some(BindingCue::BuiltIn(BuiltInCue::MuteOn)),
        ));
        store.save(&bindings_path)?;
        let reloaded = BindingsStore::load(&bindings_path);
        assert_eq!(
            reloaded.bindings[0].cue,
            Some(BindingCue::BuiltIn(BuiltInCue::MuteOn))
        );

        // MuteOn automatically pairs with MuteOff when unmuting.
        let on = resolve_effective_cue(reloaded.bindings[0].cue.as_ref(), Some(true));
        let off = resolve_effective_cue(reloaded.bindings[0].cue.as_ref(), Some(false));
        assert_eq!(on, Some(BindingCue::BuiltIn(BuiltInCue::MuteOn)));
        assert_eq!(off, Some(BindingCue::BuiltIn(BuiltInCue::MuteOff)));

        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn audio_backend_persists_defaults_and_suppresses_default_watch_in_asio() -> Result {
        let dir = std::env::temp_dir().join(format!("astral-backend-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;
        let path = dir.join("app_state.json");

        // Legacy app_state.json without backend keys defaults cleanly to WASAPI.
        std::fs::write(&path, r#"{"monitor_enabled":true}"#)?;
        let mut c = offline();
        c.app_state_path = Some(path.clone());
        c.app_state = AppState::load(&path);
        assert_eq!(c.app_state.audio_backend, AudioBackend::Wasapi);
        assert_eq!(c.app_state.asio_device, None);
        assert_eq!(c.snapshot()["audio_backend"], "wasapi");
        assert_eq!(c.snapshot()["asio_supported"], astral_io::asio_supported());

        // Switching to ASIO when compiled without `--features asio` errors and keeps WASAPI.
        if !astral_io::asio_supported() {
            let err = c
                .apply(serde_json::from_str(
                    r#"{"AudioBackend":{"backend":"asio","asio_device":"Test ASIO"}}"#,
                )?)
                .unwrap_err()
                .to_string();
            assert!(err.contains("ASIO support is not enabled"));
            assert_eq!(c.app_state.audio_backend, AudioBackend::Wasapi);
            assert_eq!(AppState::load(&path).audio_backend, AudioBackend::Wasapi);
        }

        // Default-device auto-rebind is suppressed while ASIO is active.
        assert!(astral_io::should_rebind_on_default_change(
            AudioBackend::Wasapi
        ));
        assert!(!astral_io::should_rebind_on_default_change(
            AudioBackend::Asio
        ));

        // Switching ASIO (driver A) -> WASAPI (with None) -> ASIO preserves driver A.
        let seeded = AppState {
            audio_backend: AudioBackend::Asio,
            asio_device: Some("driver A".into()),
            ..AppState::default()
        };
        seeded.save(&path)?;
        c.app_state = AppState::load(&path);
        c.audio.audio_backend = c.app_state.audio_backend;
        c.audio.asio_device = c.app_state.asio_device.clone();

        c.apply(Action::AudioBackend {
            backend: AudioBackend::Wasapi,
            asio_device: None,
        })?;
        assert!(c.dirty_since.is_none());
        let on_wasapi = AppState::load(&path);
        assert_eq!(on_wasapi.audio_backend, AudioBackend::Wasapi);
        assert_eq!(on_wasapi.asio_device.as_deref(), Some("driver A"));

        let back = c.apply(Action::AudioBackend {
            backend: AudioBackend::Asio,
            asio_device: None,
        });
        let after_back = AppState::load(&path);
        assert_eq!(after_back.asio_device.as_deref(), Some("driver A"));
        if astral_io::asio_supported() {
            assert!(back.is_ok());
            assert_eq!(after_back.audio_backend, AudioBackend::Asio);
        } else {
            assert!(
                back.unwrap_err()
                    .to_string()
                    .contains("ASIO support is not enabled")
            );
            assert_eq!(after_back.audio_backend, AudioBackend::Wasapi);
        }
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn output_follow_monitor_persists_defaults_and_preserves_across_device_edits() -> Result {
        let dir =
            std::env::temp_dir().join(format!("astral-follow-monitor-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("session.json");

        let mut c = offline();
        c.last_session_path = Some(path.clone());
        // Default is true for existing Output buses; non-Output buses reject toggling.
        assert_eq!(c.snapshot()["channels"][2]["follow_monitor"], true);
        assert!(c.apply(Action::OutputFollowMonitor(0, false)).is_err());
        assert!(c.apply(Action::OutputFollowMonitor(1, false)).is_err());

        c.apply(Action::OutputFollowMonitor(2, false))?;
        assert!(c.dirty_since.is_some());
        assert_eq!(c.snapshot()["channels"][2]["follow_monitor"], false);

        // Changing Virtual Mic settings must not overwrite follow_monitor.
        c.apply(Action::Device(
            2,
            Device {
                virtual_cable_id: Some(0),
                expose_as_virtual_device: true,
                virtual_device_name: Some("Stream".into()),
                follow_monitor: true,
            },
        ))?;
        assert_eq!(c.snapshot()["channels"][2]["follow_monitor"], false);

        c.apply(Action::Save(path.clone(), None))?;
        let (restored, audio) = restore_session(&path, &[]);
        assert_eq!(restored.channels[2].id, 3);
        assert!(!audio.follow_monitor(3));

        // Legacy session JSON without follow_monitor defaults to true.
        let mut json: Value = serde_json::from_slice(&std::fs::read(&path)?)?;
        if let Some(obj) = json["channels"][2].as_object_mut() {
            obj.remove("follow_monitor");
        }
        std::fs::write(&path, serde_json::to_vec_pretty(&json)?)?;
        let (_, legacy_audio) = restore_session(&path, &[]);
        assert!(legacy_audio.follow_monitor(3));

        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }
}
