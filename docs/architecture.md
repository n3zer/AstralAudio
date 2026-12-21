# Architecture

This document describes how AstralAudio works based strictly on the current repository source.

## Workspace Layout

Dependency direction flows strictly downward (`astral-engine` has no dependency on OS audio I/O, plugin formats, or UI frameworks):

```text
astral-app  ──►  astral-io        ──►  astral-engine
     │      ──►  astral-plugin-host ──► astral-engine
     └──────►  astral-engine

driver/sysvad (kernel driver: AstralAudioVad) ◄── Global\AstralAudio_Shm_v2 ──► astral-io
driver/shared/astral_shm.h (C ABI header mirrored by crates/astral-io/src/shm.rs & shm/v2.rs)
```

| Path | Role | Key dependencies |
| --- | --- | --- |
| [crates/astral-engine](../crates/astral-engine/Cargo.toml) | Pure real-time DSP graph: `AudioPlugin` trait, `FxSlot`/`SlotControls`, `FxChain`, `DelayLine` (PDC), `StereoResampler`, lock-free `ChainControl`/`Handoff`, `MixerGraph`/`MixerControl`, `Plan` compiler, `safety_limit`. | `arc-swap`, `rtrb`, `thiserror` |
| [crates/astral-io](../crates/astral-io/Cargo.toml) | Hardware audio I/O (`cpal`), `LiveStream` multi-device scheduler, lock-free `CableRoutes`/`PlaybackPool`, SHM ABI v1/v2 clients and mock server, callback RDTSC diagnostics, and Windows per-app audio session enumeration & endpoint override (`apps.rs`). | `astral-engine`, `cpal`, `rtrb`, `thiserror`, `windows-sys` (Windows) |
| [crates/astral-plugin-host](../crates/astral-plugin-host/Cargo.toml) | Native VST3 (`vst3` `0.3.0`) and CLAP (`clack-host`/`clack-extensions` `0.2.0`, `clap-sys` `0.5.0`) plugin loaders, folder scanner (`scan.rs`), `Settings` persistence, preset serialization (`preset.rs`), and Win32 native editor window hosting (`window.rs`, `vst3/editor.rs`, `clap/editor.rs`). | `astral-engine`, `rtrb`, `vst3`, `clack-host`, `clack-extensions`, `clap-sys`, `libloading`, `serde`, `serde_json`, `base64`, `thiserror`, `windows-sys` (Windows) |
| [crates/astral-app](../crates/astral-app/Cargo.toml) | Desktop application and CLI host: Tauri v2 shell, tray lifecycle, `Console` state/actions (`mixer.rs`), `Audio` session/shadow-bus bridge (`console.rs`), `AppPool` automatic cable pooling (`app_pool.rs`), scene management (`scenes.rs`), global hotkeys & WinMM MIDI (`bindings.rs`), Windows startup Run key (`autostart.rs`), and offline/editor CLI (`main.rs`, `chain.rs`). | `astral-engine`, `astral-io`, `astral-plugin-host`, `tauri`, `ctrlc`, `serde`, `serde_json`, `rfd`, `windows-sys` (Windows) |
| [crates/astral-app/ui](../crates/astral-app/ui/package.json) | Embedded mixer frontend built to `crates/astral-app/ui/dist` and served by Tauri's custom protocol. | React 19, TypeScript 7, Vite 8, Tailwind CSS v4, `@dnd-kit/core`, `@tauri-apps/api` |
| [driver/shared/astral_shm.h](../driver/shared/astral_shm.h) | Shared C layout and compile-time size/offset assertions for SHM ABI v1 and v2. | Kernel/user C/C++ headers |
| [driver/sysvad](../driver/sysvad/README.md) | Windows 11 x64 PortCls/WaveRT kernel driver (`AstralAudioVad`, derived from Microsoft `SimpleAudioSample`), SHM bridge (`astral_bridge.cpp/.h`), build/install/verification scripts, and standalone tests (`bridge_test.cpp`, `phase2_probe.cpp`). | MSVC v143 + Spectre libs, SDK/WDK `10.0.26100.0` |

## Audio Pipeline and Real-Time Path

### Real-Time Safety Rules

All audio callbacks (`capture`, `Playback::render`, `SinkPlayback::render`) and `AudioPlugin::process()` paths are designed to be free of heap allocations, locks, syscalls, logging, panics, and dynamic drops:

