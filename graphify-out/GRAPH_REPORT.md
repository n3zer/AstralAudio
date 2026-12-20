# Graph Report - AstralAudio  (2026-12-21)

## Corpus Check
- 8 files · ~37,979 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1290 nodes · 2759 edges · 53 communities (42 shown, 11 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 131 edges (avg confidence: 0.74)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- UI Strip Drag & Interactions
- Live Stream Capture & Config
- Engine AudioPlugin & FxChain
- Console Chain & Session
- Chain Preset Serialization
- App Tray & Session Persistence
- Plugin Host & CLAP Loader
- Window & Autostart Helpers
- App Mixer Channel Actions
- Audio Device Enumeration
- VST3 Parameter Edits
- UI npm Dependencies
- Workspace Crates & Guidelines
- Stereo Resampler & Tests
- CLAP Host Processor
- Plugin Host Info & Parameters
- Mixer Graph Node Types
- App Mixer Commands & Devices
- Engine Mixer Tests
- Plugin Host Architecture Docs
- Engine Mixer Channel Strips
- App Entry & Live Plugin
- VST3 Module Loading
- VST3 Instance & Editor
- VST3 Attribute Access
- VST3 Instance & Tests
- VST3 Mirror & Editor Tests
- Plugin Format Loaders
- Stream Capture & Restore
- CLAP Control Jobs & Module
- CLAP Editor API Config
- VST3 Editor Window
- VST3 Host Parameter Edits
- VST3 Message Attributes
- Engine Diagnostics Counters
- App Behavior Documentation
- Mixer Plan & Sends
- Mixer Control Service
- CLAP Plugin Lifecycle
- Mixer Control & Safety Limiter
- Engine Plugin Traits & Capture
- UI TypeScript Config
- CLAP Host Extensions
- CLAP Host Handlers
- VST3 Process Buffers
- Mixer Channel Modes
- CLAP Editor Control Jobs
- App Latency & Device Snapshots
- VST3 Error Types
- Delay Line & PDC
- Workspace Crate Roots
- Plugin Safety & Routing Docs

## God Nodes (most connected - your core abstractions)
1. `Action` - 31 edges
2. `LiveError` - 30 edges
3. `Vst3Plugin` - 30 edges
4. `ClapPlugin` - 27 edges
5. `Instance` - 27 edges
6. `ClapError` - 25 edges
7. `Audio` - 24 edges
8. `AudioPlugin` - 20 edges
9. `locked()` - 20 edges
10. `MixerControl` - 18 edges

## Surprising Connections (you probably didn't know these)
- `sink_playback_resamples_and_silences_on_starvation()` --references--> `LiveError`  [INFERRED]
  crates/astral-io/src/live/tests.rs → crates/astral-io/src/live.rs
- `Host` --references--> `Requests`  [INFERRED]
  crates/astral-plugin-host/src/clap.rs → crates/astral-plugin-host/src/clap/editor.rs
- `SendOp` --references--> `Fader`  [INFERRED]
  crates/astral-engine/src/mixer/plan.rs → crates/astral-engine/src/mixer.rs
- `run()` --references--> `ClapError`  [INFERRED]
  crates/astral-plugin-host/src/clap/editor.rs → crates/astral-plugin-host/src/clap.rs
- `pre_and_post_sends_follow_different_controls()` --references--> `ChannelId`  [INFERRED]
  crates/astral-engine/src/mixer/tests.rs → crates/astral-engine/src/mixer.rs

## Import Cycles
- 1-file cycle: `crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/lib.rs`
- 1-file cycle: `crates/astral-plugin-host/src/window.rs -> crates/astral-plugin-host/src/window.rs`
- 1-file cycle: `crates/astral-app/src/autostart.rs -> crates/astral-app/src/autostart.rs`
- 2-file cycle: `crates/astral-plugin-host/src/clap.rs -> crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/clap.rs`
- 2-file cycle: `crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/lib.rs`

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

## Communities (53 total, 11 thin omitted)

### Community 0 - "UI Strip Drag & Interactions"
Cohesion: 0.05
Nodes (94): computeSide(), Drags(), DropContext, DropSide, Handle(), Indicator, useDropSide(), useTarget() (+86 more)

### Community 1 - "Live Stream Capture & Config"
Cohesion: 0.05
Nodes (45): best_config(), capture(), CaptureSlot, configuration(), FeedTarget, Group, Input, Frame (+37 more)

### Community 2 - "Engine AudioPlugin & FxChain"
Cohesion: 0.05
Nodes (23): AudioPlugin, ChainError, Incompatible, InvalidBlock, InvalidConfig, Shared, FxChain, FxSlot (+15 more)

### Community 3 - "Console Chain & Session"
Cohesion: 0.08
Nodes (25): Audio, BLOCK, channel(), channel_mode(), channel_output_source(), Device, DeviceSettings, file_targets_and_slot_moves() (+17 more)

### Community 4 - "Chain Preset Serialization"
Cohesion: 0.06
Nodes (31): ChainPreset, ChannelPreset, deserialize(), mixed_chain_round_trip(), PresetError, Invalid, Io, Json (+23 more)

### Community 5 - "App Tray & Session Persistence"
Cohesion: 0.09
Nodes (26): AUTOSAVE_DEBOUNCE, build_tray_menu(), change(), delete_scene(), edit(), flush_session(), list_scenes(), load_scene() (+18 more)

### Community 6 - "Plugin Host & CLAP Loader"
Cohesion: 0.07
Nodes (23): Editor, Clap, Vst3, instantiate(), Loaded, run(), delete_scene(), existing_scene_path() (+15 more)

### Community 7 - "Window & Autostart Helpers"
Cohesion: 0.06
Nodes (12): is_enabled(), RUN_KEY, set_enabled(), startup_command(), VALUE_NAME, wide(), client_correction_preserves_measured_chrome(), corrected_outer() (+4 more)

### Community 8 - "App Mixer Channel Actions"
Cohesion: 0.13
Nodes (25): channel_input_source(), write_atomic(), DeleteBus, InputDevice, Mode, OutputDevice, Pan, Rename (+17 more)

### Community 9 - "Audio Device Enumeration"
Cohesion: 0.10
Nodes (21): AudioDevice, default_device(), DeviceError, Backend, Enumeration, Formats, Name, DeviceInfo (+13 more)

### Community 10 - "VST3 Parameter Edits"
Cohesion: 0.11
Nodes (6): Changes, Edits, EMPTY, Point, EnumValue, signed()

### Community 11 - "UI npm Dependencies"
Cohesion: 0.09
Nodes (28): dependencies, @dnd-kit/core@^6.3.1, react@^19.3.1, react-dom@^19.3.1, @tauri-apps/api@^2.13.0, devDependencies, prettier@^3.10.3, tailwindcss@^4.3.5 (+20 more)

### Community 12 - "Workspace Crates & Guidelines"
Cohesion: 0.11
Nodes (15): arc-swap, astral-app, astral-engine, astral-io, astral-plugin-host, AstralAudio Agent Guidelines & Skills, cargo clippy --workspace --all-targets -- -D warnings, cargo fmt --check (+7 more)

### Community 13 - "Stereo Resampler & Tests"
Cohesion: 0.11
Nodes (9): cubic(), fill_steers_consumption_smoothly(), InvalidRate, one_second_in_both_directions(), StereoResampler, flush_inactive(), Host, Requests (+1 more)

### Community 14 - "CLAP Host Processor"
Cohesion: 0.10
Nodes (7): Activation, Exclusive, insufficient_scratch_skips_native_call(), Main, Processor, stereo_ports_respect_pairing_and_block_length(), with_stereo_buffers()

### Community 15 - "Plugin Host Info & Parameters"
Cohesion: 0.10
Nodes (5): Parameter, PluginInfo, SAMPLE, Vst3Editor, Vst3Plugin

### Community 16 - "Mixer Graph Node Types"
Cohesion: 0.12
Nodes (16): BusId, Group, Output, ChannelId, Layout, NodeId, Bus, Input (+8 more)

### Community 17 - "App Mixer Commands & Devices"
Cohesion: 0.09
Nodes (23): Action, AddBus, AddInput, AddOutput, Device, Disconnect, Drop, Fader (+15 more)

### Community 18 - "Engine Mixer Tests"
Cohesion: 0.24
Nodes (20): chain(), channel_merge_aligns_capture_with_cumulative_upstream_latency(), channel_modes_apply_before_inserts(), compensation_clamps_at_ceiling(), graph(), group_input_sums_with_sends_before_mode_and_fx(), group_sums_inputs_and_rejects_feedback_atomically(), impulse() (+12 more)

### Community 19 - "Plugin Host Architecture Docs"
Cohesion: 0.13
Nodes (20): astral-app --list-plugins / --test-plugin, clack-host / clack-extensions 0.2.0 and clap-sys 0.5.0, CLAP Hosting, CLAP and VST3 Hosting, CLAP Stereo Port Requirement, ClapPlugin, Per-Instance Control Thread, FxSlot (+12 more)

### Community 20 - "Engine Mixer Channel Strips"
Cohesion: 0.14
Nodes (10): ChannelStrip, Fader, Meter, NodeControl, OutputBus, pan_gains(), SAFETY_CEILING, SAFETY_HEADROOM (+2 more)

### Community 21 - "App Entry & Live Plugin"
Cohesion: 0.14
Nodes (8): Gain, list_devices(), main(), monitor(), run(), smoke(), test_plugin(), timing()

### Community 22 - "VST3 Module Loading"
Cohesion: 0.16
Nodes (7): binary(), enter_bundle(), Exit, Loaded, Module, string(), uid()

### Community 23 - "VST3 Instance & Editor"
Cohesion: 0.20
Nodes (3): Instance, pro_q_editor_state_reaches_playback(), pro_q_live_gain()

### Community 24 - "VST3 Attribute Access"
Cohesion: 0.24
Nodes (6): Attributes, Value, Binary, Float, Integer, Text

### Community 25 - "VST3 Instance & Tests"
Cohesion: 0.12
Nodes (7): AUDIO, Controller, INPUT, MODE, open_editor_gain_reaches_next_block_and_survives_close(), OUTPUT, processing()

### Community 26 - "VST3 Mirror & Editor Tests"
Cohesion: 0.19
Nodes (8): Block, CAPACITY, editor_drains_stereo_and_discards_old_monitor_audio(), Feed, FRAMES, pump(), Session, Tap

### Community 27 - "Plugin Format Loaders"
Cohesion: 0.14
Nodes (6): ClapLoader, PluginFormat, Clap, Vst3, PluginLoader, Vst3Loader

### Community 28 - "Stream Capture & Restore"
Cohesion: 0.21
Nodes (4): check(), capture(), restore(), Stream

### Community 29 - "CLAP Control Jobs & Module"
Cohesion: 0.27
Nodes (7): Control, control(), inspect(), Job, lifecycle_jobs_share_a_dedicated_thread(), Result, Vst3State

### Community 30 - "CLAP Editor API Config"
Cohesion: 0.15
Nodes (11): ClapError, Config, Disconnected, Editor, Io, Layout, Missing, NoState (+3 more)

### Community 31 - "VST3 Editor Window"
Cohesion: 0.22
Nodes (3): Frame, resize(), run()

### Community 34 - "Engine Diagnostics Counters"
Cohesion: 0.25
Nodes (6): calibrate(), counter(), Diagnostics, DurationUs, Stats, Timing

### Community 35 - "App Behavior Documentation"
Cohesion: 0.17
Nodes (13): AstralAudio for Windows, Editor Window Captured State Applied on Close, Frontend Build Prerequisite (npm ci + npm run build), Keyboard Grip Navigation (Space, arrows, Escape), Monitoring Stream Restart on Graph Change, v1 Session Format (display order strips, stable numeric IDs), Strip Rename and Drag Reordering, Tauri Launch Only Without Arguments (+5 more)

### Community 36 - "Mixer Plan & Sends"
Cohesion: 0.26
Nodes (6): Node, inherit_sends(), mix(), Plan, SendOp, Step

### Community 41 - "UI TypeScript Config"
Cohesion: 0.20
Nodes (9): compilerOptions, jsx, module, moduleResolution, skipLibCheck, strict, target, types (+1 more)

### Community 42 - "CLAP Host Extensions"
Cohesion: 0.27
Nodes (4): activate(), Load, initialize(), parameters()

### Community 45 - "Mixer Channel Modes"
Cohesion: 0.25
Nodes (5): ChannelMode, Left, Mono, Right, Stereo

### Community 46 - "CLAP Editor Control Jobs"
Cohesion: 0.28
Nodes (6): ClapEditor, Command, Close, Control, Retire, ControlJob

### Community 47 - "App Latency & Device Snapshots"
Cohesion: 0.29
Nodes (6): compute_latency(), LatencyInfo, get_state_snapshot(), latency_calculation_and_zero_rate_fallback(), list_input_devices(), list_output_devices()

### Community 48 - "VST3 Error Types"
Cohesion: 0.25
Nodes (8): Vst3Error, Call, Config, Disconnected, Io, Layout, Library, Missing

### Community 50 - "Workspace Crate Roots"
Cohesion: 0.83
Nodes (4): astral-app, astral-engine, astral-io, astral-plugin-host

## Knowledge Gaps
- **91 isolated node(s):** `Default`, `Device`, `None`, `Buffer`, `Build` (+86 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 356 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AudioPlugin` connect `Engine AudioPlugin & FxChain` to `CLAP Plugin Lifecycle`, `Plugin Format Loaders`, `CLAP Host Processor`, `Plugin Host Info & Parameters`?**
  _High betweenness centrality (0.035) - this node is a cross-community bridge._
- **Are the 7 inferred relationships involving `LiveError` (e.g. with `fixed_buffer_rejection_retries_default()` and `group_bus_hybrid_capture_sums_with_sends_before_mode_and_fx()`) actually correct?**
  _`LiveError` has 7 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Default`, `Device`, `None` to the rest of the system?**
  _91 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `UI Strip Drag & Interactions` be split into smaller, more focused modules?**
  _Cohesion score 0.05054945054945055 - nodes in this community are weakly interconnected._
- **Why does `ClapError` connect `CLAP Editor API Config` to `CLAP Plugin Lifecycle`, `CLAP Host Extensions`, `Stereo Resampler & Tests`, `CLAP Editor Control Jobs`, `CLAP Host Processor`, `Plugin Format Loaders`?**
  _High betweenness centrality (0.034) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `Vst3Plugin` (e.g. with `Changes` and `Edits`) actually correct?**
  _`Vst3Plugin` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `Live Stream Capture & Config` be split into smaller, more focused modules?**
  _Cohesion score 0.05092592592592592 - nodes in this community are weakly interconnected._