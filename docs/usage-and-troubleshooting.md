# Usage and Troubleshooting

## Common Workflows

### Route a Music Player or Browser into an Input Strip (Source Picker)

1. Confirm `AstralAudioVad` is installed and the engine status in the footer shows `Engine active · 48000 Hz` (or `Cables active · 48000 Hz`).
2. Start playback in the target app (e.g., Spotify, Brave, Chrome, VLC) so Windows creates an active render session for it.
3. On an `IN` strip, click the refresh button next to **Source** (or open the **Source** dropdown to auto-refresh).
4. Under **Apps (auto cable)**, choose the app. AstralAudio automatically:
   - Picks a free virtual cable from `Cable 1`–`Cable 8` (preferring one whose capture side is also free).
   - Routes the app's Windows persisted output (`eConsole` and `eMultimedia`) to that cable's render endpoint.
   - Displays `<App Name>` with an `auto · C<n>` badge beneath the dropdown.
5. Drag **Send** from that `IN` strip to a `BUS` or `OUT` strip (or toggle **Matrix** in the top toolbar to click intersection cells).
6. To stop capturing the app, click the `<App Name> auto · C<n>` pill → **Clear App Source**, right-click the strip → **Clear App Source**, or choose a hardware input / **System Default** / **None** in **Source**.

Note: Per-app assignments are **transient** and are not saved into scenes or `last_session.json`. On clean quit, AstralAudio resets all routed apps back to the Windows default device.

### Hot-Swap Apps on the Same Strip

With an app already assigned to an `IN` strip, open the **Source** dropdown and pick a different app:
- AstralAudio reuses the same `auto · C<n>` virtual cable slot (avoiding churn across the 8-cable pool).
- If routing the new app or binding the audio device fails, AstralAudio rolls back the new app and restores the previous app.
- On success, AstralAudio resets the previous app back to the Windows default output (clearing `eConsole`, `eMultimedia`, and `eCommunications`, including additional live PIDs sharing the same executable path).

### Mix Mic + App into a `Virtual Mic` for Discord or Streaming

1. Click **Add Input** if you need a second `IN` strip (for example, `Mic` and `Music/Browser`).
2. On `Mic`, select your physical microphone under **Hardware Inputs** (use signal mode **L**, **R**, or **M** if it is a mono interface channel).
3. On `Music/Browser`, select the app under **Apps (auto cable)** (or select a manual `Cable 1`–`Cable 8` under **Manual Cables (C1–C8)** and route that app manually in Windows Sound Volume mixer).
4. Click **Add Output** and rename the new strip (click its name), e.g., `Discord Mic`.
5. Set its **Playback Out** dropdown to **None** so it does not double up on your speakers/headphones.
6. Click the **Virtual Mic: Off** button on `Discord Mic` and choose an available cable (for example, `Cable 2` → Windows endpoint `Astral Virtual Mic 2`, or `Cable 4` → `AstralAudio Virtual Cable 4`).
   - Optionally right-click the button → **Rename cable alias...** to set a friendly local label inside AstralAudio (this does **not** rename the Windows endpoint).
7. Route sends from `Mic` and `Music/Browser` to `Discord Mic`.
8. In Discord / OBS, choose the matching Windows recording device (`Astral Virtual Mic 1/2` for Cables 1–2, or `AstralAudio Virtual Cable 3`–`8` for Cables 3–8).
9. Optionally send `Music/Browser` (and `Mic` if you want sidetone) to your `Master` or `Headphones` `OUT` strip separately.

Because `Virtual Mic` writes post-fader audio from the real `Output` bus, toggling global **Monitor** off mutes `Follow Monitor` physical speakers without cutting your `Discord Mic` feed.

### Set Up an `Independent` Headphones Output Bus

1. Click **Add Output** and rename it `Headphones`.
2. Set its **Playback Out** dropdown to your headphone hardware device.
3. Click the **Follow Monitor** toggle button on the `Headphones` strip so it switches to **Independent** (`follow_monitor: false`).
4. Route whichever strips/buses you want in your headphones to `Headphones` (e.g., via sends or the **Matrix** view).
5. Now toggling the top-right **Monitor** button (or tray **Monitor**, or a bound hotkey/MIDI button) mutes your `Follow Monitor` speaker output while `Headphones` and all `Virtual Mic` outputs keep playing uninterrupted.

