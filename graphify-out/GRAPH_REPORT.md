# Graph Report - AstralAudio  (2026-12-22)

## Corpus Check
- 5 files · ~130,220 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 3246 nodes · 7003 edges · 152 communities (133 shown, 19 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 363 edges (avg confidence: 0.78)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- WaveRT Stream Processing
- Mixer Actions and Engine Commands
- Console Recovery and Reload
- Plugin Module Inspection
- WaveRT Miniport Core
- Frontend Icons
- Community 4
- Community 37
- Cable Client Counters
- WASAPI Audio Sessions
- IO Shared Memory ABI
- Engine Mixer Layout
- Cable Client Counters
- Sample Hardware Registers
- Shared Memory Client
- Engine Mixer Channels
- VST Host Protocol Codec
- Tauri Mixer Commands and Tray
- Frontend Model Actions
- Render Device Checks
- VST Host Control Commands
- WaveRT Stream Buffers
- Engine Mixer Control
- Plugin Instance Controller
- Engine Plugin Runtime
- VST3 Parameter Edits
- Live Timing Diagnostics
- Glitch Test Harness
- Plugin Module Binary
- Community 15
- App Hotkey Bindings
- Community 27
- Community 30
- Driver Common Definitions
- MicArray Topology
- Sample Topology
- Frontend Dependencies
- Driver Adapter Lifecycle
- Engine Mixer Tests
- Workspace Crate Docs
- Community 13
- Chain Sidechain Processing
- Console Session and Channel Settings
- VST3 Sidechain Tests
- Community 26
- Community 85
- VST Host Worker Protocol
- Driver COM Pointers
- WaveRT Capture Packets
- Shared Memory v2 Client
- Community 44
- Driver Endpoint Minipairs
- WaveRT Miniport Pins
- SHM Active Probe
- Engine FX Chain Swap
- Speaker Topology Filter
- Window DPI Chrome
- CLAP Audio Buffers
- VST3 Instance Host
- Documentation Concepts
- Community 82
- Cable Scene Tests
- Community 19
- CLAP Plugin Hosting
- Plugin Host Loader
- VST3 Parameter Edits
- Community 55
- App Autostart Registry
- Frontend Context Menu
- Community 65
- Community 67
- CLAP Editor Hosting
- Editor Mirror Messages
- Driver Cable Slots
- Driver Adapter Device
- CLAP Editor Lifecycle
- VST3 Hosting Errors
- Topology Miniport
- Plugin Chain Editors
- VST Host IPC Client
- Community 76
- Bindings Store Persistence
- VST3 Editor Resize
- Driver Install and Verification Docs
- Topology Property Handler
- Adapter Common Cleanup
- Schema and Scene Documentation
- Frontend Cable Routing
- Community 80
- VST3 Parameter Edits
- Community 94
- Driver Format Tables
- Live Timing Diagnostics
- Community 98
- Frontend Drag Context
- Resampling Delay Lines
- CLAP Plugin Instance Lifecycle
- Community 97
- Binding Target Migration
- App and VST Host Docs
- MIDI Manager Callbacks
- Community 103
- Documentation Concepts
- VST Host Architecture Docs
- Community 104
- Config and Persistence Docs
- Adapter Subdevice Cache
- App Routing and Diagnostics Docs
- MIDI CC Mappings
- Engine FX Chain Swap
- Community 110
- Driver Interfaces and Properties
- Plugin Audio Bus Buffers
- App Scene Files
- Host Extension Callbacks
- Win32 Event and Shared Memory
- Driver Solution Layout
- Adapter Subdevice Install
- Community 106
- Frontend TypeScript Config
- Community 119
- Driver Interfaces and Properties
- Driver NewDelete
- Miniport List Entries
- WaveRT Notification Lists
- Community 13
- Routing Matrix UI
- Community 74
- Driver Interfaces and Properties
- Adapter Subdevice Install
- Hotkey Manager
- HString Ownership
- Shared Memory Layout
- WaveRT Miniport Init
- Delay Line PDC
- Community 137
- Community 66
- Driver Interfaces and Properties
- Workspace Crate Dependencies
- Adapter Common Cleanup
- WaveRT Header Declarations
- Frontend Entry HTML
- Driver Cable Slots
- SysVAD Stage 5 Reference

## God Nodes (most connected - your core abstractions)
1. `CMiniportWaveRTStream` - 88 edges
2. `CMiniportWaveRT` - 79 edges
3. `CAdapterCommon` - 59 edges
4. `Audio` - 44 edges
5. `Action` - 43 edges
6. `Vst3Plugin` - 38 edges
7. `locked()` - 38 edges
8. `Console` - 34 edges
9. `PluginInfo` - 33 edges
10. `LiveError` - 33 edges

## Surprising Connections (you probably didn't know these)
- `CLAP and VST3 Hosting` --semantically_similar_to--> `Native VST3 and CLAP Plugin Hosting`  [INFERRED] [semantically similar]
  crates/astral-plugin-host/README.md → README.md
- `CLAP Hosting` --semantically_similar_to--> `CLAP Adapter (clack-host, clap-sys)`  [INFERRED] [semantically similar]
  docs/architecture.md → crates/astral-plugin-host/README.md
- `VST3 Hosting (astral-plugin-host)` --semantically_similar_to--> `VST3 Adapter (vst3 0.3.0, libloading)`  [INFERRED] [semantically similar]
  docs/architecture.md → crates/astral-plugin-host/README.md
- `AppPool Cable Pooling, Hot-Swap, Rollback & Cleanup` --semantically_similar_to--> `Per-App Source Routing & Automatic Cable Pooling`  [INFERRED] [semantically similar]
  docs/architecture.md → README.md
- `Output Routing and Shadow Monitoring Split` --semantically_similar_to--> `Output Monitoring Split (Real vs Shadow Output Buses)`  [INFERRED] [semantically similar]
  docs/architecture.md → README.md

## Import Cycles
- 1-file cycle: `crates/astral-io/src/live/cables.rs -> crates/astral-io/src/live/cables.rs`
- 1-file cycle: `crates/astral-vst-host/src/insert.rs -> crates/astral-vst-host/src/insert.rs`
- 1-file cycle: `crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/lib.rs`
- 1-file cycle: `crates/astral-app/src/bindings.rs -> crates/astral-app/src/bindings.rs`
- 1-file cycle: `crates/astral-io/src/default_watch.rs -> crates/astral-io/src/default_watch.rs`
- 1-file cycle: `crates/astral-io/src/shm/v2.rs -> crates/astral-io/src/shm/v2.rs`
- 1-file cycle: `crates/astral-io/src/apps.rs -> crates/astral-io/src/apps.rs`
- 1-file cycle: `crates/astral-app/src/autostart.rs -> crates/astral-app/src/autostart.rs`
- 1-file cycle: `crates/astral-plugin-host/src/window.rs -> crates/astral-plugin-host/src/window.rs`
- 2-file cycle: `crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/module.rs -> crates/astral-plugin-host/src/vst3/mod.rs`

## Hyperedges (group relationships)
- **AstralAudio Crate Boundary Layering** — agents_dependency_direction, agents_astral_app, agents_astral_engine, agents_astral_io, agents_astral_plugin_host [EXTRACTED 1.00]
- **Real-Time Audio Safety Constraint Set** — agents_real_time_audio_safety, agents_zero_heap_allocation_rule, agents_zero_lock_rule, agents_zero_syscall_io_panic_rule, agents_retired_object_off_thread_drop, agents_preallocated_f32_slices [EXTRACTED 1.00]
- **Virtual Cable Shared-Memory Audio Pipeline** — driver_sysvad_readme_astralaudiovad, driver_sysvad_readme_audio_bridge, docs_architecture_virtual_cables, docs_architecture_shm_abi_v2, docs_architecture_capture_priming_asrc [EXTRACTED 1.00]
- **Zero-Warning Verification Gate** — agents_verification_loop, agents_cargo_fmt_check, agents_cargo_clippy_deny_warnings, agents_cargo_test_workspace [EXTRACTED 1.00]
- **Embedded WebView Frontend Pipeline** — crates_astral_app_ui_index_html_document, crates_astral_app_ui_index_main_tsx_entry [INFERRED 0.85]
- **Output Monitoring Split (Real vs Shadow Buses)** — readme_output_monitoring_split, docs_architecture_output_monitoring_split, docs_usage_and_troubleshooting_independent_headphones [INFERRED 0.85]
- **Per-App Source Routing and Automatic Cable Pooling** — readme_per_app_source_routing, docs_architecture_app_pool, docs_architecture_policy_config, docs_usage_and_troubleshooting_source_picker [INFERRED 0.85]
- **Virtual Cable Routing, Capacity and Loopback Testing** — crates_astral_app_readme_virtual_cables, crates_astral_app_readme_test_scene, crates_astral_app_readme_glitch_test, docs_configuration_app_pool, docs_usage_and_troubleshooting_cable_capacity [INFERRED 0.85]
- **Sandboxed VST3 Out-of-Process Worker Stack** — crates_astral_vst_host_readme_astral_vst_host, crates_astral_app_readme_sandbox_vst3, crates_astral_vst_host_readme_control_plane, crates_astral_vst_host_readme_shm_v3, crates_astral_vst_host_readme_sidechain_transport, crates_astral_vst_host_readme_timeout_dry_bypass, crates_astral_vst_host_readme_supervisor_reload, crates_astral_vst_host_readme_standalone_editors [EXTRACTED 1.00]
- **Atomic Persistent Configuration and Session Files** — docs_configuration_write_atomic, docs_configuration_app_state_json, docs_configuration_settings_json, docs_configuration_last_session_json, docs_configuration_scenes_dir, docs_configuration_bindings_json, docs_configuration_active_app_routes_json [EXTRACTED 1.00]

## Communities (152 total, 19 thin omitted)

### Community 0 - "WaveRT Stream Processing"
Cohesion: 0.03
Nodes (46): CMiniportWaveRTStream, m_bCapture, m_bEoSReceived, m_bLastBufferRendered, m_bLfxEnabled, m_bUnregisterStream, m_CableIndex, m_captureGeneration (+38 more)

### Community 1 - "Mixer Actions and Engine Commands"
Cohesion: 0.08
Nodes (55): Action, AddBus, AddInput, AddOutput, AppSource, ChannelColor, ChannelFxBypass, DeleteBus (+47 more)

### Community 2 - "Console Recovery and Reload"
Cohesion: 0.06
Nodes (17): Audio, Counter, Key, Prepared, Processor, publication_keeps_neighbor_dsp_state(), Recovery, acquire_single_instance() (+9 more)

### Community 3 - "Plugin Module Inspection"
Cohesion: 0.08
Nodes (13): PluginInfo, Control, control(), inspect(), inspect_effects(), inspect_filtered(), Job, lifecycle_jobs_share_a_dedicated_thread() (+5 more)

### Community 4 - "WaveRT Miniport Core"
Cohesion: 0.04
Nodes (27): PADAPTERCOMMON, CMiniportWaveRT, m_bGfxEnabled, m_CableIndex, m_DeviceFlags, m_DeviceFormatsAndModes, m_DeviceFormatsAndModesCount, m_DeviceFormatsAndModesIrql (+19 more)

### Community 5 - "Frontend Icons"
Cohesion: 0.08
Nodes (44): AudioLines, FolderOpen, GripVertical, Headphones, LayoutGrid, PanelLeft, Plus, Save (+36 more)

### Community 6 - "Community 4"
Cohesion: 0.15
Nodes (38): cancel_binding_learn(), change(), clear_all_bindings(), configure_midi(), copy_insert(), create_empty_scene(), delete_scene(), dispatch_binding_target() (+30 more)

### Community 7 - "Community 37"
Cohesion: 0.13
Nodes (25): ActiveRoute, app(), AppBinding, AppPool, AppSelection, assign_to(), corrupt_journal_is_discarded_without_resets(), EndpointRouter (+17 more)

### Community 8 - "Cable Client Counters"
Cohesion: 0.09
Nodes (21): Binding, cable_status(), CableError, Capture, Driver, Full, Invalid, Rate (+13 more)

### Community 9 - "WASAPI Audio Sessions"
Cohesion: 0.06
Nodes (17): CLSID_MMDEVICE_ENUMERATOR, ComGuard, display_name_prefers_literal_then_exe_stem_then_pid(), format_policy_endpoint_id(), formats_policy_endpoint_id_idempotently(), guid(), IID_IAUDIO_SESSION_CONTROL2, IID_IAUDIO_SESSION_MANAGER2 (+9 more)

### Community 10 - "IO Shared Memory ABI"
Cohesion: 0.06
Nodes (13): ABI_VERSION, CLIENT, telemetry!, ABI_VERSION, CAPTURE_ACTIVE, ENABLED, MAPPING_SIZE, PoolSnapshot (+5 more)

### Community 11 - "Engine Mixer Layout"
Cohesion: 0.08
Nodes (18): BusId, Output, ChannelId, Layout, MixerControl, MixerGraph, NodeId, Bus (+10 more)

### Community 12 - "Cable Client Counters"
Cohesion: 0.08
Nodes (13): Samples, CableId, Client, MockServer, Pool, .NAME, probe(), Slot (+5 more)

### Community 13 - "Sample Hardware Registers"
Cohesion: 0.08
Nodes (15): CSimpleAudioSampleHW::bGetDevSpecific(), CSimpleAudioSampleHW::GetMixerMux(), CSimpleAudioSampleHW::iGetDevSpecific(), CSimpleAudioSampleHW::MixerReset(), CSimpleAudioSampleHW::uiGetDevSpecific(), CSimpleAudioSampleHW, CSimpleAudioSampleHW::CSimpleAudioSampleHW(), m_bDevSpecific (+7 more)

### Community 14 - "Shared Memory Client"
Cohesion: 0.11
Nodes (16): AstralShm, AstralShmClient, AstralShmServer, Counter, mapping_error(), probe(), Ring, shm_duplex() (+8 more)

### Community 15 - "Engine Mixer Channels"
Cohesion: 0.08
Nodes (16): ChannelMode, Left, Mono, Right, Stereo, ChannelStrip, Fader, Meter (+8 more)

### Community 16 - "VST Host Protocol Codec"
Cohesion: 0.08
Nodes (23): exchange(), GRACE, buffer(), encode(), FrameError, Io, Json, TooLarge (+15 more)

### Community 17 - "Tauri Mixer Commands and Tray"
Cohesion: 0.06
Nodes (17): AUTOSAVE_DEBOUNCE, build_tray_menu(), cable_status(), DEFAULT_DEVICE_DEBOUNCE, get_state_snapshot(), list_app_audio_sessions(), list_bindings(), list_input_devices() (+9 more)

### Community 18 - "Frontend Model Actions"
Cohesion: 0.11
Nodes (39): Action, AppAudioSession, AppBinding, AppSelection, Binding, bindingListeners, BindingsState, bindingsState (+31 more)

### Community 19 - "Render Device Checks"
Cohesion: 0.13
Nodes (26): active_render_devices(), AppAudioError, CableEndpointNotFound, Com, InvalidCable, InvalidEndpoint, PolicyUnavailable, Unsupported (+18 more)

### Community 20 - "VST Host Control Commands"
Cohesion: 0.11
Nodes (7): Command, Control, Handle, Insert, Reload, Result, serialized_health_tracks_retry_and_replacement()

### Community 21 - "WaveRT Stream Buffers"
Cohesion: 0.13
Nodes (20): CMiniportWaveRTStream::AllocateAudioBuffer(), CMiniportWaveRTStream::AllocateBufferWithNotification(), CMiniportWaveRTStream::FreeAudioBuffer(), CMiniportWaveRTStream::FreeBufferWithNotification(), CMiniportWaveRTStream::GetClockRegister(), CMiniportWaveRTStream::GetHWLatency(), CMiniportWaveRTStream::GetOutputStreamPresentationPosition(), CMiniportWaveRTStream::GetPacketCount() (+12 more)

### Community 22 - "Engine Mixer Control"
Cohesion: 0.08
Nodes (23): pool(), InputSource, Default, Device, None, LiveError, Buffer, Build (+15 more)

### Community 23 - "Plugin Instance Controller"
Cohesion: 0.10
Nodes (8): Controller, Instance, open_editor_gain_reaches_next_block_and_survives_close(), pro_q_editor_state_reaches_playback(), pro_q_live_gain(), processing(), AuxInput, Vst3State

### Community 24 - "Engine Plugin Runtime"
Cohesion: 0.07
Nodes (6): AudioPlugin, FxSlot, SlotControls, Capture, KeyProbe, Latent

### Community 25 - "VST3 Parameter Edits"
Cohesion: 0.09
Nodes (6): Changes, Edits, EMPTY, Point, EnumValue, signed()

### Community 26 - "Live Timing Diagnostics"
Cohesion: 0.11
Nodes (22): best_config(), capture(), configuration(), FeedTarget, Group, Input, Frame, NoFormat (+14 more)

### Community 27 - "Glitch Test Harness"
Cohesion: 0.11
Nodes (19): AMP, clean_quantized_tones_survive_wrap(), device(), endpoints(), Frame, gaps_ignore_idle_polls_and_coalesced_ticks(), HZ, main() (+11 more)

### Community 28 - "Plugin Module Binary"
Cohesion: 0.09
Nodes (17): Vst3Error, Config, Disconnected, Io, Layout, Library, Missing, binary() (+9 more)

### Community 29 - "Community 15"
Cohesion: 0.11
Nodes (23): PKEY_DEVICE_FRIENDLY_NAME, add_ref(), classify_default_change(), CLSID_MMDEVICE_ENUMERATOR, filters_flow_and_role_to_console_render_and_capture(), guid(), guid_eq(), IID_IMMDEVICE_ENUMERATOR (+15 more)

### Community 30 - "App Hotkey Bindings"
Cohesion: 0.06
Nodes (4): ALLOWED_MODS, BINDINGS_SCHEMA_VERSION, WM_RELOAD_HOTKEYS, WM_STOP_HOTKEYS

### Community 31 - "Community 27"
Cohesion: 0.10
Nodes (32): Cable, Mic, Pin, Power, RefreshCw, Route, actWithError(), InputDeviceInfo (+24 more)

### Community 32 - "Community 30"
Cohesion: 0.11
Nodes (21): AudioDevice, default_device(), DeviceError, Backend, Enumeration, Formats, Name, DeviceInfo (+13 more)

### Community 33 - "Driver Common Definitions"
Cohesion: 0.07
Nodes (20): CONNECTIONTYPE, CONTOSO_SUPPORTEDPATTERNSVALUE, IAdapterCommon, PHYSICALCONNECTIONTABLE, _PHYSICALCONNECTIONTABLE, eType, ulTopology, ulWave (+12 more)

### Community 34 - "MicArray Topology"
Cohesion: 0.13
Nodes (12): CMicArrayMiniportTopology, CMicArrayMiniportTopology::DataRangeIntersection(), CMicArrayMiniportTopology::GetDescription(), CMicArrayMiniportTopology::Init(), m_DeviceType, CMicArrayMiniportTopology::NonDelegatingQueryInterface(), CreateMicArrayMiniportTopology(), FloatToFixedPoint16_16() (+4 more)

### Community 35 - "Sample Topology"
Cohesion: 0.10
Nodes (14): CMiniportTopologySimpleAudioSample, m_AdapterCommon, m_DeviceMaxChannels, m_FilterDescriptor, m_Hardware, m_PortEvents, CMiniportTopologySimpleAudioSample::AddEventToEventList(), CMiniportTopologySimpleAudioSample::CMiniportTopologySimpleAudioSample() (+6 more)

### Community 36 - "Frontend Dependencies"
Cohesion: 0.09
Nodes (29): dependencies, @dnd-kit/core@^6.3.1, react@^19.3.1, react-dom@^19.3.1, @tauri-apps/api@^2.13.0, devDependencies, prettier@^3.10.3, tailwindcss@^4.3.5 (+21 more)

### Community 37 - "Driver Adapter Lifecycle"
Cohesion: 0.07
Nodes (12): CAdapterCommon, m_AdapterInstances, m_dwIdleRequests, m_pDeviceObject, m_PowerState, m_pPhysicalDeviceObject, m_pPortClsEtwHelper, m_pServiceGroupWave (+4 more)

### Community 38 - "Engine Mixer Tests"
Cohesion: 0.20
Nodes (28): Group, chain(), channel_merge_aligns_capture_with_cumulative_upstream_latency(), channel_modes_apply_before_inserts(), compensation_clamps_at_ceiling(), fx_bypass_skips_chain_and_preserves_slot_bypass(), graph(), group_input_sums_with_sends_before_mode_and_fx() (+20 more)

### Community 39 - "Workspace Crate Docs"
Cohesion: 0.11
Nodes (15): arc-swap, astral-app, astral-engine, astral-io, astral-plugin-host, AstralAudio Agent Guidelines & Skills, cargo clippy --workspace --all-targets -- -D warnings, cargo fmt --check (+7 more)

### Community 40 - "Community 13"
Cohesion: 0.15
Nodes (5): Audio, Device, file_targets_and_slot_moves(), move_slot(), restore_session()

### Community 41 - "Chain Sidechain Processing"
Cohesion: 0.13
Nodes (14): ChainError, Incompatible, InvalidBlock, InvalidConfig, Shared, FxChain, Affine, backpressure_preserves_retired_chains() (+6 more)

### Community 42 - "Console Session and Channel Settings"
Cohesion: 0.10
Nodes (15): BLOCK, ChainSettings, channel_input_source(), channel_mode(), channel_output_source(), ChannelSettings, default_device_rebind_checks_active_default_sources(), default_device_rebind_needed() (+7 more)

### Community 43 - "VST3 Sidechain Tests"
Cohesion: 0.10
Nodes (6): ALLOCATOR, Counter, mixer_to_vst3_does_not_allocate(), Probe, probe(), stereo_and_aux_blocks_do_not_allocate()

### Community 44 - "Community 26"
Cohesion: 0.16
Nodes (13): append_monitor_routes(), follow_monitor_keeps_independent_output_and_cables_active_when_monitor_off(), graph(), map_monitor_output_ids(), monitor_mute_silences_shadow_output_without_muting_cable_bus(), reorder_and_feedback(), Result, routes() (+5 more)

### Community 45 - "Community 85"
Cohesion: 0.11
Nodes (20): ChainPreset, CHANNEL_COLORS, ChannelPreset, deserialize(), RawChannelPreset, Role, Group, Input (+12 more)

### Community 46 - "VST Host Worker Protocol"
Cohesion: 0.14
Nodes (16): decode(), editor_and_crash_notifications_are_independent(), Error, Client, Closed, Io, Protocol, Spawn (+8 more)

### Community 47 - "Driver COM Pointers"
Cohesion: 0.08
Nodes (14): Port, bleed, capture, client, device, frames, hits, oldLevel (+6 more)

### Community 48 - "WaveRT Capture Packets"
Cohesion: 0.09
Nodes (23): CapturePacket, counter, firstSignal, startQpc, unpublished, CaptureStats, busyReads, busyTimers (+15 more)

### Community 49 - "Shared Memory v2 Client"
Cohesion: 0.13
Nodes (9): enable(), load(), main(), route(), run(), store(), View, pool (+1 more)

### Community 50 - "Community 44"
Cohesion: 0.13
Nodes (12): check(), ComGuard, DefaultDeviceWatcher, Enumerator, NotificationClient, start(), watcher_registers_and_unregisters_cleanly(), WatchError (+4 more)

### Community 51 - "Driver Endpoint Minipairs"
Cohesion: 0.08
Nodes (21): _ENDPOINT_MINIPAIR, CableIndex, DeviceFlags, DeviceMaxChannels, DeviceType, PhysicalConnectionCount, PhysicalConnections, PinDeviceFormatsAndModes (+13 more)

### Community 52 - "WaveRT Miniport Pins"
Cohesion: 0.19
Nodes (9): CMiniportWaveRT::DataRangeIntersection(), CMiniportWaveRT::GetDescription(), CMiniportWaveRT::GetDeviceDescription(), CMiniportWaveRT::GetModes(), CMiniportWaveRT::NewStream(), CMiniportWaveRT::NonDelegatingQueryInterface(), CreateMiniportWaveRTSimpleAudioSample(), PropertyHandler_GenericPin() (+1 more)

### Community 53 - "SHM Active Probe"
Cohesion: 0.15
Nodes (14): main(), print_snapshot(), fill_tone(), main(), report(), tone_is_continuous_across_batches(), USAGE, main() (+6 more)

### Community 54 - "Engine FX Chain Swap"
Cohesion: 0.18
Nodes (6): AudioChain, Chain, ChainControl, ChainPublisher, Handoff, Handoff<T>

### Community 55 - "Speaker Topology Filter"
Cohesion: 0.10
Nodes (5): PropertyHandler_SpeakerTopoFilter(), PropertyHandler_SpeakerTopology(), CMiniportTopology, m_DeviceType, PCMiniportTopology

### Community 56 - "Window DPI Chrome"
Cohesion: 0.11
Nodes (6): client_correction_preserves_measured_chrome(), corrected_outer(), procedure(), resize(), STYLE, Window

### Community 57 - "CLAP Audio Buffers"
Cohesion: 0.11
Nodes (4): insufficient_scratch_skips_native_call(), Main, stereo_ports_respect_pairing_and_block_length(), with_stereo_buffers()

### Community 58 - "VST3 Instance Host"
Cohesion: 0.13
Nodes (6): AUDIO, Host, INPUT, MODE, OUTPUT, SAMPLE

### Community 59 - "Documentation Concepts"
Cohesion: 0.13
Nodes (22): AppPool Cable Pooling, Hot-Swap, Rollback & Cleanup, Capture Priming and Occupancy-Based ASRC, Output Routing and Shadow Monitoring Split, Persisted Endpoint Switching (Windows.Media.Internal.AudioPolicyConfig), SHM ABI v2 Layout and Protocol, StereoResampler (Catmull-Rom + Drift Control), UI Layer and Tauri IPC, AstralAudioVad and the 8 Virtual Cables (+14 more)

### Community 60 - "Community 82"
Cohesion: 0.15
Nodes (5): compute_latency(), LatencyInfo, Console, latency_calculation_and_zero_rate_fallback(), service()

### Community 61 - "Cable Scene Tests"
Cohesion: 0.18
Nodes (9): isolated_scene(), live_three_cables(), loaded(), endpoints(), main(), Meter, mixer(), Result (+1 more)

### Community 62 - "Community 19"
Cohesion: 0.13
Nodes (17): write_atomic(), Remove, SandboxVst3, AppState, deleting_sidechain_source_clears_dependents(), Drag, Channel, Plugin (+9 more)

### Community 63 - "CLAP Plugin Hosting"
Cohesion: 0.13
Nodes (4): ClapPlugin, Prepare, Retire, parameters()

### Community 64 - "Plugin Host Loader"
Cohesion: 0.12
Nodes (8): ClapLoader, Parameter, PluginFormat, Clap, Vst3, PluginInfo, PluginLoader, Vst3Loader

### Community 65 - "VST3 Parameter Edits"
Cohesion: 0.24
Nodes (6): Attributes, Value, Binary, Float, Integer, Text

### Community 66 - "Community 55"
Cohesion: 0.17
Nodes (10): default_paths(), discover(), discovers_nested_files_and_treats_bundles_as_leaves(), filters_clap_audio_effect_features(), index(), inspect_effects(), is_audio_effect(), open() (+2 more)

### Community 67 - "App Autostart Registry"
Cohesion: 0.12
Nodes (6): is_enabled(), RUN_KEY, set_enabled(), startup_command(), VALUE_NAME, wide()

### Community 68 - "Frontend Context Menu"
Cohesion: 0.16
Nodes (19): bindingMenuItems(), closeMenu(), ColorSwatch, ContextMenu(), controlMenuProps(), emit(), hasOpenMenu(), isEditableTarget() (+11 more)

### Community 69 - "Community 65"
Cohesion: 0.23
Nodes (3): Audio, Editor, Slot

### Community 70 - "Community 67"
Cohesion: 0.18
Nodes (10): control(), error(), main(), malformed_command_does_not_desynchronize_pipe(), plugin_error(), serve(), Session, Response (+2 more)

### Community 71 - "CLAP Editor Hosting"
Cohesion: 0.16
Nodes (11): ClapEditor, ClapError, Config, Disconnected, Editor, Io, Layout, Missing (+3 more)

### Community 72 - "Editor Mirror Messages"
Cohesion: 0.21
Nodes (8): Block, CAPACITY, editor_drains_stereo_and_discards_old_monitor_audio(), Feed, FRAMES, pump(), Session, Tap

### Community 73 - "Driver Cable Slots"
Cohesion: 0.22
Nodes (12): acquire(), connected(), decode(), encode(), endpoint(), increment(), ProcessLifetime(), publish() (+4 more)

### Community 74 - "Driver Adapter Device"
Cohesion: 0.23
Nodes (12): AstralStop(), AddDevice(), DriverEntry(), DriverUnload(), fnPcDriverUnload, InstallAllCaptureFilters(), InstallAllRenderFilters(), InstallEndpointCaptureFilters() (+4 more)

### Community 75 - "CLAP Editor Lifecycle"
Cohesion: 0.16
Nodes (4): flush_inactive(), Host, Requests, run()

### Community 76 - "VST3 Hosting Errors"
Cohesion: 0.21
Nodes (4): check(), capture(), restore(), Stream

### Community 77 - "Topology Miniport"
Cohesion: 0.21
Nodes (8): CMiniportTopology::DataRangeIntersection(), CMiniportTopology::GetDescription(), CMiniportTopology::Init(), CMiniportTopology::NonDelegatingQueryInterface(), CMiniportTopology::PropertyHandlerJackDescription(), CMiniportTopology::PropertyHandlerJackDescription2(), CreateMiniportTopologySimpleAudioSample(), PropertyHandler_Topology()

### Community 78 - "Plugin Chain Editors"
Cohesion: 0.17
Nodes (7): Editor, Clap, Sandbox, Vst3, instantiate(), Loaded, run()

### Community 79 - "VST Host IPC Client"
Cohesion: 0.22
Nodes (8): Client, ClientError, Closed, Exited, Frame, Io, Shutdown, Timeout

### Community 80 - "Community 76"
Cohesion: 0.18
Nodes (7): attach_bounds_and_fault(), AudioClient, fifo_wrap(), Probe, sidechain_crosses_shm_and_none_stays_silent(), stale_signal_bypasses(), validate_header()

### Community 81 - "Bindings Store Persistence"
Cohesion: 0.17
Nodes (9): Binding, bindings_json_round_trip_replace_remove_and_fallback(), BindingsStore, ChannelMute, LoadScene, BindingTrigger, Hotkey, Midi (+1 more)

### Community 82 - "VST3 Editor Resize"
Cohesion: 0.23
Nodes (3): Frame, resize(), run()

### Community 83 - "Driver Install and Verification Docs"
Cohesion: 0.16
Nodes (9): AstralAudioVad Virtual Audio Driver, cable_recovery Example, Test Certificate Trust (package.cer), Driver & Headless Verification Utilities, Build Prerequisites, Driver Test Signing, Driver Trust/Signing Load Error (0x800b0109), 48 kHz Playback Clock Requirement (+1 more)

### Community 84 - "Topology Property Handler"
Cohesion: 0.38
Nodes (12): CMiniportTopologySimpleAudioSample::PropertyHandlerGeneric(), GetWaveFormatEx(), PropertyHandler_BasicSupport(), PropertyHandler_BasicSupportMute(), PropertyHandler_BasicSupportPeakMeter2(), PropertyHandler_BasicSupportVolume(), PropertyHandler_CpuResources(), PropertyHandler_Mute() (+4 more)

### Community 85 - "Adapter Common Cleanup"
Cohesion: 0.17
Nodes (7): CAdapterCommon::CacheSubdevice(), CAdapterCommon::Init(), CAdapterCommon::QueryDeviceCapabilities(), CAdapterCommon::RemoveCachedSubdevice(), CopyRegistryKey(), CopyRegistryValues(), MINIPAIR_UNKNOWN

### Community 86 - "Schema and Scene Documentation"
Cohesion: 0.14
Nodes (14): live_three_cables Test, Session v1 Schema, 3-Cable Loopback Scene (test-3-cables.json), Ignored Live & Plugin Tests, Verification Loop, BindingsStore / BindingTarget / BindingTrigger, FX Chain Schema (ChainPreset / PresetSlot), Channel Entry Schema (ChannelPreset) (+6 more)

### Community 87 - "Frontend Cable Routing"
Cohesion: 0.18
Nodes (7): CableStatus, Channel, Level, assigned(), astralCable(), cableSlots(), xrunSummary()

### Community 88 - "Community 80"
Cohesion: 0.28
Nodes (9): atomic_preset_saves(), mixed_chain_round_trip(), PresetError, Invalid, Io, Json, Version, version() (+1 more)

### Community 90 - "Community 94"
Cohesion: 0.13
Nodes (15): Request, AttachAudio, CloseEditor, DetachAudio, EditorStatus, GetInfo, GetParam, GetState (+7 more)

### Community 91 - "Driver Format Tables"
Cohesion: 0.14
Nodes (6): CableNames, captureTopo, captureWave, renderTopo, renderWave, InitializeCableEndpoints()

### Community 92 - "Live Timing Diagnostics"
Cohesion: 0.25
Nodes (6): calibrate(), counter(), Diagnostics, DurationUs, Stats, Timing

### Community 94 - "Frontend Drag Context"
Cohesion: 0.15
Nodes (11): ChainDragContext, computeSide(), Drags(), DropContext, DropSide, Handle(), Indicator, SlotCopyContext (+3 more)

### Community 95 - "Resampling Delay Lines"
Cohesion: 0.25
Nodes (7): cubic(), fill_steers_consumption_smoothly(), InvalidRate, one_second_in_both_directions(), StereoResampler, CaptureSlot, SinkPlayback

### Community 96 - "CLAP Plugin Instance Lifecycle"
Cohesion: 0.21
Nodes (11): activate(), Activation, Load, Command, Close, Control, Editor, ControlJob (+3 more)

### Community 97 - "Community 97"
Cohesion: 0.21
Nodes (6): ParamChange, Render, Busy, Failed, Processed, Worker

### Community 99 - "Binding Target Migration"
Cohesion: 0.19
Nodes (11): BindingTarget, ChannelFader, ChannelFxBypass, ChannelPan, ChannelSolo, InsertBypass, InsertWet, SendLevel (+3 more)

### Community 100 - "App and VST Host Docs"
Cohesion: 0.26
Nodes (13): AstralAudio Desktop App (astral-app), astral-vst-host.exe Worker Binary, astral-app CLI Modes, Sandboxed Insert Crashed Badge and Reload, Settings → Sandbox VST3 (experimental), SC Sidechain Source Selector, WebView Lifecycle and Tray, Tauri beforeBuildCommand UI Embedding (+5 more)

### Community 101 - "MIDI Manager Callbacks"
Cohesion: 0.18
Nodes (8): list_midi_inputs(), midi_trigger_matches(), MidiCallback, MidiCallbackCtx, MidiEvent, MidiManager, OpenMidi, utf16_cstr()

### Community 102 - "Community 103"
Cohesion: 0.24
Nodes (4): debouncer_merges_bursts_and_fires_once_after_window(), DefaultChange, .NONE, DefaultChangeDebouncer

### Community 103 - "Documentation Concepts"
Cohesion: 0.17
Nodes (12): CLAP Adapter (clack-host, clap-sys), CLAP and VST3 Hosting, Effect-Only Scanner Filtering & Settings, VST3 Adapter (vst3 0.3.0, libloading), Single VST3 Control Thread, CLAP Hosting, Plan::render Block Processing Order, VST3 Single Control Thread and Module Cache (+4 more)

### Community 104 - "VST Host Architecture Docs"
Cohesion: 0.18
Nodes (11): astral-vst-host, Worker Control Plane (Named Pipe JSON), 256-Slot SPSC Parameter-Edit Ring, Worker-Internal SHM v3, kAux Sidechain Transport, Standalone Win32 VST3 Editors, Crash/Hang Supervisor & Cached State Reload, astral-vst-host Ignored Pro-Q 4 Tests (+3 more)

### Community 105 - "Community 104"
Cohesion: 0.24
Nodes (10): BIN, control_session(), crash_and_reload(), early_exit_is_reported(), LIMIT, load(), pro_q_state(), sandbox_load_errors() (+2 more)

### Community 106 - "Config and Persistence Docs"
Cohesion: 0.24
Nodes (11): Clean Uninstall & Per-App Endpoint Reset, active_app_routes.json Recovery Journal, app_state.json, HKCU Run Autostart Registry Value, bindings.json, Config Directory (%APPDATA%\AstralAudio), last_session.json, Named Scene Files (scenes/<Name>.json) (+3 more)

### Community 107 - "Adapter Subdevice Cache"
Cohesion: 0.18
Nodes (5): CAdapterCommon::ConnectTopologies(), CAdapterCommon::GetCachedSubdevice(), CAdapterCommon::GetFilters(), CAdapterCommon::InstallEndpointFilters(), CAdapterCommon::RemoveEndpointFilters()

### Community 108 - "App Routing and Diagnostics Docs"
Cohesion: 0.23
Nodes (12): start_engine_on_launch, Headless Glitch Test (glitch_test), 8 Virtual Cables, AppPool Runtime-Only App Routing, Virtual Cable Ownership Limits (8 Slots), WaveRT Capture Double-Buffer Overwrite, Hot-Swap Apps on Same Strip, Hot-Swap Cleanup Warning (+4 more)

### Community 109 - "MIDI CC Mappings"
Cohesion: 0.21
Nodes (12): format_midi_label(), midi_cc_to_fader(), midi_cc_to_pan(), midi_cc_to_unit(), midi_cc_to_wet(), midi_in_proc(), midi_is_toggle_on(), midi_mapping_curves_parse_and_thresholds() (+4 more)

### Community 110 - "Engine FX Chain Swap"
Cohesion: 0.30
Nodes (7): Node, inherit_sends(), mix(), Plan, SendOp, Sidechain, Step

### Community 111 - "Community 110"
Cohesion: 0.27
Nodes (8): CreateEventW(), CreateFileMappingW(), GetLastError(), MapViewOfFile(), OpenEventW(), OpenFileMappingW(), owned(), wide()

### Community 112 - "Driver Interfaces and Properties"
Cohesion: 0.17
Nodes (9): DECLARE_INTERFACE_(), ENDPOINT_MINIPAIR, PENDPOINT_MINIPAIR, PFNCREATEMINIPORT, PIN_DEVICE_FORMATS_AND_MODES, PMODE_AND_DEFAULT_FORMAT, PPIN_DEVICE_FORMATS_AND_MODES, PSIMPLEAUDIOSAMPLE_DEVPROPERTY (+1 more)

### Community 113 - "Plugin Audio Bus Buffers"
Cohesion: 0.24
Nodes (3): AuxBuffers, Buffers, reuses_stereo_buses_and_resets_silence_flags()

### Community 115 - "App Scene Files"
Cohesion: 0.29
Nodes (8): delete_scene(), existing_scene_path(), is_reserved_windows_name(), MAX_SCENE_NAME_LEN, sanitize_blocks_traversal_strips_invalid_and_rejects_empty(), sanitize_scene_name(), save_scene(), scene_path()

### Community 117 - "Win32 Event and Shared Memory"
Cohesion: 0.20
Nodes (5): Event, SetEvent(), UnmapViewOfFile(), View, WaitForSingleObject()

### Community 118 - "Driver Solution Layout"
Cohesion: 0.22
Nodes (5): package, Filters, Inc, Main, Utilities

### Community 119 - "Adapter Subdevice Install"
Cohesion: 0.24
Nodes (6): CAdapterCommon::CreateAudioInterfaceWithProperties(), CAdapterCommon::InstallSubdevice(), CAdapterCommon::MigrateDeviceInterfaceTemplateParameters(), CAdapterCommon::UnregisterSubdevice(), NewAdapterCommon(), SimpleAudioSampleIoSetDeviceInterfacePropertyDataMultiple()

### Community 120 - "Community 106"
Cohesion: 0.31
Nodes (5): CAP, Header, MAGIC, Ring, VERSION

### Community 121 - "Frontend TypeScript Config"
Cohesion: 0.20
Nodes (9): compilerOptions, jsx, module, moduleResolution, skipLibCheck, strict, target, types (+1 more)

### Community 123 - "Driver Interfaces and Properties"
Cohesion: 0.20
Nodes (5): _SIMPLEAUDIOSAMPLE_DEVPROPERTY, Buffer, BufferSize, PropertyKey, Type

### Community 125 - "Miniport List Entries"
Cohesion: 0.20
Nodes (6): _MINIPAIR_UNKNOWN, ListEntry, MiniportInterface, Name, PortInterface, PowerInterface

### Community 126 - "WaveRT Notification Lists"
Cohesion: 0.20
Nodes (7): CMiniportWaveRT, NotificationListEntry, _NotificationListEntry, ListEntry, NotificationEvent, PCMiniportWaveRT, PCMiniportWaveRTStream

### Community 128 - "Routing Matrix UI"
Cohesion: 0.44
Nodes (8): gainDb(), roleBadge(), RoutingMatrix(), shortDb(), trimGain(), wouldCreateCycle(), adjust(), setSolo()

### Community 129 - "Community 74"
Cohesion: 0.25
Nodes (5): PresetSlot, Resolution, Found, MissingPlugin, resolution_priority()

### Community 130 - "Driver Interfaces and Properties"
Cohesion: 0.22
Nodes (8): MODE_AND_DEFAULT_FORMAT, _PIN_DEVICE_FORMATS_AND_MODES, ModeAndDefaultFormat, ModeAndDefaultFormatCount, PinType, WaveFormats, WaveFormatsCount, PINTYPE

### Community 131 - "Adapter Subdevice Install"
Cohesion: 0.25
Nodes (6): CAdapterCommon::DisconnectTopologies(), CAdapterCommon::NonDelegatingQueryInterface(), CAdapterCommon::PowerChangeState(), CAdapterCommon::QueryPowerChangeState(), CAdapterCommon::SetWaveServiceGroup(), CAdapterCommon::WriteEtwEvent()

### Community 132 - "Hotkey Manager"
Cohesion: 0.25
Nodes (4): HotkeyCallback, HotkeyManager, HotkeySpec, HotkeyState

### Community 133 - "HString Ownership"
Cohesion: 0.36
Nodes (6): HString, OwnedHString, take_hstring(), WindowsCreateString(), WindowsDeleteString(), WindowsGetStringRawBuffer()

### Community 134 - "Shared Memory Layout"
Cohesion: 0.25
Nodes (3): .NAME, Layout, .NAME

### Community 138 - "Community 137"
Cohesion: 0.33
Nodes (6): State, Bypassed, Faulted, Processing, Ready, ShuttingDown

### Community 139 - "Community 66"
Cohesion: 0.40
Nodes (4): Health, Crashed, Ok, Reloading

### Community 140 - "Driver Interfaces and Properties"
Cohesion: 0.40
Nodes (3): _MODE_AND_DEFAULT_FORMAT, DefaultFormat, Mode

### Community 141 - "Workspace Crate Dependencies"
Cohesion: 0.80
Nodes (5): astral-app, astral-engine, astral-io, astral-plugin-host, astral-vst-host

### Community 143 - "WaveRT Header Declarations"
Cohesion: 0.50
Nodes (3): CMiniportWaveRTStream, PCMiniportWaveRT, PCMiniportWaveRTStream

### Community 145 - "Frontend Entry HTML"
Cohesion: 1.00
Nodes (3): Mixer HTML Entry Document, main.tsx Module Script Entry, Root Div Mount Point (#root)

## Knowledge Gaps
- **366 isolated node(s):** `m_bCapture`, `m_bEoSReceived`, `m_bLastBufferRendered`, `m_bLfxEnabled`, `m_bUnregisterStream` (+361 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1097 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **19 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `_MODE_AND_DEFAULT_FORMAT` connect `Driver Interfaces and Properties` to `Driver Interfaces and Properties`?**
  _High betweenness centrality (0.183) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `CMiniportWaveRT` (e.g. with `CreateMiniportWaveRTSimpleAudioSample()` and `PropertyHandler_GenericPin()`) actually correct?**
  _`CMiniportWaveRT` has 4 INFERRED edges - model-reasoned connections that need verification._
- **What connects `m_bCapture`, `m_bEoSReceived`, `m_bLastBufferRendered` to the rest of the system?**
  _366 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `WaveRT Stream Processing` be split into smaller, more focused modules?**
  _Cohesion score 0.02857142857142857 - nodes in this community are weakly interconnected._
- **Why does `CMiniportWaveRT` connect `WaveRT Miniport Core` to `MicArray Topology`, `WaveRT Pin Formats`, `WaveRT Miniport Init`, `WaveRT Header Declarations`, `Driver Interfaces and Properties`, `WaveRT Miniport Pins`, `WaveRT Stream Buffers`?**
  _High betweenness centrality (0.051) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `Audio` (e.g. with `Recovery` and `Fader`) actually correct?**
  _`Audio` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `Mixer Actions and Engine Commands` be split into smaller, more focused modules?**
  _Cohesion score 0.0807909604519774 - nodes in this community are weakly interconnected._