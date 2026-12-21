# AstralAudio

AstralAudio is a Windows 11 virtual audio mixer and router with a kernel-mode virtual audio cable driver, lock-free real-time DSP engine, and native VST3/CLAP plugin hosting. It is designed for routing desktop apps, microphones, and hardware devices through low-overhead virtual cables and FX chains—for example, mixing a mic and browser audio into a virtual microphone for Discord or streaming while keeping separate speaker or headphone monitoring.

> [!NOTE]
> AstralAudio is currently under active development (`0.1.0`). The driver requires Windows test signing (`testsigning on`) and is intended for isolated Windows 11 x64 testing environments.

## Key Specifications

| Spec | Value |
| --- | --- |
| Target platform | Windows 11 x64 (Rust edition `2024`, Node 24 frontend build, WebView2 runtime) |
| Virtual cables | 8 full-duplex stereo cables (`ROOT\ASTRALAUDIO_VAD`, service `AstralAudioVad`) |
| Driver ↔ host IPC | Shared-memory ring buffer ABI v2 (`Global\AstralAudio_Shm_v2`, 529,472 bytes, 48 kHz, 2 ch, IEEE binary32, 4,096 frames per direction per slot) |
| Driver pin formats | 48,000 Hz stereo only: 32-bit IEEE float (default) and 16/24/32-bit signed PCM |
| Engine block size | 256 frames in `astral-app` (CLI `--passthrough` defaults to 256; configurable `1..=65536`) |
| Plugin formats | Native VST3 (`vst3` `0.3.0`) and CLAP (`clack-host` / `clack-extensions` `0.2.0`) |
| Default PDC ceiling | 16,384 samples per incoming path (`DEFAULT_MAX_PDC`) |
| UI shell | Tauri v2 (`custom-protocol`, `tray-icon`) with embedded React 19 + TypeScript + Vite 8 + Tailwind CSS v4 frontend |

## Implemented Features