- Pre-allocated buffers (`&mut [f32]` channel planes, per-capture/sink scratch `Vec<Frame>` allocated on stream start).
- Lock-free communication only: `rtrb` SPSC ring buffers (audio frames, `CableRoutes` updates, `Client` handle transfer, `Plan` ready/retired handoff, error reporting, VST3 editor audio mirror), `arc-swap` (`ChainPublisher` flushed on the control thread—never in the audio callback—to avoid TLS initialization), and `std::sync::atomic` scalar controls (`Fader`, `Meter`, `mode`, `solo`, `fx_bypass`, `pan`, `safety_limiter`, `bypass`, `wet_dry`, `keep_active`).
- Replaced `FxChain` and `Plan` `Arc` objects return through the `retired` `rtrb` ring in `Handoff<T>` and are dropped on the `mixer-control` worker thread in `LiveStream::control.service()` (every ~33 ms when the mixer window is open, or ~250 ms in tray mode).
- If the retired ring is full, `Handoff::update_with` stores the old object in `deferred: Option<T>` instead of dropping it on the audio thread.
- Timing diagnostics ([crates/astral-io/src/live/diagnostics.rs](../crates/astral-io/src/live/diagnostics.rs)) use fenced `_rdtsc()` on `x86_64` (calibrated once on stream start) instead of OS clock syscalls.

### `AstralAudioVad` and the 8 Virtual Cables

The driver package ([AstralAudioVad.inx](../driver/sysvad/SimpleAudioSample/Source/Main/AstralAudioVad.inx)) binds to hardware ID `ROOT\ASTRALAUDIO_VAD`, installs kernel service `AstralAudioVad`, and exposes **8 render + 8 capture endpoint pairs** (32 miniports total: 16 wave + 16 topology, verified by [check_endpoints.ps1](../driver/sysvad/check_endpoints.ps1)):

| Cable index (0-based in JSON/ABI) | UI Cable # | Windows Render (Playback) Name | Windows Capture (Recording) Name | KS Wave Names (Render / Capture) |
| --- | --- | --- | --- | --- |
| `0` | Cable 1 | `Astral Virtual Output 1` | `Astral Virtual Mic 1` | `WaveSpeaker` / `WaveMicArray1` |
| `1` | Cable 2 | `Astral Virtual Output 2` | `Astral Virtual Mic 2` | `WaveSpeaker2` / `WaveMicArray2` |
| `2` | Cable 3 | `AstralAudio Virtual Cable 3` | `AstralAudio Virtual Cable 3` | `WaveSpeaker3` / `WaveMicArray3` |
| `3` | Cable 4 | `AstralAudio Virtual Cable 4` | `AstralAudio Virtual Cable 4` | `WaveSpeaker4` / `WaveMicArray4` |
| `4` | Cable 5 | `AstralAudio Virtual Cable 5` | `AstralAudio Virtual Cable 5` | `WaveSpeaker5` / `WaveMicArray5` |
| `5` | Cable 6 | `AstralAudio Virtual Cable 6` | `AstralAudio Virtual Cable 6` | `WaveSpeaker6` / `WaveMicArray6` |
| `6` | Cable 7 | `AstralAudio Virtual Cable 7` | `AstralAudio Virtual Cable 7` | `WaveSpeaker7` / `WaveMicArray7` |
| `7` | Cable 8 | `AstralAudio Virtual Cable 8` | `AstralAudio Virtual Cable 8` | `WaveSpeaker8` / `WaveMicArray8` |

Both render and capture pins advertise **48,000 Hz stereo only** ([astral_formats.h](../driver/sysvad/SimpleAudioSample/Source/Filters/astral_formats.h)):
- 32-bit IEEE float (default)
- 16-bit, 24-bit, or 32-bit packed signed PCM

### SHM ABI v2

Defined in [driver/shared/astral_shm.h](../driver/shared/astral_shm.h) and mirrored with compile-time layout assertions in [crates/astral-io/src/shm/v2.rs](../crates/astral-io/src/shm/v2.rs):

