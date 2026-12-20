# Graph Report - AstralAudio  (2026-12-21)

## Corpus Check
- 9 files · ~36,146 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1252 nodes · 2621 edges · 53 communities (42 shown, 11 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 125 edges (avg confidence: 0.73)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Community 0
- Community 1
- Community 2
- Community 3
- Community 4
- Community 5
- Community 6
- Community 7
- Community 8
- Community 9
- Community 10
- Community 11
- Community 12
- Community 13
- Community 14
- Community 15
- Community 16
- Community 17
- Community 18
- Community 19
- Community 20
- Community 21
- Community 22
- Community 23
- Community 24
- Community 25
- Community 26
- Community 27
- Community 28
- Community 29
- Community 30
- Community 31
- Community 32
- Community 33
- Community 34
- Community 35
- Community 36
- Community 37
- Community 38
- Community 39
- Community 40
- Community 41
- Community 42
- Community 43
- Community 44
- Community 45
- Community 46
- Community 47
- Community 48
- Community 49
- Community 50
- Community 52

## God Nodes (most connected - your core abstractions)
1. `LiveError` - 31 edges
2. `Vst3Plugin` - 30 edges
3. `Action` - 30 edges
4. `ClapPlugin` - 27 edges
5. `Instance` - 27 edges
6. `ClapError` - 25 edges
7. `Audio` - 22 edges
8. `AudioPlugin` - 20 edges
9. `MixerControl` - 18 edges
10. `ChainError` - 17 edges

## Surprising Connections (you probably didn't know these)
- `gain()` --references--> `FxChain`  [INFERRED]
  crates/astral-engine/src/tests.rs → crates/astral-engine/src/lib.rs
- `Host` --references--> `Requests`  [INFERRED]
  crates/astral-plugin-host/src/clap.rs → crates/astral-plugin-host/src/clap/editor.rs
- `pre_and_post_sends_follow_different_controls()` --references--> `ChannelId`  [INFERRED]
  crates/astral-engine/src/mixer/tests.rs → crates/astral-engine/src/mixer.rs
- `SendOp` --references--> `Fader`  [INFERRED]
  crates/astral-engine/src/mixer/plan.rs → crates/astral-engine/src/mixer.rs
- `Vst3Editor` --references--> `Edits`  [INFERRED]
  crates/astral-plugin-host/src/vst3/mod.rs → crates/astral-plugin-host/src/vst3/edits.rs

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

### Community 0 - "Community 0"
Cohesion: 0.05
Nodes (91): computeSide(), Drags(), DropContext, DropSide, Handle(), Indicator, useDropSide(), useTarget() (+83 more)

### Community 1 - "Community 1"
Cohesion: 0.05
Nodes (41): best_config(), capture(), CaptureSlot, configuration(), FeedTarget, Group, Input, Frame (+33 more)

### Community 2 - "Community 2"
Cohesion: 0.05
Nodes (22): Frame, resize(), run(), check(), Vst3Error, Call, Config, Disconnected (+14 more)

### Community 3 - "Community 3"
Cohesion: 0.08
Nodes (26): Audio, BLOCK, channel(), channel_mode(), channel_output_source(), Device, DeviceSettings, file_targets_and_slot_moves() (+18 more)

### Community 4 - "Community 4"
Cohesion: 0.06
Nodes (31): ChainPreset, ChannelPreset, deserialize(), mixed_chain_round_trip(), PresetError, Invalid, Io, Json (+23 more)

### Community 5 - "Community 5"
Cohesion: 0.06
Nodes (12): is_enabled(), RUN_KEY, set_enabled(), startup_command(), VALUE_NAME, wide(), client_correction_preserves_measured_chrome(), corrected_outer() (+4 more)

### Community 6 - "Community 6"
Cohesion: 0.10
Nodes (8): Capture, Attributes, Message, Value, Binary, Float, Integer, Text

### Community 7 - "Community 7"
Cohesion: 0.12
Nodes (9): PluginInfo, Control, control(), inspect(), Job, lifecycle_jobs_share_a_dedicated_thread(), Result, Vst3Plugin (+1 more)

### Community 8 - "Community 8"
Cohesion: 0.10
Nodes (21): AudioDevice, default_device(), DeviceError, Backend, Enumeration, Formats, Name, DeviceInfo (+13 more)

### Community 9 - "Community 9"
Cohesion: 0.10
Nodes (6): Changes, Edits, EMPTY, Point, EnumValue, signed()

### Community 10 - "Community 10"
Cohesion: 0.12
Nodes (11): default_paths(), discover(), discovers_nested_files_and_treats_bundles_as_leaves(), index(), inspect(), normalize(), open(), PluginInfo (+3 more)

### Community 11 - "Community 11"
Cohesion: 0.11
Nodes (15): arc-swap, astral-app, astral-engine, astral-io, astral-plugin-host, AstralAudio Agent Guidelines & Skills, cargo clippy --workspace --all-targets -- -D warnings, cargo fmt --check (+7 more)

### Community 12 - "Community 12"
Cohesion: 0.11
Nodes (9): cubic(), fill_steers_consumption_smoothly(), InvalidRate, one_second_in_both_directions(), StereoResampler, flush_inactive(), Host, Requests (+1 more)

### Community 13 - "Community 13"
Cohesion: 0.10
Nodes (26): dependencies, @dnd-kit/core@^6.3.1, react@^19.3.1, @tauri-apps/api@^2.13.0, devDependencies, prettier@^3.10.3, tailwindcss@^4.3.5, @tailwindcss/vite@^4.3.5 (+18 more)

### Community 14 - "Community 14"
Cohesion: 0.09
Nodes (8): compute_latency(), LatencyInfo, AUTOSAVE_DEBOUNCE, get_state_snapshot(), latency_calculation_and_zero_rate_fallback(), list_input_devices(), list_output_devices(), Shared

### Community 15 - "Community 15"
Cohesion: 0.11
Nodes (8): Gain, list_devices(), main(), monitor(), run(), smoke(), test_plugin(), timing()

### Community 16 - "Community 16"
Cohesion: 0.14
Nodes (19): channel_input_source(), move_channel(), move_channel_index(), DeleteBus, InputDevice, Mode, OutputDevice, Rename (+11 more)

### Community 17 - "Community 17"
Cohesion: 0.17
Nodes (6): AudioChain, Chain, ChainControl, ChainPublisher, Handoff, Handoff<T>

### Community 18 - "Community 18"
Cohesion: 0.24
Nodes (20): chain(), channel_merge_aligns_capture_with_cumulative_upstream_latency(), channel_modes_apply_before_inserts(), compensation_clamps_at_ceiling(), graph(), group_input_sums_with_sends_before_mode_and_fx(), group_sums_inputs_and_rejects_feedback_atomically(), impulse() (+12 more)

### Community 19 - "Community 19"
Cohesion: 0.13
Nodes (20): astral-app --list-plugins / --test-plugin, clack-host / clack-extensions 0.2.0 and clap-sys 0.5.0, CLAP Hosting, CLAP and VST3 Hosting, CLAP Stereo Port Requirement, ClapPlugin, Per-Instance Control Thread, FxSlot (+12 more)

### Community 20 - "Community 20"
Cohesion: 0.14
Nodes (10): ChannelStrip, Fader, Meter, NodeControl, OutputBus, pan_gains(), SAFETY_CEILING, SAFETY_HEADROOM (+2 more)

### Community 21 - "Community 21"
Cohesion: 0.12
Nodes (4): AudioPlugin, FxSlot, SlotControls, Affine

### Community 22 - "Community 22"
Cohesion: 0.11
Nodes (4): insufficient_scratch_skips_native_call(), Main, stereo_ports_respect_pairing_and_block_length(), with_stereo_buffers()

### Community 23 - "Community 23"
Cohesion: 0.12
Nodes (11): activate(), Activation, Load, Command, Close, Prepare, ControlJob, Exclusive (+3 more)

### Community 24 - "Community 24"
Cohesion: 0.13
Nodes (13): ClapEditor, ClapError, Config, Disconnected, Editor, Io, Layout, Missing (+5 more)

### Community 25 - "Community 25"
Cohesion: 0.11
Nodes (19): Action, AddBus, AddOutput, Device, Disconnect, Drop, Fader, File (+11 more)

### Community 26 - "Community 26"
Cohesion: 0.12
Nodes (8): AUDIO, Controller, INPUT, MODE, open_editor_gain_reaches_next_block_and_survives_close(), OUTPUT, processing(), SAMPLE

### Community 27 - "Community 27"
Cohesion: 0.18
Nodes (11): BusId, Group, Output, ChannelId, NodeId, Bus, Input, Route (+3 more)

### Community 28 - "Community 28"
Cohesion: 0.13
Nodes (6): Layout, MixerControl, RoutingError, Busy, Cycle, InvalidRoute

### Community 29 - "Community 29"
Cohesion: 0.16
Nodes (4): ClapPlugin, Retire, parameters(), Parameter

### Community 30 - "Community 30"
Cohesion: 0.32
Nodes (15): write_atomic(), change(), edit(), flush_session(), locked(), notify(), Reply, run() (+7 more)

### Community 31 - "Community 31"
Cohesion: 0.22
Nodes (12): ChainError, Incompatible, InvalidBlock, InvalidConfig, Shared, backpressure_preserves_retired_chains(), bypass_is_live(), gain() (+4 more)

### Community 32 - "Community 32"
Cohesion: 0.19
Nodes (7): Block, CAPACITY, editor_drains_stereo_and_discards_old_monitor_audio(), Feed, FRAMES, Session, Tap

### Community 34 - "Community 34"
Cohesion: 0.15
Nodes (6): ClapLoader, PluginFormat, Clap, Vst3, PluginLoader, Vst3Loader

### Community 36 - "Community 36"
Cohesion: 0.25
Nodes (6): calibrate(), counter(), Diagnostics, DurationUs, Stats, Timing

### Community 37 - "Community 37"
Cohesion: 0.22
Nodes (7): Editor, Clap, Vst3, instantiate(), Loaded, run(), Vst3Editor

### Community 38 - "Community 38"
Cohesion: 0.24
Nodes (6): Node, inherit_sends(), mix(), Plan, SendOp, Step

### Community 39 - "Community 39"
Cohesion: 0.17
Nodes (13): AstralAudio for Windows, Editor Window Captured State Applied on Close, Frontend Build Prerequisite (npm ci + npm run build), Keyboard Grip Navigation (Space, arrows, Escape), Monitoring Stream Restart on Graph Change, v1 Session Format (display order strips, stable numeric IDs), Strip Rename and Drag Reordering, Tauri Launch Only Without Arguments (+5 more)

### Community 41 - "Community 41"
Cohesion: 0.20
Nodes (9): compilerOptions, jsx, module, moduleResolution, skipLibCheck, strict, target, types (+1 more)

### Community 42 - "Community 42"
Cohesion: 0.25
Nodes (5): ChannelMode, Left, Mono, Right, Stereo

### Community 43 - "Community 43"
Cohesion: 0.29
Nodes (7): Mix, Drag, Channel, Plugin, Send, Slot, missing_slot_blobs_stay_in_rust_and_survive_moves()

### Community 50 - "Community 50"
Cohesion: 0.83
Nodes (4): astral-app, astral-engine, astral-io, astral-plugin-host

## Knowledge Gaps
- **90 isolated node(s):** `Incompatible`, `InvalidBlock`, `InvalidConfig`, `Shared`, `Busy` (+85 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 349 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Instance` connect `Community 35` to `Community 33`, `Community 7`, `Community 47`, `Community 49`, `Community 26`?**
  _High betweenness centrality (0.044) - this node is a cross-community bridge._
- **Are the 8 inferred relationships involving `LiveError` (e.g. with `console.rs` and `fixed_buffer_rejection_retries_default()`) actually correct?**
  _`LiveError` has 8 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Incompatible`, `InvalidBlock`, `InvalidConfig` to the rest of the system?**
  _90 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.05089108910891089 - nodes in this community are weakly interconnected._
- **Why does `ClapError` connect `Community 24` to `Community 34`, `Community 7`, `Community 12`, `Community 22`, `Community 23`, `Community 29`?**
  _High betweenness centrality (0.042) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `Vst3Plugin` (e.g. with `Changes` and `Edits`) actually correct?**
  _`Vst3Plugin` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.05468215994531784 - nodes in this community are weakly interconnected._