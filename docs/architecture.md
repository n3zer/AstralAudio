# Architecture

This document describes how AstralAudio works based strictly on the current repository source.

## Workspace Layout

Dependency direction flows strictly downward (`astral-engine` has no dependency on OS audio I/O, plugin formats, or UI frameworks):

```text
astral-app  ──►  astral-io          ──►  {astral-engine, astral-virtual-asio}
     │      ──►  astral-plugin-host ──►  astral-engine
     │      ──►  astral-vst-host    ──►  {astral-engine, astral-plugin-host}
     └──────►  astral-engine

driver/sysvad (kernel driver: AstralAudioVad) ◄── Global\AstralAudio_Shm_v2 ──► astral-io
driver/shared/astral_shm.h (C ABI header mirrored by crates/astral-io/src/shm.rs & shm/v2.rs)
astral-app.exe ◄── Named Pipe + Local\AstralVstShm_* ──► astral-vst-host.exe (optional, per VST3 insert)
DAWs (Ableton/FL/Reaper) ◄── COM IASIO (astral_virtual_asio.dll) ──► Global\AstralAudio_VirtualAsio_v1 ──► astral-io
```

| Path | Role | Key dependencies |
| --- | --- | --- |
| [crates/astral-engine](../crates/astral-engine/Cargo.toml) | Pure real-time DSP graph: `AudioPlugin` trait (incl. `process_with_sidechain`), `FxSlot`/`SlotControls`, `FxChain`, `DelayLine` (PDC), `StereoResampler`, lock-free `ChainControl`/`Handoff`, `MixerGraph`/`MixerControl`, `SidechainRoute`/`route_with_sidechains()`, `Plan` compiler, `safety_limit`. | `arc-swap`, `rtrb`, `thiserror` |
| [crates/astral-io](../crates/astral-io/Cargo.toml) | Hardware audio I/O (`cpal`), `LiveStream` multi-device scheduler, optional duplex ASIO backend (`backend.rs`, `live/asio.rs`), lock-free `CableRoutes`/`PlaybackPool` (startup-only capture priming, occupancy ASRC, `discarded_capture_frames()`), `VirtualAsioBridge` host endpoint, monitor-only cue player (`cues.rs`), SHM ABI v1/v2 clients and mock server, callback RDTSC diagnostics, Windows default-device change watcher (`default_watch.rs`), and Windows per-app audio session enumeration & endpoint override (`apps.rs`). | `astral-engine`, `astral-virtual-asio` (`default-features = false`), `cpal`, `rtrb`, `thiserror`, `windows-sys` (Windows) |
| [crates/astral-virtual-asio](../crates/astral-virtual-asio/Cargo.toml) | User-space `AstralAudio Virtual ASIO` COM DLL (`cdylib` + `rlib`, `default = ["dll"]`): clean-room ASIO v2.3 ABI structs/vtable (`abi.rs`, zero SDK headers bundled), lock-free SHM transport (`shm.rs`), driver/worker implementation (`driver.rs`), and `regsvr32` COM exports (`com.rs`). | `thiserror`, `windows-sys` (Windows) |
| [crates/astral-plugin-host](../crates/astral-plugin-host/Cargo.toml) | Native VST3 (`vst3` `0.3.0`) and CLAP (`clack-host`/`clack-extensions` `0.2.0`, `clap-sys` `0.5.0`) plugin loaders, VST3 `kAux` sidechain detection/activation, folder scanner (`scan.rs`), `Settings` persistence, preset serialization (`preset.rs`), and Win32 native editor window hosting (`window.rs`, `vst3/editor.rs`, `clap/editor.rs`). | `astral-engine`, `rtrb`, `vst3`, `clack-host`, `clack-extensions`, `clap-sys`, `libloading`, `serde`, `serde_json`, `base64`, `thiserror`, `windows-sys` (Windows) |
| [crates/astral-vst-host](../crates/astral-vst-host/Cargo.toml) | Optional out-of-process VST3 worker library + binary (`astral-vst-host.exe`): length-prefixed JSON Named Pipe control plane (`protocol.rs`, `client.rs`), worker-internal SHM v3 transport (6 stereo `f32` planes incl. sidechain) + 256-slot parameter-edit ring (`shm.rs`), per-insert supervisor/health/reload (`insert.rs`), and worker main/audio/editor threads (`main.rs`, `audio.rs`). | `astral-engine`, `astral-plugin-host`, `base64`, `serde`, `serde_json`, `thiserror`, `tokio` (Windows: `net`, `rt`, `time`, `io-util`) |
| [crates/astral-app](../crates/astral-app/Cargo.toml) | Desktop application and CLI host: Tauri v2 shell, tray lifecycle, `Console` state/actions (`mixer.rs`), `Audio` session/shadow-bus/sidechain bridge (`console.rs`) and lock-free neighbor-preserving insert reload (`console/recovery.rs`), `AppPool` automatic cable pooling (`app_pool.rs`), scene management (`scenes.rs`), global hotkeys & WinMM MIDI (`bindings.rs`), Windows startup Run key (`autostart.rs`), and offline/editor CLI (`main.rs`, `chain.rs`). | `astral-engine`, `astral-io`, `astral-plugin-host`, `astral-vst-host` (Windows), `tauri`, `ctrlc`, `serde`, `serde_json`, `rfd`, `windows-sys` (Windows) |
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
- **Capture priming & ASRC (`crates/astral-io/src/live/cables.rs`)**:
  - **Startup-only priming**: Once per stream start or cable generation reset (`!self.primed`), when a cable's capture ring is completely empty (`free == 4096`), `Capture::write` primes it with `PRIME_FRAMES = SAMPLE_RATE / 50 = 960` frames (20 ms) of silence to absorb phase jitter between mixer and driver periods. Steady-state empty rings are **not** re-primed.
  - **Occupancy-based ASRC**: After priming, each cable passes capture audio through its own `StereoResampler` (`48000 -> 48000`) driven by `update_fill(v2::CAPACITY - free, 2 * PRIME_FRAMES)` (targeting `960` frames, `250 ms` EMA smoothing, `±1,000 ppm` bound, shared L/R fractional position with peak-preserving Catmull-Rom cubic interpolation bounded against new full-scale overshoot and 2-frame delay).
  - **Local drop accounting**: Post-resampling frames clipped by `free` (or short `publish`) are accumulated in local `AtomicU64` counters exposed via `LiveStream::discarded_capture_frames() -> [u64; CABLE_COUNT]` without changing SHM ABI v2.
  - **Driver-side WaveRT capture packet ring (`minwavertstream.h` / `minwavertstream.cpp`)**: Uses a **16-slot** monotonic packet ring (`CaptureSlots = 16`, `m_capturePackets[index & (CaptureSlots - 1)]`, valid interval `[m_captureOldest, m_captureEnd)`, reset to `0` on `KSSTATE_STOP`). `PublishCapturePackets` writes every newly completed packet from `max(previous, oldest)` to `m_llPacketCounter` (recording pre-publication retirements in `slot.unpublished`) and publishes the batch with `InterlockedExchange64(&m_captureEnd, m_llPacketCounter)`. `GetReadPacket` consumes sequentially from `max(m_captureNext, oldest)`, sets `*MoreData = m_captureNext < end`, re-checks `m_captureOldest` after `KeMemoryBarrier()` against wrap/reclaim, and logs drops only when the reader falls behind `min(intact, 16)` periods (`m_captureStats.skipped` / `unpublished` / ETW `AstralGap`, max 16 records per stop). Before writing samples, `WriteBytes` retires invalidated packets (treating partial overwrites as invalidating the entire oldest packet). When `ByteDisplacement > m_ulDmaBufferSize`, `WriteBytes` skips `ByteDisplacement - m_ulDmaBufferSize` overwritten bytes without draining SHM into a scratch buffer and calls `read_capture_frames` only for the remaining final DMA revolution (`<= m_ulDmaBufferSize`, where `astral_bridge.cpp` copies only when `used <= ASTRAL_CAPACITY`), while `UpdatePosition` still advances `m_ullPresentationPosition` and `m_ullLinearPosition` by the full wall-clock `ByteDisplacement`.
