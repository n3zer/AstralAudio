# Graph Report - AstralAudio  (2026-12-21)

## Corpus Check
- 9 files · ~18,249 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 808 nodes · 1628 edges · 37 communities (31 shown, 6 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 90 edges (avg confidence: 0.72)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Live Stream & Error Types
- egui Console GUI
- Plugin Editor Windows
- Console Chain & Presets
- VST3 Adapter & Lifecycle
- Chain Presets & Resolution
- Resampling & Device Enumeration
- Lock-Free Chain Handoff
- AGENTS.md Guidelines & Crates
- VST3 Parameter Edits
- Mixer PDC Tests
- Smoke App & Plugin CLI
- Plugin Scan & Preset Slots
- Plugin Host README Concepts
- CLAP Instance Control
- Plugin Loader Implementations
- VST3 Module Loading
- Mixer FX Control & Plan
- VST3 Instance Controller
- CLAP Audio Buffers
- Chain Error Tests
- VST3 State Stream
- Delay Line & Routing Plan
- Mixer Channel Strips
- Capture Diagnostics & Timing
- Mixer Bus & Route Types
- Mixer Graph Compile
- VST3 Host Interfaces
- CLAP AudioPlugin Impl
- CLAP Control Jobs
- VST3 Instance Constants
- CLAP GUI Host
- CLAP Host Extensions
- VST3 Error Types
- GUI Settings Persistence
- Workspace Crate Dependencies

## God Nodes (most connected - your core abstractions)
1. `ClapPlugin` - 24 edges
2. `ChainError` - 24 edges
3. `Instance` - 22 edges
4. `Vst3Plugin` - 22 edges
5. `LiveError` - 22 edges
6. `ClapError` - 21 edges
7. `PluginInfo` - 20 edges
8. `FxChain` - 18 edges
9. `Result` - 17 edges
10. `check()` - 17 edges

## Surprising Connections (you probably didn't know these)
- `run()` --references--> `ClapError`  [INFERRED]
  crates/astral-plugin-host/src/clap/editor.rs → crates/astral-plugin-host/src/clap.rs
- `Host` --references--> `Requests`  [INFERRED]
  crates/astral-plugin-host/src/clap.rs → crates/astral-plugin-host/src/clap/editor.rs
- `chain()` --references--> `ChainError`  [INFERRED]
  crates/astral-engine/src/mixer/tests.rs → crates/astral-engine/src/lib.rs
- `graph()` --references--> `ChainError`  [INFERRED]
  crates/astral-engine/src/mixer/tests.rs → crates/astral-engine/src/lib.rs
- `render()` --references--> `ChainError`  [INFERRED]
  crates/astral-engine/src/mixer/tests.rs → crates/astral-engine/src/lib.rs

## Import Cycles
- 2-file cycle: `crates/astral-plugin-host/src/vst3/instance.rs -> crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/instance.rs`
- 2-file cycle: `crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/scan.rs -> crates/astral-plugin-host/src/lib.rs`
- 2-file cycle: `crates/astral-engine/src/lib.rs -> crates/astral-engine/src/swap.rs -> crates/astral-engine/src/lib.rs`
- 3-file cycle: `crates/astral-plugin-host/src/vst3/edits.rs -> crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/instance.rs -> crates/astral-plugin-host/src/vst3/edits.rs`

## Hyperedges (group relationships)
- **AstralAudio Crate Boundary Layering** — agents_dependency_direction, agents_astral_app, agents_astral_engine, agents_astral_io, agents_astral_plugin_host [EXTRACTED 1.00]
- **CLAP Hosting Pipeline** — crates_astral_plugin_host_readme_clap, crates_astral_plugin_host_readme_clapplugin, crates_astral_plugin_host_readme_clap_stereo_io, crates_astral_plugin_host_readme_clack_host [EXTRACTED 1.00]
- **Real-Time Audio Safety Constraint Set** — agents_real_time_audio_safety, agents_zero_heap_allocation_rule, agents_zero_lock_rule, agents_zero_syscall_io_panic_rule, agents_retired_object_off_thread_drop, agents_preallocated_f32_slices [EXTRACTED 1.00]
- **VST3 Hosting Pipeline** — crates_astral_plugin_host_readme_vst3, crates_astral_plugin_host_readme_vst3plugin, crates_astral_plugin_host_readme_module_sharing, crates_astral_plugin_host_readme_vst3_adapter_details, crates_astral_plugin_host_readme_vst3_crate [EXTRACTED 1.00]
- **Zero-Warning Verification Gate** — agents_verification_loop, agents_cargo_fmt_check, agents_cargo_clippy_deny_warnings, agents_cargo_test_workspace [EXTRACTED 1.00]
- **Safe Plugin Lifecycle and Teardown** — crates_astral_plugin_host_readme_try_prepare, crates_astral_plugin_host_readme_fxslot, crates_astral_plugin_host_readme_infallible_prepare, crates_astral_plugin_host_readme_failure_flag, crates_astral_plugin_host_readme_retired_chain, crates_astral_plugin_host_readme_control_thread, crates_astral_plugin_host_readme_realtime_constraints [INFERRED 0.85]

## Communities (37 total, 6 thin omitted)

### Community 0 - "Live Stream & Error Types"
Cohesion: 0.07
Nodes (20): capture(), configuration(), Frame, LiveError, Buffer, Build, Chain, Formats (+12 more)

### Community 1 - "egui Console GUI"
Cohesion: 0.08
Nodes (31): Action, AddBus, Dialog, Disconnect, Drop, Edit, File, Monitor (+23 more)

### Community 2 - "Plugin Editor Windows"
Cohesion: 0.06
Nodes (10): Requests, run(), Frame, resize(), run(), procedure(), pump(), resize() (+2 more)

### Community 3 - "Console Chain & Presets"
Cohesion: 0.12
Nodes (17): instantiate(), Audio, BLOCK, channel(), file_targets_and_slot_moves(), graph(), initial(), lookup() (+9 more)

### Community 4 - "VST3 Adapter & Lifecycle"
Cohesion: 0.10
Nodes (11): Parameter, Buffers, Control, control(), inspect(), Job, lifecycle_jobs_share_a_dedicated_thread(), Result (+3 more)

### Community 5 - "Chain Presets & Resolution"
Cohesion: 0.08
Nodes (24): ChainPreset, ChannelPreset, deserialize(), mixed_chain_round_trip(), PresetError, Invalid, Io, Json (+16 more)

### Community 6 - "Resampling & Device Enumeration"
Cohesion: 0.09
Nodes (18): cubic(), fill_steers_consumption_smoothly(), InvalidRate, one_second_in_both_directions(), StereoResampler, AudioDevice, default_device(), DeviceError (+10 more)

### Community 7 - "Lock-Free Chain Handoff"
Cohesion: 0.12
Nodes (7): SlotControls, AudioChain, Chain, ChainControl, ChainPublisher, Handoff, Handoff<T>

### Community 8 - "AGENTS.md Guidelines & Crates"
Cohesion: 0.11
Nodes (15): arc-swap, astral-app, astral-engine, astral-io, astral-plugin-host, AstralAudio Agent Guidelines & Skills, cargo clippy --workspace --all-targets -- -D warnings, cargo fmt --check (+7 more)

### Community 9 - "VST3 Parameter Edits"
Cohesion: 0.11
Nodes (4): Changes, Edits, EMPTY, Point

### Community 10 - "Mixer PDC Tests"
Cohesion: 0.17
Nodes (18): AudioPlugin, FxSlot, chain(), channel_merge_aligns_capture_with_cumulative_upstream_latency(), compensation_clamps_at_ceiling(), graph(), group_sums_inputs_and_rejects_feedback_atomically(), impulse() (+10 more)

### Community 11 - "Smoke App & Plugin CLI"
Cohesion: 0.13
Nodes (9): run(), Gain, list_devices(), main(), monitor(), run(), smoke(), test_plugin() (+1 more)

### Community 12 - "Plugin Scan & Preset Slots"
Cohesion: 0.15
Nodes (11): PresetSlot, default_paths(), discover(), discovers_nested_files_and_treats_bundles_as_leaves(), index(), inspect(), normalize(), open() (+3 more)

### Community 13 - "Plugin Host README Concepts"
Cohesion: 0.13
Nodes (20): astral-app --list-plugins / --test-plugin, clack-host / clack-extensions 0.2.0 and clap-sys 0.5.0, CLAP Hosting, CLAP and VST3 Hosting, CLAP Stereo Port Requirement, ClapPlugin, Per-Instance Control Thread, FxSlot (+12 more)

### Community 14 - "CLAP Instance Control"
Cohesion: 0.12
Nodes (14): ClapError, Config, Disconnected, Editor, Io, Layout, Load, Missing (+6 more)

### Community 15 - "Plugin Loader Implementations"
Cohesion: 0.13
Nodes (6): ClapLoader, PluginFormat, Clap, Vst3, PluginLoader, Vst3Loader

### Community 16 - "VST3 Module Loading"
Cohesion: 0.16
Nodes (7): binary(), enter_bundle(), Exit, Loaded, Module, string(), uid()

### Community 17 - "Mixer FX Control & Plan"
Cohesion: 0.15
Nodes (4): FxChain, MixerControl, MixerFxControl, Plan

### Community 18 - "VST3 Instance Controller"
Cohesion: 0.16
Nodes (4): Controller, Instance, processing(), check()

### Community 19 - "CLAP Audio Buffers"
Cohesion: 0.12
Nodes (3): insufficient_scratch_skips_native_call(), stereo_ports_respect_pairing_and_block_length(), with_stereo_buffers()

### Community 20 - "Chain Error Tests"
Cohesion: 0.19
Nodes (12): ChainError, Incompatible, InvalidBlock, InvalidConfig, Shared, Affine, backpressure_preserves_retired_chains(), bypass_is_live() (+4 more)

### Community 21 - "VST3 State Stream"
Cohesion: 0.20
Nodes (3): capture(), restore(), Stream

### Community 22 - "Delay Line & Routing Plan"
Cohesion: 0.18
Nodes (7): DEFAULT_MAX_PDC, DelayLine, Node, inherit_sends(), mix(), SendOp, Step

### Community 23 - "Mixer Channel Strips"
Cohesion: 0.21
Nodes (5): ChannelStrip, Fader, Meter, NodeControl, OutputBus

### Community 24 - "Capture Diagnostics & Timing"
Cohesion: 0.25
Nodes (6): calibrate(), counter(), Diagnostics, DurationUs, Stats, Timing

### Community 25 - "Mixer Bus & Route Types"
Cohesion: 0.26
Nodes (10): BusId, Group, ChannelId, NodeId, Bus, Input, Route, SendTap (+2 more)

### Community 26 - "Mixer Graph Compile"
Cohesion: 0.18
Nodes (7): Output, Layout, MixerGraph, RoutingError, Busy, Cycle, InvalidRoute

### Community 29 - "CLAP Control Jobs"
Cohesion: 0.24
Nodes (9): activate(), Activation, Command, Close, Prepare, Retire, ControlJob, Exclusive (+1 more)

### Community 30 - "VST3 Instance Constants"
Cohesion: 0.22
Nodes (7): AUDIO, EnumValue, INPUT, MODE, OUTPUT, SAMPLE, signed()

### Community 33 - "VST3 Error Types"
Cohesion: 0.25
Nodes (8): Vst3Error, Call, Config, Disconnected, Io, Layout, Library, Missing

### Community 36 - "Workspace Crate Dependencies"
Cohesion: 0.83
Nodes (4): astral-app, astral-engine, astral-io, astral-plugin-host

## Knowledge Gaps
- **59 isolated node(s):** `Config`, `Disconnected`, `Editor`, `Io`, `Layout` (+54 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 223 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **6 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `PluginInfo` connect `Plugin Scan & Preset Slots` to `egui Console GUI`, `Console Chain & Presets`, `Chain Presets & Resolution`, `Smoke App & Plugin CLI`, `Plugin Loader Implementations`, `VST3 Module Loading`?**
  _High betweenness centrality (0.054) - this node is a cross-community bridge._
- **Are the 10 inferred relationships involving `ChainError` (e.g. with `.render()` and `chain()`) actually correct?**
  _`ChainError` has 10 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Config`, `Disconnected`, `Editor` to the rest of the system?**
  _59 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Live Stream & Error Types` be split into smaller, more focused modules?**
  _Cohesion score 0.06901960784313725 - nodes in this community are weakly interconnected._
- **Why does `ClapError` connect `CLAP Instance Control` to `Plugin Editor Windows`, `CLAP Audio Buffers`, `CLAP AudioPlugin Impl`, `CLAP Control Jobs`?**
  _High betweenness centrality (0.038) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `LiveError` (e.g. with `fixed_buffer_rejection_retries_default()` and `mixed_rate_playback_tracks_a_fast_capture_clock()`) actually correct?**
  _`LiveError` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `egui Console GUI` be split into smaller, more focused modules?**
  _Cohesion score 0.07922705314009662 - nodes in this community are weakly interconnected._