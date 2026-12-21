# Graph Report - AstralAudio  (2026-12-21)

## Corpus Check
- 16 files · ~47,656 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1481 nodes · 3320 edges · 62 communities (51 shown, 11 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 156 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Live Stream Capture & Config
- VST3 Parameter Edits & Buffers
- Engine AudioPlugin & FxSlot
- Console Chain & Session
- CLAP Errors & Scene Storage
- Chain Preset Serialization
- App Mixer Commands
- App Bindings & MIDI Actions
- Audio Device Enumeration
- Engine Mixer Channel Modes
- UI Routing Components
- App Tray & Command Handlers
- UI Bindings & Learn Overlay
- Windows Hotkeys & Bindings IPC
- Workspace Crates & Guidelines
- Stereo Resampler & Tests
- UI npm Dependencies
- CLAP Host Processor
- App Entry & Live Plugin
- UI Icons
- Engine Mixer Tests
- Bindings Store Persistence
- UI Scenes & Mixer Actions
- Plugin Host Architecture Docs
- VST3 Window Procedures
- VST3 Instance & Tests
- VST3 Mirror & Editor Tests
- VST3 Attribute Access
- Windows Autostart Helpers
- Console Scene & Insert Actions
- VST3 Instance & Editor
- Stream Capture & Restore
- CLAP Plugin Lifecycle
- Plugin Format Loaders
- Mixer Control & Safety Limiter
- Mixer Graph Node Types
- VST3 Editor Window
- UI Context Menu
- CLAP Editor API Config
- VST3 Host Parameter Edits
- VST3 Message Attributes
- Engine Diagnostics Counters
- App Behavior Documentation
- CLAP Editor State & Hotkeys
- MIDI Input Manager
- Mixer Graph Identifiers
- Mixer Plan & Sends
- UI Strip Drag & Drop
- UI Routing Matrix
- Plugin Host Loaders & Chain
- Engine Plugin Traits & Capture
- UI TypeScript Config
- CLAP Host Handlers
- MIDI Mapping & Safety Limiter
- MIDI Message Parsing
- Delay Line & PDC
- VST3 Error Types
- Hotkey Manager
- CLAP Plugin Parameters
- Workspace Crate Roots
- Plugin Safety & Routing Docs

## God Nodes (most connected - your core abstractions)
1. `locked()` - 37 edges
2. `Action` - 34 edges
3. `fail()` - 31 edges
4. `LiveError` - 30 edges
5. `Vst3Plugin` - 30 edges
6. `App()` - 29 edges
7. `Strip()` - 29 edges
8. `Instance` - 27 edges
9. `ClapPlugin` - 27 edges
10. `Console` - 27 edges

## Surprising Connections (you probably didn't know these)
- `sink_playback_resamples_and_silences_on_starvation()` --references--> `LiveError`  [INFERRED]
  crates/astral-io/src/live/tests.rs → crates/astral-io/src/live.rs
- `Vst3Editor` --references--> `Edits`  [INFERRED]
  crates/astral-plugin-host/src/vst3/mod.rs → crates/astral-plugin-host/src/vst3/edits.rs
- `Host` --references--> `Requests`  [INFERRED]
  crates/astral-plugin-host/src/clap.rs → crates/astral-plugin-host/src/clap/editor.rs
- `Vst3Editor` --references--> `Feed`  [INFERRED]
  crates/astral-plugin-host/src/vst3/mod.rs → crates/astral-plugin-host/src/vst3/mirror.rs
- `Vst3Plugin` --references--> `Tap`  [INFERRED]
  crates/astral-plugin-host/src/vst3/mod.rs → crates/astral-plugin-host/src/vst3/mirror.rs

## Import Cycles
- 1-file cycle: `crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/lib.rs`
- 1-file cycle: `crates/astral-app/src/bindings.rs -> crates/astral-app/src/bindings.rs`
- 1-file cycle: `crates/astral-plugin-host/src/window.rs -> crates/astral-plugin-host/src/window.rs`
- 1-file cycle: `crates/astral-app/src/autostart.rs -> crates/astral-app/src/autostart.rs`
- 2-file cycle: `crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/lib.rs`
- 2-file cycle: `crates/astral-plugin-host/src/clap.rs -> crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/clap.rs`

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

## Communities (62 total, 11 thin omitted)

### Community 0 - "Live Stream Capture & Config"
Cohesion: 0.05
Nodes (45): best_config(), capture(), CaptureSlot, configuration(), FeedTarget, Group, Input, Frame (+37 more)

### Community 1 - "VST3 Parameter Edits & Buffers"
Cohesion: 0.06
Nodes (16): Changes, Edits, EMPTY, Point, EnumValue, signed(), Buffers, Control (+8 more)

### Community 2 - "Engine AudioPlugin & FxSlot"
Cohesion: 0.05
Nodes (23): AudioPlugin, ChainError, Incompatible, InvalidBlock, InvalidConfig, Shared, FxChain, FxSlot (+15 more)

### Community 3 - "Console Chain & Session"
Cohesion: 0.07
Nodes (29): Audio, BLOCK, channel(), channel_input_source(), channel_mode(), channel_output_source(), compute_latency(), Device (+21 more)

### Community 4 - "CLAP Errors & Scene Storage"
Cohesion: 0.06
Nodes (26): delete_scene(), existing_scene_path(), is_reserved_windows_name(), MAX_SCENE_NAME_LEN, sanitize_blocks_traversal_strips_invalid_and_rejects_empty(), sanitize_scene_name(), save_scene(), scene_path() (+18 more)

### Community 5 - "Chain Preset Serialization"
Cohesion: 0.06
Nodes (33): ChainPreset, CHANNEL_COLORS, ChannelPreset, deserialize(), mixed_chain_round_trip(), PresetError, Invalid, Io (+25 more)

### Community 6 - "App Mixer Commands"
Cohesion: 0.08
Nodes (49): initial(), Action, AddBus, AddInput, AddOutput, ChannelColor, DeleteBus, Device (+41 more)

### Community 7 - "App Bindings & MIDI Actions"
Cohesion: 0.17
Nodes (37): cancel_binding_learn(), change(), clear_all_bindings(), configure_midi(), copy_insert(), create_empty_scene(), delete_scene(), dispatch_binding_target() (+29 more)

### Community 8 - "Audio Device Enumeration"
Cohesion: 0.10
Nodes (21): AudioDevice, default_device(), DeviceError, Backend, Enumeration, Formats, Name, DeviceInfo (+13 more)

### Community 9 - "Engine Mixer Channel Modes"
Cohesion: 0.09
Nodes (15): ChannelMode, Left, Mono, Right, Stereo, ChannelStrip, Fader, Meter (+7 more)

### Community 10 - "UI Routing Components"
Cohesion: 0.13
Nodes (33): Handle(), useTarget(), Cable, Pin, Power, Route, X, controlMenuProps() (+25 more)

### Community 11 - "App Tray & Command Handlers"
Cohesion: 0.07
Nodes (10): AUTOSAVE_DEBOUNCE, build_tray_menu(), list_bindings(), list_input_devices(), list_output_devices(), ManagedHotkeys, ManagedMidi, SCENE_MENU_PREFIX (+2 more)

### Community 12 - "UI Bindings & Learn Overlay"
Cohesion: 0.09
Nodes (31): BindingsSection(), LearnOverlay(), Action, Binding, bindingListeners, BindingsState, bindingsState, bindingTargetKey() (+23 more)

### Community 13 - "Windows Hotkeys & Bindings IPC"
Cohesion: 0.06
Nodes (3): ALLOWED_MODS, WM_RELOAD_HOTKEYS, WM_STOP_HOTKEYS

### Community 14 - "Workspace Crates & Guidelines"
Cohesion: 0.11
Nodes (15): arc-swap, astral-app, astral-engine, astral-io, astral-plugin-host, AstralAudio Agent Guidelines & Skills, cargo clippy --workspace --all-targets -- -D warnings, cargo fmt --check (+7 more)

### Community 15 - "Stereo Resampler & Tests"
Cohesion: 0.11
Nodes (9): cubic(), fill_steers_consumption_smoothly(), InvalidRate, one_second_in_both_directions(), StereoResampler, flush_inactive(), Host, Requests (+1 more)

### Community 16 - "UI npm Dependencies"
Cohesion: 0.09
Nodes (27): dependencies, @dnd-kit/core@^6.3.1, react@^19.3.1, react-dom@^19.3.1, @tauri-apps/api@^2.13.0, devDependencies, prettier@^3.10.3, tailwindcss@^4.3.5 (+19 more)

### Community 17 - "CLAP Host Processor"
Cohesion: 0.09
Nodes (7): Activation, Exclusive, insufficient_scratch_skips_native_call(), Main, Processor, stereo_ports_respect_pairing_and_block_length(), with_stereo_buffers()

### Community 18 - "App Entry & Live Plugin"
Cohesion: 0.11
Nodes (8): Gain, list_devices(), main(), monitor(), run(), smoke(), test_plugin(), timing()

### Community 19 - "UI Icons"
Cohesion: 0.18
Nodes (22): AudioLines, FolderOpen, GripVertical, Headphones, LayoutGrid, PanelLeft, Plus, Save (+14 more)

### Community 20 - "Engine Mixer Tests"
Cohesion: 0.22
Nodes (22): chain(), channel_merge_aligns_capture_with_cumulative_upstream_latency(), channel_modes_apply_before_inserts(), compensation_clamps_at_ceiling(), fx_bypass_skips_chain_and_preserves_slot_bypass(), graph(), group_input_sums_with_sends_before_mode_and_fx(), group_sums_inputs_and_rejects_feedback_atomically() (+14 more)

### Community 21 - "Bindings Store Persistence"
Cohesion: 0.10
Nodes (19): Binding, bindings_json_round_trip_replace_remove_and_fallback(), BindingsStore, BindingTarget, ChannelFader, ChannelFxBypass, ChannelMute, ChannelPan (+11 more)

### Community 22 - "UI Scenes & Mixer Actions"
Cohesion: 0.18
Nodes (23): ScenesPanel(), toggleAutostart(), connect(), copyInsert(), createEmptyScene(), deleteScene(), duplicateFxChain(), duplicateInsert() (+15 more)

### Community 23 - "Plugin Host Architecture Docs"
Cohesion: 0.13
Nodes (20): astral-app --list-plugins / --test-plugin, clack-host / clack-extensions 0.2.0 and clap-sys 0.5.0, CLAP Hosting, CLAP and VST3 Hosting, CLAP Stereo Port Requirement, ClapPlugin, Per-Instance Control Thread, FxSlot (+12 more)

### Community 24 - "VST3 Window Procedures"
Cohesion: 0.11
Nodes (6): client_correction_preserves_measured_chrome(), corrected_outer(), procedure(), resize(), STYLE, Window

### Community 25 - "VST3 Instance & Tests"
Cohesion: 0.11
Nodes (8): AUDIO, Controller, INPUT, MODE, open_editor_gain_reaches_next_block_and_survives_close(), OUTPUT, processing(), SAMPLE

### Community 26 - "VST3 Mirror & Editor Tests"
Cohesion: 0.16
Nodes (9): pro_q_live_gain(), Block, CAPACITY, editor_drains_stereo_and_discards_old_monitor_audio(), Feed, FRAMES, pump(), Session (+1 more)

### Community 27 - "VST3 Attribute Access"
Cohesion: 0.24
Nodes (6): Attributes, Value, Binary, Float, Integer, Text

### Community 28 - "Windows Autostart Helpers"
Cohesion: 0.12
Nodes (6): is_enabled(), RUN_KEY, set_enabled(), startup_command(), VALUE_NAME, wide()

### Community 29 - "Console Scene & Insert Actions"
Cohesion: 0.16
Nodes (3): Console, list_scenes(), scenes_round_trip_and_delete()

### Community 31 - "Stream Capture & Restore"
Cohesion: 0.19
Nodes (5): check(), Call, capture(), restore(), Stream

### Community 32 - "CLAP Plugin Lifecycle"
Cohesion: 0.18
Nodes (3): ClapPlugin, Prepare, Retire

### Community 33 - "Plugin Format Loaders"
Cohesion: 0.14
Nodes (7): ClapLoader, PluginFormat, Clap, Vst3, PluginInfo, PluginLoader, Vst3Loader

### Community 35 - "Mixer Graph Node Types"
Cohesion: 0.14
Nodes (8): Group, Output, Layout, MixerGraph, RoutingError, Busy, Cycle, InvalidRoute

### Community 36 - "VST3 Editor Window"
Cohesion: 0.22
Nodes (3): Frame, resize(), run()

### Community 37 - "UI Context Menu"
Cohesion: 0.17
Nodes (15): bindingMenuItems(), closeMenu(), ColorSwatch, ContextMenu(), emit(), isEditableTarget(), listeners, MenuItem (+7 more)

### Community 38 - "CLAP Editor API Config"
Cohesion: 0.16
Nodes (13): activate(), ClapError, Config, Disconnected, Editor, Io, Layout, Load (+5 more)

### Community 41 - "Engine Diagnostics Counters"
Cohesion: 0.25
Nodes (6): calibrate(), counter(), Diagnostics, DurationUs, Stats, Timing

### Community 42 - "App Behavior Documentation"
Cohesion: 0.17
Nodes (13): AstralAudio for Windows, Editor Window Captured State Applied on Close, Frontend Build Prerequisite (npm ci + npm run build), Keyboard Grip Navigation (Space, arrows, Escape), Monitoring Stream Restart on Graph Change, v1 Session Format (display order strips, stable numeric IDs), Strip Rename and Drag Reordering, Tauri Launch Only Without Arguments (+5 more)

### Community 43 - "CLAP Editor State & Hotkeys"
Cohesion: 0.21
Nodes (8): HotkeySpec, HotkeyState, ClapEditor, Command, Close, Control, Editor, ControlJob

### Community 44 - "MIDI Input Manager"
Cohesion: 0.18
Nodes (9): list_midi_inputs(), midi_trigger_matches(), MidiCallback, MidiCallbackCtx, MidiEvent, MidiManager, OpenMidi, utf16_cstr() (+1 more)

### Community 45 - "Mixer Graph Identifiers"
Cohesion: 0.26
Nodes (9): BusId, ChannelId, NodeId, Bus, Input, Route, SendTap, PostFader (+1 more)

### Community 46 - "Mixer Plan & Sends"
Cohesion: 0.26
Nodes (6): Node, inherit_sends(), mix(), Plan, SendOp, Step

### Community 47 - "UI Strip Drag & Drop"
Cohesion: 0.18
Nodes (9): ChainDragContext, computeSide(), Drags(), DropContext, DropSide, Indicator, SlotCopyContext, useDropSide() (+1 more)

### Community 48 - "UI Routing Matrix"
Cohesion: 0.30
Nodes (11): gainDb(), roleBadge(), RoutingMatrix(), shortDb(), trimGain(), wouldCreateCycle(), adjust(), control() (+3 more)

### Community 49 - "Plugin Host Loaders & Chain"
Cohesion: 0.31
Nodes (7): Editor, Clap, Vst3, instantiate(), Loaded, run(), Vst3Editor

### Community 51 - "UI TypeScript Config"
Cohesion: 0.20
Nodes (9): compilerOptions, jsx, module, moduleResolution, skipLibCheck, strict, target, types (+1 more)

### Community 53 - "MIDI Mapping & Safety Limiter"
Cohesion: 0.33
Nodes (8): midi_cc_to_fader(), midi_cc_to_pan(), midi_cc_to_unit(), midi_cc_to_wet(), midi_mapping_curves_parse_and_thresholds(), ChannelFxBypass, SafetyLimiter, fx_bypass_persists_defaults_and_toggles()

### Community 54 - "MIDI Message Parsing"
Cohesion: 0.25
Nodes (7): format_midi_label(), midi_in_proc(), midi_is_toggle_on(), MidiKind, Cc, Note, parse_midi_short_msg()

### Community 56 - "VST3 Error Types"
Cohesion: 0.29
Nodes (7): Vst3Error, Config, Disconnected, Io, Layout, Library, Missing

### Community 59 - "Workspace Crate Roots"
Cohesion: 0.83
Nodes (4): astral-app, astral-engine, astral-io, astral-plugin-host

## Knowledge Gaps
- **104 isolated node(s):** `Default`, `Device`, `None`, `Buffer`, `Build` (+99 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 423 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **11 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Vst3Plugin` connect `VST3 Parameter Edits & Buffers` to `Plugin Format Loaders`, `Engine AudioPlugin & FxSlot`, `CLAP Plugin Parameters`, `Plugin Host Loaders & Chain`, `VST3 Instance & Tests`, `VST3 Mirror & Editor Tests`?**
  _High betweenness centrality (0.027) - this node is a cross-community bridge._
- **Are the 13 inferred relationships involving `fail()` (e.g. with `main.tsx` and `App()`) actually correct?**
  _`fail()` has 13 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Default`, `Device`, `None` to the rest of the system?**
  _104 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Live Stream Capture & Config` be split into smaller, more focused modules?**
  _Cohesion score 0.05058717253839205 - nodes in this community are weakly interconnected._
- **Why does `ClapPlugin` connect `CLAP Plugin Lifecycle` to `Plugin Format Loaders`, `Engine AudioPlugin & FxSlot`, `CLAP Editor State & Hotkeys`, `Plugin Host Loaders & Chain`, `CLAP Host Processor`, `Hotkey Manager`, `CLAP Plugin Parameters`?**
  _High betweenness centrality (0.022) - this node is a cross-community bridge._
- **Are the 7 inferred relationships involving `LiveError` (e.g. with `fixed_buffer_rejection_retries_default()` and `group_bus_hybrid_capture_sums_with_sends_before_mode_and_fx()`) actually correct?**
  _`LiveError` has 7 INFERRED edges - model-reasoned connections that need verification._
- **Should `VST3 Parameter Edits & Buffers` be split into smaller, more focused modules?**
  _Cohesion score 0.05707762557077625 - nodes in this community are weakly interconnected._