Changing between **Follow Monitor** and **Independent** updates only that output's shadow bus mute flag in place—no stream restart or plugin interruption.

### Route a Sidechain Key to a VST3 or CLAP Effect (`SC`)

1. Insert a VST3 effect (in-process or sandboxed via `astral-vst-host.exe`) or a CLAP effect that advertises a stereo or mono auxiliary input bus/port (`kAux` / `aux`; e.g., a dynamic EQ or compressor).
2. On the insert row, use the compact **SC** dropdown to choose another channel as the post-fader key source (or **None** to disconnect and fall back to silent key input).
3. Cycles are rejected automatically—self-loops, mutual sidechain loops, and cycles combining ordinary sends with sidechains return an error and roll back.
4. Deleting the source channel or removing the insert slot cleans up the sidechain binding automatically; moving a slot shifts/carries its binding and rolls back if it would introduce a cycle. Sandboxed worker crash/reload preserves the `sidechain_source` binding.

### Use Experimental VST3 Process Isolation (`Sandbox VST3`)

1. Build or deploy `astral-vst-host.exe` in the **same folder** as `astral-app.exe`.
2. Toggle **Settings → Sandbox VST3 (experimental)** (persisted as `sandbox_vst3` in `app_state.json`; default `false`).
3. Only **newly loaded** VST3 inserts use worker processes; CLAP inserts and already-loaded in-process inserts remain untouched.
4. Click the plugin name while the engine is running to toggle its standalone Win32 editor window (no `SetParent` embedding). Sidechain-capable VST3 inserts expose the same **SC** selector over worker-internal SHM v3.
5. If a worker crashes or hangs, audio bypasses dry immediately and the slot displays a **Crashed** badge with a **Reload** button (also in the right-click menu). Reloading restarts the worker with the last-known-good cached state while keeping neighboring plugins' live DSP state and `sidechain_source` bindings intact.

### Everyday Mixer Shortcuts & Controls

- **Rename**: Click a strip's name to edit inline (`Enter` saves, `Esc` cancels).
- **Reorder / Route / Insert**: Drag a strip's grip handle to reorder or pin across zones; drag a plugin from the left browser or between slots to insert/move; drag **Send** onto a destination strip to route. Keyboard drag: focus a grip, press `Space`, move with arrow keys, press `Space` to drop or `Escape` to cancel.
- **Duplicate / Copy-Paste FX**: Right-click an insert for **Copy Plugin**, **Duplicate**, or **Duplicate to…**, or hold `Ctrl` / `Alt` while dragging an insert slot to duplicate it; drag the rack's save handle to another strip to duplicate the entire FX chain, or click it to save a `.astral` / `.json` chain file.
- **Reset controls**: Double-click or `Alt+Left-Click` a fader, pan slider, send slider, or wet slider to reset (`0 dB`, `C`, `100%`). In **Matrix**, `Alt+Click` resets a send to `0.0 dB`, scroll wheel trims by `±0.5 dB`, click adds/removes a send, and right-click opens Pre/Post, mute, preset levels, and binding learn.
- **Bindings**: Right-click mute, solo, FX bypass, fader, pan, send level/mute, insert bypass/wet, **Monitor**, or a scene to learn a global Windows hotkey or MIDI CC/Note binding. Manage bindings and MIDI input selection in **Settings → Bindings**.
- **Scenes**: Open the **Scenes** tab in the left sidebar to save, load, create blank (`New Empty`), or delete named scenes. Saved scenes also appear in the system tray menu.
- **3-cable loopback test scene**: Click **Load**, select [crates/astral-app/scenes/test-3-cables.json](../crates/astral-app/scenes/test-3-cables.json), confirm `48000 Hz`, play into `Astral Virtual Output 1`, `Astral Virtual Output 2`, and `AstralAudio Virtual Cable 3`, and record from `AstralAudio Virtual Cable 4`, `5`, and `6`. It outputs nothing to physical speakers.

---

## Troubleshooting and Known Caveats