- **Render draining**: Even if a cable slot only has a capture owner, `PlaybackPool::read` still drains its render ring so an unused render side cannot back up a duplex cable.
- **Telemetry**: `heartbeat` counts completed driver render calls only (capture-only cables do not advance it). `active_flags` uses bit `0` (`RENDER_ACTIVE = 1`) and bit `1` (`CAPTURE_ACTIVE = 2`). `xrun_count` counts render overflows and capture underruns modulo `2^32`.
- **Ownership rules (`CableRoutes::bind`)**: Each cable accepts at most one render owner (`NodeId::Input`) and at most one capture owner (`NodeId::Bus`, i.e. `Group` or `Output`). Fan-out and summing are done via mixer sends.

> [!NOTE]
> The legacy SHM ABI v1 layout (`Global\AstralAudio_Shm_v1`, `66,048` bytes, single duplex slot) still lives in [crates/astral-io/src/shm.rs](../crates/astral-io/src/shm.rs) for older probe examples (`shm_probe`, `shm_active_probe`, `shm_loopback_probe`). The current driver and mixer use ABI v2.

### Sample-Rate, Buffer, and Graph Processing

- **Clock selection (`LiveStream::start_with_cables`, [crates/astral-io/src/live.rs](../crates/astral-io/src/live.rs))**:
  - `astral-app` requests `BLOCK = 256` frames (`crates/astral-app/src/console.rs`). The backend may negotiate `BufferSize::Fixed(256)` and fall back to `BufferSize::Default` on build/play failure; `Playback::render` splits larger backend buffers into chunks of at most `self.block` frames.
  - `best_config` chooses `SampleFormat::F32`, preferring channel count closest to `2` and sample rate closest to `48,000 Hz`.
  - When any virtual cable is enabled (`needs_48k == true`), the mixer runs at `48,000 Hz` internally (matching the driver ABI). `select_clock(...)` chooses `ClockChoice::Bound(i)` if a bound output runs at 48 kHz, then `ClockChoice::Default` (if 48 kHz), then `ClockChoice::VirtualDevice` (an `AstralAudio Virtual Audio Device` playback endpoint at 48 kHz), and otherwise `ClockChoice::Timer(48_000)` — a monotonic drift-compensated `ClockThread` paced via a high-resolution Windows waitable timer (`CreateWaitableTimerExW` with `CREATE_WAITABLE_TIMER_HIGH_RESOLUTION` and an auto-reset stop event, falling back to `park_timeout` if unavailable or on non-Windows). Non-48 kHz physical endpoints (44.1 / 96 kHz, etc.) are opened through `CaptureSlot` / `open_sink` and resampled transparently on the host side without failing with `CableError::Rate`. Headless or cable-only systems with no physical output also fall back to `ClockChoice::Timer(48_000)` instead of failing with `LiveError::Missing("output")`.
  - Shared physical input devices open **once** and feed all bound strips/groups via a per-device `CaptureSlot` scratch buffer. Shared physical output devices also open **once** and sum all assigned buses.