- **Kernel name / Win32 name**: `\BaseNamedObjects\AstralAudio_Shm_v2` / `Global\AstralAudio_Shm_v2`.
- **Total size**: `529,472` bytes (64-byte header + `8 × 66,176`-byte `AstralCableSlot` entries). Every atomic counter occupies its own 64-byte cache-line-aligned `AstralCounter` slot.
- **Immutable header fields**: `magic = 0x41535452` (`"ASTR"`, published last with `Release`), `abi_version = 2`, `sample_rate = 48000`, `channels = 2`, `frame_capacity = 4096`, `cable_count = 8`, `slot_stride = 66176`, `mapping_size = 529472`.
- **Single-client ownership (`pool_flags` + `owner_pid`, offset 32)**: Claimed as a single aligned 64-bit atomic word with a `compare_exchange` from `SERVER (1)` to `(pid << 32) | SERVER | CLIENT (3)`. On clean drop, `Client::drop` disables all 8 slots before clearing `CLIENT` and `owner_pid`. On process crash, the driver's process-exit notification callback (`PsSetCreateProcessNotifyRoutine`, documented in [driver/sysvad/README.md](../driver/sysvad/README.md)) disables all slots and releases ownership.
- **Per-slot handshake**: `command` holds enable bit `0` and a generation counter in bits `1..31` incremented by `2` on each transition. Each direction stops transferring until `render_ack` / `capture_ack` equals `command`. On mismatch, the server discards stale samples by resetting its own cursor (`write = read` for render, `read = write` for capture) before release-storing the ack.
- **Audio rings**: Each direction holds `4096` stereo frames (`32,768` bytes) of IEEE binary32 PCM (interleaved L, R). Ring indices wrap modulo `2^32`.
- **Capture priming**: When a cable's capture ring is completely empty (`free == 4096`), `PlaybackPool::write` primes it with `PRIME_FRAMES = SAMPLE_RATE / 50 = 960` frames (20 ms) of silence to absorb phase jitter between the mixer and driver timers ([crates/astral-io/src/live/cables.rs](../crates/astral-io/src/live/cables.rs)).
- **Render draining**: Even if a cable slot only has a capture owner, `PlaybackPool::read` still drains its render ring so an unused render side cannot back up a duplex cable.
- **Telemetry**: `heartbeat` counts completed driver render calls only (capture-only cables do not advance it). `active_flags` uses bit `0` (`RENDER_ACTIVE = 1`) and bit `1` (`CAPTURE_ACTIVE = 2`). `xrun_count` counts render overflows and capture underruns modulo `2^32`.
- **Ownership rules (`CableRoutes::bind`)**: Each cable accepts at most one render owner (`NodeId::Input`) and at most one capture owner (`NodeId::Bus`, i.e. `Group` or `Output`). Fan-out and summing are done via mixer sends.

> [!NOTE]
> The legacy SHM ABI v1 layout (`Global\AstralAudio_Shm_v1`, `66,048` bytes, single duplex slot) still lives in [crates/astral-io/src/shm.rs](../crates/astral-io/src/shm.rs) for older probe examples (`shm_probe`, `shm_active_probe`, `shm_loopback_probe`). The current driver and mixer use ABI v2.

### Sample-Rate, Buffer, and Graph Processing

- **Clock selection (`LiveStream::start_with_cables`, [crates/astral-io/src/live.rs](../crates/astral-io/src/live.rs))**:
  - `astral-app` requests `BLOCK = 256` frames (`crates/astral-app/src/console.rs`). The backend may negotiate `BufferSize::Fixed(256)` and fall back to `BufferSize::Default` on build/play failure; `Playback::render` splits larger backend buffers into chunks of at most `self.block` frames.
  - `best_config` chooses `SampleFormat::F32`, preferring channel count closest to `2` and sample rate closest to `48,000 Hz`.
  - When any virtual cable is enabled (`needs_48k == true`), the primary clock-driving output must run at `48,000 Hz`. If none of the bound output devices run at 48 kHz, `LiveStream` clocks silently from the Windows default output (if 48 kHz) or an `AstralAudio Virtual Audio Device` endpoint (if 48 kHz); otherwise it returns `CableError::Rate`.
  - Shared physical input devices open **once** and feed all bound strips/groups via a per-device `CaptureSlot` scratch buffer. Shared physical output devices also open **once** and sum all assigned buses.
