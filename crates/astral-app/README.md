# AstralAudio for Windows

From the workspace root, build the embedded mixer assets before the first Rust build.
Use Node 24 and the Windows Rust toolchain with WebView2 installed.

```powershell
npm --prefix crates/astral-app/ui ci
npm --prefix crates/astral-app/ui run build
cargo run -p astral-app
```

Repeat the frontend build after changing the UI. Pass `-- --help` to Cargo to list
the existing command-line modes. Only launching without arguments starts Tauri.

Click a strip name to rename it. Drag a grip to move a strip or insert. Keyboard
users can focus a grip, press Space, move with arrow keys and press Space to
drop or Escape to cancel. Drag Send to a destination strip to route audio.
Drop trusted presets on an empty part of the workspace for a session or on a
strip for a chain. Scanning and loading plugins can execute native code.

Closing the mixer destroys its WebView. Use the tray to reopen, toggle monitoring
or quit. An editor runs independently and applies captured state when it closes.
Close it before saving, replacing or moving effects. Loading a full session stops
monitoring. Adding a bus while monitoring restarts the stream with the new graph.

The v1 session stores strips in display order. Routing uses stable numeric IDs.
Bus and output entries also store `expose_as_virtual_device` and
`virtual_device_name`. These fields only configure future Phase 5 endpoints.