- **Lock-free real-time audio engine (`astral-engine`)**: Fixed-capacity pre-allocated buffers, `rtrb` SPSC rings, `arc-swap` chain publishing, stereo sample-rate conversion (`StereoResampler`) with ring-fill drift control, per-path plugin delay compensation (PDC), pre/post-fader sends, cycle detection, signal modes (`Stereo`, `Left`, `Right`, `Mono`), mute, solo, pan, per-channel FX bypass, and an optional −0.3 dBFS output safety limiter (`safety_limit`).
- **8 virtual cables over SHM ABI v2 (`driver/`, `astral-io`)**: Kernel-mode PortCls/WaveRT driver (`AstralAudioVad`) exposing 8 render/capture endpoint pairs over a single shared-memory section with atomic single-client ownership (`pool_flags` + `owner_pid`), generation-acked enable/disable handshakes, process-exit crash recovery, render heartbeat counters, and xrun counters.
- **Output monitoring split (`astral-app`, `astral-io`)**: Real `Role::Output` buses feed `Virtual Mic` virtual cables post-fader while paired shadow output buses own physical hardware devices. The global **Monitor** toggle mutes only shadow outputs set to **Follow Monitor**, leaving virtual cables and **Independent** outputs live.
- **Per-app source routing & automatic cable pooling (`astral-io`, `astral-app`)**: Enumerates active/inactive non-system Windows render audio sessions via `IAudioSessionManager2`, routes apps via `Windows.Media.Internal.AudioPolicyConfig` (`SetPersistedDefaultAudioEndpoint`), auto-allocates and reuses cables from the 8-cable pool with rollback on failure, handles multi-process/stale-PID resets by executable path, strips transient auto-cables on save, and resets bound apps on clean exit.
- **Native VST3 and CLAP hosting (`astral-plugin-host`)**: Folder scanning with custom search paths, Windows verbatim `\\?\` path normalization for VST3 modules, shared module handles, stereo float32 processing, latency caching, JSON + base64 state persistence, and native Win32 editor windows (one open at a time) with live VST3 parameter edit forwarding and mirrored audio.
- **Mixer UI, scenes, and bindings (`astral-app`)**: Drag-and-drop channel reordering, right-pinning, color accents, routing matrix view, copy/duplicate/paste inserts and FX chains, saved scenes with tray menu switching, global Windows hotkeys and WinMM MIDI input bindings with learn mode, auto-save (`last_session.json`), live xrun/latency readouts, and optional minimize-to-tray launch on Windows startup.

## Known Limitations & Planned / Out-of-Scope Items

- **Test-signed driver**: `AstralAudioVad` is test-signed only; Secure Boot must be disabled and `testsigning on` enabled to load it.
- **48 kHz virtual cable clock**: Virtual cables require a 48,000 Hz playback clock (the driver advertises 48 kHz stereo only).
- **Per-app routing caveats**: Uses the undocumented `Windows.Media.Internal.AudioPolicyConfig` WinRT factory. Some apps must be paused/resumed or restarted after switching endpoints. Force-killing `astral-app` leaves routed apps stuck on a virtual cable override in Windows.
- **No dynamic OS default-device hot-migration**: `OutputSource::Default` and `InputSource::Default` resolve the Windows default device when the stream starts and do not automatically migrate when Windows changes defaults mid-stream.
- **Unfiltered plugin scans**: VST3 scanning selects all `"Audio Module Class"` entries without excluding instrument subcategories; CLAP scanning does not filter by plugin features. Instruments appear in insert scans.
- **Not currently implemented**: Host automation lanes, MIDI note/CC routing to plugins, dynamic plugin sample-rate restarts without rebuilding the chain, and multi-instance host locking (a second running instance fails to claim SHM ABI v2 with `ShmError::Busy`).
- **One native editor at a time**: `astral-app` permits only a single open plugin editor window at once and locks structural mutations until it closes.

## Quick Start

From the repository root on Windows 11 x64 (with Node 24, Rust MSVC toolchain, and WebView2 Runtime installed):

```powershell
# 1. Install frontend dependencies and build the embedded UI assets
npm --prefix crates/astral-app/ui ci
npm --prefix crates/astral-app/ui run build

# 2. Run the desktop mixer (launching with no arguments opens the Tauri UI)
cargo run -p astral-app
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
astral-app --passthrough [--buffer-size N]    # Default-device passthrough monitor (0.5x gain)
astral-app --load-chain FILE.json [--plugin PATH | --open-editor PATH]... [--save-chain FILE.json]
astral-app --help | -h                        # Print usage
```

(`--smoke` is also accepted as an unlisted flag to list devices and verify an in-process chain swap with stereo gain.)

> [!WARNING]
> Scanning, testing, and loading plugins or preset files execute native code in-process. Only use trusted plugins and trusted `.astral` / `.json` preset files.

## Documentation

- [Architecture](docs/architecture.md) — Crate boundaries, real-time DSP path, SHM ABI v2, output/shadow monitoring, per-app routing & cable pool, VST3/CLAP hosting, and WebView2 IPC.
- [Configuration](docs/configuration.md) — On-disk file locations, complete JSON schemas, defaults, fallback behavior, copyable examples, and transient state exclusion.
- [Build and Install](docs/build-and-install.md) — Prerequisites, UI & release builds, test commands (including ignored live tests and `node --test`), driver build/install/update/uninstall, and resetting app audio endpoints.
- [Usage and Troubleshooting](docs/usage-and-troubleshooting.md) — Step-by-step routing workflows and known caveats/troubleshooting recipes.

For repository-level agent/contributor conventions, see [AGENTS.md](AGENTS.md). Crate-local notes also exist at [crates/astral-app/README.md](crates/astral-app/README.md), [crates/astral-plugin-host/README.md](crates/astral-plugin-host/README.md), and [driver/sysvad/README.md](driver/sysvad/README.md) (note that some older sections in those files lag behind the current ABI v2 and editor implementations; the docs under `docs/` reflect the current code).