- **Resampling & drift control (`StereoResampler`, [crates/astral-engine/src/resample.rs](../crates/astral-engine/src/resample.rs))**:
  - Input devices and secondary output sinks running at independent clocks or rates connect via `rtrb` rings sized to `max(block, ceil(preferred * device_rate / mixer_rate)) * 8` frames (floored to `2048` for fixed buffer or `8192` for default buffer), pre-filled to the midpoint (`capacity / 2`).
  - `StereoResampler` uses peak-preserving Catmull-Rom cubic interpolation (2-frame delay, preserves exact silence when adjacent samples are zero, and bounds only new overshoot beyond `±1.0` full scale — fixed in `v0.5.2` to stop peak flattening and high-frequency harmonic distortion on 44.1 → 48 kHz conversion), steers consumption smoothly by up to `±1000 ppm` (`±0.1%`) based on ring fill error, and provides `reset()` / `set_rates()` to clear history and drift state cleanly on rate changes.
- **Block processing order (`Plan::render`, [crates/astral-engine/src/mixer/plan.rs](../crates/astral-engine/src/mixer/plan.rs))**:
  1. Activate any queued routing/FX `Plan` and inherit matching delay-line histories.
  2. Apply `input_delay` PDC alignment to local input captures before upstream sends sum onto nodes.
  3. Process nodes in topological order (cycles—including self-loops, mutual sidechain cycles, and mixed send+sidechain cycles—are rejected at compile time with `RoutingError::Cycle`):
     - Copy post-fader sidechain key audio from already-processed `key.source` nodes into preallocated per-slot `Step::sidechains` buffers (`left`/`right` of `layout.capacity`). Sidechain edges constrain execution order in the current block without altering main-path PDC.
     - `ChannelMode` (`Stereo`, `Left`, `Right`, `Mono`)
     - `FxChain::process` or `FxChain::process_slots` (calling `AudioPlugin::process_with_sidechain` only for routed slots; skipped if `fx_bypass` is true; slot bypass/wet-dry and `keep_active` pumping run inside `FxChain`)
     - Pre-fader sends (`SendTap::PreFader`)
     - Channel fader, mute, solo gating, pan (constant-power-style asymmetric law: `left = sqrt(1 - pan)` for `pan > 0`, `right = sqrt(1 + pan)` for `pan < 0`), peak metering, and `safety_limit` on `Output` buses when `safety_limiter` is enabled (soft-knee `tanh` limiting starting at `85%` of `-0.3 dBFS` ceiling `0.9660508`, plus NaN/Inf zeroing)
     - Post-fader sends (`SendTap::PostFader`)
  4. `Playback::render` reads enabled virtual cables before `graph.process(n)` and writes post-fader bus outputs to capture cables right after `graph.process(n)`.
