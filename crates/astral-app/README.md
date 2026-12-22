# AstralAudio for Windows

From the workspace root, build the embedded mixer assets before the first Rust build.
Use Node 24 and the Windows Rust toolchain with WebView2 installed.

```powershell
npm --prefix crates/astral-app/ui ci
npm --prefix crates/astral-app/ui run build
cargo run -p astral-app
```

For release builds with optional **Settings → Sandbox VST3 (experimental)** support, build both binaries together and keep `astral-app.exe` and `astral-vst-host.exe` in the same folder:

```powershell
cargo build --release -p astral-app -p astral-vst-host
```

Repeat the frontend build after changing the UI. Pass `-- --help` to Cargo to list
the CLI modes (`--minimized`, `--tray`, `--list-plugins`, `--test-plugin`,
`--passthrough`, `--load-chain`/`--plugin`/`--open-editor`/`--save-chain`; unlisted
`--smoke` lists devices and checks an in-process FX chain swap). Only launching
without arguments (or with `--minimized` / `--tray`) starts Tauri.

For full documentation of architecture, configuration schemas, build/install, and
troubleshooting, see [../../docs/architecture.md](../../docs/architecture.md),
[../../docs/configuration.md](../../docs/configuration.md),
[../../docs/build-and-install.md](../../docs/build-and-install.md), and
[../../docs/usage-and-troubleshooting.md](../../docs/usage-and-troubleshooting.md).

For a cable check, click **Load**, open [test-3-cables.json](scenes/test-3-cables.json),
and confirm the engine is running at 48000 Hz (it starts automatically on launch
when `start_engine_on_launch` is `true`, and virtual cables stay live regardless
of the global **Monitor** toggle). Play into Windows playback endpoints
Astral Virtual Output 1, Astral Virtual Output 2 and AstralAudio Virtual Cable 3.
Record from AstralAudio Virtual Cable 4, 5 and 6 respectively. Test Mic 1–3
are mixer aliases. This scene sends no audio to physical speakers.

With the mixer closed and AstralAudioVad installed, run the live isolation test
from the workspace root with
`cargo test -p astral-app live_three_cables -- --ignored --nocapture`.

### Headless glitch test

Close the mixer and stop other audio on the selected cables. Run from the
workspace root with AstralAudioVad ABI v2 (non-48 kHz physical endpoints are
resampled automatically on the host side).

```powershell
cargo run --release -p astral-io --example glitch_test -- --seconds 60 --pairs 1:4,2:5,3:6 --events target/glitch-60.csv --wav target/glitch-60.wav
```

With no options the example warms up for two seconds and measures 180 seconds
on the same three playback-to-mic pairs at 440, 900 and 1700 Hz. Use 1-based
cable numbers 1–8 once per direction. The example starts its own unity-gain
mixer. The optional WAV contains the first pair's full stereo capture as
48 kHz PCM16. Both output paths are overwritten.

Dropouts start at two consecutive all-zero frames. Jumps count frames where
either channel exceeds the maximum adjacent sine step plus 0.0001, or a
sample is nonfinite. Stereo mismatches count frames with |L−R| above 0.0001.
Counts can overlap. Smaller phase slips can pass these checks.

The CSV records signal events by capture frame and seconds per pair, and
xrun deltas by cable at the elapsed time of observation. Without `--events`
these print to the terminal. Heartbeat gaps measure time between observed
counter changes. Polling can combine ticks and includes VM scheduling delays.
Only render writes advance the heartbeat, so capture-only gaps show n/a.
The verdict covers captured samples. XRuns and long gaps can help correlate
glitches across routes, but this loop includes WASAPI and cannot isolate a
driver defect from VM scheduling jitter.

Click a strip name to rename it. Drag a grip to move a strip or insert. Keyboard
users can focus a grip, press Space, move with arrow keys and press Space to
drop or Escape to cancel. Drag Send to a destination strip to route audio.
Drop trusted presets on an empty part of the workspace for a session or on a
strip for a chain. Scanning and loading plugins can execute native code.

Closing the mixer destroys its WebView. Use the tray to reopen, toggle monitoring,
switch scenes, or quit. An **in-process** plugin editor locks structural mutations
until it closes and commits captured state back to the slot; **sandboxed VST3**
editors (when **Settings → Sandbox VST3 (experimental)** is enabled) open in
separate worker windows via `astral-vst-host.exe` and toggle independently per
worker (one editor per worker, no `SetParent` embedding). Loading a full session
restarts the live engine stream with the new graph (preserving `monitor_enabled`).
Adding a bus while the engine is running restarts the stream with the new graph.

VST3 inserts (both in-process and sandboxed via `astral-vst-host.exe`) and CLAP
inserts that advertise an active stereo or mono auxiliary input bus/port
display a compact `SC` sidechain source selector (post-fader key; cycles
rejected; omitted from JSON when `None`; preserved across sandboxed worker
crash/reload; cleaned up on source/slot deletion). Sandboxed VST3 inserts show a
`Crashed` badge and `Reload` button if the worker exits or hangs.

The v1 session stores strips in display order. Routing uses stable numeric IDs.
Each strip stores a zero-based `virtual_cable_id` separately from its local
`virtual_device_name` alias, `expose_as_virtual_device` switch, and output
`follow_monitor` flag (`true` by default; `Independent` outputs keep playing when
global **Monitor** is off). Older sessions without an ID stay unassigned. Select
cable 1–8 on a strip with the engine running at 48 kHz (or pick an app under
**Source** for transient auto-pooled routing; auto-cables are stripped on save and
reset on clean quit). An enabled input replaces its hardware source with cable
render audio. Disabling it restores the hardware source. Groups and outputs send
post-fader audio to capture alongside normal routing. Each cable accepts one input
and one capture owner. Use mixer sends for fan-out or summing. Settings shows live
driver counters. Renaming an alias leaves Windows endpoint names unchanged.

### Optional ASIO Backend

Default builds use `WASAPI`. Build with `--features astral-app/asio` (after
setting `CPAL_ASIO_DIR` to an external Steinberg ASIO SDK — see
[docs/build-and-install.md](../../docs/build-and-install.md)) to enable the
**Settings → Audio** `WASAPI / ASIO` toggle, driver selector, refresh button
(`list_asio_drivers`, reading `HKLM\SOFTWARE\ASIO` directly without loading
COM DLLs and filtering out `AstralAudio Virtual ASIO`), and external download
link button (`open_asio_download_page`). Keybind audio cues use the
`set_binding_cue` and `preview_cue` commands (built-in `mute_on` / `mute_off` /
`toggle` or custom `.wav`, mixed only into local monitor outputs and never into
virtual cables or Virtual ASIO capture).