- **Resampling & drift control (`StereoResampler`, [crates/astral-engine/src/resample.rs](../crates/astral-engine/src/resample.rs))**:
  - Input devices and secondary output sinks running at independent clocks or rates connect via `rtrb` rings sized to `max(block, ceil(preferred * device_rate / mixer_rate)) * 8` frames (floored to `2048` for fixed buffer or `8192` for default buffer), pre-filled to the midpoint (`capacity / 2`).
  - `StereoResampler` uses clamped Catmull-Rom cubic interpolation (2-frame delay) and steers consumption smoothly by up to `±1000 ppm` (`±0.1%`) based on ring fill error.
- **Block processing order (`Plan::render`, [crates/astral-engine/src/mixer/plan.rs](../crates/astral-engine/src/mixer/plan.rs))**:
  1. Activate any queued routing/FX `Plan` and inherit matching delay-line histories.
  2. Apply `input_delay` PDC alignment to local input captures before upstream sends sum onto nodes.
  3. Process nodes in topological order (cycles rejected at compile time with `RoutingError::Cycle`):
     - `ChannelMode` (`Stereo`, `Left`, `Right`, `Mono`)
     - `FxChain::process` (unless `fx_bypass` is true; slot bypass/wet-dry and `keep_active` pumping run inside `FxChain`)
     - Pre-fader sends (`SendTap::PreFader`)
     - Channel fader, mute, solo gating, pan (constant-power-style asymmetric law: `left = sqrt(1 - pan)` for `pan > 0`, `right = sqrt(1 + pan)` for `pan < 0`), peak metering, and `safety_limit` on `Output` buses when `safety_limiter` is enabled (soft-knee `tanh` limiting starting at `85%` of `-0.3 dBFS` ceiling `0.9660508`, plus NaN/Inf zeroing)
     - Post-fader sends (`SendTap::PostFader`)
  4. `Playback::render` reads enabled virtual cables before `graph.process(n)` and writes post-fader bus outputs to capture cables right after `graph.process(n)`.
- **Solo behavior**: Solo flags on `Input` and `Group` nodes propagate `solo_pass` downstream to reached `Group` buses. `Output` buses (`src >= output_start`) are always considered `audible` for solo evaluation so monitoring and cable capture continue flowing.
- **First live cable assignment**: If `Audio::set_device()` hits `CableError::Rate` while running (e.g., first cable enabled on a non-48 kHz hardware clock), `console.rs` stops the stream and restarts it with `start_with_routes` to acquire a 48 kHz clock (restoring the previous session stream if restart fails).

## Output Routing and Monitoring

To prevent the global **Monitor** toggle from silencing virtual microphones (`Virtual Mic: Cable N`) or independent outputs, [crates/astral-app/src/console.rs](../crates/astral-app/src/console.rs) splits every `Role::Output` channel into **two** `MixerGraph` output buses when starting `LiveStream`:

```text
Inputs / Groups ──► Real Output bus i (OutputSource::None)
                          │
                          ├──► Virtual Mic: Cable N (post-fader SHM capture write)
                          │
                          └──► Post-fader route ──► Shadow Output bus (N + i)
                                                         │  (muted iff !monitor_enabled && follow_monitor[i])
                                                         ▼
                                                Physical output device
```

- **Real output buses (`0..output_count`)**: Bound to `OutputSource::None` so they write no audio directly to hardware, and own any `Virtual Mic` virtual cable capture binding. They are never muted by the **Monitor** toggle.
- **Shadow output buses (`output_count..2*output_count`)**: Empty `FxChain` buses connected post-fader from each real output bus via `append_monitor_routes`. Each shadow bus owns the physical hardware `OutputSource` configured for its corresponding Output strip.
- **Global `Monitor` vs. per-output `follow_monitor`**:
  - Shadow bus `i` is muted if and only if `!monitor_enabled && follow_monitor[i]` (`shadow_is_muted`).
  - Toggling **Monitor** (`Action::Monitor`) updates `app_state.monitor_enabled`, persists `app_state.json`, and flips shadow-bus atomic mute flags in place.
  - Toggling **Follow Monitor** / **Independent** (`Action::OutputFollowMonitor`) updates only that output's `Device.follow_monitor` flag and flips its shadow-bus atomic mute flag immediately—without restarting streams, dropping virtual cables, or disturbing VST3 plugins.
- **Failure mapping**: `map_monitor_output_ids` maps missing or disconnected shadow output indices (`>= output_count`) back to the owning real channel `id` for UI offline indicators.

## Per-App Source Routing and Automatic Cable Pooling