- **Solo behavior**: Solo flags on `Input` and `Group` nodes propagate `solo_pass` downstream to reached `Group` buses. `Output` buses (`src >= output_start`) are always considered `audible` for solo evaluation so monitoring and cable capture continue flowing.
- **First live cable assignment**: `PoolControl::publish` still enforces `48,000 Hz` at the cable ABI boundary. If a non-48 kHz stream (started with cables disabled) receives its first live cable assignment in `Audio::set_device()`, `console.rs` intercepts the internal `CableError::Rate`, stops the stream, and transparently restarts via `start_with_routes` at 48 kHz (using host-side resampling and `ClockChoice::Timer(48_000)` if no 48 kHz endpoint exists).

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
- **Persistence exclusion & crash-recovery journal (`active_app_routes.json`)**: `Action::AppSource` does not mark the session dirty. When saving sessions, scenes, or autosaving `last_session.json`, `encode_session_without_auto_cables()` resets `expose_as_virtual_device = false`, `virtual_cable_id = null`, and `virtual_device_name = null` for any channel present in `app_pool`. Separately, `AppPool` maintains an atomic, strictly transient crash-cleanup journal at `%APPDATA%\AstralAudio\active_app_routes.json` (array of `{ pid, exe_path, cable_id }`, written via `json.tmp` + `sync_all` + `rename` on route changes and deleted when empty). On startup—after acquiring `Local\AstralAudio_SingleInstance`—`AppPool::recover()` resets any recorded PIDs and matching live processes by `exe_path`, ignores corrupt JSON without blocking startup, and clears the journal.

### Default-Device Change Watching (`crates/astral-io/src/default_watch.rs`)

- **COM watcher thread (`DefaultDeviceWatcher`)**: Spawns a dedicated `"default-device-watch"` MTA thread that creates `IMMDeviceEnumerator`, registers a `#[repr(C)]` `IMMNotificationClient` (IID `{7991EEC9-7E89-4D85-8390-6C703CEC60C0}`), and unregisters/releases cleanly on `Drop`.
- **Real-time safe callback**: `OnDefaultDeviceChanged` filters to `eConsole` render/capture only (`classify_default_change`), performs zero heap allocations, mutexes, or stream restarts, sets an `AtomicU8` bit with `Ordering::Release`, and calls `Thread::unpark()` to wake the `mixer-control` thread.
- **Switchable audio backend ([crates/astral-io/src/backend.rs](../crates/astral-io/src/backend.rs), [crates/astral-io/src/live/asio.rs](../crates/astral-io/src/live/asio.rs))**:
  - `AudioBackend` (`Wasapi` default | `Asio`, lowercase serde), `asio_supported()`, `should_rebind_on_default_change()`, and `list_asio_drivers()` live in `backend.rs`.
  - Default builds omit `asio` so no Steinberg ASIO SDK is required (`list_asio_drivers()` returns empty and `LiveStream::start_with_backend` returns `LiveError::AsioUnsupported`).
  - On Windows with `feature = "asio"`, `list_asio_drivers()` reads `HKLM\SOFTWARE\ASIO` subkeys directly via `RegOpenKeyExW` / `RegEnumKeyExW` (with a `RegKey` drop guard and `normalize_driver_names()` sorting/deduping) instead of calling `cpal::HostId::Asio::devices()`. This performs zero `LoadLibrary`/COM calls and avoids ripping an active driver out of Steinberg's process-global `asioDrivers` singleton when opening **Settings** or refreshing drivers. `normalize_driver_names()` also filters out `astral_virtual_asio::abi::DRIVER_NAME` (`"AstralAudio Virtual ASIO"`, case-insensitive) to prevent accidental self-loopback inside AstralAudio's physical ASIO dropdown.
  - Under `#[cfg(feature = "asio")]`, `live/asio.rs` uses `cpal`'s `asio` host for single-clock duplex I/O (`F32`, `I32`, and `I16` with preallocated scratch buffers; zero allocations/locks/OS calls in callbacks). Non-48 kHz driver rates are bridged via `StereoResampler` on input (`CaptureSlot`) and output (`AsioOutput` pulling `block`-sized mixer frames) so virtual cables stay fixed at 48 kHz stereo internally.
  - Because `cpal 0.16.0`'s ASIO host ignores `_error_callback`, `AsioWatch::poll_restart()` polls `default_output_config()` on the control thread (`LiveStream::take_restart_needed()`) to trigger a clean restart on driver sample-rate/buffer-range changes or resets.
  - `app_state.json` persists `audio_backend` and `asio_device`, preserving the last selected `asio_device` when temporarily switching to `WASAPI` (falling back cleanly to `WASAPI` with an error message if opening `ASIO` fails).
