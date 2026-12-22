use crate::console::write_atomic;
use astral_io::cues::BuiltInCue;
use astral_plugin_host::preset::ChannelPreset;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

pub const BINDINGS_SCHEMA_VERSION: u32 = 2;

fn legacy_schema_version() -> u32 {
    1
}

/// Channel-scoped targets store stable `ChannelPreset::id` values (`u32`) in schema v2.
/// Legacy v1 files (no `schema_version`) contain 0-based visual indices and migrate on load.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BindingTarget {
    ChannelMute(u32),
    ChannelSolo(u32),
    ChannelFxBypass(u32),
    ChannelFader(u32),
    ChannelPan(u32),
    SendMute(u32, usize),
    SendLevel(u32, usize),
    InsertBypass(u32, usize),
    InsertWet(u32, usize),
    ToggleMonitor,
    ToggleSafetyLimiter,
    LoadScene(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MidiKind {
    Note,
    Cc,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BindingTrigger {
    Hotkey {
        modifiers: u32,
        vk_code: u32,
        label: String,
    },
    Midi {
        device: Option<String>,
        channel: u8,
        kind: MidiKind,
        number: u8,
        label: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BindingCue {
    BuiltIn(BuiltInCue),
    Custom(PathBuf),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Binding {
    pub target: BindingTarget,
    pub trigger: BindingTrigger,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cue: Option<BindingCue>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BindingsStore {
    #[serde(default = "legacy_schema_version")]
    pub schema_version: u32,
    /// `None` opens all available MIDI inputs; `Some("")` disables MIDI input.
    #[serde(default)]
    pub midi_input: Option<String>,
    #[serde(default)]
    pub bindings: Vec<Binding>,
}

impl Default for BindingsStore {
    fn default() -> Self {
        Self {
            schema_version: BINDINGS_SCHEMA_VERSION,
            midi_input: None,
            bindings: Vec::new(),
        }
    }
}

impl BindingsStore {
    pub fn load(path: &Path) -> Self {
        let Ok(bytes) = fs::read(path) else {
            return Self::default();
        };
        let mut store: Self = serde_json::from_slice(&bytes).unwrap_or_default();
        if store.bindings.is_empty() {
            store.schema_version = BINDINGS_SCHEMA_VERSION;
        }
        store
    }

    /// Upgrade legacy v1 visual-index targets to stable v2 channel IDs.
    /// Entries whose legacy index does not exist in `channels` are dropped to avoid misbinding.
    pub fn migrate_to_channel_ids(&mut self, channels: &[ChannelPreset]) -> bool {
        if self.schema_version >= BINDINGS_SCHEMA_VERSION {
            return false;
        }
        let map_id = |index: u32| channels.get(index as usize).map(|c| c.id);
        let mut migrated: Vec<Binding> = Vec::with_capacity(self.bindings.len());
        for mut binding in self.bindings.drain(..) {
            let next_target = match binding.target {
                BindingTarget::ChannelMute(i) => map_id(i).map(BindingTarget::ChannelMute),
                BindingTarget::ChannelSolo(i) => map_id(i).map(BindingTarget::ChannelSolo),
                BindingTarget::ChannelFxBypass(i) => map_id(i).map(BindingTarget::ChannelFxBypass),
                BindingTarget::ChannelFader(i) => map_id(i).map(BindingTarget::ChannelFader),
                BindingTarget::ChannelPan(i) => map_id(i).map(BindingTarget::ChannelPan),
                BindingTarget::SendMute(i, j) => map_id(i).map(|id| BindingTarget::SendMute(id, j)),
                BindingTarget::SendLevel(i, j) => {
                    map_id(i).map(|id| BindingTarget::SendLevel(id, j))
                }
                BindingTarget::InsertBypass(i, j) => {
                    map_id(i).map(|id| BindingTarget::InsertBypass(id, j))
                }
                BindingTarget::InsertWet(i, j) => {
                    map_id(i).map(|id| BindingTarget::InsertWet(id, j))
                }
                other => Some(other),
            };
            if let Some(target) = next_target {
                binding.target = target;
                migrated.retain(|b| b.target != binding.target);
                migrated.push(binding);
            }
        }
        self.bindings = migrated;
        self.schema_version = BINDINGS_SCHEMA_VERSION;
        true
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let bytes = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        write_atomic(path, &bytes)
    }

    /// Replace any previous binding for `target` without leaving duplicates, preserving any configured cue.
    pub fn set_binding(&mut self, target: BindingTarget, trigger: BindingTrigger) {
        let cue = self
            .bindings
            .iter()
            .find(|b| b.target == target)
            .and_then(|b| b.cue.clone());
        self.bindings.retain(|b| b.target != target);
        self.bindings.push(Binding {
            target,
            trigger,
            cue,
        });
    }

    /// Update only the audio cue attached to an existing binding.
    pub fn set_binding_cue(&mut self, target: &BindingTarget, cue: Option<BindingCue>) -> bool {
        let Some(binding) = self.bindings.iter_mut().find(|b| &b.target == target) else {
            return false;
        };
        binding.cue = cue;
        true
    }

    pub fn remove_binding(&mut self, target: &BindingTarget) -> bool {
        let before = self.bindings.len();
        self.bindings.retain(|b| &b.target != target);
        self.bindings.len() != before
    }

    pub fn clear_all(&mut self) {
        self.bindings.clear();
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MidiEvent {
    pub device: String,
    /// 1-based MIDI channel (`1..=16`).
    pub channel: u8,
    pub kind: MidiKind,
    pub number: u8,
    pub value: u8,
}

/// Map a MIDI CC value (`0..=127`) linearly to `0.0..=1.0`.
pub fn midi_cc_to_unit(value: u8) -> f32 {
    (f32::from(value.min(127)) / 127.0).clamp(0.0, 1.0)
}

/// Map a MIDI CC value (`0..=127`) to pan `-1.0..=1.0` with a center detent at `64`.
pub fn midi_cc_to_pan(value: u8) -> f32 {
    let clamped = value.min(127);
    if clamped == 64 {
        return 0.0;
    }
    ((f32::from(clamped) / 127.0) * 2.0 - 1.0).clamp(-1.0, 1.0)
}

/// Map a MIDI CC value (`0..=127`) to insert wet mix `0.0..=1.0`.
pub fn midi_cc_to_wet(value: u8) -> f32 {
    midi_cc_to_unit(value)
}

/// Map a MIDI CC value (`0..=127`) to linear fader gain (`0.0..=2.0`, quadratic taper).
pub fn midi_cc_to_fader(value: u8) -> f32 {
    let u = midi_cc_to_unit(value);
    (u * u * 2.0).clamp(0.0, 2.0)
}

/// True when a MIDI Note/CC event should trigger a discrete toggle action.
pub fn midi_is_toggle_on(kind: MidiKind, value: u8) -> bool {
    match kind {
        MidiKind::Note => value > 0,
        MidiKind::Cc => value >= 64,
    }
}

/// Parse a WinMM short MIDI message (`dwParam1`) into `(channel 1..=16, kind, number, value)`.
pub fn parse_midi_short_msg(raw: u32) -> Option<(u8, MidiKind, u8, u8)> {
    let status = (raw & 0xFF) as u8;
    let data1 = ((raw >> 8) & 0x7F) as u8;
    let data2 = ((raw >> 16) & 0x7F) as u8;
    let channel = (status & 0x0F) + 1;
    match status & 0xF0 {
        0x90 if data2 > 0 => Some((channel, MidiKind::Note, data1, data2)),
        0xB0 => Some((channel, MidiKind::Cc, data1, data2)),
        _ => None,
    }
}

pub fn format_midi_label(channel: u8, kind: MidiKind, number: u8) -> String {
    match kind {
        MidiKind::Cc => format!("CC {number} · Ch {channel}"),
        MidiKind::Note => format!("Note {number} · Ch {channel}"),
    }
}

pub fn midi_trigger_matches(trigger: &BindingTrigger, event: &MidiEvent) -> bool {
    let BindingTrigger::Midi {
        device,
        channel,
        kind,
        number,
        ..
    } = trigger
    else {
        return false;
    };
    if *channel != event.channel || *kind != event.kind || *number != event.number {
        return false;
    }
    match device.as_deref() {
        None | Some("") => true,
        Some(name) => name == event.device,
    }
}

pub type HotkeyCallback = Arc<dyn Fn(BindingTarget) + Send + Sync + 'static>;
pub type MidiCallback = Arc<dyn Fn(MidiEvent) + Send + Sync + 'static>;

#[cfg(windows)]
mod win {
    use super::*;
    use std::{
        collections::HashMap,
        ffi::c_void,
        mem::size_of,
        ptr,
        sync::{Mutex, mpsc},
        thread::JoinHandle,
        time::Duration,
    };
    use windows_sys::Win32::{
        Media::{
            Audio::{
                CALLBACK_FUNCTION, HMIDIIN, MIDIINCAPSW, midiInClose, midiInGetDevCapsW,
                midiInGetNumDevs, midiInOpen, midiInStart, midiInStop,
            },
            MM_MIM_DATA, MMSYSERR_NOERROR,
        },
        System::Threading::GetCurrentThreadId,
        UI::{
            Input::KeyboardAndMouse::{
                MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, RegisterHotKey,
                UnregisterHotKey,
            },
            WindowsAndMessaging::{
                GetMessageW, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, WM_APP, WM_HOTKEY,
                WM_QUIT,
            },
        },
    };

    const WM_RELOAD_HOTKEYS: u32 = WM_APP + 1;
    const WM_STOP_HOTKEYS: u32 = WM_APP + 2;
    const ALLOWED_MODS: u32 = MOD_ALT | MOD_CONTROL | MOD_SHIFT | MOD_WIN;

    #[derive(Clone)]
    struct HotkeySpec {
        target: BindingTarget,
        modifiers: u32,
        vk_code: u32,
        label: String,
    }

    struct HotkeyState {
        specs: Vec<HotkeySpec>,
        ack: Option<mpsc::Sender<Vec<String>>>,
    }

    pub struct HotkeyManager {
        thread_id: u32,
        state: Arc<Mutex<HotkeyState>>,
        thread: Option<JoinHandle<()>>,
    }

    impl HotkeyManager {
        pub fn start(on_hotkey: HotkeyCallback) -> Self {
            let state = Arc::new(Mutex::new(HotkeyState {
                specs: Vec::new(),
                ack: None,
            }));
            let worker_state = Arc::clone(&state);
            let (ready_tx, ready_rx) = mpsc::sync_channel::<u32>(1);
            let thread = std::thread::Builder::new()
                .name("hotkey-loop".into())
                .spawn(move || {
                    let mut msg = MSG::default();
                    // Force message queue creation before exposing the thread ID.
                    // SAFETY: `msg` is valid writable storage and HWND is null for thread messages.
                    unsafe {
                        PeekMessageW(&mut msg, ptr::null_mut(), 0, 0, PM_NOREMOVE);
                    }
                    // SAFETY: Thread ID lookup has no preconditions.
                    let tid = unsafe { GetCurrentThreadId() };
                    let _ = ready_tx.send(tid);
                    let mut registered: HashMap<i32, BindingTarget> = HashMap::new();
                    loop {
                        // SAFETY: `msg` is valid writable storage; null HWND reads thread queue.
                        let ok = unsafe { GetMessageW(&mut msg, ptr::null_mut(), 0, 0) };
                        if ok <= 0 {
                            break;
                        }
                        match msg.message {
                            WM_HOTKEY => {
                                let id = msg.wParam as i32;
                                if let Some(target) = registered.get(&id).cloned() {
                                    on_hotkey(target);
                                }
                            }
                            WM_RELOAD_HOTKEYS => {
                                for id in registered.drain().map(|(id, _)| id) {
                                    // SAFETY: `id` was registered on this thread with null HWND.
                                    unsafe {
                                        UnregisterHotKey(ptr::null_mut(), id);
                                    }
                                }
                                let (specs, ack) = {
                                    let mut guard = worker_state
                                        .lock()
                                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                                    (guard.specs.clone(), guard.ack.take())
                                };
                                let mut conflicts = Vec::new();
                                let mut next_id = 1i32;
                                for spec in specs {
                                    let mods = (spec.modifiers & ALLOWED_MODS) | MOD_NOREPEAT;
                                    // SAFETY: Registers a thread-owned hotkey with null HWND.
                                    let res = unsafe {
                                        RegisterHotKey(ptr::null_mut(), next_id, mods, spec.vk_code)
                                    };
                                    if res == 0 {
                                        conflicts.push(format!(
                                            "Hotkey {} is unavailable or already in use",
                                            spec.label
                                        ));
                                    } else {
                                        registered.insert(next_id, spec.target);
                                    }
                                    next_id = next_id.saturating_add(1);
                                }
                                if let Some(tx) = ack {
                                    let _ = tx.send(conflicts);
                                }
                            }
                            WM_STOP_HOTKEYS | WM_QUIT => break,
                            _ => {}
                        }
                    }
                    for id in registered.keys() {
                        // SAFETY: Each `id` was registered on this thread with null HWND.
                        unsafe {
                            UnregisterHotKey(ptr::null_mut(), *id);
                        }
                    }
                })
                .ok();
            let thread_id = thread
                .as_ref()
                .and_then(|_| ready_rx.recv().ok())
                .unwrap_or(0);
            Self {
                thread_id,
                state,
                thread,
            }
        }

        /// Replace all registered global hotkeys and return any conflict descriptions.
        pub fn sync(&self, bindings: &[Binding]) -> Vec<String> {
            if self.thread_id == 0 {
                return Vec::new();
            }
            let specs: Vec<HotkeySpec> = bindings
                .iter()
                .filter_map(|b| match &b.trigger {
                    BindingTrigger::Hotkey {
                        modifiers,
                        vk_code,
                        label,
                    } => Some(HotkeySpec {
                        target: b.target.clone(),
                        modifiers: *modifiers,
                        vk_code: *vk_code,
                        label: label.clone(),
                    }),
                    BindingTrigger::Midi { .. } => None,
                })
                .collect();
            let (ack_tx, ack_rx) = mpsc::channel();
            {
                let mut guard = self
                    .state
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                guard.specs = specs;
                guard.ack = Some(ack_tx);
            }
            // SAFETY: Thread message queue exists before `thread_id` was published.
            let posted = unsafe { PostThreadMessageW(self.thread_id, WM_RELOAD_HOTKEYS, 0, 0) };
            if posted == 0 {
                return Vec::new();
            }
            ack_rx
                .recv_timeout(Duration::from_millis(500))
                .unwrap_or_default()
        }
    }

    impl Drop for HotkeyManager {
        fn drop(&mut self) {
            if self.thread_id != 0 {
                // SAFETY: Signals the hotkey message loop thread to unregister and exit.
                unsafe {
                    PostThreadMessageW(self.thread_id, WM_STOP_HOTKEYS, 0, 0);
                }
            }
            if let Some(handle) = self.thread.take() {
                let _ = handle.join();
            }
        }
    }

    struct MidiCallbackCtx {
        device: String,
        tx: mpsc::SyncSender<MidiEvent>,
    }

    struct OpenMidi {
        handle: HMIDIIN,
        ctx_ptr: *mut MidiCallbackCtx,
    }

    // SAFETY: WinMM input handles and leaked callback contexts are only stopped/closed/freed
    // sequentially on `MidiManager` under control-thread ownership.
    unsafe impl Send for OpenMidi {}

    impl Drop for OpenMidi {
        fn drop(&mut self) {
            // SAFETY: Stop and close before freeing `ctx_ptr` so WinMM cannot invoke the
            // callback with a dangling instance pointer.
            unsafe {
                midiInStop(self.handle);
                midiInClose(self.handle);
                if !self.ctx_ptr.is_null() {
                    drop(Box::from_raw(self.ctx_ptr));
                }
            }
        }
    }

    unsafe extern "system" fn midi_in_proc(
        _hmi: HMIDIIN,
        msg: u32,
        instance: usize,
        param1: usize,
        _param2: usize,
    ) {
        if msg != MM_MIM_DATA || instance == 0 {
            return;
        }
        let Some((channel, kind, number, value)) = parse_midi_short_msg(param1 as u32) else {
            return;
        };
        // SAFETY: `instance` points to a live `MidiCallbackCtx` freed only after `midiInClose`.
        let ctx = unsafe { &*(instance as *const MidiCallbackCtx) };
        let _ = ctx.tx.try_send(MidiEvent {
            device: ctx.device.clone(),
            channel,
            kind,
            number,
            value,
        });
    }

    fn utf16_cstr(buf: &[u16]) -> String {
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..end])
    }

    pub fn list_midi_inputs() -> Vec<String> {
        // SAFETY: `midiInGetNumDevs` takes no parameters.
        let count = unsafe { midiInGetNumDevs() };
        let mut names = Vec::with_capacity(count as usize);
        for id in 0..count {
            let mut caps = MIDIINCAPSW::default();
            // SAFETY: `caps` is valid writable storage of size `size_of::<MIDIINCAPSW>()`.
            let res = unsafe {
                midiInGetDevCapsW(id as usize, &mut caps, size_of::<MIDIINCAPSW>() as u32)
            };
            if res == MMSYSERR_NOERROR {
                let pname = caps.szPname;
                let name = utf16_cstr(&pname);
                if !name.is_empty() {
                    names.push(name);
                }
            }
        }
        names
    }

    pub struct MidiManager {
        tx: mpsc::SyncSender<MidiEvent>,
        streams: Vec<OpenMidi>,
    }

    impl MidiManager {
        pub fn start(on_midi: MidiCallback) -> Self {
            let (tx, rx) = mpsc::sync_channel::<MidiEvent>(256);
            let _ = std::thread::Builder::new()
                .name("midi-dispatch".into())
                .spawn(move || {
                    while let Ok(event) = rx.recv() {
                        on_midi(event);
                    }
                });
            Self {
                tx,
                streams: Vec::new(),
            }
        }

        /// Reopen MIDI inputs according to `selected` (`None` = all, `Some("")` = none).
        pub fn configure(&mut self, selected: Option<&str>) {
            self.streams.clear();
            if selected == Some("") {
                return;
            }
            // SAFETY: `midiInGetNumDevs` takes no parameters.
            let count = unsafe { midiInGetNumDevs() };
            for id in 0..count {
                let mut caps = MIDIINCAPSW::default();
                // SAFETY: `caps` is valid writable storage of size `size_of::<MIDIINCAPSW>()`.
                let res = unsafe {
                    midiInGetDevCapsW(id as usize, &mut caps, size_of::<MIDIINCAPSW>() as u32)
                };
                if res != MMSYSERR_NOERROR {
                    continue;
                }
                let pname = caps.szPname;
                let name = utf16_cstr(&pname);
                if let Some(target) = selected
                    && name != target
                {
                    continue;
                }
                let ctx_ptr = Box::into_raw(Box::new(MidiCallbackCtx {
                    device: name,
                    tx: self.tx.clone(),
                }));
                let mut handle: HMIDIIN = ptr::null_mut();
                let callback_addr = midi_in_proc as *const c_void as usize;
                // SAFETY: `handle` is writable, `callback_addr` matches WinMM's callback ABI,
                // and `ctx_ptr` outlives `handle` via `OpenMidi::drop`.
                let open_res = unsafe {
                    midiInOpen(
                        &mut handle,
                        id,
                        callback_addr,
                        ctx_ptr as usize,
                        CALLBACK_FUNCTION,
                    )
                };
                if open_res != MMSYSERR_NOERROR || handle.is_null() {
                    // SAFETY: `midiInOpen` failed so WinMM will never invoke the callback.
                    unsafe {
                        drop(Box::from_raw(ctx_ptr));
                    }
                    continue;
                }
                // SAFETY: `handle` was successfully opened above.
                let start_res = unsafe { midiInStart(handle) };
                if start_res != MMSYSERR_NOERROR {
                    // SAFETY: Close before freeing `ctx_ptr`.
                    unsafe {
                        midiInClose(handle);
                        drop(Box::from_raw(ctx_ptr));
                    }
                    continue;
                }
                self.streams.push(OpenMidi { handle, ctx_ptr });
            }
        }
    }
}

#[cfg(not(windows))]
mod win {
    use super::*;

    pub struct HotkeyManager;

    impl HotkeyManager {
        pub fn start(_on_hotkey: HotkeyCallback) -> Self {
            Self
        }

        pub fn sync(&self, _bindings: &[Binding]) -> Vec<String> {
            Vec::new()
        }
    }

    pub fn list_midi_inputs() -> Vec<String> {
        Vec::new()
    }

    pub struct MidiManager;

    impl MidiManager {
        pub fn start(_on_midi: MidiCallback) -> Self {
            Self
        }

        pub fn configure(&mut self, _selected: Option<&str>) {}
    }
}

pub use win::{HotkeyManager, MidiManager, list_midi_inputs};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bindings_json_round_trip_replace_remove_and_fallback() {
        let dir = std::env::temp_dir().join(format!("astral-bindings-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("bindings.json");

        // Missing file falls back to empty default store.
        assert_eq!(BindingsStore::load(&path), BindingsStore::default());

        let mut store = BindingsStore {
            schema_version: BINDINGS_SCHEMA_VERSION,
            midi_input: Some("Launchkey".into()),
            bindings: Vec::new(),
        };
        let target = BindingTarget::ChannelMute(1);
        let hotkey = BindingTrigger::Hotkey {
            modifiers: 0x0003,
            vk_code: 0x4D,
            label: "Ctrl+Alt+M".into(),
        };
        let midi = BindingTrigger::Midi {
            device: Some("Launchkey".into()),
            channel: 1,
            kind: MidiKind::Note,
            number: 36,
            label: "Note 36 · Ch 1".into(),
        };
        store.set_binding(target.clone(), hotkey);
        // Re-binding the same target replaces cleanly without leaving duplicates.
        store.set_binding(target.clone(), midi.clone());
        assert_eq!(store.bindings.len(), 1);
        assert_eq!(store.bindings[0].trigger, midi);

        store.set_binding(
            BindingTarget::LoadScene("Streaming".into()),
            BindingTrigger::Hotkey {
                modifiers: 0x0002,
                vk_code: 0x70,
                label: "Ctrl+F1".into(),
            },
        );
        store.save(&path).unwrap();
        assert_eq!(BindingsStore::load(&path), store);

        assert!(store.remove_binding(&target));
        assert!(!store.remove_binding(&target));
        assert_eq!(store.bindings.len(), 1);
        store.clear_all();
        assert!(store.bindings.is_empty());

        // Legacy/corrupt JSON falls back cleanly without panicking.
        std::fs::write(&path, b"{broken").unwrap();
        assert_eq!(BindingsStore::load(&path), BindingsStore::default());
        std::fs::write(&path, b"{}").unwrap();
        assert_eq!(BindingsStore::load(&path), BindingsStore::default());

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn legacy_index_bindings_migrate_to_stable_channel_ids() {
        use crate::console::initial;
        let dir = std::env::temp_dir().join(format!("astral-bindings-mig-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("bindings.json");

        // Legacy v1 JSON (no schema_version): index 0 -> id 1 (Input), index 2 -> id 3 (Master),
        // index 9 -> dropped (out of range).
        let legacy = serde_json::json!({
            "midi_input": null,
            "bindings": [
                {
                    "target": { "ChannelMute": 0 },
                    "trigger": { "Hotkey": { "modifiers": 2, "vk_code": 77, "label": "Ctrl+M" } }
                },
                {
                    "target": { "SendLevel": [0, 0] },
                    "trigger": { "Midi": { "device": null, "channel": 1, "kind": "Cc", "number": 7, "label": "CC 7 · Ch 1" } }
                },
                {
                    "target": { "InsertBypass": [2, 1] },
                    "trigger": { "Hotkey": { "modifiers": 2, "vk_code": 66, "label": "Ctrl+B" } }
                },
                {
                    "target": { "ChannelMute": 9 },
                    "trigger": { "Hotkey": { "modifiers": 2, "vk_code": 88, "label": "Ctrl+X" } }
                },
                {
                    "target": "ToggleMonitor",
                    "trigger": { "Hotkey": { "modifiers": 3, "vk_code": 77, "label": "Ctrl+Alt+M" } }
                }
            ]
        });
        std::fs::write(&path, serde_json::to_vec_pretty(&legacy).unwrap()).unwrap();

        let mut store = BindingsStore::load(&path);
        assert_eq!(store.schema_version, 1);
        let session = initial();
        assert!(store.migrate_to_channel_ids(&session.channels));
        assert_eq!(store.schema_version, BINDINGS_SCHEMA_VERSION);
        // Re-running migration on v2 is a no-op.
        assert!(!store.migrate_to_channel_ids(&session.channels));
        let targets: Vec<_> = store.bindings.iter().map(|b| &b.target).collect();
        assert_eq!(
            targets,
            vec![
                &BindingTarget::ChannelMute(1),
                &BindingTarget::SendLevel(1, 0),
                &BindingTarget::InsertBypass(3, 1),
                &BindingTarget::ToggleMonitor,
            ]
        );
        store.save(&path).unwrap();
        let reloaded = BindingsStore::load(&path);
        assert_eq!(reloaded.schema_version, BINDINGS_SCHEMA_VERSION);
        assert_eq!(reloaded, store);

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn midi_mapping_curves_parse_and_thresholds() {
        assert_eq!(midi_cc_to_wet(0), 0.0);
        assert_eq!(midi_cc_to_wet(127), 1.0);
        assert!((midi_cc_to_wet(64) - 64.0 / 127.0).abs() < 1e-6);

        assert_eq!(midi_cc_to_pan(0), -1.0);
        assert_eq!(midi_cc_to_pan(64), 0.0);
        assert_eq!(midi_cc_to_pan(127), 1.0);

        assert_eq!(midi_cc_to_fader(0), 0.0);
        assert_eq!(midi_cc_to_fader(127), 2.0);
        assert!(midi_cc_to_fader(64) > 0.0 && midi_cc_to_fader(64) < midi_cc_to_fader(100));

        assert!(!midi_is_toggle_on(MidiKind::Note, 0));
        assert!(midi_is_toggle_on(MidiKind::Note, 1));
        assert!(!midi_is_toggle_on(MidiKind::Cc, 63));
        assert!(midi_is_toggle_on(MidiKind::Cc, 64));

        // Note On ch 1 note 60 vel 100.
        assert_eq!(
            parse_midi_short_msg(0x0064_3C90),
            Some((1, MidiKind::Note, 60, 100))
        );
        // Note On with velocity 0 is treated as Note Off and ignored.
        assert_eq!(parse_midi_short_msg(0x0000_3C90), None);
        // CC ch 3 controller 7 value 127.
        assert_eq!(
            parse_midi_short_msg(0x007F_07B2),
            Some((3, MidiKind::Cc, 7, 127))
        );
        // Non Note/CC status ignored.
        assert_eq!(parse_midi_short_msg(0x0040_00E0), None);
        assert_eq!(format_midi_label(3, MidiKind::Cc, 7), "CC 7 · Ch 3");
    }
}