Per-app capture combines Windows session/policy COM calls in [crates/astral-io/src/apps.rs](../crates/astral-io/src/apps.rs) with pool state management in [crates/astral-app/src/app_pool.rs](../crates/astral-app/src/app_pool.rs).

### Session Enumeration (`IAudioSessionManager2`)

`list_app_audio_sessions()` initializes COM (MTA, tolerating `RPC_E_CHANGED_MODE`), enumerates all active render endpoints (`DEVICE_STATE_ACTIVE`), activates `IAudioSessionManager2` on each, and walks `IAudioSessionControl2` entries:

- Skips system-sound sessions (`IsSystemSoundsSession() == S_OK`), expired sessions (`AudioSessionStateExpired`), PID `0`, and AstralAudio's own PID.
- Resolves process image paths via `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)` + `QueryFullProcessImageNameW`.
- Chooses display names in priority order: literal session display name (ignoring empty or `@...` resource strings), executable filename stem, or `PID <n>`.
- Deduplicates multi-process apps by lowercase `exe_path` (or `pid:<pid>` if unavailable), preferring `AudioSessionStateActive` entries over inactive ones.
- Reads any existing `persisted_endpoint_id` via `GetPersistedDefaultAudioEndpoint(pid, eRender, eConsole)`.

### Persisted Endpoint Switching (`Windows.Media.Internal.AudioPolicyConfig`)

`PolicyConfig::open()` warms `IMMDeviceEnumerator` with `GetDefaultAudioEndpoint(eRender, eConsole)` (avoiding `E_INVALIDARG` `0x80070057` on initial Windows 11 calls) and activates `Windows.Media.Internal.AudioPolicyConfig` using `RoGetActivationFactory` across three known IIDs:

- `AB3D4648-E242-459F-B02F-541C70306324` (Windows 10 20H1+ / Windows 11 21H2–24H2+)
- `A668FB11-7E5A-40E2-830D-6835B39B8798` (alternate Windows 11 Insider build)
- `2A59116D-6C4F-45E0-A74F-707E3FEF9258` (Windows 10 1809–1909 downlevel IID)

Endpoints are formatted as `\\?\SWD#MMDEVAPI#<mmdev_id>#{e6327cad-dcec-4949-ae8a-991e976a79d2}` (idempotently). `set_app_render_endpoint(pid, endpoint_id)` calls vtable slot `25` (`SetPersistedDefaultAudioEndpoint`):
- **When routing to a cable (`Some(id)`)**: sets both `eConsole` and `eMultimedia` roles.
- **When clearing (`None`)**: clears `eConsole`, `eMultimedia`, and `eCommunications` so call/WebRTC apps are not left trapped on a virtual cable.

### Cable Pool Selection, Hot-Swap, Rollback, and Cleanup

`AppPool` maps `channel_id -> AppBinding { pid, name, exe_path, cable_id }` purely in memory:

- **Duplicate prevention**: `plan_assign()` rejects assigning the same `pid` to two different Input channels simultaneously.
- **Cable selection (`pick_cable`)**: Collects all cables currently occupied on the render side (enabled manual `Role::Input` devices plus other `AppPool` bindings) and capture side (enabled `Group`/`Output` devices).
  1. On hot-swap of an already app-bound Input strip, reuses its existing `cable_id` if still `< 8` and free.
  2. Otherwise prefers the lowest index `0..8` where **both** render and capture sides are free (avoiding confusing duplex labels).
  3. Falls back to any cable `0..8` with a free render side.
  4. Returns an error if all 8 render slots are occupied.
- **Atomic assignment & rollback (`assign_on_cable`)**:
  1. Routes the new app PID to `cable_id`.
  2. Binds the channel's `Device { virtual_cable_id: Some(cable_id), expose_as_virtual_device: true, virtual_device_name: Some(app.name), ..Default::default() }` on `Audio`.
  3. If `bind_device` fails (e.g., 48 kHz clock error), resets the new app to default (if different from `prev`) and re-routes `prev` back to its cable.
  4. On success, if replacing a different app, calls `reset_binding()` on `prev`.
