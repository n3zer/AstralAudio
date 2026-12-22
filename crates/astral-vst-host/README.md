# astral-vst-host

Optional out-of-process VST3 worker crate (library + `astral-vst-host.exe`
binary) used when **Settings → Sandbox VST3 (experimental)** is enabled in
`astral-app` (`sandbox_vst3` in `app_state.json`, default `false`).

> [!NOTE]
> This is **process isolation** for crash/hang resilience, **not** an OS
> security sandbox. Workers run with normal user privileges and load native
> VST3 binaries directly. Only use trusted plugins.

## Deployment

Build both binaries together and keep `astral-vst-host.exe` in the **same
directory** as `astral-app.exe`:

```powershell
cargo build --release -p astral-app -p astral-vst-host
```

`astral-app` launches the worker automatically via
`current_exe().with_file_name("astral-vst-host.exe")`:

```text
astral-vst-host --pipe \\.\pipe\<name>
```

CLAP inserts and already-loaded in-process VST3 inserts are unaffected by this
setting.

## Architecture

- **Control plane (`src/protocol.rs`, `src/client.rs`, `src/main.rs`)**:
  Length-prefixed JSON frames (max `16 MiB`) over a local Named Pipe
  (`\\.\pipe\astral-vst-<pid>-<seq>`, `first_pipe_instance(true)`,
  `reject_remote_clients(true)`), spawned with `CREATE_NO_WINDOW`. `Client`
  drives a single-threaded Tokio runtime on a dedicated `"vst-control"` thread.
- **Audio transport (`src/shm.rs`)**:
  Single-flight worker-internal **SHM v3** (`Local\AstralVstShm_<pid>_<seq>`,
  magic `b"AVST"`, version `3` — strictly internal to `astral-vst-host` and
  distinct from `Global\AstralAudio_Shm_v2`) with a `256`-slot SPSC
  parameter-edit ring (`ParamChange { id: u32, value: f64 }`),
  `sidechain_present: AtomicU32` flag, and **6 preallocated stereo `f32` planes**
  (2 main input + 2 main output + `sc_left`/`sc_right` key input). `Insert::load()`
  selects **hybrid event-driven waiting** (`AudioClient::create()`): after
  processing a block, the worker spins briefly (`WORKER_SPIN_BUDGET = 250 µs`),
  then sleeps in `WaitForSingleObject(ready, WORKER_EVENT_WAIT_MS = 100)` on a
  Win32 named auto-reset event (dropping idle wakeups from ~10,000/s to ~10/s,
  with instant wake on `Worker::drop`). Counter-only polling
  (`AudioClient::create_polling()`, sleeping `1 ms` when idle) remains available
  in `src/shm.rs`.
- **Sidechain (`kAux`) transport (`src/protocol.rs`, `src/audio.rs`, `src/insert.rs`)**:
  `Payload::Info` reports `has_sidechain`, exposed via `Insert::has_sidechain()`
  and `Handle::has_sidechain()`. `Insert::process_with_sidechain` copies key
  audio only when supported and present (otherwise clears `sidechain_present`),
  and `Worker::attach_with_sidechain` passes `Some(key)` when `sidechain_present`
  is set and the plugin has an active `kAux` bus (`None` otherwise for silent
  fallback). Crash/reload preserves `sidechain_source` bindings cleanly.
- **Bounded timeout & dry bypass (`src/insert.rs`)**:
  `Insert::process_with_sidechain` uses a `4 ms` timeout further clamped to
  `75%` of the current block duration (`4.0 ms` at 256 frames / 48 kHz). Any
  timeout, short slice, stale completion, fault, or non-`Ready` state falls
  back immediately to dry passthrough and increments `bypass_count()`. Latest
  verified `tests/audio.rs::round_trip` latency at 48 kHz / 256 frames is
  `1 µs` median / `1.1 µs` P95 / `1.1 µs` P99 with `0` bypasses.
- **Crash/hang detection, state caching & reload (`src/insert.rs`)**:
  The supervisor polls every `100 ms` for process exit, `probe.faulted()`, and
  stuck `request_seq` (`> 2 s`). Last-known-good `Vst3State` is cached on load,
  `SetState`, editor close, and periodic `GetState` polling (`2 s`, or `300 ms`
  after `SetParam`). In `astral-app`, crashed slots display a **Crashed** badge
  and **Reload** button that restarts the worker with cached state while
  preserving neighboring inserts' DSP state (`crates/astral-app/src/console/recovery.rs`).
- **Standalone editors (`src/audio.rs`)**:
  `OpenEditor` spawns a `"vst-editor"` thread running `Vst3Editor::run_with_close`
  in its own standalone Win32 window (no `SetParent` embedding). The worker
  permits one editor per worker and returns final `Vst3State` on close.

## Tests

```powershell
cargo test -p astral-vst-host
```

Ignored tests requiring `ASTRAL_PRO_Q4` pointing to a trusted Pro-Q 4 `.vst3`:
- `cargo test -p astral-vst-host --test worker sandbox_pro_q_insert -- --ignored --nocapture`
- `cargo test -p astral-vst-host --test worker crash_and_reload -- --ignored --nocapture`
- `cargo test -p astral-vst-host --test worker pro_q_state -- --ignored --nocapture`

## Known Limitations

- **No OS sandboxing**: Provides crash/hang isolation only, not security containment.
