# AstralAudio

AstralAudio is a Windows 11 virtual audio mixer and router with a kernel-mode virtual audio cable driver, lock-free real-time DSP engine, native VST3/CLAP plugin hosting, optional out-of-process VST3 isolation (`astral-vst-host.exe`), VST3 (`kAux`) and CLAP (`aux`) sidechain routing, and a user-space Virtual ASIO COM DLL bridge for DAWs. It is designed for routing desktop apps, microphones, and hardware devices through low-overhead virtual cables and FX chains—for example, mixing a mic and browser audio into a virtual microphone for Discord or streaming while keeping separate speaker or headphone monitoring.

> [!NOTE]
> AstralAudio is currently under active development (`0.5.2`). The driver requires Windows test signing (`testsigning on`) and is intended for isolated Windows 11 x64 testing environments.
>
> **`v0.5.2` release highlight:** Fixes high-frequency harmonic distortion on non-48 kHz → 48 kHz virtual-cable resampling (`crates/astral-engine/src/resample.rs` Catmull-Rom interpolator; 15 kHz harmonic on a half-scale 5 kHz sine at 44.1 → 48 kHz dropped from −48.5 dB to −172.4 dB). **No driver reinstall or re-sign is required.** See [Changelog](docs/changelog.md).

## Key Specifications