- **Stale PID / multi-process reset (`reset_binding`)**: Queries `find_app_session_pids_by_exe(exe_path)` and attempts to reset both the originally stored `binding.pid` and every live PID sharing that `exe_path`. If a live PID fails to reset, or no live PID succeeds and the original PID fails, returns an error.
- **Release triggers**: Switching the channel to a hardware input/Default/None (`Action::InputDevice`), switching to a manual cable (`Action::Device`), deleting the channel (`Action::DeleteBus`), loading another full session (`Action::File(_, None)`) or scene (`load_scene`), clicking **Clear App Source**, or clean exit (`quit` tray item / `RunEvent::Exit`).
- **Persistence exclusion**: `Action::AppSource` does not mark the session dirty. When saving sessions, scenes, or autosaving `last_session.json`, `encode_session_without_auto_cables()` resets `expose_as_virtual_device = false`, `virtual_cable_id = null`, and `virtual_device_name = null` for any channel present in `app_pool`.

## VST3 and CLAP Plugin Hosting

### Scanning and Discovery

[crates/astral-plugin-host/src/scan.rs](../crates/astral-plugin-host/src/scan.rs) discovers `.vst3` and `.clap` files/bundles recursively (treating `.vst3` bundles as leaf directories, skipping unreadable entries and unloadable modules). On Windows, default search paths are:

- `%COMMONPROGRAMFILES%\CLAP`
- `%COMMONPROGRAMFILES%\VST3`
- `%LOCALAPPDATA%\Programs\Common\VST3`
- `%LOCALAPPDATA%\Programs\Common\CLAP`

Duplicate `(format, id)` entries are deduplicated via `BTreeSet` and sorted by whitespace-normalized lowercase name. Note that neither VST3 nor CLAP discovery filters out instrument plugins: VST3 accepts all `"Audio Module Class"` entries (`vst3/module.rs`), and CLAP accepts all descriptors with valid ID and name (`scan.rs`).

### VST3 Hosting (`crates/astral-plugin-host/src/vst3/`)

- **Single control thread**: All module loading, factory calls, COM instantiation, activation, state capture/restore, editor loops, and teardown execute on one dedicated `"VST3 control"` thread initialized with `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2`.
- **Windows verbatim `\\?\` normalization (`vst3/module.rs`)**: `strip_windows_verbatim()` strips `\\?\` from drive paths (`\\?\C:\...` → `C:\...`) and `\\?\UNC\...` (`\\server\share\...`) when UTF-16 length `< 260`, preventing companion-resource lookup failures in plugins that reject verbatim prefixes while preserving `\\?\` for paths `>= 260` UTF-16 code units and `\\?\Volume{...}\` paths.
- **Module caching & unloading**: `Control::module()` shares one `Rc<Module>` across all instances with the same normalized canonical path. The last instance releasing its COM pointers triggers `ExitDll` (Windows) / `ModuleExit` (Linux) / `bundleExit` (macOS) before `libloading::Library` unloads.
- **`IHostApplication` & `IComponentHandler` (`vst3/instance.rs`)**: `getName` returns `"AstralAudio"`. `createInstance` constructs `IMessage` and `IAttributeList` **only** when `editor_messages == true` (dedicated editor instances, never playback processors, avoiding allocation on the audio path). `performEdit` records normalized values into lock-free `Edits`; `restartComponent(kParamValuesChanged)` sets a deferred refresh flag drained outside the callback.
- **Audio bus negotiation & processing**: Negotiates stereo (`kStereo`) main input/output buses in 32-bit float (`kSample32`, `kRealtime`), deactivates extra audio buses (`1..count`), caches `getLatencySamples()` on activation, and aliases the engine's `&mut [f32]` slices in place via pre-allocated `Buffers`. Reset toggles `setProcessing(0)`/`setProcessing(1)` when implemented (`kNotImplemented` is accepted).
- **PDC & wet/dry**: `FxChain::new` reads `plugin.latency_samples()` and allocates a per-slot `DelayLine` clamped to `DEFAULT_MAX_PDC = 16_384` samples. `Plan::compile` aligns parallel paths across nodes and sends. Dry history stays warm even at 100% wet so live bypass toggles keep timing aligned.
- **Editor lifecycle (`vst3/editor.rs`, `vst3/edits.rs`, `vst3/mirror.rs`, `window.rs`)**:
  - `astral-app` permits **one** open editor at a time (`editing: Option<(u32, usize)>`) and blocks structural, device, file, scan, save, and engine-stop actions while it is open (deleting the edited channel calls `end_edit()` first).
  - `SlotControls::set_keep_active(true)` keeps processing the plugin even when bypassed/dry and parks the processor inside `SlotControls` if a stream restarts while the editor is open (`resume()` restores it without teardown).
  - `Vst3Editor::run` spawns a dedicated editor `Instance` with `editor_messages: true`, loads initial `Vst3State`, connects its `Edits` to playback's `Edits` for live lock-free parameter forwarding (`IParameterChanges` with per-ID coalescing via `AtomicU64`), and opens a `mirror::Session` (`16 × 256`-frame `rtrb` ring gated by odd/even `generation`).
  - The editor runs in a DPI-aware Win32 window (`WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX`), handles `IPlugFrame::resizeView` and `IPlugViewContentScaleSupport`, pumps audio blocks and Win32 messages (capped at 128 messages per pump with up to 10 ms `MsgWaitForMultipleObjects`), and on close returns `Vst3State`, which `astral-app` saves back into the slot and flushes to `last_session.json`.

### CLAP Hosting (`crates/astral-plugin-host/src/clap.rs`, `clap/editor.rs`)

- Each CLAP instance owns a dedicated control thread for loading, activation, `request_callback` / `request_flush` handling, state, native Win32 GUI (`WIN32` embedded or floating), and teardown.
- Requires exactly one stereo input port and one stereo output port. Paired ports share sample memory in place; unpaired ports copy through prepared scratch buffers.
- Latency is cached via `PluginLatency` at activation; reset calls the core CLAP reset callback.

## UI Layer and Tauri IPC

- **Packaging & security ([crates/astral-app/tauri.conf.json](../crates/astral-app/tauri.conf.json))**: Builds `ui/` with `npm --prefix ui run build` (`tsc --noEmit && vite build`) into `ui/dist`. CSP allows `default-src 'self'; connect-src ipc: http://ipc.localhost; style-src 'self' 'unsafe-inline'`. Window capability `"mixer"` grants `core:event:allow-listen` and `core:event:allow-unlisten`.
- **Window & tray lifecycle ([crates/astral-app/src/mixer.rs](../crates/astral-app/src/mixer.rs))**:
  - Closing the mixer window prevents app exit and **destroys** the WebView (`w.destroy()`) to drop UI memory overhead while audio and virtual cables keep running.
  - The tray menu provides **Show Mixer**, **Monitor** (checkbox), **Scenes** submenu, and **Quit** (which runs `release_all_apps`, `flush_session`, tears down hotkeys/MIDI, stops audio, and exits).
  - Left-clicking the tray icon opens or focuses the mixer window.