- **Monitor-only keybind audio cues ([crates/astral-io/src/cues.rs](../crates/astral-io/src/cues.rs))**:
  - `synthesize_built_in()` deterministically generates subtle 48 kHz stereo cues with cosine attack/release envelopes (`mute_on` ~140 ms descending, `mute_off` ~140 ms ascending, `toggle` ~80 ms single blip).
  - Dependency-free RIFF/WAVE decoder (`decode_wav_bytes` / `decode_wav_file`) supports mono/stereo PCM (8/16/24/32-bit), float32, and `WAVE_FORMAT_EXTENSIBLE`, capped at `16 MiB` and `5 s` (`MAX_CUE_FRAMES = 240_000`), resampling non-48 kHz files to 48 kHz via `StereoResampler` on the control thread.
  - `CueCache` caches built-in and decoded custom `Arc<[[f32; 2]]>` clips on the control thread. `CueControl` / `CuePlayer` pass triggered clips over a lock-free `rtrb` ring and retire finished `Arc`s back through a second `rtrb` ring drained by `LiveStream::service_cues()` (zero drops, allocations, locks, or I/O on the audio thread).
  - `Playback::render()` calls `self.virtual_asio.exchange(&self.graph, n)` right after `self.cables.write(&self.graph, n)` and **before** `self.cues.render_block(&mut self.cue_scratch[..n])`, then mixes DAW return audio (`bridge.to`) and local cues into physical monitor outputs (`self.outputs` and non-empty `self.sinks`), covering both `WASAPI` and `ASIO` with zero leakage of cues into virtual cables, Virtual ASIO capture, sends, or FX chains.
