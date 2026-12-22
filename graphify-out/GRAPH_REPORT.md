# Graph Report - AstralAudio  (2026-12-22)

## Corpus Check
- 19 files · ~127,087 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 3110 nodes · 6708 edges · 136 communities (116 shown, 20 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 340 edges (avg confidence: 0.78)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- VST3 Parameter Edits
- WaveRT Stream Processing
- VST Host Shared Audio Memory
- Console Recovery and Reload
- Documentation Concepts
- VST Host Worker Control
- Plugin Module Inspection
- WaveRT Miniport Core
- Engine Mixer Control
- WASAPI Audio Sessions
- App Binding Triggers
- Engine Mixer Channels
- IO Shared Memory ABI
- Sample Hardware Registers
- Cable Client Counters
- App Session Editing
- Frontend App Actions
- WaveRT Stream Buffers
- App Tray and Latency
- App State and Editing
- Plugin Instance Controller
- VST Host IPC Client
- Driver Interfaces and Properties
- Frontend App Shell
- IO Audio Devices
- App Pool Assignment
- Sample Topology
- App Hotkey Bindings
- Live Timing Diagnostics
- Driver Adapter Lifecycle
- Driver Common Definitions
- MicArray Topology
- Engine Plugin Runtime
- Plugin Scan Defaults
- Frontend Cable Controls
- Engine Mixer Tests
- Shared Memory Client
- VST Host IPC Protocol
- Engine Console Routing
- Engine FX Chain Swap
- VST Host Audio Control
- Workspace Crate Docs
- Glitch Test Harness
- Frontend Icons
- Frontend Dependencies
- Engine Console Session
- Plugin Module Binary
- VST3 Sidechain Tests
- Engine Chain Presets
- CLAP Audio Buffers
- Driver COM Pointers
- WaveRT Capture Packets
- Shared Memory v2 Client
- CLAP Editor Hosting
- VST3 Hosting Errors
- Driver Endpoint Minipairs
- WaveRT Miniport Pins
- SHM Active Probe
- Frontend Model Actions
- VST3 Instance Host
- Engine FX Chain Swap
- Cable Scene Tests
- App Audio Errors
- Window DPI Chrome
- Frontend Context Menu
- SHM Open Errors
- Cable Client Counters
- Plugin Chain Editors
- Chain Sidechain Processing
- Engine Mixer Layout
- Plugin Host Loader
- Speaker Topology Filter
- Adapter Subdevice Install
- App State Persistence
- App Autostart Registry
- Render Device Checks
- Editor Mirror Messages
- Driver Cable Slots
- Driver Adapter Device
- Topology Miniport
- Shared Memory Layout
- VST3 Editor Resize
- Bindings Store Persistence
- Frontend Drag Context
- Topology Property Handler
- Adapter Common Cleanup
- CLAP Plugin Hosting
- Engine Chain Presets
- VST Host Protocol Messages
- Driver Format Tables
- Live Timing Diagnostics
- MIDI CC Mappings
- MIDI Manager Callbacks
- Frontend Cable Routing
- VST Host Worker Tests
- Binding Target Migration
- Routing Matrix UI
- HString Ownership
- Host Extension Callbacks
- Driver Solution Layout
- Adapter Subdevice Cache
- Plugin Audio Bus Buffers
- App Scene Files
- Frontend TypeScript Config
- Resampling Delay Lines
- VST Host Control Commands
- Plugin Resolution and Presets
- Driver NewDelete
- Miniport List Entries
- WaveRT Notification Lists
- CLAP Editor Lifecycle
- CLAP Editor Lifecycle
- VST Host Parameter Protocol
- Hotkey Manager
- WaveRT Miniport Init
- Delay Line PDC
- Plugin Capture Runtime
- Adapter Power and Interface
- Offline Plugin Slot
- VST Host Worker Health
- Workspace Crate Dependencies
- Frontend Send Drag
- WaveRT Header Declarations
- Frontend Entry HTML
- Driver Cable Slots
- SysVAD Stage 5 Reference

## God Nodes (most connected - your core abstractions)
1. `CMiniportWaveRTStream` - 88 edges
2. `CMiniportWaveRT` - 79 edges
3. `CAdapterCommon` - 59 edges
4. `Audio` - 43 edges
5. `Action` - 43 edges
6. `Vst3Plugin` - 41 edges
7. `locked()` - 38 edges
8. `Console` - 34 edges
9. `LiveError` - 33 edges
10. `AppAudioError` - 33 edges

## Surprising Connections (you probably didn't know these)
- `AppPool Cable Pooling, Hot-Swap, Rollback & Cleanup` --semantically_similar_to--> `Per-App Source Routing & Automatic Cable Pooling`  [INFERRED] [semantically similar]
  docs/architecture.md → README.md
- `CLAP and VST3 Hosting` --semantically_similar_to--> `Native VST3 and CLAP Plugin Hosting`  [INFERRED] [semantically similar]
  crates/astral-plugin-host/README.md → README.md
- `Out-of-Process VST3 Worker (astral-vst-host)` --semantically_similar_to--> `Optional VST3 Process Isolation (astral-vst-host)`  [INFERRED] [semantically similar]
  crates/astral-vst-host/README.md → README.md
- `Out-of-Process VST3 Isolation (Sandbox VST3)` --semantically_similar_to--> `Out-of-Process VST3 Worker (astral-vst-host)`  [INFERRED] [semantically similar]
  docs/architecture.md → crates/astral-vst-host/README.md
- `Driver Package Build (build.ps1 / MSBuild + InfVerif)` --semantically_similar_to--> `Virtual Audio Driver Setup (AstralAudioVad)`  [INFERRED] [semantically similar]
  driver/sysvad/README.md → docs/build-and-install.md

## Import Cycles
- 1-file cycle: `crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/lib.rs`
- 1-file cycle: `crates/astral-io/src/live/cables.rs -> crates/astral-io/src/live/cables.rs`
- 1-file cycle: `crates/astral-io/src/shm/v2.rs -> crates/astral-io/src/shm/v2.rs`
- 1-file cycle: `crates/astral-io/src/apps.rs -> crates/astral-io/src/apps.rs`
- 1-file cycle: `crates/astral-plugin-host/src/window.rs -> crates/astral-plugin-host/src/window.rs`
- 1-file cycle: `crates/astral-app/src/autostart.rs -> crates/astral-app/src/autostart.rs`
- 1-file cycle: `crates/astral-app/src/bindings.rs -> crates/astral-app/src/bindings.rs`
- 2-file cycle: `crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/module.rs -> crates/astral-plugin-host/src/vst3/mod.rs`

## Hyperedges (group relationships)
- **AstralAudio Crate Boundary Layering** — agents_dependency_direction, agents_astral_app, agents_astral_engine, agents_astral_io, agents_astral_plugin_host [EXTRACTED 1.00]
- **Real-Time Audio Safety Constraint Set** — agents_real_time_audio_safety, agents_zero_heap_allocation_rule, agents_zero_lock_rule, agents_zero_syscall_io_panic_rule, agents_retired_object_off_thread_drop, agents_preallocated_f32_slices [EXTRACTED 1.00]
- **Zero-Warning Verification Gate** — agents_verification_loop, agents_cargo_fmt_check, agents_cargo_clippy_deny_warnings, agents_cargo_test_workspace [EXTRACTED 1.00]
- **Embedded WebView Frontend Pipeline** — crates_astral_app_ui_index_html_document, crates_astral_app_ui_index_main_tsx_entry [INFERRED 0.85]
- **Virtual Cable Shared-Memory Audio Pipeline** — driver_sysvad_readme_astralaudiovad, driver_sysvad_readme_audio_bridge, docs_architecture_virtual_cables, docs_architecture_shm_abi_v2, docs_architecture_capture_priming_asrc [EXTRACTED 1.00]
- **Output Monitoring Split (Real vs Shadow Buses)** — readme_output_monitoring_split, docs_architecture_output_monitoring_split, crates_astral_app_readme_output_routing, docs_usage_and_troubleshooting_virtual_mic_routing, docs_usage_and_troubleshooting_independent_headphones [INFERRED 0.85]
- **Per-App Source Routing and Automatic Cable Pooling** — readme_per_app_source_routing, docs_architecture_app_pool, docs_architecture_policy_config, docs_configuration_transient_app_routing, docs_usage_and_troubleshooting_source_picker [INFERRED 0.85]

## Communities (136 total, 20 thin omitted)

### Community 0 - "VST3 Parameter Edits"
Cohesion: 0.05
Nodes (13): Changes, Edits, EMPTY, Point, EnumValue, signed(), Attributes, Message (+5 more)

### Community 1 - "WaveRT Stream Processing"
Cohesion: 0.03
Nodes (46): CMiniportWaveRTStream, m_bCapture, m_bEoSReceived, m_bLastBufferRendered, m_bLfxEnabled, m_bUnregisterStream, m_CableIndex, m_captureGeneration (+38 more)

### Community 2 - "VST Host Shared Audio Memory"
Cohesion: 0.06
Nodes (36): attach_bounds_and_fault(), AudioClient, CAP, CreateEventW(), CreateFileMappingW(), Event, fifo_wrap(), GetLastError() (+28 more)

### Community 3 - "Console Recovery and Reload"
Cohesion: 0.05
Nodes (17): Audio, Counter, Key, Prepared, Processor, publication_keeps_neighbor_dsp_state(), Recovery, acquire_single_instance() (+9 more)

### Community 4 - "Documentation Concepts"
Cohesion: 0.05
Nodes (62): Headless Glitch Test (astral-io glitch_test example), AstralAudio Mixer UI and CLI Host, Virtual Cable Binding and Follow Monitor Routing, v1 Session Format and Persistence Rules, CLAP Adapter (clack-host, clap-sys), CLAP and VST3 Hosting, Effect-Only Scanner Filtering & Settings, VST3 Adapter (vst3 0.3.0, libloading) (+54 more)

### Community 5 - "VST Host Worker Control"
Cohesion: 0.09
Nodes (16): Command, Control, decode(), editor_and_crash_notifications_are_independent(), Worker, exchange(), Handle, handle() (+8 more)

### Community 6 - "Plugin Module Inspection"
Cohesion: 0.10
Nodes (14): inspect(), inspect_effects(), PluginInfo, Control, control(), inspect(), inspect_effects(), inspect_filtered() (+6 more)

### Community 7 - "WaveRT Miniport Core"
Cohesion: 0.04
Nodes (26): CMiniportWaveRT, m_bGfxEnabled, m_CableIndex, m_DeviceFlags, m_DeviceFormatsAndModes, m_DeviceFormatsAndModesCount, m_DeviceFormatsAndModesIrql, m_DeviceFormatsAndModesLock (+18 more)

### Community 8 - "Engine Mixer Control"
Cohesion: 0.08
Nodes (26): MixerControl, pool(), InputSource, Default, Device, None, LiveError, Buffer (+18 more)

### Community 9 - "WASAPI Audio Sessions"
Cohesion: 0.06
Nodes (17): CLSID_MMDEVICE_ENUMERATOR, display_name_prefers_literal_then_exe_stem_then_pid(), format_policy_endpoint_id(), formats_policy_endpoint_id_idempotently(), guid(), IID_IAUDIO_SESSION_CONTROL2, IID_IAUDIO_SESSION_MANAGER2, IID_IMMDEVICE_ENUMERATOR (+9 more)

### Community 10 - "App Binding Triggers"
Cohesion: 0.15
Nodes (38): cancel_binding_learn(), change(), clear_all_bindings(), configure_midi(), copy_insert(), create_empty_scene(), delete_scene(), dispatch_binding_target() (+30 more)

### Community 11 - "Engine Mixer Channels"
Cohesion: 0.07
Nodes (16): ChannelMode, Left, Mono, Right, Stereo, ChannelStrip, Fader, Meter (+8 more)

### Community 12 - "IO Shared Memory ABI"
Cohesion: 0.06
Nodes (14): ABI_VERSION, CLIENT, telemetry!, ABI_VERSION, CABLE_COUNT, CAPTURE_ACTIVE, ENABLED, MAPPING_SIZE (+6 more)

### Community 13 - "Sample Hardware Registers"
Cohesion: 0.08
Nodes (15): CSimpleAudioSampleHW::bGetDevSpecific(), CSimpleAudioSampleHW::GetMixerMux(), CSimpleAudioSampleHW::iGetDevSpecific(), CSimpleAudioSampleHW::MixerReset(), CSimpleAudioSampleHW::uiGetDevSpecific(), CSimpleAudioSampleHW, CSimpleAudioSampleHW::CSimpleAudioSampleHW(), m_bDevSpecific (+7 more)

### Community 14 - "Cable Client Counters"
Cohesion: 0.09
Nodes (21): Binding, cable_status(), CableError, Capture, Driver, Full, Invalid, Rate (+13 more)

### Community 15 - "App Session Editing"
Cohesion: 0.11
Nodes (8): Audio, Device, file_targets_and_slot_moves(), move_slot(), reorder_and_feedback(), restore_session(), Result, write_atomic()

### Community 16 - "Frontend App Actions"
Cohesion: 0.07
Nodes (35): Action, AddBus, AddInput, AddOutput, AppSource, ChannelColor, ChannelFxBypass, Device (+27 more)

### Community 17 - "WaveRT Stream Buffers"
Cohesion: 0.13
Nodes (20): CMiniportWaveRTStream::AllocateAudioBuffer(), CMiniportWaveRTStream::AllocateBufferWithNotification(), CMiniportWaveRTStream::FreeAudioBuffer(), CMiniportWaveRTStream::FreeBufferWithNotification(), CMiniportWaveRTStream::GetClockRegister(), CMiniportWaveRTStream::GetHWLatency(), CMiniportWaveRTStream::GetOutputStreamPresentationPosition(), CMiniportWaveRTStream::GetPacketCount() (+12 more)

### Community 18 - "App Tray and Latency"
Cohesion: 0.06
Nodes (13): AUTOSAVE_DEBOUNCE, build_tray_menu(), cable_status(), get_state_snapshot(), list_app_audio_sessions(), list_bindings(), list_input_devices(), list_output_devices() (+5 more)

### Community 19 - "App State and Editing"
Cohesion: 0.14
Nodes (31): DeleteBus, Mode, OutputDevice, Rename, Save, add_persist_and_delete_extra_inputs(), AppState, autosave_atomic_restore_and_corrupt_fallback() (+23 more)

### Community 20 - "Plugin Instance Controller"
Cohesion: 0.10
Nodes (7): Controller, Instance, pro_q_editor_state_reaches_playback(), pro_q_live_gain(), processing(), AuxInput, Vst3State

### Community 21 - "VST Host IPC Client"
Cohesion: 0.08
Nodes (16): Client, ClientError, Closed, Exited, Frame, Io, Shutdown, Timeout (+8 more)

### Community 22 - "Driver Interfaces and Properties"
Cohesion: 0.06
Nodes (25): DECLARE_INTERFACE_(), ENDPOINT_MINIPAIR, MODE_AND_DEFAULT_FORMAT, _MODE_AND_DEFAULT_FORMAT, DefaultFormat, Mode, PENDPOINT_MINIPAIR, PFNCREATEMINIPORT (+17 more)

### Community 23 - "Frontend App Shell"
Cohesion: 0.14
Nodes (34): App(), Browser, CableMonitor(), LatencyReadout(), nextEmptySceneName(), ScenesPanel(), Settings(), add() (+26 more)

### Community 24 - "IO Audio Devices"
Cohesion: 0.10
Nodes (21): AudioDevice, default_device(), DeviceError, Backend, Enumeration, Formats, Name, DeviceInfo (+13 more)

### Community 25 - "App Pool Assignment"
Cohesion: 0.18
Nodes (18): app(), AppBinding, AppPool, AppSelection, assign_to(), EndpointRouter, falls_back_to_duplex_cable_when_all_others_busy(), hot_swap_recovers_stale_pid_via_exe_path_and_resets_multi_process_app() (+10 more)

### Community 26 - "Sample Topology"
Cohesion: 0.09
Nodes (14): CMiniportTopologySimpleAudioSample, m_AdapterCommon, m_DeviceMaxChannels, m_FilterDescriptor, m_Hardware, m_PortEvents, CMiniportTopologySimpleAudioSample::AddEventToEventList(), CMiniportTopologySimpleAudioSample::CMiniportTopologySimpleAudioSample() (+6 more)

### Community 27 - "App Hotkey Bindings"
Cohesion: 0.06
Nodes (4): ALLOWED_MODS, BINDINGS_SCHEMA_VERSION, WM_RELOAD_HOTKEYS, WM_STOP_HOTKEYS

### Community 28 - "Live Timing Diagnostics"
Cohesion: 0.10
Nodes (22): best_config(), capture(), CaptureSlot, configuration(), FeedTarget, Group, Input, Frame (+14 more)

### Community 29 - "Driver Adapter Lifecycle"
Cohesion: 0.07
Nodes (13): CAdapterCommon, CAdapterCommon::ConnectTopologies(), m_AdapterInstances, m_dwIdleRequests, m_pDeviceObject, m_PowerState, m_pPhysicalDeviceObject, m_pPortClsEtwHelper (+5 more)

### Community 30 - "Driver Common Definitions"
Cohesion: 0.07
Nodes (20): CONNECTIONTYPE, CONTOSO_SUPPORTEDPATTERNSVALUE, IAdapterCommon, PHYSICALCONNECTIONTABLE, _PHYSICALCONNECTIONTABLE, eType, ulTopology, ulWave (+12 more)

### Community 31 - "MicArray Topology"
Cohesion: 0.13
Nodes (12): CMicArrayMiniportTopology, CMicArrayMiniportTopology::DataRangeIntersection(), CMicArrayMiniportTopology::GetDescription(), CMicArrayMiniportTopology::Init(), m_DeviceType, CMicArrayMiniportTopology::NonDelegatingQueryInterface(), CreateMicArrayMiniportTopology(), FloatToFixedPoint16_16() (+4 more)

### Community 32 - "Engine Plugin Runtime"
Cohesion: 0.09
Nodes (5): AudioPlugin, FxSlot, SlotControls, KeyProbe, Latent

### Community 33 - "Plugin Scan Defaults"
Cohesion: 0.12
Nodes (12): default_paths(), discover(), discovers_nested_files_and_treats_bundles_as_leaves(), filters_clap_audio_effect_features(), index(), is_audio_effect(), normalize(), open() (+4 more)

### Community 34 - "Frontend Cable Controls"
Cohesion: 0.10
Nodes (30): Cable, Mic, Pin, Power, RefreshCw, Route, useCableMonitor(), poll() (+22 more)

### Community 35 - "Engine Mixer Tests"
Cohesion: 0.19
Nodes (29): Group, Output, chain(), channel_merge_aligns_capture_with_cumulative_upstream_latency(), channel_modes_apply_before_inserts(), compensation_clamps_at_ceiling(), fx_bypass_skips_chain_and_preserves_slot_bypass(), graph() (+21 more)

### Community 36 - "Shared Memory Client"
Cohesion: 0.15
Nodes (8): AstralShm, AstralShmClient, AstralShmServer, probe(), Ring, Samples, shm_duplex(), View<T>

### Community 37 - "VST Host IPC Protocol"
Cohesion: 0.12
Nodes (16): exchange(), main(), malformed_command_does_not_desynchronize_pipe(), serve(), buffer(), encode(), FrameError, Io (+8 more)

### Community 38 - "Engine Console Routing"
Cohesion: 0.15
Nodes (12): append_monitor_routes(), channel_mode(), follow_monitor_keeps_independent_output_and_cables_active_when_monitor_off(), graph(), lookup(), map_monitor_output_ids(), monitor_mute_silences_shadow_output_without_muting_cable_bus(), node() (+4 more)

### Community 39 - "Engine FX Chain Swap"
Cohesion: 0.11
Nodes (10): FxChain, Layout, MixerGraph, Node, inherit_sends(), mix(), Plan, SendOp (+2 more)

### Community 40 - "VST Host Audio Control"
Cohesion: 0.15
Nodes (10): Audio, Editor, Slot, control(), error(), plugin_error(), Session, Response (+2 more)

### Community 41 - "Workspace Crate Docs"
Cohesion: 0.11
Nodes (15): arc-swap, astral-app, astral-engine, astral-io, astral-plugin-host, AstralAudio Agent Guidelines & Skills, cargo clippy --workspace --all-targets -- -D warnings, cargo fmt --check (+7 more)

### Community 42 - "Glitch Test Harness"
Cohesion: 0.13
Nodes (18): AMP, clean_quantized_tones_survive_wrap(), device(), endpoints(), Frame, gaps_ignore_idle_polls_and_coalesced_ticks(), HZ, main() (+10 more)

### Community 43 - "Frontend Icons"
Cohesion: 0.12
Nodes (25): AudioLines, FolderOpen, GripVertical, Headphones, LayoutGrid, PanelLeft, Plus, Save (+17 more)

### Community 44 - "Frontend Dependencies"
Cohesion: 0.09
Nodes (27): dependencies, @dnd-kit/core@^6.3.1, react@^19.3.1, react-dom@^19.3.1, @tauri-apps/api@^2.13.0, devDependencies, prettier@^3.10.3, tailwindcss@^4.3.5 (+19 more)

### Community 45 - "Engine Console Session"
Cohesion: 0.10
Nodes (16): BLOCK, ChainSettings, channel_input_source(), channel_output_source(), ChannelSettings, compute_latency(), DeviceSettings, empty_session() (+8 more)

### Community 46 - "Plugin Module Binary"
Cohesion: 0.13
Nodes (10): binary(), enter_bundle(), Exit, is_fx_subcategory(), Loaded, Module, normalize_path(), string() (+2 more)

### Community 47 - "VST3 Sidechain Tests"
Cohesion: 0.10
Nodes (6): ALLOCATOR, Counter, mixer_to_vst3_does_not_allocate(), Probe, probe(), stereo_and_aux_blocks_do_not_allocate()

### Community 48 - "Engine Chain Presets"
Cohesion: 0.10
Nodes (19): CHANNEL_COLORS, ChannelPreset, deserialize(), RawChannelPreset, Role, Group, Input, Output (+11 more)

### Community 49 - "CLAP Audio Buffers"
Cohesion: 0.10
Nodes (7): Activation, Exclusive, insufficient_scratch_skips_native_call(), Main, Processor, stereo_ports_respect_pairing_and_block_length(), with_stereo_buffers()

### Community 50 - "Driver COM Pointers"
Cohesion: 0.08
Nodes (14): Port, bleed, capture, client, device, frames, hits, oldLevel (+6 more)

### Community 51 - "WaveRT Capture Packets"
Cohesion: 0.09
Nodes (23): CapturePacket, counter, firstSignal, startQpc, unpublished, CaptureStats, busyReads, busyTimers (+15 more)

### Community 52 - "Shared Memory v2 Client"
Cohesion: 0.13
Nodes (9): enable(), load(), main(), route(), run(), store(), View, pool (+1 more)

### Community 53 - "CLAP Editor Hosting"
Cohesion: 0.12
Nodes (16): ClapEditor, ClapError, Config, Disconnected, Editor, Io, Layout, Missing (+8 more)

### Community 54 - "VST3 Hosting Errors"
Cohesion: 0.13
Nodes (11): check(), Vst3Error, Config, Disconnected, Io, Layout, Library, Missing (+3 more)

### Community 55 - "Driver Endpoint Minipairs"
Cohesion: 0.08
Nodes (21): _ENDPOINT_MINIPAIR, CableIndex, DeviceFlags, DeviceMaxChannels, DeviceType, PhysicalConnectionCount, PhysicalConnections, PinDeviceFormatsAndModes (+13 more)

### Community 56 - "WaveRT Miniport Pins"
Cohesion: 0.19
Nodes (9): CMiniportWaveRT::DataRangeIntersection(), CMiniportWaveRT::GetDescription(), CMiniportWaveRT::GetDeviceDescription(), CMiniportWaveRT::GetModes(), CMiniportWaveRT::NewStream(), CMiniportWaveRT::NonDelegatingQueryInterface(), CreateMiniportWaveRTSimpleAudioSample(), PropertyHandler_GenericPin() (+1 more)

### Community 57 - "SHM Active Probe"
Cohesion: 0.15
Nodes (14): main(), print_snapshot(), fill_tone(), main(), report(), tone_is_continuous_across_batches(), USAGE, main() (+6 more)

### Community 58 - "Frontend Model Actions"
Cohesion: 0.10
Nodes (23): Action, AppBinding, AppSelection, Binding, bindingListeners, BindingsState, bindingsState, BindingTrigger (+15 more)

### Community 59 - "VST3 Instance Host"
Cohesion: 0.11
Nodes (7): AUDIO, Host, INPUT, MODE, open_editor_gain_reaches_next_block_and_survives_close(), OUTPUT, SAMPLE

### Community 60 - "Engine FX Chain Swap"
Cohesion: 0.18
Nodes (6): AudioChain, Chain, ChainControl, ChainPublisher, Handoff, Handoff<T>

### Community 61 - "Cable Scene Tests"
Cohesion: 0.15
Nodes (9): isolated_scene(), live_three_cables(), loaded(), endpoints(), main(), Meter, mixer(), Result (+1 more)

### Community 62 - "App Audio Errors"
Cohesion: 0.15
Nodes (17): WindowsEndpointRouter, AppAudioError, CableEndpointNotFound, Com, InvalidCable, InvalidEndpoint, PolicyUnavailable, Unsupported (+9 more)

### Community 63 - "Window DPI Chrome"
Cohesion: 0.11
Nodes (6): client_correction_preserves_measured_chrome(), corrected_outer(), procedure(), resize(), STYLE, Window

### Community 64 - "Frontend Context Menu"
Cohesion: 0.14
Nodes (21): bindingMenuItems(), closeMenu(), ColorSwatch, ContextMenu(), controlMenuProps(), emit(), hasOpenMenu(), isEditableTarget() (+13 more)

### Community 65 - "SHM Open Errors"
Cohesion: 0.13
Nodes (14): mapping_error(), ShmError, AccessDenied, Busy, Incompatible, Mapping, Missing, Unsupported (+6 more)

### Community 66 - "Cable Client Counters"
Cohesion: 0.19
Nodes (5): Counter, CableId, Client, MockServer, Slot

### Community 67 - "Plugin Chain Editors"
Cohesion: 0.13
Nodes (8): Editor, Clap, Sandbox, Vst3, instantiate(), Loaded, run(), Vst3Editor

### Community 68 - "Chain Sidechain Processing"
Cohesion: 0.17
Nodes (13): ChainError, Incompatible, InvalidBlock, InvalidConfig, Shared, Affine, backpressure_preserves_retired_chains(), bypass_is_live() (+5 more)

### Community 69 - "Engine Mixer Layout"
Cohesion: 0.16
Nodes (14): BusId, ChannelId, NodeId, Bus, Input, Route, RoutingError, Busy (+6 more)

### Community 70 - "Plugin Host Loader"
Cohesion: 0.12
Nodes (8): ClapLoader, Parameter, PluginFormat, Clap, Vst3, PluginInfo, PluginLoader, Vst3Loader

### Community 71 - "Speaker Topology Filter"
Cohesion: 0.11
Nodes (5): PropertyHandler_SpeakerTopoFilter(), PropertyHandler_SpeakerTopology(), CMiniportTopology, m_DeviceType, PCMiniportTopology

### Community 72 - "Adapter Subdevice Install"
Cohesion: 0.17
Nodes (13): CAdapterCommon::CacheSubdevice(), CAdapterCommon::CreateAudioInterfaceWithProperties(), CAdapterCommon::DisconnectTopologies(), CAdapterCommon::Init(), CAdapterCommon::InstallSubdevice(), CAdapterCommon::MigrateDeviceInterfaceTemplateParameters(), CAdapterCommon::PowerChangeState(), CAdapterCommon::QueryPowerChangeState() (+5 more)

### Community 74 - "App Autostart Registry"
Cohesion: 0.12
Nodes (6): is_enabled(), RUN_KEY, set_enabled(), startup_command(), VALUE_NAME, wide()

### Community 75 - "Render Device Checks"
Cohesion: 0.27
Nodes (10): active_render_devices(), check(), ComPtr, create_enumerator(), device_friendly_name(), device_id(), for_each_app_session(), PolicyConfig (+2 more)

### Community 76 - "Editor Mirror Messages"
Cohesion: 0.21
Nodes (8): Block, CAPACITY, editor_drains_stereo_and_discards_old_monitor_audio(), Feed, FRAMES, pump(), Session, Tap

### Community 77 - "Driver Cable Slots"
Cohesion: 0.22
Nodes (12): acquire(), connected(), decode(), encode(), endpoint(), increment(), ProcessLifetime(), publish() (+4 more)

### Community 78 - "Driver Adapter Device"
Cohesion: 0.23
Nodes (12): AstralStop(), AddDevice(), DriverEntry(), DriverUnload(), fnPcDriverUnload, InstallAllCaptureFilters(), InstallAllRenderFilters(), InstallEndpointCaptureFilters() (+4 more)

### Community 79 - "Topology Miniport"
Cohesion: 0.21
Nodes (8): CMiniportTopology::DataRangeIntersection(), CMiniportTopology::GetDescription(), CMiniportTopology::Init(), CMiniportTopology::NonDelegatingQueryInterface(), CMiniportTopology::PropertyHandlerJackDescription(), CMiniportTopology::PropertyHandlerJackDescription2(), CreateMiniportTopologySimpleAudioSample(), PropertyHandler_Topology()

### Community 80 - "Shared Memory Layout"
Cohesion: 0.12
Nodes (5): .NAME, Layout, .NAME, Pool, .NAME

### Community 81 - "VST3 Editor Resize"
Cohesion: 0.21
Nodes (3): Frame, resize(), run()

### Community 82 - "Bindings Store Persistence"
Cohesion: 0.17
Nodes (9): Binding, bindings_json_round_trip_replace_remove_and_fallback(), BindingsStore, ChannelMute, LoadScene, BindingTrigger, Hotkey, Midi (+1 more)

### Community 83 - "Frontend Drag Context"
Cohesion: 0.15
Nodes (13): ChainDragContext, computeSide(), Drags(), DropContext, DropSide, Handle(), Indicator, SlotCopyContext (+5 more)

### Community 84 - "Topology Property Handler"
Cohesion: 0.38
Nodes (12): CMiniportTopologySimpleAudioSample::PropertyHandlerGeneric(), GetWaveFormatEx(), PropertyHandler_BasicSupport(), PropertyHandler_BasicSupportMute(), PropertyHandler_BasicSupportPeakMeter2(), PropertyHandler_BasicSupportVolume(), PropertyHandler_CpuResources(), PropertyHandler_Mute() (+4 more)

### Community 85 - "Adapter Common Cleanup"
Cohesion: 0.15
Nodes (6): CAdapterCommon::Cleanup(), CAdapterCommon::EmptySubdeviceCache(), CAdapterCommon::QueryDeviceCapabilities(), CopyRegistryKey(), CopyRegistryValues(), MINIPAIR_UNKNOWN

### Community 86 - "CLAP Plugin Hosting"
Cohesion: 0.19
Nodes (3): ClapPlugin, Prepare, Retire

### Community 87 - "Engine Chain Presets"
Cohesion: 0.28
Nodes (8): ChainPreset, mixed_chain_round_trip(), PresetError, Invalid, Io, Json, Version, version()

### Community 88 - "VST Host Protocol Messages"
Cohesion: 0.13
Nodes (15): Request, AttachAudio, CloseEditor, DetachAudio, EditorStatus, GetInfo, GetParam, GetState (+7 more)

### Community 89 - "Driver Format Tables"
Cohesion: 0.14
Nodes (6): CableNames, captureTopo, captureWave, renderTopo, renderWave, InitializeCableEndpoints()

### Community 90 - "Live Timing Diagnostics"
Cohesion: 0.25
Nodes (6): calibrate(), counter(), Diagnostics, DurationUs, Stats, Timing

### Community 91 - "MIDI CC Mappings"
Cohesion: 0.19
Nodes (12): format_midi_label(), midi_cc_to_fader(), midi_cc_to_pan(), midi_cc_to_unit(), midi_cc_to_wet(), midi_in_proc(), midi_is_toggle_on(), midi_mapping_curves_parse_and_thresholds() (+4 more)

### Community 92 - "MIDI Manager Callbacks"
Cohesion: 0.18
Nodes (9): list_midi_inputs(), midi_trigger_matches(), MidiCallback, MidiCallbackCtx, MidiEvent, MidiManager, OpenMidi, utf16_cstr() (+1 more)

### Community 93 - "Frontend Cable Routing"
Cohesion: 0.22
Nodes (5): CableStatus, assigned(), astralCable(), cableSlots(), xrunSummary()

### Community 94 - "VST Host Worker Tests"
Cohesion: 0.22
Nodes (10): BIN, control_session(), crash_and_reload(), early_exit_is_reported(), LIMIT, load(), pro_q_state(), sandbox_load_errors() (+2 more)

### Community 96 - "Binding Target Migration"
Cohesion: 0.21
Nodes (11): BindingTarget, ChannelFader, ChannelFxBypass, ChannelPan, ChannelSolo, InsertBypass, InsertWet, SendLevel (+3 more)

### Community 97 - "Routing Matrix UI"
Cohesion: 0.30
Nodes (11): gainDb(), roleBadge(), RoutingMatrix(), shortDb(), trimGain(), wouldCreateCycle(), adjust(), control() (+3 more)

### Community 98 - "HString Ownership"
Cohesion: 0.25
Nodes (7): HString, OwnedHString, RoGetActivationFactory(), take_hstring(), WindowsCreateString(), WindowsDeleteString(), WindowsGetStringRawBuffer()

### Community 100 - "Driver Solution Layout"
Cohesion: 0.22
Nodes (5): package, Filters, Inc, Main, Utilities

### Community 101 - "Adapter Subdevice Cache"
Cohesion: 0.22
Nodes (4): CAdapterCommon::GetCachedSubdevice(), CAdapterCommon::GetFilters(), CAdapterCommon::InstallEndpointFilters(), CAdapterCommon::RemoveEndpointFilters()

### Community 102 - "Plugin Audio Bus Buffers"
Cohesion: 0.27
Nodes (3): AuxBuffers, Buffers, reuses_stereo_buses_and_resets_silence_flags()

### Community 104 - "App Scene Files"
Cohesion: 0.33
Nodes (8): delete_scene(), existing_scene_path(), is_reserved_windows_name(), MAX_SCENE_NAME_LEN, sanitize_blocks_traversal_strips_invalid_and_rejects_empty(), sanitize_scene_name(), save_scene(), scene_path()

### Community 105 - "Frontend TypeScript Config"
Cohesion: 0.20
Nodes (9): compilerOptions, jsx, module, moduleResolution, skipLibCheck, strict, target, types (+1 more)

### Community 106 - "Resampling Delay Lines"
Cohesion: 0.40
Nodes (5): cubic(), fill_steers_consumption_smoothly(), InvalidRate, one_second_in_both_directions(), StereoResampler

### Community 107 - "VST Host Control Commands"
Cohesion: 0.27
Nodes (4): activate(), Load, initialize(), parameters()

### Community 108 - "Plugin Resolution and Presets"
Cohesion: 0.22
Nodes (5): PresetSlot, Resolution, Found, MissingPlugin, resolution_priority()

### Community 110 - "Miniport List Entries"
Cohesion: 0.20
Nodes (6): _MINIPAIR_UNKNOWN, ListEntry, MiniportInterface, Name, PortInterface, PowerInterface

### Community 111 - "WaveRT Notification Lists"
Cohesion: 0.20
Nodes (7): CMiniportWaveRT, NotificationListEntry, _NotificationListEntry, ListEntry, NotificationEvent, PCMiniportWaveRT, PCMiniportWaveRTStream

### Community 112 - "CLAP Editor Lifecycle"
Cohesion: 0.33
Nodes (3): flush_inactive(), Requests, run()

### Community 114 - "VST Host Parameter Protocol"
Cohesion: 0.22
Nodes (9): Param, Payload, Ack, Editor, Info, Params, Pong, State (+1 more)

### Community 115 - "Hotkey Manager"
Cohesion: 0.25
Nodes (4): HotkeyCallback, HotkeyManager, HotkeySpec, HotkeyState

### Community 120 - "Adapter Power and Interface"
Cohesion: 0.33
Nodes (3): PADAPTERCOMMON, CAdapterCommon::NonDelegatingQueryInterface(), CAdapterCommon::WriteEtwEvent()

### Community 122 - "VST Host Worker Health"
Cohesion: 0.40
Nodes (4): Health, Crashed, Ok, Reloading

### Community 124 - "Workspace Crate Dependencies"
Cohesion: 0.80
Nodes (5): astral-app, astral-engine, astral-io, astral-plugin-host, astral-vst-host

### Community 125 - "Frontend Send Drag"
Cohesion: 0.50
Nodes (4): Drag, Channel, Plugin, Send

### Community 126 - "WaveRT Header Declarations"
Cohesion: 0.50
Nodes (3): CMiniportWaveRTStream, PCMiniportWaveRT, PCMiniportWaveRTStream

### Community 128 - "Frontend Entry HTML"
Cohesion: 1.00
Nodes (3): Mixer HTML Entry Document, main.tsx Module Script Entry, Root Div Mount Point (#root)

## Knowledge Gaps
- **350 isolated node(s):** `m_bCapture`, `m_bEoSReceived`, `m_bLastBufferRendered`, `m_bLfxEnabled`, `m_bUnregisterStream` (+345 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1083 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **20 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `CMiniportWaveRTStream` connect `WaveRT Stream Processing` to `WaveRT Notification Lists`, `WaveRT Stream Buffers`, `WaveRT Capture Packets`, `WaveRT Miniport Pins`, `WaveRT Capture Publish`?**
  _High betweenness centrality (0.050) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `CMiniportWaveRT` (e.g. with `CreateMiniportWaveRTSimpleAudioSample()` and `PropertyHandler_GenericPin()`) actually correct?**
  _`CMiniportWaveRT` has 4 INFERRED edges - model-reasoned connections that need verification._
- **What connects `m_bCapture`, `m_bEoSReceived`, `m_bLastBufferRendered` to the rest of the system?**
  _350 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `VST3 Parameter Edits` be split into smaller, more focused modules?**
  _Cohesion score 0.05359937402190924 - nodes in this community are weakly interconnected._
- **Why does `CMiniportWaveRT` connect `WaveRT Miniport Core` to `WaveRT Stream Buffers`, `WaveRT Miniport Init`, `Driver Interfaces and Properties`, `Adapter Power and Interface`, `WaveRT Miniport Pins`, `MicArray Topology`, `WaveRT Header Declarations`, `WaveRT Pin Formats`?**
  _High betweenness centrality (0.032) - this node is a cross-community bridge._
- **Should `WaveRT Stream Processing` be split into smaller, more focused modules?**
  _Cohesion score 0.02857142857142857 - nodes in this community are weakly interconnected._
- **Should `VST Host Shared Audio Memory` be split into smaller, more focused modules?**
  _Cohesion score 0.06233538191395961 - nodes in this community are weakly interconnected._