- **State flow**: Large/opaque plugin blobs (`state`, `component_state`, `controller_state`) are **never** sent to the WebView. `Console::snapshot()` sends strip metadata, plugin index entries, search paths, engine/monitor/startup flags, `LatencyInfo`, `active_scene`, and `copied_insert`.
- **Backend events emitted to `"mixer"`**:
  - `changed` (`string | null`): Sent after hotkey/MIDI actions, tray Monitor toggles, editor close, or output-device disconnects; triggers UI re-hydration.
  - `bindings-changed` (`BindingsState`): Sent when bindings or learn state change.
  - `peaks` (`Array<[channel_id, [left, right]]>`): Sent roughly every `33 ms` while the window is open and engine is running; applied directly to CSS variables `--p0` / `--p1` on `#meter-<id>` without React re-renders.
  - `latency` (`LatencyInfo | null`): Sent only when `LatencyInfo` changes.
- **Tauri commands registered in `mixer.rs`**:
  - State & settings: `get_state_snapshot`, `get_autostart`, `set_autostart`, `cable_status`, `change`, `choose`
  - Devices & apps: `list_app_audio_sessions`, `list_input_devices`, `set_channel_input`, `list_output_devices`, `set_channel_output`
  - Strip & insert editing: `set_channel_color`, `set_channel_fx_bypass`, `set_channel_mode`, `duplicate_insert`, `copy_insert`, `paste_insert`, `duplicate_fx_chain`, `edit`
  - Scenes: `list_scenes`, `save_scene`, `create_empty_scene`, `load_scene`, `delete_scene`
  - Bindings & MIDI: `list_bindings`, `set_binding`, `remove_binding`, `clear_all_bindings`, `list_midi_inputs`, `set_midi_input`, `start_binding_learn`, `cancel_binding_learn`