- **Virtual ASIO bridge ([crates/astral-virtual-asio/](../crates/astral-virtual-asio/Cargo.toml))**:
  - Builds as both `rlib` and `cdylib` (`astral_virtual_asio.dll`, `default = ["dll"]`; `astral-io` depends with `default-features = false` so only the SHM/ABI types compile into `astral-app`).
  - Clean-room Steinberg ASIO v2.3 binary ABI definitions (`abi.rs`: zero SDK headers bundled, keeping `GPL-3.0-or-later` clean), COM class factory + `DllGetClassObject`/`DllCanUnloadNow`/`DllRegisterServer`/`DllUnregisterServer` (`com.rs`, `CLSID {B7A4E921-5C3D-4F18-9E2A-61D4B8F02C37}` under `HKCR\CLSID\...` and `HKLM\SOFTWARE\ASIO\AstralAudio Virtual ASIO`).
  - Dedicated lock-free SHM mapping (`Global\AstralAudio_VirtualAsio_v1` with `Local\` fallback; distinct from `Global\AstralAudio_Shm_v2`), 128-byte `Header` (`magic = b"AVASIO01"`, `ABI_VERSION = 1`, `sample_rate`, `buffer_size`, `host_alive`, `host_heartbeat`, `daw_alive`, `daw_buffer_size`, ring cursors, xrun counters) plus `4` `to_host` + `4` `from_host` planar `f32` rings of `8192` frames (2 stereo pairs per direction, buffer sizes `64..=1024`, preferred `256`, default `48,000 Hz`).
  - Host-clocked signaling via `Global\AstralAudio_VirtualAsio_BlockReady_v1` (with `Local\` fallback): `VirtualAsioBridge` signals each rendered block from AstralAudio's live loop (`WASAPI` and `ASIO`), and the DLL worker thread waits on that event to invoke the DAW's `bufferSwitch` / `bufferSwitchTimeInfo` callback with zero independent timer drift. Offline/stopped hosts output clean silence without crashing the DAW.
- **Debounced hot-rebind (`mixer.rs`, `console.rs`)**: `DefaultChangeDebouncer` merges rapid bursts with a `350 ms` window. Auto-rebind is suppressed while `audio_backend` is `Asio` (`!should_rebind_on_default_change(...)` clears pending notifications). Under `Wasapi`, when ready and the engine is running, `default_device_rebind_needed()` checks whether any active channel uses `OutputSource::Default` or non-cable-overridden `InputSource::Default`. If so (and no in-process editor is open—otherwise deferred until close), `service()` calls `audio.stop()` + `audio.start(&mut session)` (preserving `Monitor`, `follow_monitor`, FX chains, sidechains, and virtual cables) and emits `"changed"` with a brief status message.

## VST3 and CLAP Plugin Hosting

### Scanning and Discovery

[crates/astral-plugin-host/src/scan.rs](../crates/astral-plugin-host/src/scan.rs) discovers `.vst3` and `.clap` files/bundles recursively (treating `.vst3` bundles as leaf directories, skipping unreadable entries and unloadable modules). On Windows, default search paths are:

- `%COMMONPROGRAMFILES%\CLAP`
- `%COMMONPROGRAMFILES%\VST3`
- `%LOCALAPPDATA%\Programs\Common\VST3`
- `%LOCALAPPDATA%\Programs\Common\CLAP`

Duplicate `(format, id)` entries are deduplicated via `BTreeSet` and sorted by whitespace-normalized lowercase name. `Settings::scan()` filters discovery to audio effects only: VST3 classes are queried via `IPluginFactory2::getClassInfo2` and kept only when `subCategories` contains the case-insensitive `|`-delimited token `"Fx"` (`vst3/module.rs::effect_classes`, skipping modules/classes lacking `IPluginFactory2` or failing `getClassInfo2`), and CLAP descriptors are kept only when `features` contains `"audio-effect"` case-insensitively (`scan.rs`). Explicit-path operations (`Vst3Plugin::load`, `ClapPlugin::load`, `scan::inspect` used by `PresetSlot::resolve` and `Action::Locate`) remain unfiltered so `--test-plugin`, `--load-chain`, and already-saved presets continue to work.

### VST3 Hosting (`crates/astral-plugin-host/src/vst3/`)

- **Single control thread**: All module loading, factory calls, COM instantiation, activation, state capture/restore, editor loops, and teardown execute on one dedicated `"VST3 control"` thread initialized with `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2`.
- **Windows verbatim `\\?\` normalization (`vst3/module.rs`)**: `strip_windows_verbatim()` strips `\\?\` from drive paths (`\\?\C:\...` → `C:\...`) and `\\?\UNC\...` (`\\server\share\...`) when UTF-16 length `< 260`, preventing companion-resource lookup failures in plugins that reject verbatim prefixes while preserving `\\?\` for paths `>= 260` UTF-16 code units and `\\?\Volume{...}\` paths.
- **Module caching & unloading**: `Control::module()` shares one `Rc<Module>` across all instances with the same normalized canonical path. The last instance releasing its COM pointers triggers `ExitDll` (Windows) / `ModuleExit` (Linux) / `bundleExit` (macOS) before `libloading::Library` unloads.
- **`IHostApplication` & `IComponentHandler` (`vst3/instance.rs`)**: `getName` returns `"AstralAudio"`. `createInstance` constructs `IMessage` and `IAttributeList` **only** when `editor_messages == true` (dedicated editor instances, never playback processors, avoiding allocation on the audio path). `performEdit` records normalized values into lock-free `Edits`; `restartComponent(kParamValuesChanged)` sets a deferred refresh flag drained outside the callback.
- **Audio bus negotiation, `kAux` sidechain, & processing**: Negotiates stereo (`kStereo`) main input/output buses in 32-bit float (`kSample32`, `kRealtime`). `Instance::aux_input()` scans audio input buses `1..count.min(64)` for the first `BusTypes_::kAux` bus with `1` (mono) or `2` (stereo) channels, activates it during `prepare_buses` for playback (falling back to `None` if activation fails), and deactivates all other extra audio buses. `AuxBuffers` copies incoming sidechain blocks into isolated preallocated `left`/`right` buffers (mono downmixes `(L + R) * 0.5`; disconnected or length-mismatched blocks are zeroed with `silenceFlags = (1 << numChannels) - 1`). Caches `getLatencySamples()` on activation and aliases the engine's main `&mut [f32]` slices in place via pre-allocated `Buffers`. Reset toggles `setProcessing(0)`/`setProcessing(1)` when implemented (`kNotImplemented` is accepted).
- **PDC & wet/dry**: `FxChain::new` reads `plugin.latency_samples()` and allocates a per-slot `DelayLine` clamped to `DEFAULT_MAX_PDC = 16_384` samples. `Plan::compile` aligns parallel paths across nodes and sends. Dry history stays warm even at 100% wet so live bypass toggles keep timing aligned.
- **Editor lifecycle (`vst3/editor.rs`, `vst3/edits.rs`, `vst3/mirror.rs`, `window.rs`)**:
  - For **in-process** editors, `astral-app` permits **one** open editor at a time (`editing: Option<(u32, usize)>`) and blocks structural, device, file, scan, save, and engine-stop actions while it is open (deleting the edited channel calls `end_edit()` first).
  - `SlotControls::set_keep_active(true)` keeps processing the plugin even when bypassed/dry and parks the processor inside `SlotControls` if a stream restarts while the editor is open (`resume()` restores it without teardown).
  - `Vst3Editor::run` spawns a dedicated editor `Instance` with `editor_messages: true`, loads initial `Vst3State`, connects its `Edits` to playback's `Edits` for live lock-free parameter forwarding (`IParameterChanges` with per-ID coalescing via `AtomicU64`), and opens a `mirror::Session` (`16 × 256`-frame `rtrb` ring gated by odd/even `generation`).
  - The editor runs in a standalone DPI-aware Win32 window (`WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX`, no `SetParent` embedding), handles `IPlugFrame::resizeView` and `IPlugViewContentScaleSupport`, pumps audio blocks and Win32 messages (capped at 128 messages per pump with up to 10 ms `MsgWaitForMultipleObjects`), and on close returns `Vst3State`, which `astral-app` saves back into the slot and flushes to `last_session.json`.

### Out-of-Process VST3 Isolation (`crates/astral-vst-host/`)

When **Settings → Sandbox VST3 (experimental)** (`app_state.json`: `sandbox_vst3`, default `false`) is enabled, newly loaded VST3 inserts spawn a dedicated `astral-vst-host.exe` child process located next to `astral-app.exe`. Existing in-process inserts and all CLAP inserts remain untouched.

> [!NOTE]
> This is **process isolation** for crash/hang resilience, not an OS security sandbox. The worker runs under the current user account and loads native VST3 code directly.

- **Control plane (`protocol.rs`, `client.rs`, `main.rs`)**: Length-prefixed JSON frames (max `16 MiB`) over a local Named Pipe (`\\.\pipe\astral-vst-<pid>-<seq>`, `first_pipe_instance(true)`, `reject_remote_clients(true)`), launched with `CREATE_NO_WINDOW` (`0x08000000`) and `--pipe \\.\pipe\<name>`. `Client` runs a single-threaded Tokio runtime on a dedicated `"vst-control"` thread (never inside Tauri's runtime).
- **Audio transport (`shm.rs`)**: Single-flight worker-internal **SHM v3** (`Local\AstralVstShm_<pid>_<seq>`, magic `b"AVST"`, version `3` — strictly internal to `astral-vst-host` and distinct from `Global\AstralAudio_Shm_v2`), containing header (including `sidechain_present: AtomicU32`) + `256`-slot SPSC parameter-edit ring (`ParamChange { id: u32, value: f64 }`) + **6 preallocated stereo `f32` planes** (2 main input + 2 main output + `sc_left`/`sc_right` key input). `Insert::load()` selects **hybrid event-driven waiting** (`AudioClient::create()`): after processing a block, the worker spins briefly (`WORKER_SPIN_BUDGET = 250 µs`) so active streams stay ultra-responsive, then parks in `WaitForSingleObject(ready, WORKER_EVENT_WAIT_MS = 100)` on a Win32 named auto-reset event (`Local\..._ready` / `_done`), dropping idle wakeups from ~10,000/s to ~10/s (with instant wake on `Worker::drop`). Legacy counter-only polling (`AudioClient::create_polling()`, sleeping `1 ms` when idle) remains available in `shm.rs`. Latest verified `tests/audio.rs::round_trip` latency at 48 kHz / 256 frames is `1 µs` median / `1.1 µs` P95 / `1.1 µs` P99 with `0` bypasses.
- **Bounded timeout & dry bypass (`Insert::process_with_sidechain`)**: Audio calls `process_block_with_sidechain` with a `4 ms` timeout further clamped to `75%` of the current block duration (`4.0 ms` at 256 frames / 48 kHz). Key audio is copied into `sc_left`/`sc_right` only when `has_sidechain` is true and a key slice is supplied (`sidechain_present` cleared to `0` otherwise so stale samples cannot leak). Any timeout, short slice, stale completion, fault, or non-`Ready` worker state returns immediately with dry passthrough audio and increments `bypass_count()`.
- **Crash detection, state caching & reload (`insert.rs`, `console/recovery.rs`)**:
  - The `"vst-control"` supervisor polls every `100 ms`, checking child exit, `probe.faulted()`, and hung DSP (`request_seq != completed_seq` unchanged for `> 2 s`).
  - Last-known-good `Vst3State` is cached on load, `SetState`, editor close, and periodic `GetState` polling (`2 s` cadence, or `300 ms` after `SetParam`).
  - On crash/hang, the UI marks the slot `Crashed` with a `Reload` button (context menu + inline status bar). `recovery::Recovery` wraps inserts in `AtomicPtr`-swapped `Processor` handles (whose `Prepared` wrapper forwards `process_with_sidechain`) so reloading a crashed slot replaces only that insert, republishes the channel's `FxChain` (recalculating PDC), sets `reroute_pending` when sidechains are active, and preserves both neighboring plugins' live DSP state and `sidechain_source` bindings.
- **Standalone editors (`audio.rs`)**: `OpenEditor` spawns a `"vst-editor"` thread inside the worker running `Vst3Editor::run_with_close` in a standalone Win32 window (no `SetParent` embedding). While live, `astral-app` calls `handle.toggle_editor()` directly without locking `Console::editing`. The supervisor polls `EditorStatus` and returns final `Vst3State` on close.
- **Sidechain (`kAux`) support**: `Payload::Info` exposes `has_sidechain`, propagated through `Insert::has_sidechain()` and `Handle::has_sidechain()`. `Worker::attach_with_sidechain` passes `Some(key)` to `Vst3Plugin::process_with_sidechain` when `sidechain_present != 0` and the plugin has an active `kAux` bus (`None` otherwise for silent fallback). `Action::SetInsertSidechain` and the UI `SC` selector work identically on sidechain-capable sandboxed VST3 inserts.

### CLAP Hosting (`crates/astral-plugin-host/src/clap.rs`, `clap/editor.rs`)

- Each CLAP instance owns a dedicated control thread for loading, activation, `request_callback` / `request_flush` handling, state, native Win32 GUI (`WIN32` embedded or floating), and teardown.
- **Audio-port classification & sidechain (`classify_ports()`, `query_layout()`)**: Queries `PluginAudioPorts` (`AudioPortFlags::IS_MAIN`). Port `0` must be the stereo main input (rejects `IS_MAIN` on ports `>= 1`, non-stereo main ports, non-single-stereo outputs, multi-input plugins lacking a 1/2-channel aux port, `> 64` ports, or `> 64` extra channels). Selects the first mono or stereo non-main input port (`>= 1`) as `AuxInput`. Standard stereo-only plugins (1 main stereo input, 1 stereo output) keep identical behavior and allocate no aux buffers.
- **Preallocated buffers & zero-alloc processing (`AuxBuffers`, `build_audio_buffers()`)**: Allocates `AuxBuffers` (stereo or mono, downmixing stereo key `(l + r) * 0.5` for mono aux) and dedicated zeroed `extra_planes` for any additional non-main, non-aux input ports during `try_prepare()`. `build_audio_buffers()` uses fixed stack-allocated pointer and `clap_audio_buffer` tables (zero heap allocations, mutexes, or OS calls in `process`), assigns `data32` after populating pointers (Stacked/Tree Borrows sound), sets `constant_mask` on silent aux/extra ports, clears disconnected/mismatched/unused blocks every frame to prevent stale leaks, and pairs main ports in-place only when mutually advertised via `in_place_pair`.
- **Capability wiring**: `ClapPlugin::load()` performs a non-fatal port query so `has_sidechain()` is known immediately (`try_prepare()` confirms and updates it). `crates/astral-app/src/chain.rs` propagates `Editor::Clap(editor, has_sidechain)`, `Audio::has_sidechain()` accepts `Editor::Clap(_, true)`, and `Action::SetInsertSidechain` enables routing for both VST3 and CLAP inserts that advertise an aux input.
- Latency is cached via `PluginLatency` at activation; reset calls the core CLAP reset callback.

## UI Layer and Tauri IPC

- **Packaging & security ([crates/astral-app/tauri.conf.json](../crates/astral-app/tauri.conf.json))**: Builds `ui/` with `npm --prefix ui run build` (`tsc --noEmit && vite build`) into `ui/dist`. CSP allows `default-src 'self'; connect-src ipc: http://ipc.localhost; style-src 'self' 'unsafe-inline'`. Window capability `"mixer"` grants `core:event:allow-listen` and `core:event:allow-unlisten`.
- **Window & tray lifecycle ([crates/astral-app/src/mixer.rs](../crates/astral-app/src/mixer.rs))**:
  - Closing the mixer window prevents app exit and **destroys** the WebView (`w.destroy()`) to drop UI memory overhead while audio and virtual cables keep running.
  - The tray menu provides **Show Mixer**, **Monitor** (checkbox), **Scenes** submenu, and **Quit** (which runs `release_all_apps`, `flush_session`, tears down hotkeys/MIDI, stops audio, and exits).
  - Left-clicking the tray icon opens or focuses the mixer window.
- **State flow**: Large/opaque plugin blobs (`state`, `component_state`, `controller_state`) are **never** sent to the WebView. `Console::snapshot()` sends strip metadata, per-slot sidechain/sandbox status (`has_sidechain`, `sidechain_source`, `sandboxed`, `sandbox_error`, `sandbox`, `editing`), plugin index entries, search paths, engine/monitor/`sandbox_vst3`/startup flags, `LatencyInfo`, `active_scene`, and `copied_insert`.
- **Backend events emitted to `"mixer"`**:
  - `changed` (`string | null`): Sent after hotkey/MIDI actions, tray Monitor toggles, editor close, or output-device disconnects; triggers UI re-hydration.
  - `bindings-changed` (`BindingsState`): Sent when bindings or learn state change.
  - `peaks` (`Array<[channel_id, [left, right]]>`): Sent roughly every `33 ms` while the window is open and engine is running; applied directly to CSS variables `--p0` / `--p1` on `#meter-<id>` without React re-renders.
  - `latency` (`LatencyInfo | null`): Sent only when `LatencyInfo` changes.
- **Tauri commands registered in `mixer.rs`**:
  - State & settings: `get_state_snapshot`, `get_autostart`, `set_autostart`, `cable_status`, `change`, `choose`
  - Devices & apps: `list_app_audio_sessions`, `list_input_devices`, `set_channel_input`, `list_asio_drivers`, `open_asio_download_page`, `list_output_devices`, `set_channel_output`
  - Strip & insert editing: `set_channel_color`, `set_channel_fx_bypass`, `set_channel_mode`, `duplicate_insert`, `copy_insert`, `paste_insert`, `duplicate_fx_chain`, `edit`
  - Scenes: `list_scenes`, `save_scene`, `create_empty_scene`, `load_scene`, `delete_scene`
  - Bindings & MIDI: `list_bindings`, `set_binding`, `set_binding_cue`, `preview_cue`, `remove_binding`, `clear_all_bindings`, `list_midi_inputs`, `set_midi_input`, `start_binding_learn`, `cancel_binding_learn`
