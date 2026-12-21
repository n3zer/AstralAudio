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

Transient per-app endpoint overrides are reset only during clean exit (`Quit` in the tray menu or normal app shutdown), channel release, hot-swap, or session/scene load. Killing the process via Task Manager, `Stop-Process -Force`, or a crash skips `release_all_apps()`, leaving routed apps directed at `Astral Virtual Output N` / `AstralAudio Virtual Cable N` in Windows.
- **Fix**: Open **Windows Settings → System → Sound → Volume mixer** and switch the affected app back to **Default** (or reset all app sound devices). Reopening `astral-app` alone will not restore those overrides because `AppPool` is not persisted.

### `OutputSource::Default` / `InputSource::Default` Does Not Follow Mid-Stream Windows Default Changes

`LiveStream::start_with_cables` resolves the Windows default device once when the stream starts; there is no `IMMNotificationClient` listener for OS default-device changes.
- **Fix**: In **Settings → Audio**, click **Stop Engine** then **Start Engine** (or re-select the device) after changing the Windows default playback/recording device.

### Virtual Cables Fail with `virtual cables require a 48 kHz playback clock`

`AstralAudioVad` supports only **48,000 Hz stereo**. If your hardware playback device is fixed at another rate (e.g., 44.1 kHz) and no 48 kHz default output or `AstralAudio Virtual Audio Device` endpoint is available as the clock source, enabling a virtual cable returns `CableError::Rate`.
- **Fix**: Set your Windows playback endpoint (or default output) to **48000 Hz** in Sound Control Panel → Advanced, or leave an `AstralAudio Virtual Audio Device` playback endpoint enabled at 48 kHz so `LiveStream` can use it as a silent clock and resample hardware sinks.

### `All 8 virtual cables are in use` or Cable Conflicts

`AstralAudioVad` provides 8 cable slots (`Cable 1`–`Cable 8`). Each slot supports **one** render owner (`IN` strip, manual or auto-pooled) and **one** capture owner (`BUS` or `OUT` strip).
- **Fix**: Clear unused app sources, turn off unused manual `Playback In` / `Virtual Mic` bindings, or combine multiple sources onto one bus/output using mixer sends instead of assigning a separate cable per strip.

### VST3 / CLAP Instruments Appear in the Plugin Browser

Plugin discovery currently accepts all VST3 `"Audio Module Class"` entries (`crates/astral-plugin-host/src/vst3/module.rs`) and all CLAP descriptors with an ID and name (`crates/astral-plugin-host/src/scan.rs`), without filtering out instrument subcategories/features. Because AstralAudio has no MIDI-to-plugin instrument path and requires stereo-in/stereo-out effects, inserting an instrument may fail layout negotiation (`Expected stereo main input and output` / `Expected one stereo input and one stereo output`) or output silence.
- **Fix**: Insert audio effect plugins only. Use **Settings → Save & Rescan** only on trusted plugin directories.

### Plugin Editor Blocks Other Actions or Only One Editor Opens

Only one native plugin editor can be open at a time (`An editor is already open`). While an editor is open, actions that mutate channels, plugins, devices, app sources, files, scans, saves, or stop the engine are blocked (`Close the plugin editor to finish applying its state first`). Deleting the edited channel itself closes the edit guard.
- **Fix**: Close the open plugin editor window so captured state is committed back to the slot and flushed to `last_session.json`.

### Hot-Swap Shows an Error Banner Even Though the New App Routed

If replacing App A with App B succeeds in routing App B and binding the cable, but clearing App A's old Windows endpoint override fails (for example, App A rotated PIDs and exited), `Action::AppSource` still keeps App B assigned on the cable and returns the cleanup error message.
- **Fix**: Check Windows **Volume mixer** if App A is still running, or ignore the warning if App A has already exited.

### `settings.json` Corruption Prevents Launch

Unlike `app_state.json`, `bindings.json`, and `last_session.json` (which fall back cleanly to defaults), a corrupt `settings.json` or one missing `plugin_search_paths` causes startup to exit with an error.
- **Fix**: Repair or delete `%APPDATA%\AstralAudio\settings.json` and relaunch.

### Bindings Shift After Reordering or Deleting Strips

`bindings.json` stores 0-based channel/send/insert array indices rather than stable channel IDs. Dragging a strip left/right or adding/deleting earlier strips/sends/inserts changes what existing bindings target.
- **Fix**: Re-bind affected controls via right-click (or **Settings → Bindings → Clear All** and re-learn) after rearranging your layout.

### Driver Fails to Load / `Test signing is inactive` / `0x800b0109` (`CERT_E_UNTRUSTEDROOT`)

- Ensure **Secure Boot** is disabled in VM settings, `bcdedit.exe /set testsigning on` was run in elevated 64-bit PowerShell, and the VM was **rebooted**.
- Confirm `package.cer` is installed in both `LocalMachine\Root` and `LocalMachine\TrustedPublisher` (use `certutil.exe -addstore Root` and `certutil.exe -f -addstore TrustedPublisher`).
- Inspect SetupAPI logs if `devcon.exe` fails:
  ```powershell
  Select-String "$env:windir\INF\setupapi.dev.log" -Pattern 'AstralAudioVad|ASTRALAUDIO_VAD|0x800b0109' | Select-Object -Last 20
  pnputil.exe /enum-devices /deviceid 'ROOT\ASTRALAUDIO_VAD'
  ```
- Remember that `Global\AstralAudio_Shm_v2` allows only **one** active mixer/client process at a time. Close any running `astral-app` instance (including tray mode) before running `live_three_cables`, `glitch_test`, or `cable_recovery`.

### Audio Dropouts, XRuns, or Missing Devices

- Check the footer **XRuns +N** readout (click **Reset** to clear the baseline delta) and **Settings → Virtual cables** table for per-cable `Active flags` (`1` render, `2` capture, `3` both), `Render heartbeat` (advances on render calls only), and raw `XRuns`.
- Note that `xrun_count` is measured inside the driver and can reflect VM scheduling jitter or WASAPI contention as well as load.
- For kernel diagnostics in an isolated VM, run Sysinternals DebugView as Administrator with **Capture Kernel** and **Enable Verbose Kernel Output**, filtering for `AstralAudio:` (optionally setting `IHVDRIVER` = `0x9` under `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Debug Print Filter` and rebooting).
- Per-app routing also logs `[app-audio]` and `[app-pool]` status lines (including HRESULTs) to `stderr` when launched from a terminal.
- If a secondary hardware output disconnects while running, AstralAudio marks it offline (`output_missing`), silences its feed, and emits `"Output device disconnected"` without stopping the rest of the mixer.
