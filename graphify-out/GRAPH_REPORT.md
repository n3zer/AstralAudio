# Graph Report - AstralAudio  (2026-12-21)

## Corpus Check
- 2 files · ~25,689 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1053 nodes · 2135 edges · 42 communities (38 shown, 4 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 111 edges (avg confidence: 0.7)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- VST3 Editor & Messages
- Chain & Session Presets
- UI Strip Drag & Icons
- VST3 Instance & Editor
- Plugin Host Info & Buffers
- Engine FX Chain & Handoff
- Engine FX Slots & Chain
- CLAP Editor Window Pump
- VST3 Parameter Edits
- Mixer Snapshot & Locking
- AGENTS.md Guidelines & Crates
- UI npm Dependencies
- Console Actions
- Audio Device Enumeration
- Smoke App & Plugin CLI
- Console Chain & Sessions
- CLAP Host Params & Buffers
- Plugin Host README Concepts
- Live Stream Error Types
- CLAP Editor Control
- VST3 Mirror Session
- VST3 Module Loading
- Mixer PDC Tests
- Live Stream & Diagnostics
- Delay Line & Routing Plan
- Console Graph Tests
- CLAP AudioPlugin Impl
- Capture Diagnostics & Timing
- Mixer Channel Strips
- App README & HTML Entry
- Mixer Bus & Route Types
- Mixer Control Service
- UI TypeScript Config
- Mixer Graph Compile
- CLAP Control Jobs
- CLAP Host Extensions
- Live Capture Tests
- Plugin Instantiate Slots
- CLAP Processor Init
- Workspace Crate Dependencies
- App README Plugin Safety

## God Nodes (most connected - your core abstractions)
1. `Vst3Plugin` - 30 edges
2. `ClapPlugin` - 27 edges
3. `Instance` - 27 edges
4. `ClapError` - 25 edges
5. `ChainError` - 25 edges
6. `LiveError` - 22 edges
7. `AudioPlugin` - 22 edges
8. `Action` - 20 edges
9. `FxChain` - 20 edges
10. `Audio` - 18 edges

## Surprising Connections (you probably didn't know these)
- `Action` --references--> `Device`  [INFERRED]
  crates/astral-app/src/mixer.rs → crates/astral-app/src/console.rs
- `Console` --references--> `Audio`  [INFERRED]
  crates/astral-app/src/mixer.rs → crates/astral-app/src/console.rs
- `SendOp` --references--> `Fader`  [INFERRED]
  crates/astral-engine/src/mixer/plan.rs → crates/astral-engine/src/mixer.rs
- `graph()` --references--> `MixerControl`  [INFERRED]
  crates/astral-engine/src/mixer/tests.rs → crates/astral-engine/src/mixer.rs
- `parallel()` --references--> `MixerControl`  [INFERRED]
  crates/astral-engine/src/mixer/tests.rs → crates/astral-engine/src/mixer.rs

## Import Cycles
- 1-file cycle: `crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/lib.rs`
- 1-file cycle: `crates/astral-plugin-host/src/window.rs -> crates/astral-plugin-host/src/window.rs`
- 2-file cycle: `crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/lib.rs`
- 2-file cycle: `crates/astral-plugin-host/src/clap.rs -> crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/clap.rs`
- 3-file cycle: `crates/astral-plugin-host/src/clap.rs -> crates/astral-plugin-host/src/scan.rs -> crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/clap.rs`

## Hyperedges (group relationships)
- **AstralAudio Crate Boundary Layering** — agents_dependency_direction, agents_astral_app, agents_astral_engine, agents_astral_io, agents_astral_plugin_host [EXTRACTED 1.00]
- **CLAP Hosting Pipeline** — crates_astral_plugin_host_readme_clap, crates_astral_plugin_host_readme_clapplugin, crates_astral_plugin_host_readme_clap_stereo_io, crates_astral_plugin_host_readme_clack_host [EXTRACTED 1.00]
- **Real-Time Audio Safety Constraint Set** — agents_real_time_audio_safety, agents_zero_heap_allocation_rule, agents_zero_lock_rule, agents_zero_syscall_io_panic_rule, agents_retired_object_off_thread_drop, agents_preallocated_f32_slices [EXTRACTED 1.00]
- **VST3 Hosting Pipeline** — crates_astral_plugin_host_readme_vst3, crates_astral_plugin_host_readme_vst3plugin, crates_astral_plugin_host_readme_module_sharing, crates_astral_plugin_host_readme_vst3_adapter_details, crates_astral_plugin_host_readme_vst3_crate [EXTRACTED 1.00]
- **Zero-Warning Verification Gate** — agents_verification_loop, agents_cargo_fmt_check, agents_cargo_clippy_deny_warnings, agents_cargo_test_workspace [EXTRACTED 1.00]
- **Mixer Strip Interaction Flow (rename, drag, keyboard, send routing)** — crates_astral_app_readme_strip_rename_and_drag, crates_astral_app_readme_keyboard_grip_navigation, crates_astral_app_readme_send_routing, crates_astral_app_ui_index_root_div [INFERRED 0.75]
- **Session Persistence and Audio Graph Lifecycle** — crates_astral_app_readme_session_format_v1, crates_astral_app_readme_virtual_device_fields, crates_astral_app_readme_monitoring_stream_restart, crates_astral_app_readme_editor_window_state_capture [INFERRED 0.75]
- **Embedded WebView Frontend Pipeline** — crates_astral_app_readme_frontend_build_prerequisite, crates_astral_app_readme_tauri_launch, crates_astral_app_ui_index_html_document, crates_astral_app_ui_index_main_tsx_entry [INFERRED 0.85]
- **Safe Plugin Lifecycle and Teardown** — crates_astral_plugin_host_readme_try_prepare, crates_astral_plugin_host_readme_fxslot, crates_astral_plugin_host_readme_infallible_prepare, crates_astral_plugin_host_readme_failure_flag, crates_astral_plugin_host_readme_retired_chain, crates_astral_plugin_host_readme_control_thread, crates_astral_plugin_host_readme_realtime_constraints [INFERRED 0.85]

## Communities (42 total, 4 thin omitted)

### Community 0 - "VST3 Editor & Messages"
Cohesion: 0.05
Nodes (22): Frame, resize(), run(), Attributes, Message, Value, Binary, Float (+14 more)

### Community 1 - "Chain & Session Presets"
Cohesion: 0.05
Nodes (36): ChainPreset, ChannelPreset, deserialize(), mixed_chain_round_trip(), PresetError, Invalid, Io, Json (+28 more)

### Community 2 - "UI Strip Drag & Icons"
Cohesion: 0.08
Nodes (52): Drags(), Handle(), useTarget(), AudioLines, Cable, FolderOpen, GripVertical, Headphones (+44 more)

### Community 3 - "VST3 Instance & Editor"
Cohesion: 0.06
Nodes (12): AUDIO, Controller, Host, INPUT, Instance, MODE, open_editor_gain_reaches_next_block_and_survives_close(), OUTPUT (+4 more)

### Community 4 - "Plugin Host Info & Buffers"
Cohesion: 0.09
Nodes (14): Loaded, Parameter, PluginInfo, Buffers, Control, control(), inspect(), Job (+6 more)

### Community 5 - "Engine FX Chain & Handoff"
Cohesion: 0.08
Nodes (21): ChainError, Incompatible, InvalidBlock, InvalidConfig, Shared, FxChain, MixerFxControl, AudioChain (+13 more)

### Community 6 - "Engine FX Slots & Chain"
Cohesion: 0.06
Nodes (14): AudioPlugin, FxSlot, SlotControls, cubic(), fill_steers_consumption_smoothly(), InvalidRate, one_second_in_both_directions(), StereoResampler (+6 more)

### Community 7 - "CLAP Editor Window Pump"
Cohesion: 0.07
Nodes (10): flush_inactive(), Host, Requests, run(), client_correction_preserves_measured_chrome(), corrected_outer(), procedure(), resize() (+2 more)

### Community 8 - "VST3 Parameter Edits"
Cohesion: 0.10
Nodes (6): Changes, Edits, EMPTY, Point, EnumValue, signed()

### Community 9 - "Mixer Snapshot & Locking"
Cohesion: 0.11
Nodes (11): change(), edit(), get_state_snapshot(), locked(), notify(), Reply, run(), service() (+3 more)

### Community 10 - "AGENTS.md Guidelines & Crates"
Cohesion: 0.11
Nodes (15): arc-swap, astral-app, astral-engine, astral-io, astral-plugin-host, AstralAudio Agent Guidelines & Skills, cargo clippy --workspace --all-targets -- -D warnings, cargo fmt --check (+7 more)

### Community 11 - "UI npm Dependencies"
Cohesion: 0.09
Nodes (27): dependencies, @dnd-kit/core@^6.3.1, react-dom@^19.3.1, @tauri-apps/api@^2.13.0, devDependencies, prettier@^3.10.3, tailwindcss@^4.3.5, @tailwindcss/vite@^4.3.5 (+19 more)

### Community 12 - "Console Actions"
Cohesion: 0.10
Nodes (24): Action, AddBus, Device, Disconnect, Drop, File, Locate, Mix (+16 more)

### Community 13 - "Audio Device Enumeration"
Cohesion: 0.11
Nodes (14): run(), AudioDevice, default_device(), DeviceError, Backend, Enumeration, Formats, Name (+6 more)

### Community 14 - "Smoke App & Plugin CLI"
Cohesion: 0.11
Nodes (8): Gain, list_devices(), main(), monitor(), run(), smoke(), test_plugin(), timing()

### Community 15 - "Console Chain & Sessions"
Cohesion: 0.19
Nodes (9): Audio, file_targets_and_slot_moves(), lookup(), move_slot(), node(), Result, routes(), send_handles() (+1 more)

### Community 16 - "CLAP Host Params & Buffers"
Cohesion: 0.10
Nodes (4): insufficient_scratch_skips_native_call(), Main, stereo_ports_respect_pairing_and_block_length(), with_stereo_buffers()

### Community 17 - "Plugin Host README Concepts"
Cohesion: 0.13
Nodes (20): astral-app --list-plugins / --test-plugin, clack-host / clack-extensions 0.2.0 and clap-sys 0.5.0, CLAP Hosting, CLAP and VST3 Hosting, CLAP Stereo Port Requirement, ClapPlugin, Per-Instance Control Thread, FxSlot (+12 more)

### Community 18 - "Live Stream Error Types"
Cohesion: 0.11
Nodes (12): LiveError, Buffer, Build, Chain, Formats, Missing, NoFormat, Play (+4 more)

### Community 19 - "CLAP Editor Control"
Cohesion: 0.13
Nodes (13): ClapEditor, ClapError, Config, Disconnected, Editor, Io, Layout, Missing (+5 more)

### Community 20 - "VST3 Mirror Session"
Cohesion: 0.16
Nodes (8): Block, CAPACITY, editor_drains_stereo_and_discards_old_monitor_audio(), Feed, FRAMES, pump(), Session, Tap

### Community 21 - "VST3 Module Loading"
Cohesion: 0.16
Nodes (7): binary(), enter_bundle(), Exit, Loaded, Module, string(), uid()

### Community 22 - "Mixer PDC Tests"
Cohesion: 0.25
Nodes (16): chain(), channel_merge_aligns_capture_with_cumulative_upstream_latency(), compensation_clamps_at_ceiling(), graph(), group_sums_inputs_and_rejects_feedback_atomically(), impulse(), independent_sends_and_sum(), Latent (+8 more)

### Community 23 - "Live Stream & Diagnostics"
Cohesion: 0.15
Nodes (3): Frame, LiveStream, Playback

### Community 24 - "Delay Line & Routing Plan"
Cohesion: 0.16
Nodes (8): DEFAULT_MAX_PDC, DelayLine, Node, inherit_sends(), mix(), Plan, SendOp, Step

### Community 25 - "Console Graph Tests"
Cohesion: 0.20
Nodes (10): BLOCK, channel(), Device, DeviceSettings, graph(), initial(), reorder_and_feedback(), ResultGraph (+2 more)

### Community 26 - "CLAP AudioPlugin Impl"
Cohesion: 0.18
Nodes (3): ClapPlugin, Prepare, Retire

### Community 27 - "Capture Diagnostics & Timing"
Cohesion: 0.25
Nodes (6): calibrate(), counter(), Diagnostics, DurationUs, Stats, Timing

### Community 28 - "Mixer Channel Strips"
Cohesion: 0.23
Nodes (5): ChannelStrip, Fader, Meter, NodeControl, OutputBus

### Community 29 - "App README & HTML Entry"
Cohesion: 0.17
Nodes (13): AstralAudio for Windows, Editor Window Captured State Applied on Close, Frontend Build Prerequisite (npm ci + npm run build), Keyboard Grip Navigation (Space, arrows, Escape), Monitoring Stream Restart on Graph Change, v1 Session Format (display order strips, stable numeric IDs), Strip Rename and Drag Reordering, Tauri Launch Only Without Arguments (+5 more)

### Community 30 - "Mixer Bus & Route Types"
Cohesion: 0.26
Nodes (10): BusId, Group, ChannelId, NodeId, Bus, Input, Route, SendTap (+2 more)

### Community 32 - "UI TypeScript Config"
Cohesion: 0.20
Nodes (9): compilerOptions, jsx, module, moduleResolution, skipLibCheck, strict, target, types (+1 more)

### Community 33 - "Mixer Graph Compile"
Cohesion: 0.22
Nodes (6): Output, Layout, RoutingError, Busy, Cycle, InvalidRoute

### Community 34 - "CLAP Control Jobs"
Cohesion: 0.31
Nodes (7): activate(), Activation, Command, Close, ControlJob, Exclusive, Processor

### Community 36 - "Live Capture Tests"
Cohesion: 0.25
Nodes (5): capture(), configuration(), mixed_rate_playback_tracks_a_fast_capture_clock(), mono_capture_chunked_stereo_playback_and_xruns(), negotiation_accepts_independent_rates()

### Community 37 - "Plugin Instantiate Slots"
Cohesion: 0.36
Nodes (4): Editor, Clap, Vst3, instantiate()

### Community 38 - "CLAP Processor Init"
Cohesion: 0.33
Nodes (3): Load, initialize(), parameters()

### Community 39 - "Workspace Crate Dependencies"
Cohesion: 0.83
Nodes (4): astral-app, astral-engine, astral-io, astral-plugin-host

## Knowledge Gaps
- **74 isolated node(s):** `Float`, `AddBus`, `Device`, `Disconnect`, `Drop` (+69 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 292 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **4 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Vst3Plugin` connect `Plugin Host Info & Buffers` to `VST3 Parameter Edits`, `VST3 Instance & Editor`, `VST3 Mirror Session`, `Engine FX Slots & Chain`?**
  _High betweenness centrality (0.045) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `Vst3Plugin` (e.g. with `Changes` and `Edits`) actually correct?**
  _`Vst3Plugin` has 3 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Float`, `AddBus`, `Device` to the rest of the system?**
  _74 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `VST3 Editor & Messages` be split into smaller, more focused modules?**
  _Cohesion score 0.050616050616050616 - nodes in this community are weakly interconnected._
- **Why does `AudioPlugin` connect `Engine FX Slots & Chain` to `Plugin Host Info & Buffers`, `Engine FX Chain & Handoff`, `CLAP Host Params & Buffers`, `Mixer PDC Tests`, `CLAP AudioPlugin Impl`?**
  _High betweenness centrality (0.045) - this node is a cross-community bridge._
- **Are the 11 inferred relationships involving `ChainError` (e.g. with `.render()` and `chain()`) actually correct?**
  _`ChainError` has 11 INFERRED edges - model-reasoned connections that need verification._
- **Should `Chain & Session Presets` be split into smaller, more focused modules?**
  _Cohesion score 0.0525879917184265 - nodes in this community are weakly interconnected._