### App Does Not Switch Audio Output Immediately After Selecting It in **Source**

Windows `SetPersistedDefaultAudioEndpoint` updates the persisted default endpoint for that PID, but some apps (browsers, games, Electron apps, media players) keep playing on their previously opened WASAPI stream.
- **Fix**: Pause and resume playback in the app, switch its own in-app output setting to "Default", or restart the app. (For multi-process apps, AstralAudio picks the active session PID during enumeration, which may differ from a helper process if the app spawns a new audio process after restart.)

### Force-Killing `astral-app` Leaves Auto-Routed Apps on a Virtual Cable

Transient per-app endpoint overrides are reset on clean exit (`Quit` in the tray menu or normal app shutdown), channel release, hot-swap, or session/scene load. In addition, `AppPool` keeps an atomic transient journal at `%APPDATA%\AstralAudio\active_app_routes.json` (`[{ pid, exe_path, cable_id }]`).
- **Fix**: Relaunch `astral-app` (after acquiring `Local\AstralAudio_SingleInstance`, `AppPool::recover()` automatically resets recorded PIDs and matching live `exe_path` sessions and clears the journal), or switch the affected app back to **Default** in **Windows Settings → System → Sound → Volume mixer**.

### Switching Between `WASAPI` and `ASIO` (**Settings → Audio**)

