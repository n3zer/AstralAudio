# AstralAudio Agent Guidelines & Skills

## 1. Context & Token Economy (Read-Only Graph)
- A pre-generated `graphify` output (architecture/dependency graph) is maintained externally in the repo.
- **READ ONLY:** Read the existing graph file FIRST to understand crate boundaries, traits, and dependencies before proposing changes or writing code.
- **Do NOT** run, rebuild, or regenerate `graphify` yourself.
- Do NOT blindly scan or read the entire codebase. Use the graph to pinpoint only the exact files relevant to the current task and open only those.
- Verify dependency direction against the graph: `astral-app` -> `{astral-io, astral-plugin-host, astral-engine}`. `astral-engine` must remain decoupled from OS I/O, plugin formats, and UI frameworks.

## 2. Real-Time Audio Safety (Zero Exceptions)
Inside any audio callback or `process()` path:
- ZERO heap allocations (`Vec::push`, `Box::new`, `String`, `format!`).
- ZERO locks (`Mutex`, `RwLock`, blocking channels).
- ZERO syscalls, I/O, logging, or panics.
- ZERO `drop()` calls on dynamically allocated types (send retired objects off-thread via `rtrb` to be dropped on the UI/GC thread).
- Use only pre-allocated `&mut [f32]` slices, `rtrb`, `arc-swap`, and `std::sync::atomic`.

## 3. Clean & Idiomatic Rust (No-Slop Standard)
- Write minimal, readable, flat code. Prefer early returns over nested conditionals.
- No `.unwrap()` or `.expect()` in library crates (`astral-engine`, `astral-io`, `astral-plugin-host`). Use `thiserror` for structured errors.
- Avoid unnecessary `.clone()`; borrow whenever possible.
- Comment *why* (especially memory ordering like `Ordering::Acquire`/`Release` and lock-free invariants), never *what*.
- Keep changes tightly scoped to the current roadmap step. Do not invent speculative abstractions (YAGNI).

## 4. Verification Loop
After every implementation step, run and pass with zero warnings:
- `cargo fmt --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`

## 5. Strict No-Visual / Headless Policy (Token Economy)
- **DO NOT** capture screenshots, inspect the screen, open GUI windows for visual verification, or invoke any computer-use / vision / UI-automation tools.
- Verify everything headlessly via CLI output, automated unit/integration tests, exit codes, and serialized state/data checks only.
- When a task involves GUI code (like native plugin editors or the future mixer UI), implement and compile-check it, add headless tests for non-visual logic, and ask the user to visually verify the window themselves if needed.