| Spec | Value |
| --- | --- |
| Target platform | Windows 11 x64 (Rust edition `2024`, Node 24 frontend build, WebView2 runtime) |
| Virtual cables | 8 full-duplex stereo cables (`ROOT\ASTRALAUDIO_VAD`, service `AstralAudioVad`) |
| Driver ↔ host IPC | Shared-memory ring buffer ABI v2 (`Global\AstralAudio_Shm_v2`, 529,472 bytes, 48 kHz, 2 ch, IEEE binary32, 4,096 frames per direction per slot) |
| Driver pin formats | 48,000 Hz stereo only: 32-bit IEEE float (default) and 16/24/32-bit signed PCM |
| Engine block size | 256 frames in `astral-app` (CLI `--passthrough` defaults to 256; configurable `1..=65536`) |
| Plugin formats | Native VST3 (`vst3` `0.3.0`) and CLAP (`clack-host` / `clack-extensions` `0.2.0`), plus optional out-of-process VST3 worker (`astral-vst-host.exe`) |
| VST3 isolation IPC | Length-prefixed JSON over Named Pipe (`\\.\pipe\astral-vst-<pid>-<seq>`, max 16 MiB) + worker-internal SHM v3 (`Local\AstralVstShm_<pid>_<seq>`, 6 stereo `f32` planes incl. sidechain) |
| Virtual ASIO bridge | User-space ASIO v2.3 COM DLL (`astral_virtual_asio.dll`, `Global\AstralAudio_VirtualAsio_v1` with `Local\` fallback, 4 in / 4 out, host-clocked `BlockReady` event, `regsvr32`) |
| Default PDC ceiling | 16,384 samples per incoming path (`DEFAULT_MAX_PDC`) |
| Automated tests | 163 passed, 0 failed, 11 ignored (`cargo test --workspace` baseline; +2 resample regression tests in `v0.5.2`) + 4 passed (`node --test` UI checks) |
| UI shell | Tauri v2 (`custom-protocol`, `tray-icon`) with embedded React 19 + TypeScript + Vite 8 + Tailwind CSS v4 frontend |

## Implemented Features

- **Lock-free real-time audio engine (`astral-engine`)**: Fixed-capacity pre-allocated buffers, `rtrb` SPSC rings, `arc-swap` chain publishing, stereo sample-rate conversion (`StereoResampler` with `reset`/`set_rates` for clean rate changes) with occupancy-based drift control (250 ms EMA, `±1,000 ppm`, shared L/R fractional position), per-path plugin delay compensation (PDC), pre/post-fader sends, sidechain key routing (`route_with_sidechains()` with DAG cycle rejection), signal modes (`Stereo`, `Left`, `Right`, `Mono`), mute, solo, pan, per-channel FX bypass, and an optional −0.3 dBFS output safety limiter (`safety_limit`).
- **8 virtual cables over SHM ABI v2 (`driver/`, `astral-io`)**: Kernel-mode PortCls/WaveRT driver (`AstralAudioVad`) exposing 8 render/capture endpoint pairs over a single shared-memory section with atomic single-client ownership (`pool_flags` + `owner_pid`), generation-acked enable/disable handshakes, process-exit crash recovery, startup-only 960-frame capture priming with occupancy-based ASRC and local drop accounting (`LiveStream::discarded_capture_frames()`), render heartbeat counters, and xrun counters.
- **Output monitoring split (`astral-app`, `astral-io`)**: Real `Role::Output` buses feed `Virtual Mic` virtual cables post-fader while paired shadow output buses own physical hardware devices. The global **Monitor** toggle mutes only shadow outputs set to **Follow Monitor**, leaving virtual cables and **Independent** outputs live.
- **Per-app source routing & automatic cable pooling (`astral-io`, `astral-app`)**: Enumerates active/inactive non-system Windows render audio sessions via `IAudioSessionManager2`, routes apps via `Windows.Media.Internal.AudioPolicyConfig` (`SetPersistedDefaultAudioEndpoint`), auto-allocates and reuses cables from the 8-cable pool with rollback on failure, handles multi-process/stale-PID resets by executable path, strips transient auto-cables on save, records an atomic crash-cleanup journal (`active_app_routes.json`) recovered on relaunch after acquiring the single-instance lock, and resets bound apps on clean exit.
- **Sample-rate independence & decoupled clock (`astral-io`, `astral-engine`)**: Virtual cables stay fixed at 48,000 Hz stereo internally, while non-48 kHz physical endpoints (44.1 / 96 kHz, etc.) are resampled transparently on the host side via `StereoResampler` (`CaptureSlot` / `OutputSink`). `select_clock(...)` prefers a compatible bound/default output or 48 kHz `AstralAudio Virtual Audio Device` endpoint and falls back to `ClockChoice::Timer(48_000)` (high-resolution Windows waitable timer via `CreateWaitableTimerExW`, with `park_timeout` fallback) when no 48 kHz endpoint or physical output exists. `DefaultDeviceWatcher` registers an `IMMNotificationClient` on a dedicated `"default-device-watch"` MTA thread for `eConsole` render/capture changes (allocation-free, mutex-free callback using atomic flags + `Thread::unpark()`). `astral-app` debounces bursts (`350 ms`) and gracefully rebinds active `OutputSource::Default` / `InputSource::Default` channels across sample-rate changes (deferring while an in-process editor is open) without disrupting `Monitor`, `follow_monitor`, FX chains, sidechains, or virtual cables.
- **Optional switchable `WASAPI / ASIO` audio backend (`astral-io`, `astral-app`)**: Default builds stay `WASAPI`-only with zero Steinberg ASIO SDK dependencies. Enabling Cargo feature `asio` (`--features astral-app/asio` or `--features astral-io/asio`) unlocks a duplex ASIO backend driven by a single driver callback/clock (`StereoResampler` bridges non-48 kHz driver rates to 48 kHz virtual cables). Driver discovery reads `HKLM\SOFTWARE\ASIO` directly without loading third-party ASIO COM DLLs (preventing conflicts with a live `asioDrivers` singleton) and filters out `AstralAudio Virtual ASIO` to prevent self-loopback. `app_state.json` persists `audio_backend` and remembers the last selected `asio_device` across `WASAPI` ↔ `ASIO` switches; switching to `ASIO` falls back cleanly to `WASAPI` if opening the driver fails, and `DefaultDeviceWatcher` auto-rebind is suppressed while `ASIO` is active.
- **Virtual ASIO COM DLL bridge (`astral-virtual-asio`)**: Clean-room ASIO v2.3 user-space COM DLL (`astral_virtual_asio.dll`, `CLSID {B7A4E921-5C3D-4F18-9E2A-61D4B8F02C37}`, registered via `regsvr32`) exposing 4 in / 4 out channels (2 stereo pairs per direction, `48 kHz` `f32`, `8192`-frame lock-free rings, buffer sizes `64..=1024`, preferred `256`) over dedicated SHM (`Global\AstralAudio_VirtualAsio_v1`, with `Local\` fallback) and a host-clocked `BlockReady` event. Exchanged strictly before local keybind cues in `astral-io` so cues never leak into DAW capture.
- **Monitor-only keybind audio cues (`astral-io`, `astral-app`)**: Deterministically synthesized, click-free 48 kHz stereo built-in cues (`mute_on`, `mute_off`, `toggle`) plus bounded custom `.wav` playback (max `16 MiB` / `5 s`, auto-resampled to 48 kHz on the control thread), mixed strictly after `cables.write()` and `virtual_asio.exchange()` so cues play only in physical headphones/monitor outputs and never leak into virtual cables, Virtual ASIO capture, sends, or FX chains. `MuteOn` auto-pairs with `MuteOff` on unmute/toggle-off; global `cues_enabled` / `cue_volume_db` (default `-18.0 dB`) persist in `app_state.json` and per-binding cues persist optionally in `bindings.json`.
- **Native VST3 and CLAP hosting (`astral-plugin-host`)**: Effect-only folder scanning (`Settings::scan()` filters VST3 via `IPluginFactory2::getClassInfo2` for the `Fx` token and CLAP descriptors for `"audio-effect"`, while explicit-path loads remain unfiltered), custom search paths, Windows verbatim `\\?\` path normalization for VST3 modules, shared module handles, stereo float32 processing, VST3 (`kAux`) and CLAP (`aux` input port) stereo/mono sidechain detection and activation (silent fallback when disconnected), latency caching, atomic JSON + base64 state persistence, and native Win32 editor windows with live VST3 parameter edit forwarding and mirrored audio.
- **Optional VST3 process isolation (`astral-vst-host`)**: Opt-in **Settings → Sandbox VST3 (experimental)** (`sandbox_vst3: false` by default in `app_state.json`) spawns one `astral-vst-host.exe` worker per newly loaded VST3 insert (leaving CLAP and existing in-process inserts untouched). Uses a Named Pipe JSON control plane, preallocated worker-internal SHM v3 (`6` stereo `f32` planes incl. `sc_left`/`sc_right` + `sidechain_present` flag, distinct from `Global\AstralAudio_Shm_v2`) with a 256-slot parameter-edit ring, **hybrid event-driven waiting** (`AudioClient::create()`: `WORKER_SPIN_BUDGET = 250 µs` post-block spin + `WaitForSingleObject` `100 ms` on Win32 named auto-reset events, dropping idle wakeups from ~10,000/s to ~10/s), bounded timeout (`min(4 ms, 75% of block)`) with instant dry bypass (`1 µs` median / `1.1 µs` P95 / `1.1 µs` P99, 0 bypasses in `tests/audio.rs::round_trip`), `kAux` sidechain transport, crash/hang detection, last-known-good state caching, UI `Crashed` badge + `Reload` button, and standalone editor windows (no `SetParent` embedding). This provides **process isolation for crash resilience, not an OS security sandbox**.
- **Sidechain support (`astral-engine`, `astral-plugin-host`, `astral-vst-host`, `astral-app`)**: Compact `SC` source selector on in-process VST3, sandboxed VST3, and CLAP inserts that advertise an active stereo or mono auxiliary input bus/port, preallocated key buffers, post-fader key taps, DAG cycle rejection (self-loops, mutual cycles, and cycles involving ordinary sends), backward-compatible `sidechain_source` persistence in session/scene/chain JSON (omitted when `None`), preservation across sandboxed worker crash/reload, and automatic cleanup on source channel or slot deletion.
- **Mixer UI, scenes, and bindings (`astral-app`)**: Drag-and-drop channel reordering, right-pinning (`.zone-pinned` aligned to `data.engine_running`, `max-width: 70%`), color accents, routing matrix view, copy/duplicate/paste inserts and FX chains, saved scenes with tray menu switching, global Windows hotkeys and WinMM MIDI input bindings with learn mode and stable `u32` IDs for channels, sends, and inserts (`bindings.json` schema **v3** with automatic v1/v2 migration preserving `cue` fields), atomic safe config and preset persistence (`settings.json`, `app_state.json`, `bindings.json`, `last_session.json`, `SessionPreset::save`, `ChainPreset::save`), GUI single-instance mutex (`Local\AstralAudio_SingleInstance`), live xrun/latency readouts, and optional minimize-to-tray launch on Windows startup.

## Known Limitations & Backlog

- **Test-signed driver**: `AstralAudioVad` is test-signed only; Secure Boot must be disabled and `testsigning on` enabled to load it.
- **Driver-side WaveRT capture overrun bounds (`driver/`)**: Host-side capture sync (`cables.rs`) handles clock drift with startup-only priming and ASRC, and `CMiniportWaveRTStream` in `driver/sysvad/SimpleAudioSample/Source/Main/minwavertstream.cpp` now tracks capture metadata in a **16-slot** monotonic packet ring (`CaptureSlots = 16`, `[m_captureOldest, m_captureEnd)`) via `PublishCapturePackets` / `GetReadPacket` (with `*MoreData = m_captureNext < end`). Packets are still dropped/skipped only if the reader falls behind `min(intact, 16)` periods (counted in `m_captureStats.skipped` / `m_captureStats.unpublished` and ETW `AstralGap`, up to 16 gap records per stop). When `ByteDisplacement > m_ulDmaBufferSize`, `WriteBytes` retires invalidated packet bounds first and skips consuming SHM audio for the overwritten excess bytes—writing only the final DMA revolution (`<= m_ulDmaBufferSize`) while `UpdatePosition` keeps the full wall-clock position.
- **Process isolation, not a security sandbox**: `astral-vst-host.exe` isolates crashes/hangs into a separate process with instant dry bypass, but runs with the user's normal privileges and loads native plugin binaries directly. Keep `astral-vst-host.exe` in the same folder as `astral-app.exe` when enabling **Sandbox VST3 (experimental)**.
- **Per-app routing caveats (`Action::AppSource`)**: Uses the undocumented `Windows.Media.Internal.AudioPolicyConfig` WinRT factory. Some apps must be paused/resumed or restarted after switching endpoints. `Action::AppSource` is transient (not saved to session/scene JSON); if `astral-app` crashes or is force-killed, relaunching `astral-app` automatically recovers leftover overrides from `%APPDATA%\AstralAudio\active_app_routes.json` (resetting recorded PIDs and matching live processes by `exe_path`). During hot-swap, if cleaning up the previous app fails after routing the new app, `astral-app` logs `[app-pool] Warning: <App> is routed to Cable <N>, but cleanup of the previous app failed: <msg>` to stderr and surfaces that warning in the UI while keeping the new app cleanly tracked.
- **Scanner skips legacy VST3 without `IPluginFactory2`**: `Settings::scan()` skips VST3 modules/classes lacking `IPluginFactory2` (or failing `getClassInfo2`) because `subCategories` cannot be verified as `Fx`. Explicit-path loads (`--test-plugin`, `--load-chain`, saved presets, `Locate`) remain unfiltered.
- **Layout caveat**: `.zone-pinned` in the mixer UI is capped at `max-width: 70%` with horizontal overflow scrolling (`pinned_right` defaults to `role == "Output"`).
- **In-process editors & unimplemented features**: Only one **in-process** native plugin editor can be open at a time (blocking structural mutations until close; sandboxed VST3 inserts manage editors per worker process). Host automation lanes, MIDI note/CC routing to plugins, and dynamic plugin sample-rate restarts without rebuilding the chain are not currently implemented.

## Quick Start

From the repository root on Windows 11 x64 (with Node 24, Rust MSVC toolchain, and WebView2 Runtime installed):

```powershell
# 1. Install frontend dependencies and build the embedded UI assets
npm --prefix crates/astral-app/ui ci
npm --prefix crates/astral-app/ui run build

# 2. Run the desktop mixer (launching with no arguments opens the Tauri UI)
cargo run -p astral-app

# For release builds with optional VST3 process isolation, build both binaries together
# and keep target\release\astral-app.exe and target\release\astral-vst-host.exe in the same folder:
cargo build --release -p astral-app -p astral-vst-host
```

To use the 8 virtual cables, build and install `AstralAudioVad` on an isolated test-signing Windows 11 x64 machine (see [Build and Install](docs/build-and-install.md) for full prerequisites, certificate trust, and `bcdedit` steps):

```powershell
# Elevated 64-bit PowerShell (build package)
.\driver\sysvad\build.ps1

# After enabling testsigning, rebooting, and trusting package.cer:
.\driver\sysvad\install_vm.ps1 -Action Install
```

Verify the workspace headlessly:

```powershell
node --test crates/astral-app/ui/routing.test.mjs crates/astral-app/ui/xruns.test.mjs
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### CLI Modes

Passing arguments to `astral-app` runs headless/CLI modes instead of opening the Tauri UI (defined in [crates/astral-app/src/main.rs](crates/astral-app/src/main.rs)):

```text
astral-app                                    # Launch Tauri mixer UI
astral-app --minimized | --tray               # Launch minimized to system tray
astral-app --list-plugins [PATH]              # Scan default dirs (+ optional PATH)
astral-app --test-plugin PATH                 # Offline 48 kHz test of one .clap/.vst3
astral-app --smoke                            # Unlisted flag: list devices & verify FX chain swap/gain
astral-app --passthrough [--buffer-size N]    # Default-device passthrough monitor (0.5x gain)
astral-app --load-chain FILE.json [--plugin PATH | --open-editor PATH]... [--save-chain FILE.json]
astral-app --help | -h                        # Print usage
```

The companion worker binary accepts a single flag and is launched automatically by `astral-app`:

```text
astral-vst-host --pipe \\.\pipe\<name>
```

> [!WARNING]
> Scanning, testing, and loading plugins or preset files execute native code in-process. Only use trusted plugins and trusted `.astral` / `.json` preset files.

## Documentation

- [Changelog](docs/changelog.md) — Release notes, fixes, and driver-compatibility guidance (`v0.5.2`).
- [Architecture](docs/architecture.md) — Crate boundaries, real-time DSP path, SHM ABI v2, output/shadow monitoring, per-app routing & cable pool, VST3/CLAP hosting, and WebView2 IPC.
- [Configuration](docs/configuration.md) — On-disk file locations, complete JSON schemas, defaults, fallback behavior, copyable examples, and transient state exclusion.
- [Build and Install](docs/build-and-install.md) — Prerequisites, UI & release builds, test commands (including ignored live tests and `node --test`), driver build/install/update/uninstall, and resetting app audio endpoints.
- [Usage and Troubleshooting](docs/usage-and-troubleshooting.md) — Step-by-step routing workflows and known caveats/troubleshooting recipes.

For repository-level agent/contributor conventions, see [AGENTS.md](AGENTS.md). Crate-local notes also exist at [crates/astral-app/README.md](crates/astral-app/README.md), [crates/astral-plugin-host/README.md](crates/astral-plugin-host/README.md), [crates/astral-vst-host/README.md](crates/astral-vst-host/README.md), and [driver/sysvad/README.md](driver/sysvad/README.md).

## License

AstralAudio is licensed under the **GNU General Public License v3.0 or later** (`GPL-3.0-or-later`). See [LICENSE](LICENSE) for the full text.

Under the terms of GPLv3:
- You may use, study, modify, and fork this software freely.
- Any distributed derivative works must remain open-source under GPLv3.
- Commercial redistribution of builds is permitted only if you provide the complete corresponding source code free of charge (with no additional fee beyond the cost of physically performing source distribution, or at no charge when conveyed over a network) under the same license.

`GPL-3.0-or-later` is compatible with the GPLv3 licensing option of the Steinberg VST3 SDK.