- **When to use `WASAPI` (default)**: Best for general desktop routing, multiple independent Windows playback/capture devices, hot-plugging USB headsets (`IMMNotificationClient` auto-rebind), and default builds without the Steinberg ASIO SDK.
- **When to use `ASIO`** (requires `--features astral-app/asio` build): Best for external audio interfaces where you want single-clock duplex I/O directly through the interface driver. `DefaultDeviceWatcher` auto-rebind is paused while `ASIO` is active, and non-48 kHz driver rates are resampled automatically for 48 kHz virtual cables.
- **Controls**:
  - **Backend (`WASAPI / ASIO`)**: Disabled with a tooltip when built without ASIO support or when no ASIO drivers are installed.
  - **ASIO driver selector & Refresh button**: Re-runs `list_asio_drivers` (reads `HKLM\SOFTWARE\ASIO` directly without loading third-party COM DLLs or disturbing an active driver, and filters out `AstralAudio Virtual ASIO` to prevent self-loopback) live without restarting `astral-app`, keeping your saved driver selected if it appears. Switching back to `WASAPI` preserves `asio_device` in `app_state.json`.
  - **Get ASIO driver**: Opens `https://github.com/dechamps/FlexASIO/releases` in your default browser; owners of external audio interfaces should prefer their manufacturer's native ASIO driver.
  - **Virtual ASIO in DAWs**: Register `target\release\astral_virtual_asio.dll` with elevated `regsvr32.exe` (unregister with `regsvr32.exe /u`; see [Build and Install](build-and-install.md)). In your DAW, select **AstralAudio Virtual ASIO** and prefer buffer size **`256`** or **`512`** (matching AstralAudio's `256`-frame host block size) for the steadiest callback cadence.
- **Automatic fallback**: If switching to `ASIO` (or launching with saved `ASIO`) fails because the feature is disabled, the driver is missing, or the interface is busy, `astral-app` reverts to `WASAPI`, persists `app_state.json`, and reports the error clearly in the UI.

### Sound Cues & Numpad Hotkeys

- **Settings → Audio**: Toggle **Sound cues** (`cues_enabled`), adjust **Cue volume** (`-48` to `0 dB`, default `-18 dB`), and click the play button to preview the built-in cue locally. Cues mix strictly after virtual-cable capture so they play in your headphones/monitors only and never leak to Discord/OBS mics.
- **Settings → Bindings**: Each binding row has a cue selector (`No cue`, `Mute On`, `Mute Off`, `Toggle`, active custom filename, or `Custom file...` for a `.wav` up to `16 MiB` / `5 s`) plus a play/preview button. Choosing `Mute On` on mute/toggle bindings automatically plays `Mute Off` when unmuting.
- **Numpad keys**: Keyboard numpad hotkeys (e.g., `Num0`) require **NumLock** enabled on Windows to generate their numpad virtual-key codes.

### Windows Default Device Changes Do Not Rebind (or Rebind Is Deferred)

`astral-app` watches `eConsole` render/capture default-device changes via `IMMNotificationClient` (`crates/astral-io/src/default_watch.rs`), debounces bursts for `350 ms`, and automatically restarts affected `OutputSource::Default` / non-cable-overridden `InputSource::Default` streams (including across 44.1 / 48 / 96 kHz sample-rate transitions) while preserving `Monitor`, `follow_monitor`, FX chains, sidechains, and virtual cables.
- If an **in-process** plugin editor is open, rebind is intentionally deferred until the editor closes.
- If the watcher fails to register (logged as `[default-watch] unavailable: ...` on `stderr`), click **Stop Engine** then **Start Engine** in **Settings → Audio**.

### `All 8 virtual cables are in use` or Cable Conflicts

`AstralAudioVad` provides 8 cable slots (`Cable 1`–`Cable 8`). Each slot supports **one** render owner (`IN` strip, manual or auto-pooled) and **one** capture owner (`BUS` or `OUT` strip).
- **Fix**: Clear unused app sources, turn off unused manual `Playback In` / `Virtual Mic` bindings, or combine multiple sources onto one bus/output using mixer sends instead of assigning a separate cable per strip.

### Sandboxed VST3 Fails to Load

- If a slot displays `Load failed` mentioning `astral-vst-host.exe`, ensure `astral-vst-host.exe` is built and placed in the exact same folder as `astral-app.exe` (or disable **Settings → Sandbox VST3 (experimental)**).
- If the engine is stopped while **Sandbox VST3 (experimental)** is on, opening a VST3 editor returns `"Start the engine to open a sandbox editor"`.

### Second GUI Instance Exits Immediately

GUI launches (no arguments, `--minimized`, or `--tray`) acquire the Windows named mutex `Local\AstralAudio_SingleInstance` before opening SHM or config files. If another `astral-app` GUI instance is already running, the second process prints `AstralAudio is already running.` to `stderr` and exits cleanly with code `0`. CLI modes (`--list-plugins`, `--test-plugin`, `--passthrough`, `--load-chain`, `--smoke`, `--help`) bypass this lock.
- **Fix**: Open the existing instance from the system tray icon (or quit it before launching again).

### Plugin Editor Blocks Other Actions or Only One Editor Opens

Only one **in-process** native plugin editor can be open at a time (`An editor is already open`). While an in-process editor is open, actions that mutate channels, plugins, devices, app sources, files, scans, saves, or stop the engine are blocked (`Close the plugin editor to finish applying its state first`). Deleting the edited channel itself closes the edit guard. Sandboxed VST3 editors run in their own worker processes and toggle independently via `OpenEditor`/`CloseEditor` (one editor per worker).
- **Fix**: Close the open plugin editor window so captured state is committed back to the slot and flushed to `last_session.json`.

### Hot-Swap Shows a Cleanup Warning After Routing the New App

If replacing App A with App B succeeds in routing App B and binding the cable, but clearing App A's old Windows endpoint override fails (for example, App A rotated PIDs and exited), `Action::AppSource` keeps App B cleanly tracked on the cable, logs `[app-pool] Warning: <App> is routed to Cable <N>, but cleanup of the previous app failed: <msg>` to `stderr`, and surfaces that warning in the UI.
- **Fix**: Check Windows **Volume mixer** if App A is still running, or dismiss the warning if App A has already exited.

### Missing VST3 Plugin in Scanner

`Settings::scan()` includes only audio effects: VST3 classes must expose `IPluginFactory2::getClassInfo2` with a case-insensitive `|`-delimited `Fx` token in `subCategories`, and CLAP descriptors must include `"audio-effect"` (case-insensitive) in `features`. Legacy VST3 plugins lacking `IPluginFactory2` are skipped by the scanner.
- **Note**: Explicit-path loading (`--test-plugin`, `--load-chain`, saved session presets, and **Locate**) remains unfiltered.

### Driver Fails to Load / `Test signing is inactive` / `0x800b0109` (`CERT_E_UNTRUSTEDROOT`)

- Ensure **Secure Boot** is disabled in VM settings, `bcdedit.exe /set testsigning on` was run in elevated 64-bit PowerShell, and the VM was **rebooted**.
- Confirm `package.cer` is installed in both `LocalMachine\Root` and `LocalMachine\TrustedPublisher` (use `certutil.exe -addstore Root` and `certutil.exe -f -addstore TrustedPublisher`).
- Inspect SetupAPI logs if `devcon.exe` fails:
  ```powershell
  Select-String "$env:windir\INF\setupapi.dev.log" -Pattern 'AstralAudioVad|ASTRALAUDIO_VAD|0x800b0109' | Select-Object -Last 20
  pnputil.exe /enum-devices /deviceid 'ROOT\ASTRALAUDIO_VAD'
  ```
- Remember that `Global\AstralAudio_Shm_v2` allows only **one** active mixer/client process at a time. Close any running `astral-app` instance (including tray mode) before running `live_three_cables`, `glitch_test`, or `cable_recovery`.

### High-Frequency Distortion or Harshness on 44.1 kHz → 48 kHz Virtual Cables (Fixed in `v0.5.2`)

Older builds clamped every Catmull-Rom interpolated sample in `crates/astral-engine/src/resample.rs` (line 90) to the range of its two neighboring samples, flattening legitimate inter-sample waveform peaks and generating high-frequency harmonics even with an empty FX chain. This was most audible when routing 44.1 kHz hardware inputs (for example, Komplete Audio 2) into 48 kHz virtual cables.
- **Fix**: Update to **`v0.5.2`**, which preserves legitimate interpolated peaks, bounds only new overshoot beyond full scale (`±1.0`), and preserves exact silence during warmup/silent gaps. On a half-scale 5 kHz sine resampled 44.1 kHz → 48 kHz, the unwanted 15 kHz harmonic dropped from **−48.5 dB** (`0.001860`) to **−172.4 dB** (`0.0000000012`).
- **Driver note**: No driver files changed in `v0.5.2`, so reinstalling or re-signing `AstralAudioVad` is **not** required.

### Audio Dropouts, XRuns, or Missing Devices

- Check the footer **XRuns +N** readout (click **Reset** to clear the baseline delta) and **Settings → Virtual cables** table for per-cable `Active flags` (`1` render, `2` capture, `3` both), `Render heartbeat` (advances on render calls only), and raw `XRuns`.
- Note that `xrun_count` is measured inside the driver and can reflect VM scheduling jitter or WASAPI contention as well as load.
- On the host side, [crates/astral-io/src/live/cables.rs](../crates/astral-io/src/live/cables.rs) primes capture rings once at startup (960 frames, no steady-state re-priming), runs occupancy-based ASRC (target 960 frames, 250 ms smoothing, `±1,000 ppm`), and counts local post-resampling drops in `LiveStream::discarded_capture_frames()`. On the driver side, `CMiniportWaveRTStream` (`driver/sysvad/SimpleAudioSample/Source/Main/minwavertstream.cpp`) uses a **16-slot** monotonic capture packet ring (`CaptureSlots = 16`, `[m_captureOldest, m_captureEnd)`, with `*MoreData = m_captureNext < end`); drops occur only if reads fall behind `min(intact, 16)` periods (`skipped` / `unpublished` / ETW `AstralGap`, emitted on stream stop). If `ByteDisplacement > m_ulDmaBufferSize`, `WriteBytes` retires invalidated packets first and skips overwritten bytes without a scratch-buffer drain, calling `read_capture_frames` only for the final DMA revolution (`<= m_ulDmaBufferSize`) while `UpdatePosition` keeps the full wall-clock position.
- For kernel diagnostics in an isolated VM, run Sysinternals DebugView as Administrator with **Capture Kernel** and **Enable Verbose Kernel Output**, filtering for `AstralAudio:` (optionally setting `IHVDRIVER` = `0x9` under `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Debug Print Filter` and rebooting).
- Per-app routing also logs `[app-audio]` and `[app-pool]` status lines (including HRESULTs) to `stderr` when launched from a terminal.
- If a secondary hardware output disconnects while running, AstralAudio marks it offline (`output_missing`), silences its feed, and emits `"Output device disconnected"` without stopping the rest of the mixer.
