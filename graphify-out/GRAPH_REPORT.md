# Graph Report - AstralAudio  (2026-12-21)

## Corpus Check
- 9 files · ~26,350 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1096 nodes · 2210 edges · 46 communities (36 shown, 10 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 97 edges (avg confidence: 0.71)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Plugin Host Loader & Buffers
- UI Strip Drag & Icons
- VST3 Editor & Instances
- App Mixer Commands & Devices
- VST3 Instance & Tests
- Console Chain Control
- Preset Serialization & Validation
- CLAP Editor Window Pump
- Stereo Resampler & Tests
- VST3 Attribute Queues
- VST3 Parameter Edits
- Engine Diagnostics Counters
- UI npm Dependencies
- Workspace Crates & Guidelines
- CLAP Host Processor
- Plugin Scanner & Discovery
- Audio Chain Handoff
- Engine Mixer Channel Strips
- App Entry & Live Plugin
- Plugin Host Architecture Docs
- Engine Abstraction & FxSlot
- Live Stream & Error Types
- Engine Mixer Tests
- Engine Chain Errors & Tests
- CLAP Editor API Config
- Mixer Graph Node Types
- Plugin Format Loaders
- App Behavior Documentation
- Mixer Plan & Sends
- Mixer Control & Live Stream
- Mixer Control Service
- Live Capture & Playback
- Mixer Routing Control
- CLAP Plugin Lifecycle
- UI TypeScript Config
- CLAP Host Extensions
- CLAP Host Handlers
- CLAP Editor Control Jobs
- Delay Line & PDC
- Engine FxChain Lifecycle
- Latency-Aware Plugin Trait
- Capture Plugin Interface
- Audio Stream Config
- Workspace Crate Roots
- Plugin Safety & Routing Docs

## God Nodes (most connected - your core abstractions)
1. `Vst3Plugin` - 30 edges
2. `ClapPlugin` - 27 edges
3. `Instance` - 27 edges
4. `ClapError` - 25 edges
5. `LiveError` - 22 edges
6. `Action` - 22 edges
7. `AudioPlugin` - 20 edges
8. `Audio` - 18 edges
9. `Result` - 17 edges
10. `ChainError` - 17 edges

## Surprising Connections (you probably didn't know these)
- `run()` --references--> `ClapError`  [INFERRED]
  crates/astral-plugin-host/src/clap/editor.rs → crates/astral-plugin-host/src/clap.rs
- `Vst3Editor` --references--> `Feed`  [INFERRED]
  crates/astral-plugin-host/src/vst3/mod.rs → crates/astral-plugin-host/src/vst3/mirror.rs
- `Vst3Plugin` --references--> `Tap`  [INFERRED]
  crates/astral-plugin-host/src/vst3/mod.rs → crates/astral-plugin-host/src/vst3/mirror.rs
- `Host` --references--> `Requests`  [INFERRED]
  crates/astral-plugin-host/src/clap.rs → crates/astral-plugin-host/src/clap/editor.rs
- `Vst3Editor` --references--> `Edits`  [INFERRED]
  crates/astral-plugin-host/src/vst3/mod.rs → crates/astral-plugin-host/src/vst3/edits.rs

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

## Communities (46 total, 10 thin omitted)

### Community 0 - "Plugin Host Loader & Buffers"
Cohesion: 0.06
Nodes (19): Editor, Clap, Vst3, instantiate(), Loaded, Parameter, PluginInfo, MODE (+11 more)

### Community 1 - "UI Strip Drag & Icons"
Cohesion: 0.08
Nodes (56): Drags(), Handle(), useTarget(), AudioLines, Cable, FolderOpen, GripVertical, Headphones (+48 more)

### Community 2 - "VST3 Editor & Instances"
Cohesion: 0.05
Nodes (22): Frame, resize(), run(), check(), Vst3Error, Call, Config, Disconnected (+14 more)

### Community 3 - "App Mixer Commands & Devices"
Cohesion: 0.06
Nodes (38): Action, AddBus, Device, Disconnect, Drop, File, Locate, Mix (+30 more)

### Community 4 - "VST3 Instance & Tests"
Cohesion: 0.07
Nodes (11): AUDIO, Controller, Host, INPUT, Instance, open_editor_gain_reaches_next_block_and_survives_close(), OUTPUT, pro_q_editor_state_reaches_playback() (+3 more)

### Community 5 - "Console Chain Control"
Cohesion: 0.09
Nodes (20): Audio, BLOCK, channel(), channel_mode(), Device, DeviceSettings, file_targets_and_slot_moves(), graph() (+12 more)

### Community 6 - "Preset Serialization & Validation"
Cohesion: 0.06
Nodes (30): ChainPreset, ChannelPreset, deserialize(), mixed_chain_round_trip(), PresetError, Invalid, Io, Json (+22 more)

### Community 7 - "CLAP Editor Window Pump"
Cohesion: 0.06
Nodes (10): flush_inactive(), Host, Requests, run(), client_correction_preserves_measured_chrome(), corrected_outer(), procedure(), resize() (+2 more)

### Community 8 - "Stereo Resampler & Tests"
Cohesion: 0.09
Nodes (19): run(), cubic(), fill_steers_consumption_smoothly(), InvalidRate, one_second_in_both_directions(), StereoResampler, AudioDevice, default_device() (+11 more)

### Community 9 - "VST3 Attribute Queues"
Cohesion: 0.12
Nodes (7): Attributes, Message, Value, Binary, Float, Integer, Text

### Community 10 - "VST3 Parameter Edits"
Cohesion: 0.10
Nodes (6): Changes, Edits, EMPTY, Point, EnumValue, signed()

### Community 11 - "Engine Diagnostics Counters"
Cohesion: 0.12
Nodes (14): calibrate(), counter(), Diagnostics, DurationUs, Stats, Timing, Block, CAPACITY (+6 more)

### Community 12 - "UI npm Dependencies"
Cohesion: 0.09
Nodes (28): dependencies, @dnd-kit/core@^6.3.1, react@^19.3.1, react-dom@^19.3.1, @tauri-apps/api@^2.13.0, devDependencies, prettier@^3.10.3, tailwindcss@^4.3.5 (+20 more)

### Community 13 - "Workspace Crates & Guidelines"
Cohesion: 0.11
Nodes (15): arc-swap, astral-app, astral-engine, astral-io, astral-plugin-host, AstralAudio Agent Guidelines & Skills, cargo clippy --workspace --all-targets -- -D warnings, cargo fmt --check (+7 more)

### Community 14 - "CLAP Host Processor"
Cohesion: 0.10
Nodes (7): Activation, Exclusive, insufficient_scratch_skips_native_call(), Main, Processor, stereo_ports_respect_pairing_and_block_length(), with_stereo_buffers()

### Community 15 - "Plugin Scanner & Discovery"
Cohesion: 0.14
Nodes (11): default_paths(), discover(), discovers_nested_files_and_treats_bundles_as_leaves(), index(), inspect(), normalize(), open(), PluginInfo (+3 more)

### Community 16 - "Audio Chain Handoff"
Cohesion: 0.16
Nodes (6): AudioChain, Chain, ChainControl, ChainPublisher, Handoff, Handoff<T>

### Community 17 - "Engine Mixer Channel Strips"
Cohesion: 0.12
Nodes (10): ChannelMode, Left, Mono, Right, Stereo, ChannelStrip, Fader, Meter (+2 more)

### Community 18 - "App Entry & Live Plugin"
Cohesion: 0.12
Nodes (8): Gain, list_devices(), main(), monitor(), run(), smoke(), test_plugin(), timing()

### Community 19 - "Plugin Host Architecture Docs"
Cohesion: 0.13
Nodes (20): astral-app --list-plugins / --test-plugin, clack-host / clack-extensions 0.2.0 and clap-sys 0.5.0, CLAP Hosting, CLAP and VST3 Hosting, CLAP Stereo Port Requirement, ClapPlugin, Per-Instance Control Thread, FxSlot (+12 more)

### Community 20 - "Engine Abstraction & FxSlot"
Cohesion: 0.14
Nodes (3): AudioPlugin, FxSlot, SlotControls

### Community 21 - "Live Stream & Error Types"
Cohesion: 0.11
Nodes (12): LiveError, Buffer, Build, Chain, Formats, Play, Rate, Routing (+4 more)

### Community 22 - "Engine Mixer Tests"
Cohesion: 0.28
Nodes (16): chain(), channel_merge_aligns_capture_with_cumulative_upstream_latency(), channel_modes_apply_before_inserts(), compensation_clamps_at_ceiling(), graph(), group_sums_inputs_and_rejects_feedback_atomically(), impulse(), independent_sends_and_sum() (+8 more)

### Community 23 - "Engine Chain Errors & Tests"
Cohesion: 0.20
Nodes (13): ChainError, Incompatible, InvalidBlock, InvalidConfig, Shared, Affine, backpressure_preserves_retired_chains(), bypass_is_live() (+5 more)

### Community 24 - "CLAP Editor API Config"
Cohesion: 0.15
Nodes (11): ClapError, Config, Disconnected, Editor, Io, Layout, Missing, NoState (+3 more)

### Community 25 - "Mixer Graph Node Types"
Cohesion: 0.21
Nodes (11): BusId, Group, Output, ChannelId, NodeId, Bus, Input, Route (+3 more)

### Community 26 - "Plugin Format Loaders"
Cohesion: 0.15
Nodes (6): ClapLoader, PluginFormat, Clap, Vst3, PluginLoader, Vst3Loader

### Community 27 - "App Behavior Documentation"
Cohesion: 0.17
Nodes (13): AstralAudio for Windows, Editor Window Captured State Applied on Close, Frontend Build Prerequisite (npm ci + npm run build), Keyboard Grip Navigation (Space, arrows, Escape), Monitoring Stream Restart on Graph Change, v1 Session Format (display order strips, stable numeric IDs), Strip Rename and Drag Reordering, Tauri Launch Only Without Arguments (+5 more)

### Community 28 - "Mixer Plan & Sends"
Cohesion: 0.26
Nodes (6): Node, inherit_sends(), mix(), Plan, SendOp, Step

### Community 29 - "Mixer Control & Live Stream"
Cohesion: 0.19
Nodes (3): Missing, NoFormat, LiveStream

### Community 31 - "Live Capture & Playback"
Cohesion: 0.26
Nodes (3): capture(), Frame, Playback

### Community 32 - "Mixer Routing Control"
Cohesion: 0.21
Nodes (6): Layout, MixerControl, RoutingError, Busy, Cycle, InvalidRoute

### Community 34 - "UI TypeScript Config"
Cohesion: 0.20
Nodes (9): compilerOptions, jsx, module, moduleResolution, skipLibCheck, strict, target, types (+1 more)

### Community 35 - "CLAP Host Extensions"
Cohesion: 0.27
Nodes (4): activate(), Load, initialize(), parameters()

### Community 37 - "CLAP Editor Control Jobs"
Cohesion: 0.28
Nodes (6): ClapEditor, Command, Close, Control, Retire, ControlJob

### Community 43 - "Workspace Crate Roots"
Cohesion: 0.83
Nodes (4): astral-app, astral-engine, astral-io, astral-plugin-host

## Knowledge Gaps
- **82 isolated node(s):** `Float`, `Config`, `Disconnected`, `Io`, `Layout` (+77 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 305 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `ClapError` connect `CLAP Editor API Config` to `Plugin Host Loader & Buffers`, `CLAP Plugin Lifecycle`, `CLAP Host Extensions`, `CLAP Editor Control Jobs`, `CLAP Editor Window Pump`, `CLAP Host Processor`, `Plugin Format Loaders`?**
  _High betweenness centrality (0.030) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `Vst3Plugin` (e.g. with `Changes` and `Edits`) actually correct?**
  _`Vst3Plugin` has 3 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Float`, `Config`, `Disconnected` to the rest of the system?**
  _82 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Plugin Host Loader & Buffers` be split into smaller, more focused modules?**
  _Cohesion score 0.06490384615384616 - nodes in this community are weakly interconnected._
- **Why does `AudioPlugin` connect `Engine Abstraction & FxSlot` to `Plugin Host Loader & Buffers`, `CLAP Plugin Lifecycle`, `Engine FxChain Lifecycle`, `CLAP Host Processor`, `Engine Chain Errors & Tests`, `Plugin Format Loaders`?**
  _High betweenness centrality (0.029) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `LiveError` (e.g. with `fixed_buffer_rejection_retries_default()` and `mixed_rate_playback_tracks_a_fast_capture_clock()`) actually correct?**
  _`LiveError` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `UI Strip Drag & Icons` be split into smaller, more focused modules?**
  _Cohesion score 0.08234126984126984 - nodes in this community are weakly interconnected._