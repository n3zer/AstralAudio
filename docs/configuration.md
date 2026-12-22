# Configuration Reference

All persistent JSON files are UTF-8 written atomically via same-directory temp files, `sync_all()`, and `fs::rename()` (`SessionPreset::save`, `ChainPreset::save`, and `Settings::save` share `write_atomic` in `crates/astral-plugin-host/src/scan.rs` using `create_new` + PID/timestamp/sequence temp names with cleanup on failure).

## File Locations on Disk

Base config directory (`Settings::config_dir()` in [crates/astral-plugin-host/src/scan.rs](../crates/astral-plugin-host/src/scan.rs)):

- **Windows**: `%APPDATA%\AstralAudio\` (typically `C:\Users\<User>\AppData\Roaming\AstralAudio\`)
- **Non-Windows**: `$XDG_CONFIG_HOME/AstralAudio/` or `$HOME/.config/AstralAudio/`

| File / Directory | Purpose | Written by | Missing / corrupt fallback |
| --- | --- | --- | --- |
| `app_state.json` | Global runtime preferences (`sandbox_vst3`, `monitor_enabled`, `start_engine_on_launch`, `audio_backend`, `asio_device`, `cues_enabled`, `cue_volume_db`) | `AppState::save` (atomic) | Falls back to defaults (`false`, `true`, `true`, `"wasapi"`, `null`, `true`, `-18.0`) on missing, corrupt, or unreadable file. Missing optional fields default independently. |
| `settings.json` | Plugin search paths, safety limiter, active scene, autostart mirror | `Settings::save` (atomic temp-file + `sync_all` + rename) | Missing → `Settings::default()`. Missing `plugin_search_paths` defaults to `[]`. Corrupt/invalid JSON logs a warning to `stderr` and falls back to `Settings::default()`. |
| `last_session.json` | Auto-saved mixer session (debounced `600 ms`, flushed on exit/scene load/editor close) | `write_atomic` via `encode_session_without_auto_cables` | Missing or corrupt/invalid → falls back to `initial()` default session (`Input`, `Bus 1`, `Master`) with stderr log. |
| `scenes/<Name>.json` | Named mixer scenes shown in the **Scenes** sidebar tab and tray menu | `scenes::save_scene` (atomic) | Invalid/corrupt scene returns an error when loaded; missing active scene clears `settings.active_scene` at startup. |
| `active_app_routes.json` | Strictly transient crash-recovery journal for active `AppPool` app-to-cable routes (`[{ pid, exe_path, cable_id }]`) | `app_pool::write_routes` (atomic `json.tmp` + `sync_all` + rename; deleted when empty) | Recovered on startup after acquiring `Local\AstralAudio_SingleInstance` (resets recorded PIDs & live `exe_path` matches, then clears). Corrupt JSON is logged and discarded without blocking startup or resetting endpoints. |
| `bindings.json` | Selected MIDI input device, global hotkeys, and MIDI CC/Note bindings | `BindingsStore::save` (atomic) | Missing or corrupt JSON → falls back to `BindingsStore::default()` (`midi_input: null`, `bindings: []`). |
| User-chosen `*.astral` / `*.json` | Manually exported sessions or per-strip FX chains (Load/Save buttons or drag-and-drop) | `Action::Save` / `ChainPreset::save` | Validation failure returns an error and leaves the active session untouched. |
| Registry: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` value `AstralAudio` | Windows startup launch entry (`"<exe>" --minimized`) | [autostart.rs](../crates/astral-app/src/autostart.rs) | Live registry value is the source of truth reported to the UI (overrides `settings.json`'s `start_with_windows` display). |

A sample 3-cable loopback test session is checked into the repo at [crates/astral-app/scenes/test-3-cables.json](../crates/astral-app/scenes/test-3-cables.json).

---

## `app_state.json`

Defined in `AppState` ([crates/astral-app/src/mixer.rs](../crates/astral-app/src/mixer.rs)).

| Field | Type | Default | Description |
| --- | --- | --- | --- |
| `sandbox_vst3` | `bool` | `false` | **Settings → Sandbox VST3 (experimental)**. Runs newly loaded VST3 inserts in separate `astral-vst-host.exe` worker processes (must sit beside `astral-app.exe`). Does not affect CLAP or already-loaded in-process inserts. |
| `monitor_enabled` | `bool` | `true` | Global **Monitor** toggle. When `false`, shadow physical outputs with `follow_monitor: true` are muted. Virtual cables and `Independent` outputs stay live. |
| `start_engine_on_launch` | `bool` | `true` | Automatically start the audio engine and virtual cables when `astral-app` launches (even when `monitor_enabled` is `false`). |
| `audio_backend` | `"wasapi" \| "asio"` | `"wasapi"` | Active audio backend. Switching to `"asio"` falls back cleanly to `"wasapi"` if the build omits `--features asio` or opening the driver fails. |
| `asio_device` | `string \| null` | `null` | Last selected ASIO driver name. Preserved when temporarily switching to `"wasapi"` so switching back to `"asio"` restores it automatically. |
| `cues_enabled` | `bool` | `true` | Global toggle for monitor-only keybind audio cues. |
| `cue_volume_db` | `f32` | `-18.0` | Master cue gain in dB (clamped to `-60.0..=6.0`; UI slider `-48..0 dB`). |

### Example

```json
{
  "sandbox_vst3": false,
  "monitor_enabled": true,
  "start_engine_on_launch": true,
  "audio_backend": "wasapi",
  "asio_device": null,
  "cues_enabled": true,
  "cue_volume_db": -18.0
}
```

Fallback: missing `sandbox_vst3` defaults to `false`, missing `monitor_enabled` / `start_engine_on_launch` / `cues_enabled` default to `true`, missing `audio_backend` defaults to `"wasapi"`, missing `asio_device` defaults to `null`, missing `cue_volume_db` defaults to `-18.0`, and corrupt JSON falls back to `AppState::default()`.

---

## `settings.json`

Defined in `Settings` ([crates/astral-plugin-host/src/scan.rs](../crates/astral-plugin-host/src/scan.rs)).

| Field | Type | Default | Required? | Description |
| --- | --- | --- | --- | --- |
| `plugin_search_paths` | `string[]` | `[]` | No (`#[serde(default)]`) | Extra directories to scan in addition to system defaults (`%COMMONPROGRAMFILES%\{CLAP,VST3}` and `%LOCALAPPDATA%\Programs\Common\{VST3,CLAP}`). Only additions are persisted. |
| `start_with_windows` | `bool` | `false` | No | Mirror written when toggling **Launch on Windows startup**. At runtime, `snapshot().start_with_windows` reads the live Windows `HKCU\...\Run` registry value instead. |
| `safety_limiter` | `bool` | `true` | No | Enables the `-0.3 dBFS` soft-knee limiter and NaN/Inf zeroing on all `Output` buses. |
| `active_scene` | `string \| null` | `null` (omitted when `null`) | No | Display name of the currently active scene under `scenes/`. Cleared on startup if the file no longer exists, on full session file load (`Action::File`), or when deleting the active scene. |

### Example

```json
{
  "plugin_search_paths": [
    "D:\\Audio\\VST3",
    "D:\\Audio\\CLAP"
  ],
  "start_with_windows": false,
  "safety_limiter": true,
  "active_scene": "Streaming"
}
```

> [!NOTE]
> `Settings::read()` falls back to `Settings::default()` on missing files, and logs a warning to `stderr` (`Failed to load settings (...): <err>; using defaults`) before falling back on corrupt/invalid JSON. `Settings::save()` writes atomically via a unique temp file (`tmp.<pid>.<stamp>.<seq>`), `sync_all()`, and `fs::rename()`.

---

## Session and Scene Files (`last_session.json`, `scenes/*.json`, `*.astral`)

Sessions and scenes share the same schema: `SessionPreset` ([crates/astral-plugin-host/src/preset.rs](../crates/astral-plugin-host/src/preset.rs)) extended inline on each channel entry with `Device` fields ([crates/astral-app/src/console.rs](../crates/astral-app/src/console.rs)).

`Action::File` accepts `.json` or `.astral` (case-insensitive). Scene filenames under `scenes/` are `<name>.json` after sanitization ([crates/astral-app/src/scenes.rs](../crates/astral-app/src/scenes.rs)):
- Trims whitespace; rejects empty names, `/`, `\`, `..`, `.`, reserved Windows device names (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, checked on the stem before `.`), and names longer than `120` characters.
- Strips `<`, `>`, `:`, `"`, `|`, `?`, `*`, and control characters, then trims trailing `.` and spaces.

### Top-Level Fields

| Field | Type | Default / Constraint | Description |
| --- | --- | --- | --- |
| `schema_version` | `u32` | Must be `1` | Rejected with `PresetError::Version` if any value other than `1`. |
| `channels` | `ChannelPreset[]` | Required | Strips stored in visual display order (left to right). Routing references stable `id` values, not array position. |

### `channels[]` Fields

| Field | Type | Default / Fallback | Description |
| --- | --- | --- | --- |
| `id` | `u32` | Required (unique) | Stable numeric channel ID. Duplicate IDs fail routing validation. |
| `name` | `string` | Required | Display name shown on the strip header. |
| `role` | `"Input" \| "Group" \| "Output"` | Required | Channel role. UI displays `Group` as `BUS`. |
| `device_label` | `string` | Required | Human-readable label (`"Default input"`, `"Default output"`, `"None"`, `""`, or device name). |
| `input_device` | `string \| null` | `null` | For `Input`: `null` = Windows default, `""` = silent/none, `"__default__"` = default, or exact device name. For `Group`: `null` or `""` = pure summing bus (no direct capture), `"__default__"` = default, or device name. Ignored on `Output`. |
| `output_device` | `string \| null` | `null` | For `Output`: `null` or `"__default__"` = Windows default (saved as `null` when changed via UI), `""` = silent (no hardware sink; virtual cable still works), or exact device name. Ignored on `Input`/`Group`. |
| `color` | `string \| null` | `null` (omitted when `null`) | Optional studio accent hex color. Allowed palette (case-insensitive, normalized uppercase on load; unknown values fall back to `null`): `#4A7BA7` (Steel Blue), `#4E8A6E` (Sage), `#B0833E` (Amber), `#A85458` (Rose), `#7B66A3` (Violet), `#6E7B85` (Slate), `#3F878C` (Teal). |
| `gain` | `f32` | Required (`1.0` for new) | Linear channel gain. UI clamps edits to `0.0..=2.0` (`−∞` to `+6.02 dB`). |
| `mute` | `bool` | Required (`false`) | Channel mute state. |
| `solo` | `bool` | `false` | Channel solo state (UI hides solo on `Output` strips; engine ignores solo on `Output` for audibility). |
| `fx_bypass` | `bool` | `false` | Bypasses the entire channel FX chain while preserving each slot's individual `bypass` state. |
| `pan` | `f32` | `0.0` | Stereo pan in `-1.0..=1.0`. Non-finite values deserialize to `0.0`; out-of-range values clamp. |
| `signal_mode` | `"Stereo" \| "Left" \| "Right" \| "Mono"` | `"Stereo"` | Applied before inserts: `Left` copies L→R, `Right` copies R→L, `Mono` averages `(L+R)*0.5`. |
| `pinned_right` | `bool` | `role == "Output"` | Pins the strip into the right-hand pinned zone when missing in legacy presets. |
| `sends` | `SendPreset[]` | Required (`[]`) | Outgoing sends from this channel. Duplicate destinations or feedback cycles are rejected. |
| `chain` | `ChainPreset` | Required | Ordered insert FX slots on this channel. |
| `expose_as_virtual_device` | `bool` | `false` (`Device` default) | Enables the manual virtual cable binding on this channel. |
| `virtual_cable_id` | `u8 \| null` | `null` (`Device` default) | Zero-based cable index (`0..=7`, displayed as `Cable 1`–`Cable 8` in UI). Older sessions without an ID stay unassigned. |
| `virtual_device_name` | `string \| null` | `null` (`Device` default) | Local mixer alias for the cable binding. Does **not** rename Windows audio endpoints. |
| `follow_monitor` | `bool` | `true` (`Device` default) | `Output` channels only: when `true`, turning global **Monitor** off mutes this channel's physical shadow output; when `false` (**Independent**), physical audio stays unmuted. Preserved when editing virtual cable fields. |

### `sends[]` Fields (`SendPreset`)

| Field | Type | Default / Constraint | Description |
| --- | --- | --- | --- |
| `destination` | `u32` | Required | Stable `id` of target channel. Must exist and not duplicate another send from the same source or form a cycle. |
| `gain` | `f32` | Required (`1.0` for new) | Linear send gain (`0.0..=2.0` via UI). |
| `mute` | `bool` | Required (`false`) | Send mute state. |
| `tap` | `"Pre" \| "Post"` | Required (`"Post"` for new) | `Pre` taps after inserts and before channel gain/mute; `Post` taps after fader/mute/pan (and after safety limiter on `Output`). |

### `chain` (`ChainPreset`) and `slots[]` (`PresetSlot`)

Standalone FX chain files (saved from a strip's rack save button or `--save-chain`) contain only a `ChainPreset` object.

| Field | Type | Constraint / Default | Description |
| --- | --- | --- | --- |
| `schema_version` | `u32` | Must be `1` | Rejected if not `1`. |
| `slots` | `PresetSlot[]` | Required (`[]`) | Ordered insert slots. |

Each `PresetSlot`:

| Field | Type | Constraint | Description |
| --- | --- | --- | --- |
| `format` | `"clap" \| "vst3"` | Must match `path` extension | Case-insensitive extension check via `PluginFormat::from_path`. |
| `name` | `string` | Required | Plugin display name (used as fallback during resolution after `id`). |
| `id` | `string` | Must be non-empty | CLAP plugin ID or VST3 uppercase 32-hex class UID. |
| `path` | `string` | Required | Path to `.clap` file or `.vst3` bundle/binary. |
| `bypass` | `bool` | Required | Individual slot bypass flag. |
| `wet_dry` | `f32` | Must be in `0.0..=1.0` | Dry/wet mix (`0.0` = dry, `1.0` = wet). |
| `state` | `string \| null` (base64) | **CLAP only** (omitted if `None`) | Opaque base64-encoded CLAP state blob. Must be absent/`null` for VST3. |
| `component_state` | `string \| null` (base64) | **VST3 only** (omitted if `None`) | Opaque base64-encoded VST3 `IComponent` state blob. Must be absent/`null` for CLAP. |
| `controller_state` | `string \| null` (base64) | **VST3 only** (omitted if `None`) | Optional base64-encoded VST3 `IEditController` state blob (separate controllers). Requires `component_state` to be present. |
| `sidechain_source` | `u32 \| null` | Optional (omitted if `None`; defaults to `null` on load) | Extended by `astral-app` (`console.rs`, not `astral-plugin-host::PresetSlot`): stable channel `id` feeding this insert's auxiliary sidechain input (VST3 `kAux` or CLAP `aux`) post-fader. Backward-compatible with older presets that omit it; dropped on load if the referenced channel ID does not exist. |
| `slot_id` | `u32 \| null` | Optional (omitted if `None`; assigned automatically on load/insert) | Extended by `astral-app` (`console.rs`, `InsertSettings`, not `astral-plugin-host::PresetSlot`): persistent unique `u32` identifier for this insert slot so `bindings.json` v3 insert targets remain attached across slot reorder, insertion, and deletion. |

### How Transient App-Routing State Is Excluded

Per-app bindings (`AppPool`: `pid`, `name`, `exe_path`, auto-assigned `cable_id`) are **runtime-only** and are never written to session or scene JSON files:

- `Action::AppSource` does not trigger autosave (`marks_dirty = false`).
- Whenever `last_session.json`, a named scene (`save_scene`), or a manual session save (`Action::Save(_, None)`) is written, `Console::encode_session_without_auto_cables()` ([crates/astral-app/src/mixer.rs](../crates/astral-app/src/mixer.rs)) overwrites these three fields on any channel currently managed by `AppPool`:
  - `expose_as_virtual_device`: `false`
  - `virtual_cable_id`: `null`
  - `virtual_device_name`: `null`
- Manual virtual cable bindings (channels **not** in `AppPool`) and `follow_monitor` flags are persisted normally.
- On clean exit, `release_all_apps()` resets Windows endpoint overrides and removes those channel entries from `audio.devices` before `flush_session()` writes `last_session.json`.

### Copyable Example Session (Mic + Virtual Mic + Independent Headphones)

```json
{
  "schema_version": 1,
  "channels": [
    {
      "id": 1,
      "name": "Mic",
      "role": "Input",
      "device_label": "Default input",
      "input_device": null,
      "output_device": null,
      "color": "#4A7BA7",
      "gain": 1.0,
      "mute": false,
      "solo": false,
      "fx_bypass": false,
      "pan": 0.0,
      "signal_mode": "Mono",
      "pinned_right": false,
      "expose_as_virtual_device": false,
      "virtual_cable_id": null,
      "virtual_device_name": null,
      "follow_monitor": true,
      "sends": [
        { "destination": 2, "gain": 1.0, "mute": false, "tap": "Post" }
      ],
      "chain": { "schema_version": 1, "slots": [] }
    },
    {
      "id": 2,
      "name": "Discord Mic",
      "role": "Output",
      "device_label": "None",
      "input_device": null,
      "output_device": "",
      "color": "#4E8A6E",
      "gain": 1.0,
      "mute": false,
      "solo": false,
      "fx_bypass": false,
      "pan": 0.0,
      "signal_mode": "Stereo",
      "pinned_right": true,
      "expose_as_virtual_device": true,
      "virtual_cable_id": 0,
      "virtual_device_name": "Discord Mic",
      "follow_monitor": true,
      "sends": [],
      "chain": { "schema_version": 1, "slots": [] }
    },
    {
      "id": 3,
      "name": "Headphones",
      "role": "Output",
      "device_label": "Default output",
      "input_device": null,
      "output_device": null,
      "color": "#7B66A3",
      "gain": 1.0,
      "mute": false,
      "solo": false,
      "fx_bypass": false,
      "pan": 0.0,
      "signal_mode": "Stereo",
      "pinned_right": true,
      "expose_as_virtual_device": false,
      "virtual_cable_id": null,
      "virtual_device_name": null,
      "follow_monitor": false,
      "sends": [],
      "chain": { "schema_version": 1, "slots": [] }
    }
  ]
}
```

### Copyable Example Standalone FX Chain

```json
{
  "schema_version": 1,
  "slots": []
}
```

(When populated, slots follow the `PresetSlot` schema above. Keep state blobs untouched when hand-editing, or remove the `state` / `component_state` / `controller_state` fields to reset a plugin to defaults.)

---

## `bindings.json`

Defined in `BindingsStore` ([crates/astral-app/src/bindings.rs](../crates/astral-app/src/bindings.rs)).

| Field | Type | Default | Description |
| --- | --- | --- | --- |
| `schema_version` | `u32` | `3` (new/empty); older files without it deserialize as v1 | Version `3` stores stable `u32` IDs for channel, send, and insert targets (`channel_id`, `dest_channel_id`, and `slot_id`). Legacy v1 and v2 files are upgraded automatically on load via `BindingsStore::migrate_to_stable_ids(&session.channels, &audio.slot_ids)` and re-saved as v3, preserving `cue` fields verbatim, logging warnings on `stderr` for dangling/out-of-range legacy indices, and deduplicating colliding targets. |
| `midi_input` | `string \| null` | `null` | `null` opens all available WinMM MIDI input devices; `""` disables MIDI input; any other string opens only the exact matching device name. |
| `bindings` | `Binding[]` | `[]` | List of `{ target, trigger, cue? }` mappings. Only one trigger per target is kept when saved via the UI. |

### `target` (`BindingTarget`, externally tagged serde enum)

> [!NOTE]
> All channel, send, and insert targets store stable `u32` IDs rather than visual array indices, so reordering, inserting, or deleting channels, sends, or FX slots does not shift bindings. Deleted/missing channels or slots resolve safely to `None` (no-op) and display as `Missing ch #<id>` / `Missing FX #<slot_id>` in the UI.

- `"ToggleMonitor"`
- `"ToggleSafetyLimiter"`
- `{ "LoadScene": "<scene name>" }`
- `{ "ChannelMute": <channel_id> }`
- `{ "ChannelSolo": <channel_id> }` (ignored on `Output` channels)
- `{ "ChannelFxBypass": <channel_id> }`
- `{ "ChannelFader": <channel_id> }` (MIDI CC only: quadratic taper `(v / 127)^2 * 2.0`)
- `{ "ChannelPan": <channel_id> }` (MIDI CC only: `-1.0..=1.0`, center detent `0.0` at `64`)
- `{ "SendMute": [<channel_id>, <dest_channel_id>] }`
- `{ "SendLevel": [<channel_id>, <dest_channel_id>] }` (MIDI CC only)
- `{ "InsertBypass": [<channel_id>, <slot_id>] }`
- `{ "InsertWet": [<channel_id>, <slot_id>] }` (MIDI CC only: linear `v / 127`)

### `trigger` (`BindingTrigger`)

- **Hotkey**: `{ "Hotkey": { "modifiers": <u32>, "vk_code": <u32>, "label": "<string>" } }`
  - Windows modifier bits: `Alt = 1`, `Ctrl = 2`, `Shift = 4`, `Win = 8`. Registered with `MOD_NOREPEAT`.
- **MIDI**: `{ "Midi": { "device": <string|null>, "channel": <1..=16>, "kind": "Note" | "Cc", "number": <0..=127>, "label": "<string>" } }`
  - `device: null` or `""` matches any open MIDI input.
  - Note On with velocity `0` is ignored as Note Off.
  - Discrete toggle targets fire on Note `value > 0` or CC `value >= 64`.

### `cue` (optional `BindingCue`, omitted when `null`)

- Built-in synthesized cues: `{ "BuiltIn": "mute_on" }`, `{ "BuiltIn": "mute_off" }`, `{ "BuiltIn": "toggle" }`
- Custom `.wav` cue (max `16 MiB` / `5 s`, mono or stereo PCM or float32): `{ "Custom": "C:\\path\\to\\cue.wav" }`
- On mute/toggle bindings, choosing `"mute_on"` automatically pairs with `"mute_off"` when unmuting or toggling off (`resolve_effective_cue`).
- Older `bindings.json` entries without `cue` deserialize safely as `None`.

### Example

```json
{
  "schema_version": 3,
  "midi_input": null,
  "bindings": [
    {
      "target": "ToggleMonitor",
      "trigger": {
        "Hotkey": {
          "modifiers": 3,
          "vk_code": 77,
          "label": "Ctrl+Alt+M"
        }
      },
      "cue": {
        "BuiltIn": "mute_on"
      }
    },
    {
      "target": { "ChannelFader": 1 },
      "trigger": {
        "Midi": {
          "device": null,
          "channel": 1,
          "kind": "Cc",
          "number": 7,
          "label": "CC 7 · Ch 1"
        }
      }
    }
  ]
}
```
