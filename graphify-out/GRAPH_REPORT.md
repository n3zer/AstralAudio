# Graph Report - AstralAudio  (2026-12-21)

## Corpus Check
- 14 files · ~25,387 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1049 nodes · 2132 edges · 49 communities (42 shown, 7 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 115 edges (avg confidence: 0.7)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- VST3 Editor & Messages
- Tauri Mixer App
- UI Strip Drag & Icons
- Console Chain & Slots
- Smoke App & Plugin CLI
- CLAP Editor Window Pump
- VST3 Parameter Edits
- UI npm Dependencies
- AGENTS.md Guidelines & Crates
- Audio Device Enumeration
- Mixer Channel Strips
- VST3 Instance & Editor Tests
- VST3 Module & Lifecycle Jobs
- Mixer PDC Tests
- Plugin Host README Concepts
- Lock-Free Chain Handoff
- CLAP Host Params & Buffers
- Plugin Scan & Settings
- VST3 Instance State & Params
- Live Stream Error Types
- CLAP Editor Control
- VST3 Module Loading
- Chain Error Tests
- Session Preset Roles
- Plugin Loader & Info
- VST3 Mirror Capture
- Delay Line & Routing Plan
- VST3 Audio Buses & Jobs
- Mixer Bus & Route Types
- Chain & Session Presets
- Capture Diagnostics & Timing
- Live Capture & Resampling
- VST3 Host Interfaces
- App README & HTML Entry
- Mixer FX Handoff
- CLAP AudioPlugin Impl
- CLAP Control Jobs
- UI TypeScript Config
- Stereo Resampler
- CLAP Host Extensions
- Preset Slots & Resolution
- Live Capture Tests
- Live Stream Lifecycle
- VST3 Error Types
- CLAP Processor Init
- Plugin Format Dispatch
- Workspace Crate Dependencies
- App README Plugin Safety

## God Nodes (most connected - your core abstractions)
1. `Vst3Plugin` - 30 edges
2. `ClapPlugin` - 27 edges
3. `Instance` - 27 edges
4. `ChainError` - 25 edges
5. `ClapError` - 25 edges
6. `LiveError` - 22 edges
7. `AudioPlugin` - 22 edges
8. `Action` - 20 edges
9. `FxChain` - 20 edges
10. `Result` - 19 edges

## Surprising Connections (you probably didn't know these)
- `mixed_rate_playback_tracks_a_fast_capture_clock()` --references--> `LiveError`  [INFERRED]
  crates/astral-io/src/live/tests.rs → crates/astral-io/src/live.rs
- `mono_capture_chunked_stereo_playback_and_xruns()` --references--> `LiveError`  [INFERRED]
  crates/astral-io/src/live/tests.rs → crates/astral-io/src/live.rs
- `Plan` --references--> `FxChain`  [INFERRED]
  crates/astral-engine/src/mixer/plan.rs → crates/astral-engine/src/lib.rs
- `SendOp` --references--> `Fader`  [INFERRED]
  crates/astral-engine/src/mixer/plan.rs → crates/astral-engine/src/mixer.rs
- `pre_and_post_sends_follow_different_controls()` --references--> `ChannelId`  [INFERRED]
  crates/astral-engine/src/mixer/tests.rs → crates/astral-engine/src/mixer.rs

## Import Cycles
- 1-file cycle: `crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/lib.rs`
- 1-file cycle: `crates/astral-plugin-host/src/window.rs -> crates/astral-plugin-host/src/window.rs`
- 2-file cycle: `crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/lib.rs`
- 2-file cycle: `crates/astral-plugin-host/src/vst3/instance.rs -> crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/instance.rs`
- 2-file cycle: `crates/astral-plugin-host/src/vst3/edits.rs -> crates/astral-plugin-host/src/vst3/instance.rs -> crates/astral-plugin-host/src/vst3/edits.rs`
- 2-file cycle: `crates/astral-plugin-host/src/clap.rs -> crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/clap.rs`
- 3-file cycle: `crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/instance.rs -> crates/astral-plugin-host/src/lib.rs`
- 3-file cycle: `crates/astral-plugin-host/src/vst3/edits.rs -> crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/instance.rs -> crates/astral-plugin-host/src/vst3/edits.rs`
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

## Communities (49 total, 7 thin omitted)

### Community 0 - "VST3 Editor & Messages"
Cohesion: 0.06
Nodes (11): Frame, resize(), run(), Attributes, Message, Value, Binary, Float (+3 more)

### Community 1 - "Tauri Mixer App"
Cohesion: 0.06
Nodes (37): move_slot(), Action, AddBus, Device, Disconnect, Drop, Fader, File (+29 more)

### Community 2 - "UI Strip Drag & Icons"
Cohesion: 0.08
Nodes (51): Drags(), Handle(), useTarget(), AudioLines, Cable, FolderOpen, GripVertical, Headphones (+43 more)

### Community 3 - "Console Chain & Slots"
Cohesion: 0.09
Nodes (22): Editor, Clap, Vst3, instantiate(), Loaded, Audio, BLOCK, channel() (+14 more)

### Community 4 - "Smoke App & Plugin CLI"
Cohesion: 0.07
Nodes (10): Gain, list_devices(), main(), monitor(), run(), smoke(), test_plugin(), timing() (+2 more)

### Community 5 - "CLAP Editor Window Pump"
Cohesion: 0.06
Nodes (10): flush_inactive(), Host, Requests, run(), client_correction_preserves_measured_chrome(), corrected_outer(), procedure(), resize() (+2 more)

### Community 6 - "VST3 Parameter Edits"
Cohesion: 0.10
Nodes (6): Changes, Edits, EMPTY, Point, EnumValue, signed()

### Community 7 - "UI npm Dependencies"
Cohesion: 0.09
Nodes (28): dependencies, @dnd-kit/core@^6.3.1, react@^19.3.1, react-dom@^19.3.1, @tauri-apps/api@^2.13.0, devDependencies, prettier@^3.10.3, tailwindcss@^4.3.5 (+20 more)

### Community 8 - "AGENTS.md Guidelines & Crates"
Cohesion: 0.11
Nodes (15): arc-swap, astral-app, astral-engine, astral-io, astral-plugin-host, AstralAudio Agent Guidelines & Skills, cargo clippy --workspace --all-targets -- -D warnings, cargo fmt --check (+7 more)

### Community 9 - "Audio Device Enumeration"
Cohesion: 0.11
Nodes (14): run(), AudioDevice, default_device(), DeviceError, Backend, Enumeration, Formats, Name (+6 more)

### Community 10 - "Mixer Channel Strips"
Cohesion: 0.13
Nodes (12): ChannelStrip, Fader, Layout, Meter, MixerControl, NodeControl, OutputBus, Route (+4 more)

### Community 11 - "VST3 Instance & Editor Tests"
Cohesion: 0.10
Nodes (12): AUDIO, Controller, INPUT, MODE, open_editor_gain_reaches_next_block_and_survives_close(), OUTPUT, pro_q_live_gain(), processing() (+4 more)

### Community 12 - "VST3 Module & Lifecycle Jobs"
Cohesion: 0.18
Nodes (5): control(), lifecycle_jobs_share_a_dedicated_thread(), Result, Vst3Editor, Vst3Plugin

### Community 13 - "Mixer PDC Tests"
Cohesion: 0.21
Nodes (17): MixerGraph, chain(), channel_merge_aligns_capture_with_cumulative_upstream_latency(), compensation_clamps_at_ceiling(), graph(), group_sums_inputs_and_rejects_feedback_atomically(), impulse(), independent_sends_and_sum() (+9 more)

### Community 14 - "Plugin Host README Concepts"
Cohesion: 0.13
Nodes (20): astral-app --list-plugins / --test-plugin, clack-host / clack-extensions 0.2.0 and clap-sys 0.5.0, CLAP Hosting, CLAP and VST3 Hosting, CLAP Stereo Port Requirement, ClapPlugin, Per-Instance Control Thread, FxSlot (+12 more)

### Community 15 - "Lock-Free Chain Handoff"
Cohesion: 0.18
Nodes (6): AudioChain, Chain, ChainControl, ChainPublisher, Handoff, Handoff<T>

### Community 16 - "CLAP Host Params & Buffers"
Cohesion: 0.11
Nodes (4): insufficient_scratch_skips_native_call(), Main, stereo_ports_respect_pairing_and_block_length(), with_stereo_buffers()

### Community 17 - "Plugin Scan & Settings"
Cohesion: 0.15
Nodes (9): default_paths(), discover(), discovers_nested_files_and_treats_bundles_as_leaves(), index(), normalize(), open(), scan_plugins(), Settings (+1 more)

### Community 18 - "VST3 Instance State & Params"
Cohesion: 0.17
Nodes (4): Parameter, Instance, pro_q_editor_state_reaches_playback(), Vst3State

### Community 19 - "Live Stream Error Types"
Cohesion: 0.11
Nodes (12): LiveError, Buffer, Build, Chain, Formats, Missing, NoFormat, Play (+4 more)

### Community 20 - "CLAP Editor Control"
Cohesion: 0.13
Nodes (13): ClapEditor, ClapError, Config, Disconnected, Editor, Io, Layout, Missing (+5 more)

### Community 21 - "VST3 Module Loading"
Cohesion: 0.16
Nodes (7): binary(), enter_bundle(), Exit, Loaded, Module, string(), uid()

### Community 22 - "Chain Error Tests"
Cohesion: 0.17
Nodes (13): ChainError, Incompatible, InvalidBlock, InvalidConfig, Shared, Affine, backpressure_preserves_retired_chains(), bypass_is_live() (+5 more)

### Community 23 - "Session Preset Roles"
Cohesion: 0.11
Nodes (11): ChannelPreset, deserialize(), Role, Group, Input, Output, SendPreset, serialize() (+3 more)

### Community 24 - "Plugin Loader & Info"
Cohesion: 0.14
Nodes (5): AudioPlugin, ClapLoader, PluginInfo, PluginLoader, Vst3Loader

### Community 25 - "VST3 Mirror Capture"
Cohesion: 0.19
Nodes (7): Block, CAPACITY, Feed, FRAMES, pump(), Session, Tap

### Community 26 - "Delay Line & Routing Plan"
Cohesion: 0.18
Nodes (8): DEFAULT_MAX_PDC, DelayLine, Node, inherit_sends(), mix(), Plan, SendOp, Step

### Community 27 - "VST3 Audio Buses & Jobs"
Cohesion: 0.17
Nodes (5): Buffers, Control, inspect(), Job, reuses_stereo_buses_and_resets_silence_flags()

### Community 28 - "Mixer Bus & Route Types"
Cohesion: 0.18
Nodes (10): BusId, Group, Output, ChannelId, NodeId, Bus, Input, SendTap (+2 more)

### Community 29 - "Chain & Session Presets"
Cohesion: 0.26
Nodes (9): ChainPreset, mixed_chain_round_trip(), PresetError, Invalid, Io, Json, Version, SessionPreset (+1 more)

### Community 30 - "Capture Diagnostics & Timing"
Cohesion: 0.25
Nodes (6): calibrate(), counter(), Diagnostics, DurationUs, Stats, Timing

### Community 31 - "Live Capture & Resampling"
Cohesion: 0.22
Nodes (3): capture(), Frame, Playback

### Community 33 - "App README & HTML Entry"
Cohesion: 0.17
Nodes (13): AstralAudio for Windows, Editor Window Captured State Applied on Close, Frontend Build Prerequisite (npm ci + npm run build), Keyboard Grip Navigation (Space, arrows, Escape), Monitoring Stream Restart on Graph Change, v1 Session Format (display order strips, stable numeric IDs), Strip Rename and Drag Reordering, Tauri Launch Only Without Arguments (+5 more)

### Community 36 - "CLAP Control Jobs"
Cohesion: 0.27
Nodes (8): activate(), Activation, Command, Close, Retire, ControlJob, Exclusive, Processor

### Community 37 - "UI TypeScript Config"
Cohesion: 0.20
Nodes (9): compilerOptions, jsx, module, moduleResolution, skipLibCheck, strict, target, types (+1 more)

### Community 38 - "Stereo Resampler"
Cohesion: 0.40
Nodes (5): cubic(), fill_steers_consumption_smoothly(), InvalidRate, one_second_in_both_directions(), StereoResampler

### Community 40 - "Preset Slots & Resolution"
Cohesion: 0.29
Nodes (7): PresetSlot, Resolution, Found, MissingPlugin, resolution_priority(), inspect(), PluginInfo

### Community 41 - "Live Capture Tests"
Cohesion: 0.25
Nodes (4): configuration(), mixed_rate_playback_tracks_a_fast_capture_clock(), mono_capture_chunked_stereo_playback_and_xruns(), negotiation_accepts_independent_rates()

### Community 43 - "VST3 Error Types"
Cohesion: 0.25
Nodes (8): Vst3Error, Call, Config, Disconnected, Io, Layout, Library, Missing

### Community 44 - "CLAP Processor Init"
Cohesion: 0.33
Nodes (3): Load, initialize(), parameters()

### Community 45 - "Plugin Format Dispatch"
Cohesion: 0.33
Nodes (3): PluginFormat, Clap, Vst3

### Community 46 - "Workspace Crate Dependencies"
Cohesion: 0.83
Nodes (4): astral-app, astral-engine, astral-io, astral-plugin-host

## Knowledge Gaps
- **74 isolated node(s):** `Float`, `Buffer`, `Build`, `Chain`, `Formats` (+69 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 295 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `PluginInfo` connect `Plugin Loader & Info` to `Tauri Mixer App`, `Console Chain & Slots`, `CLAP AudioPlugin Impl`, `VST3 Instance & Editor Tests`, `CLAP Processor Init`, `VST3 Module & Lifecycle Jobs`, `CLAP Host Params & Buffers`, `VST3 Instance State & Params`, `VST3 Audio Buses & Jobs`?**
  _High betweenness centrality (0.041) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `Vst3Plugin` (e.g. with `Changes` and `Edits`) actually correct?**
  _`Vst3Plugin` has 3 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Float`, `Buffer`, `Build` to the rest of the system?**
  _74 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `VST3 Editor & Messages` be split into smaller, more focused modules?**
  _Cohesion score 0.06153846153846154 - nodes in this community are weakly interconnected._
- **Why does `AudioPlugin` connect `Plugin Loader & Info` to `Mixer FX Handoff`, `CLAP AudioPlugin Impl`, `Smoke App & Plugin CLI`, `VST3 Module & Lifecycle Jobs`, `Mixer PDC Tests`, `CLAP Host Params & Buffers`, `Chain Error Tests`, `VST3 Audio Buses & Jobs`?**
  _High betweenness centrality (0.037) - this node is a cross-community bridge._
- **Are the 11 inferred relationships involving `ChainError` (e.g. with `.render()` and `chain()`) actually correct?**
  _`ChainError` has 11 INFERRED edges - model-reasoned connections that need verification._
- **Should `Tauri Mixer App` be split into smaller, more focused modules?**
  _Cohesion score 0.058699101004759384 - nodes in this community are weakly interconnected._