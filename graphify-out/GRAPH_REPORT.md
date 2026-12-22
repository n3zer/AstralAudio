# Graph Report - AstralAudio  (2026-12-22)

## Corpus Check
- 35 files · ~151,520 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 3739 nodes · 8310 edges · 173 communities (149 shown, 24 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 450 edges (avg confidence: 0.76)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- App Audio Session Endpoints
- VST Host Audio Worker SHM
- WaveRT Stream Processing
- SHM ABI v2 Client
- Engine Mixer Channel Strips
- Plugin Module Inspection
- Shared Memory Client Server
- Audio Backend Device Enumeration
- WaveRT Miniport Core
- App Bindings and Scene Commands
- Frontend Dependencies
- Plugin Instance Controller
- Tauri Mixer Commands and Tray
- Virtual ASIO ABI Types
- Cable Client Counters
- Virtual ASIO Endpoints
- Sample Hardware Registers
- Shared Memory Layout Constants
- Virtual ASIO COM Registration
- Virtual ASIO COM Driver Tests
- Frontend Icons
- VST3 Parameter Edits
- WaveRT Stream Buffers
- Mixer Actions and Engine Commands
- Virtual ASIO Driver Interface
- Session Route Planning
- Audio Session Route Control
- Engine Mixer Tests
- Mixer Actions and Engine Commands
- Engine Mixer Control
- Live Timing Diagnostics
- VST3 Parameter Edits
- Frontend Icons
- Frontend Model Actions
- Driver Adapter Lifecycle
- Driver Common Definitions
- App Hotkey Bindings
- MicArray Topology
- Sample Topology
- Glitch Test Harness
- Default Device Watcher COM
- Plugin Chain Loading and Editors
- Workspace Crate Docs
- Live Stream Input Output
- Console Recovery and Reload
- Console Recovery and Reload
- Architecture Documentation
- App Pool Routing
- VST3 Sidechain Tests
- Channel and Chain Presets
- SHM Active Probe
- Engine Plugin Runtime
- VST Host IPC Client
- CLAP Audio Buffers
- Plugin Module Binary
- Console Session and Channel Settings
- Driver COM Pointers
- WaveRT Capture Packets
- Shared Memory v2 Client
- VST Host RPC Requests
- Driver Endpoint Minipairs
- WaveRT Miniport Pins
- Console Scene Commands
- Cable Scene Tests
- Frontend Scene Store Tests
- Engine FX Chain Swap
- VST Host Control Commands
- Speaker Topology Filter
- Window DPI Chrome
- ASIO Output and Watch
- CLAP Editor Hosting
- Plugin Host Loader
- Documentation Overview Concepts
- Frontend Context Menu
- VST Host Audio Controller
- VST Host Protocol Codec
- VST Host Worker Main
- Adapter Subdevice Install
- App Pool Assignment Tests
- App Autostart Registry
- Mixer Actions and Engine Commands
- COM Device Watcher Guards
- CLAP Plugin Hosting
- Editor Mirror Messages
- Driver Cable Slots
- Driver Adapter Device
- Chain Sidechain Processing
- Built-In Audio Cue Synthesis
- Audio Clock Thread
- Preset Slot Plugin Resolution
- VST Host Control Commands
- Usage and Troubleshooting Docs
- Topology Miniport
- CLAP Plugin Scanner
- CLAP Plugin Instance Lifecycle
- VST3 Hosting Errors
- Configuration and Persistence Docs
- Engine Plugin Runtime
- Bindings Store Persistence
- Cue WAV Codec
- Session Preset Persistence
- VST3 Editor Resize
- VST Host Control Commands
- Topology Property Handler
- Adapter Common Cleanup
- Cue Playback Engine
- Build and Verification Docs
- Driver Format Tables
- Live Timing Diagnostics
- Virtual ASIO Driver State
- Binding Target Migration
- MIDI CC Mappings
- Frontend Cable Routing
- Resampling Delay Lines
- Default Change Debouncer
- Plugin Host Documentation
- CLAP Audio Buffers
- VST Host Worker Tests
- MIDI Manager Callbacks
- Routing Matrix UI
- Engine FX Chain Swap
- VST3 Instance Host
- Driver Interfaces and Properties
- Plugin Audio Bus Buffers
- App and UI Documentation
- Cue Definitions and Cache
- Host Extension Callbacks
- Driver Solution Layout
- Adapter Subdevice Cache
- App Scene Files
- Frontend TypeScript Config
- App Settings Persistence
- VST Host Control Commands
- Driver Interfaces and Properties
- Plugin Host Architecture Docs
- Driver NewDelete
- Miniport List Entries
- WaveRT Notification Lists
- CLAP Editor Lifecycle
- Hotkey Manager
- Engine Mixer Layout
- Engine Mixer Channels
- CLAP Editor Lifecycle
- VST Host Worker Docs
- Driver Interfaces and Properties
- VST Host Control Commands
- Virtual Output Clock Selection
- WaveRT Miniport Init
- Delay Line PDC
- VST3 Hosting Errors
- Console Recovery and Reload
- Engine Plugin Runtime
- Adapter Subdevice Install
- Workspace Crate Dependencies
- Binding Cue Types
- VST Host Control Commands
- Driver Interfaces and Properties
- COM Device Watcher Guards
- Driver and SHM ABI Docs
- WaveRT Header Declarations
- Frontend Entry HTML
- Driver Cable Slots
- SysVAD Stage 5 Reference

## God Nodes (most connected - your core abstractions)
1. `CMiniportWaveRTStream` - 88 edges
2. `CMiniportWaveRT` - 79 edges
3. `CAdapterCommon` - 59 edges
4. `Audio` - 51 edges
5. `Action` - 47 edges
6. `LiveError` - 45 edges
7. `locked()` - 40 edges
8. `Architecture Document` - 38 edges
9. `Vst3Plugin` - 37 edges
10. `offline()` - 36 edges

## Surprising Connections (you probably didn't know these)
- `Lock-Free Real-Time Audio Engine (astral-engine)` --semantically_similar_to--> `astral-engine Crate`  [INFERRED] [semantically similar]
  README.md → docs/architecture.md
- `AstralAudioVad Virtual Audio Driver` --semantically_similar_to--> `AstralAudioVad 8 Virtual Cables`  [INFERRED] [semantically similar]
  README.md → docs/architecture.md
- `SHM ABI v2` --semantically_similar_to--> `SHM ABI v2 Architecture`  [INFERRED] [semantically similar]
  README.md → docs/architecture.md
- `Per-App Source Routing and Automatic Cable Pooling` --semantically_similar_to--> `Per-App Source Routing`  [INFERRED] [semantically similar]
  README.md → docs/architecture.md
- `DefaultDeviceWatcher` --semantically_similar_to--> `DefaultDeviceWatcher Architecture`  [INFERRED] [semantically similar]
  README.md → docs/architecture.md

## Import Cycles
- 1-file cycle: `crates/astral-vst-host/src/insert.rs -> crates/astral-vst-host/src/insert.rs`
- 1-file cycle: `crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/lib.rs`
- 1-file cycle: `crates/astral-io/src/shm/v2.rs -> crates/astral-io/src/shm/v2.rs`
- 1-file cycle: `crates/astral-app/src/bindings.rs -> crates/astral-app/src/bindings.rs`
- 1-file cycle: `crates/astral-io/src/default_watch.rs -> crates/astral-io/src/default_watch.rs`
- 1-file cycle: `crates/astral-io/src/apps.rs -> crates/astral-io/src/apps.rs`
- 1-file cycle: `crates/astral-plugin-host/src/window.rs -> crates/astral-plugin-host/src/window.rs`
- 1-file cycle: `crates/astral-app/src/autostart.rs -> crates/astral-app/src/autostart.rs`
- 2-file cycle: `crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/module.rs -> crates/astral-plugin-host/src/vst3/mod.rs`
- 2-file cycle: `crates/astral-io/src/live.rs -> crates/astral-io/src/live/cables.rs -> crates/astral-io/src/live.rs`

## Hyperedges (group relationships)
- **AstralAudio Crate Boundary Layering** — agents_dependency_direction, agents_astral_app, agents_astral_engine, agents_astral_io, agents_astral_plugin_host [EXTRACTED 1.00]
- **Out-of-process VST3 isolation architecture** — crates_astral_vst_host_readme_astral_vst_host, crates_astral_vst_host_readme_control_plane, crates_astral_vst_host_readme_shm_v3, crates_astral_vst_host_readme_hybrid_waiting, crates_astral_vst_host_readme_bounded_timeout_dry_bypass, crates_astral_vst_host_readme_crash_detection_reload, crates_astral_vst_host_readme_sidechain_transport, crates_astral_vst_host_readme_standalone_editors [EXTRACTED 1.00]
- **Real-Time Audio Safety Constraint Set** — agents_real_time_audio_safety, agents_zero_heap_allocation_rule, agents_zero_lock_rule, agents_zero_syscall_io_panic_rule, agents_retired_object_off_thread_drop, agents_preallocated_f32_slices [EXTRACTED 1.00]
- **Zero-Warning Verification Gate** — agents_verification_loop, agents_cargo_fmt_check, agents_cargo_clippy_deny_warnings, agents_cargo_test_workspace [EXTRACTED 1.00]
- **Embedded WebView Frontend Pipeline** — crates_astral_app_ui_index_html_document, crates_astral_app_ui_index_main_tsx_entry [INFERRED 0.85]
- **Real-Time Audio Pipeline** — docs_architecture_realtime_safety_rules, docs_architecture_live_stream, docs_architecture_mixer_graph_plan, docs_architecture_stereo_resampler, docs_architecture_shm_abi_v2, docs_architecture_pdc, docs_architecture_sidechain_routing [EXTRACTED 1.00]
- **Virtual Cable and Monitoring Routing** — docs_architecture_astralaudiovad_cables, docs_architecture_shm_abi_v2, docs_architecture_capture_priming_asrc, docs_architecture_output_monitoring_split, docs_architecture_per_app_routing, docs_architecture_app_pool, docs_architecture_virtual_asio_bridge, docs_architecture_monitor_only_cues [INFERRED 0.85]
- **Plugin Hosting and VST3 Process Isolation** — docs_architecture_plugin_scanning, docs_architecture_vst3_hosting, docs_architecture_clap_hosting, docs_architecture_vst3_process_isolation, docs_architecture_crash_recovery, docs_architecture_native_plugin_editors, docs_architecture_sidechain_routing [INFERRED 0.85]

## Communities (173 total, 24 thin omitted)

### Community 0 - "App Audio Session Endpoints"
Cohesion: 0.05
Nodes (50): active_render_devices(), AppAudioError, CableEndpointNotFound, Com, InvalidCable, InvalidEndpoint, PolicyUnavailable, Unsupported (+42 more)

### Community 1 - "VST Host Audio Worker SHM"
Cohesion: 0.05
Nodes (34): attach_bounds_and_fault(), AudioClient, CAP, CreateEventW(), CreateFileMappingW(), Event, fifo_wrap(), GetLastError() (+26 more)

### Community 2 - "WaveRT Stream Processing"
Cohesion: 0.03
Nodes (46): CMiniportWaveRTStream, m_bCapture, m_bEoSReceived, m_bLastBufferRendered, m_bLfxEnabled, m_bUnregisterStream, m_CableIndex, m_captureGeneration (+38 more)

### Community 3 - "SHM ABI v2 Client"
Cohesion: 0.06
Nodes (23): Counter, Samples, ABI_VERSION, CableId, CAPTURE_ACTIVE, Client, ENABLED, MAPPING_SIZE (+15 more)

### Community 4 - "Engine Mixer Channel Strips"
Cohesion: 0.06
Nodes (25): ChannelId, ChannelStrip, Fader, Layout, Meter, MixerControl, NodeControl, NodeId (+17 more)

### Community 5 - "Plugin Module Inspection"
Cohesion: 0.09
Nodes (14): check(), Control, control(), inspect(), inspect_effects(), inspect_filtered(), Job, lifecycle_jobs_share_a_dedicated_thread() (+6 more)

### Community 6 - "Shared Memory Client Server"
Cohesion: 0.08
Nodes (19): AstralShm, .NAME, AstralShmClient, AstralShmServer, Layout, .NAME, mapping_error(), probe() (+11 more)

### Community 7 - "Audio Backend Device Enumeration"
Cohesion: 0.07
Nodes (33): asio_disabled_enumeration_and_default_watch_suppression(), asio_driver_normalization_sorts_dedups_and_drops_blanks(), asio_registry_enumeration_does_not_load_drivers_or_crash(), asio_supported(), AudioBackend, Asio, Wasapi, enumerate_asio_registry() (+25 more)

### Community 8 - "WaveRT Miniport Core"
Cohesion: 0.04
Nodes (26): CMiniportWaveRT, m_bGfxEnabled, m_CableIndex, m_DeviceFlags, m_DeviceFormatsAndModes, m_DeviceFormatsAndModesCount, m_DeviceFormatsAndModesIrql, m_DeviceFormatsAndModesLock (+18 more)

### Community 9 - "App Bindings and Scene Commands"
Cohesion: 0.14
Nodes (40): cancel_binding_learn(), change(), clear_all_bindings(), configure_midi(), copy_insert(), create_empty_scene(), delete_scene(), dispatch_binding_target() (+32 more)

### Community 10 - "Frontend Dependencies"
Cohesion: 0.05
Nodes (43): ChainDragContext, computeSide(), Drags(), DropContext, DropSide, Handle(), Indicator, SlotCopyContext (+35 more)

### Community 11 - "Plugin Instance Controller"
Cohesion: 0.08
Nodes (12): AUDIO, Controller, INPUT, Instance, MODE, open_editor_gain_reaches_next_block_and_survives_close(), OUTPUT, pro_q_editor_state_reaches_playback() (+4 more)

### Community 12 - "Tauri Mixer Commands and Tray"
Cohesion: 0.05
Nodes (16): ASIO_DOWNLOAD_URL, AUTOSAVE_DEBOUNCE, build_tray_menu(), cable_status(), DEFAULT_DEVICE_DEBOUNCE, get_state_snapshot(), list_app_audio_sessions(), list_bindings() (+8 more)

### Community 13 - "Virtual ASIO ABI Types"
Cohesion: 0.07
Nodes (40): ASE_INVALID_MODE, ASE_INVALID_PARAMETER, ASE_NO_CLOCK, ASE_NO_MEMORY, ASE_NOT_PRESENT, ASE_OK, ASE_SP_NOT_ADVANCING, ASE_SUCCESS (+32 more)

### Community 14 - "Cable Client Counters"
Cohesion: 0.08
Nodes (20): Binding, cable_status(), CableError, Capture, Driver, Full, Invalid, Rate (+12 more)

### Community 15 - "Virtual ASIO Endpoints"
Cohesion: 0.11
Nodes (13): BlockEvent, DawEndpoint, header_layout_and_validation(), HostEndpoint, local_buf(), Mapping, ShmError, InvalidHeader (+5 more)

### Community 16 - "Sample Hardware Registers"
Cohesion: 0.08
Nodes (15): CSimpleAudioSampleHW::bGetDevSpecific(), CSimpleAudioSampleHW::GetMixerMux(), CSimpleAudioSampleHW::iGetDevSpecific(), CSimpleAudioSampleHW::MixerReset(), CSimpleAudioSampleHW::uiGetDevSpecific(), CSimpleAudioSampleHW, CSimpleAudioSampleHW::CSimpleAudioSampleHW(), m_bDevSpecific (+7 more)

### Community 17 - "Shared Memory Layout Constants"
Cohesion: 0.06
Nodes (17): ABI_VERSION, CLIENT, telemetry!, ABI_VERSION, DEFAULT_SAMPLE_RATE, EVENT_NAME_GLOBAL, EVENT_NAME_LOCAL, Header (+9 more)

### Community 18 - "Virtual ASIO COM Registration"
Cohesion: 0.08
Nodes (22): CLSID_ASTRAL_VIRTUAL_ASIO, Guid, IID_ICLASS_FACTORY, IID_IUNKNOWN, ACTIVE_OBJECTS, ClassFactory, ClassFactoryVtbl, dll_path() (+14 more)

### Community 19 - "Virtual ASIO COM Driver Tests"
Cohesion: 0.10
Nodes (20): CHANNELS, build_buffer_infos(), CB_COUNT, ComDriver, ComGuard, daw_out_value(), dual_asio_message(), dual_buffer_switch() (+12 more)

### Community 20 - "Frontend Icons"
Cohesion: 0.12
Nodes (35): AudioLines, FolderOpen, GripVertical, Headphones, LayoutGrid, PanelLeft, Play, Plus (+27 more)

### Community 21 - "VST3 Parameter Edits"
Cohesion: 0.09
Nodes (6): Changes, Edits, EMPTY, Point, EnumValue, signed()

### Community 22 - "WaveRT Stream Buffers"
Cohesion: 0.13
Nodes (20): CMiniportWaveRTStream::AllocateAudioBuffer(), CMiniportWaveRTStream::AllocateBufferWithNotification(), CMiniportWaveRTStream::FreeAudioBuffer(), CMiniportWaveRTStream::FreeBufferWithNotification(), CMiniportWaveRTStream::GetClockRegister(), CMiniportWaveRTStream::GetHWLatency(), CMiniportWaveRTStream::GetOutputStreamPresentationPosition(), CMiniportWaveRTStream::GetPacketCount() (+12 more)

### Community 23 - "Mixer Actions and Engine Commands"
Cohesion: 0.14
Nodes (34): ChannelColor, DeleteBus, Fader, InputDevice, Mode, OutputDevice, Pan, Rename (+26 more)

### Community 24 - "Virtual ASIO Driver Interface"
Cohesion: 0.17
Nodes (31): AsioError, write_c_buf(), add_ref(), can_sample_rate(), control_panel(), dispose_buffers(), driver(), driver_handles_offline_host_gracefully() (+23 more)

### Community 25 - "Session Route Planning"
Cohesion: 0.15
Nodes (15): append_monitor_routes(), follow_monitor_keeps_independent_output_and_cables_active_when_monitor_off(), graph(), lookup(), map_monitor_output_ids(), monitor_mute_silences_shadow_output_without_muting_cable_bus(), node(), reorder_and_feedback() (+7 more)

### Community 26 - "Audio Session Route Control"
Cohesion: 0.09
Nodes (5): Audio, file_targets_and_slot_moves(), move_slot(), restore_session(), shadow_is_muted()

### Community 27 - "Engine Mixer Tests"
Cohesion: 0.16
Nodes (29): Group, chain(), channel_merge_aligns_capture_with_cumulative_upstream_latency(), channel_modes_apply_before_inserts(), compensation_clamps_at_ceiling(), fx_bypass_skips_chain_and_preserves_slot_bypass(), graph(), group_input_sums_with_sends_before_mode_and_fx() (+21 more)

### Community 28 - "Mixer Actions and Engine Commands"
Cohesion: 0.07
Nodes (31): Action, AddBus, AddInput, AddOutput, AppSource, AudioBackend, ChannelFxBypass, CueSettings (+23 more)

### Community 29 - "Engine Mixer Control"
Cohesion: 0.10
Nodes (28): pool(), capture(), LiveError, Asio, AsioDriverNotFound, AsioUnsupported, Buffer, Build (+20 more)

### Community 30 - "Live Timing Diagnostics"
Cohesion: 0.10
Nodes (18): best_config(), CaptureSlot, configuration(), FeedTarget, Group, Input, Frame, open_sink() (+10 more)

### Community 31 - "VST3 Parameter Edits"
Cohesion: 0.13
Nodes (7): Attributes, Message, Value, Binary, Float, Integer, Text

### Community 32 - "Frontend Icons"
Cohesion: 0.12
Nodes (32): Cable, Mic, Pin, Power, Route, useCableMonitor(), poll(), actWithError() (+24 more)

### Community 33 - "Frontend Model Actions"
Cohesion: 0.08
Nodes (32): LearnOverlay(), Action, AppBinding, AppSelection, AudioBackend, Binding, BindingCue, bindingListeners (+24 more)

### Community 34 - "Driver Adapter Lifecycle"
Cohesion: 0.07
Nodes (13): CAdapterCommon, CAdapterCommon::ConnectTopologies(), m_AdapterInstances, m_dwIdleRequests, m_pDeviceObject, m_PowerState, m_pPhysicalDeviceObject, m_pPortClsEtwHelper (+5 more)

### Community 35 - "Driver Common Definitions"
Cohesion: 0.07
Nodes (20): CONNECTIONTYPE, CONTOSO_SUPPORTEDPATTERNSVALUE, IAdapterCommon, PHYSICALCONNECTIONTABLE, _PHYSICALCONNECTIONTABLE, eType, ulTopology, ulWave (+12 more)

### Community 36 - "App Hotkey Bindings"
Cohesion: 0.06
Nodes (4): ALLOWED_MODS, BINDINGS_SCHEMA_VERSION, WM_RELOAD_HOTKEYS, WM_STOP_HOTKEYS

### Community 37 - "MicArray Topology"
Cohesion: 0.13
Nodes (12): CMicArrayMiniportTopology, CMicArrayMiniportTopology::DataRangeIntersection(), CMicArrayMiniportTopology::GetDescription(), CMicArrayMiniportTopology::Init(), m_DeviceType, CMicArrayMiniportTopology::NonDelegatingQueryInterface(), CreateMicArrayMiniportTopology(), FloatToFixedPoint16_16() (+4 more)

### Community 38 - "Sample Topology"
Cohesion: 0.10
Nodes (14): CMiniportTopologySimpleAudioSample, m_AdapterCommon, m_DeviceMaxChannels, m_FilterDescriptor, m_Hardware, m_PortEvents, CMiniportTopologySimpleAudioSample::AddEventToEventList(), CMiniportTopologySimpleAudioSample::CMiniportTopologySimpleAudioSample() (+6 more)

### Community 39 - "Glitch Test Harness"
Cohesion: 0.13
Nodes (19): AMP, clean_quantized_tones_survive_wrap(), device(), endpoints(), Frame, gaps_ignore_idle_polls_and_coalesced_ticks(), HZ, main() (+11 more)

### Community 40 - "Default Device Watcher COM"
Cohesion: 0.13
Nodes (22): add_ref(), classify_default_change(), CLSID_MMDEVICE_ENUMERATOR, filters_flow_and_role_to_console_render_and_capture(), guid(), guid_eq(), IID_IMMDEVICE_ENUMERATOR, IID_IMMNOTIFICATION_CLIENT (+14 more)

### Community 41 - "Plugin Chain Loading and Editors"
Cohesion: 0.09
Nodes (8): Editor, Clap, Sandbox, Vst3, instantiate(), Loaded, run(), OfflineSlot

### Community 42 - "Workspace Crate Docs"
Cohesion: 0.11
Nodes (15): arc-swap, astral-app, astral-engine, astral-io, astral-plugin-host, AstralAudio Agent Guidelines & Skills, cargo clippy --workspace --all-targets -- -D warnings, cargo fmt --check (+7 more)

### Community 43 - "Live Stream Input Output"
Cohesion: 0.13
Nodes (10): output_label(), InputSource, Default, Device, None, LiveStream, OutputSource, Default (+2 more)

### Community 44 - "Console Recovery and Reload"
Cohesion: 0.11
Nodes (10): acquire_single_instance(), Gain, list_devices(), main(), monitor(), run(), SingleInstanceGuard, smoke() (+2 more)

### Community 45 - "Console Recovery and Reload"
Cohesion: 0.15
Nodes (6): Counter, Key, Prepared, Processor, publication_keeps_neighbor_dsp_state(), Recovery

### Community 46 - "Architecture Documentation"
Cohesion: 0.21
Nodes (22): AppPool Automatic Cable Pooling, astral-app Crate, astral-engine Crate, astral-io Crate, astral-virtual-asio Crate, AstralAudioVad 8 Virtual Cables, CableRoutes Ownership Rules, Capture Priming and Occupancy-Based ASRC (+14 more)

### Community 47 - "App Pool Routing"
Cohesion: 0.17
Nodes (9): ActiveRoute, AppBinding, AppPool, EndpointRouter, journal_tracks_assign_swap_rollback_and_release(), MockRouter, reset_binding(), WindowsEndpointRouter (+1 more)

### Community 48 - "VST3 Sidechain Tests"
Cohesion: 0.10
Nodes (6): ALLOCATOR, Counter, mixer_to_vst3_does_not_allocate(), Probe, probe(), stereo_and_aux_blocks_do_not_allocate()

### Community 49 - "Channel and Chain Presets"
Cohesion: 0.11
Nodes (20): ChainPreset, CHANNEL_COLORS, ChannelPreset, deserialize(), RawChannelPreset, Role, Group, Input (+12 more)

### Community 50 - "SHM Active Probe"
Cohesion: 0.14
Nodes (14): main(), print_snapshot(), fill_tone(), main(), report(), tone_is_continuous_across_batches(), USAGE, main() (+6 more)

### Community 51 - "Engine Plugin Runtime"
Cohesion: 0.11
Nodes (4): AudioPlugin, FxSlot, SlotControls, Latent

### Community 52 - "VST Host IPC Client"
Cohesion: 0.13
Nodes (9): Client, ClientError, Closed, Exited, Frame, Io, Shutdown, Timeout (+1 more)

### Community 53 - "CLAP Audio Buffers"
Cohesion: 0.10
Nodes (8): classifies_audio_ports_for_stereo_and_aux(), classify_ports(), Main, MAX_EXTRA_CHANNELS, MAX_INPUT_CHANNELS, MAX_PORTS, PortSpec, spec()

### Community 54 - "Plugin Module Binary"
Cohesion: 0.13
Nodes (10): binary(), enter_bundle(), Exit, is_fx_subcategory(), Loaded, Module, normalize_path(), string() (+2 more)

### Community 55 - "Console Session and Channel Settings"
Cohesion: 0.10
Nodes (14): BLOCK, ChainSettings, channel_input_source(), channel_mode(), channel_output_source(), ChannelSettings, default_device_rebind_checks_active_default_sources(), default_device_rebind_needed() (+6 more)

### Community 56 - "Driver COM Pointers"
Cohesion: 0.08
Nodes (14): Port, bleed, capture, client, device, frames, hits, oldLevel (+6 more)

### Community 57 - "WaveRT Capture Packets"
Cohesion: 0.09
Nodes (23): CapturePacket, counter, firstSignal, startQpc, unpublished, CaptureStats, busyReads, busyTimers (+15 more)

### Community 58 - "Shared Memory v2 Client"
Cohesion: 0.13
Nodes (9): enable(), load(), main(), route(), run(), store(), View, pool (+1 more)

### Community 59 - "VST Host RPC Requests"
Cohesion: 0.08
Nodes (25): Param, Payload, Ack, Editor, Info, Params, Pong, State (+17 more)

### Community 60 - "Driver Endpoint Minipairs"
Cohesion: 0.08
Nodes (21): _ENDPOINT_MINIPAIR, CableIndex, DeviceFlags, DeviceMaxChannels, DeviceType, PhysicalConnectionCount, PhysicalConnections, PinDeviceFormatsAndModes (+13 more)

### Community 61 - "WaveRT Miniport Pins"
Cohesion: 0.19
Nodes (9): CMiniportWaveRT::DataRangeIntersection(), CMiniportWaveRT::GetDescription(), CMiniportWaveRT::GetDeviceDescription(), CMiniportWaveRT::GetModes(), CMiniportWaveRT::NewStream(), CMiniportWaveRT::NonDelegatingQueryInterface(), CreateMiniportWaveRTSimpleAudioSample(), PropertyHandler_GenericPin() (+1 more)

### Community 62 - "Console Scene Commands"
Cohesion: 0.12
Nodes (5): compute_latency(), LatencyInfo, Console, latency_calculation_and_zero_rate_fallback(), service()

### Community 63 - "Cable Scene Tests"
Cohesion: 0.14
Nodes (9): isolated_scene(), live_three_cables(), loaded(), endpoints(), main(), Meter, mixer(), Result (+1 more)

### Community 64 - "Frontend Scene Store Tests"
Cohesion: 0.21
Nodes (23): ScenesPanel(), act(), connect(), copyInsert(), createEmptyScene(), deleteScene(), duplicateFxChain(), duplicateInsert() (+15 more)

### Community 65 - "Engine FX Chain Swap"
Cohesion: 0.18
Nodes (6): AudioChain, Chain, ChainControl, ChainPublisher, Handoff, Handoff<T>

### Community 66 - "VST Host Control Commands"
Cohesion: 0.15
Nodes (13): decode(), editor_and_crash_notifications_are_independent(), handle(), invalid_controller_cannot_replace_last_good_state(), LIMIT, Monitor, serialized_health_tracks_retry_and_replacement(), State (+5 more)

### Community 67 - "Speaker Topology Filter"
Cohesion: 0.10
Nodes (5): PropertyHandler_SpeakerTopoFilter(), PropertyHandler_SpeakerTopology(), CMiniportTopology, m_DeviceType, PCMiniportTopology

### Community 68 - "Window DPI Chrome"
Cohesion: 0.11
Nodes (6): client_correction_preserves_measured_chrome(), corrected_outer(), procedure(), resize(), STYLE, Window

### Community 69 - "ASIO Output and Watch"
Cohesion: 0.19
Nodes (8): AsioOutput, AsioWatch, build_input_any(), build_output_any(), clamp_buffer(), start(), OutputDriver, Stream

### Community 70 - "CLAP Editor Hosting"
Cohesion: 0.13
Nodes (13): ClapEditor, ClapError, Config, Disconnected, Editor, Io, Layout, Missing (+5 more)

### Community 71 - "Plugin Host Loader"
Cohesion: 0.12
Nodes (8): ClapLoader, Parameter, PluginFormat, Clap, Vst3, PluginInfo, PluginLoader, Vst3Loader

### Community 72 - "Documentation Overview Concepts"
Cohesion: 0.16
Nodes (13): Driver Audio Bridge (SHM v2 Section, Ownership & Crash Recovery), AstralAudio, AstralAudioVad Virtual Audio Driver, astral-app CLI Modes, DefaultDeviceWatcher, AstralAudio README, GPL-3.0-or-later License, Legacy VST3 Scanner Filtering (+5 more)

### Community 73 - "Frontend Context Menu"
Cohesion: 0.16
Nodes (19): bindingMenuItems(), closeMenu(), ColorSwatch, ContextMenu(), controlMenuProps(), emit(), hasOpenMenu(), isEditableTarget() (+11 more)

### Community 74 - "VST Host Audio Controller"
Cohesion: 0.23
Nodes (3): Audio, Editor, Slot

### Community 75 - "VST Host Protocol Codec"
Cohesion: 0.17
Nodes (12): exchange(), buffer(), encode(), FrameError, Io, Json, TooLarge, MAX_FRAME (+4 more)

### Community 76 - "VST Host Worker Main"
Cohesion: 0.18
Nodes (10): control(), error(), main(), malformed_command_does_not_desynchronize_pipe(), plugin_error(), serve(), Session, Response (+2 more)

### Community 77 - "Adapter Subdevice Install"
Cohesion: 0.17
Nodes (13): CAdapterCommon::CacheSubdevice(), CAdapterCommon::CreateAudioInterfaceWithProperties(), CAdapterCommon::DisconnectTopologies(), CAdapterCommon::Init(), CAdapterCommon::InstallSubdevice(), CAdapterCommon::MigrateDeviceInterfaceTemplateParameters(), CAdapterCommon::PowerChangeState(), CAdapterCommon::QueryPowerChangeState() (+5 more)

### Community 78 - "App Pool Assignment Tests"
Cohesion: 0.32
Nodes (16): app(), AppSelection, assign_to(), corrupt_journal_is_discarded_without_resets(), falls_back_to_duplex_cable_when_all_others_busy(), hot_swap_recovers_stale_pid_via_exe_path_and_resets_multi_process_app(), hot_swap_reuses_cable_and_resets_previous_app(), journal_path() (+8 more)

### Community 79 - "App Autostart Registry"
Cohesion: 0.12
Nodes (6): is_enabled(), RUN_KEY, set_enabled(), startup_command(), VALUE_NAME, wide()

### Community 80 - "Mixer Actions and Engine Commands"
Cohesion: 0.19
Nodes (15): write_atomic(), Remove, AppState, clap_sidechain_routing_persists_and_rejects_cycles(), cue_settings_and_binding_cue_backwards_compat(), deleting_sidechain_source_clears_dependents(), Slot, legacy_state_and_session_default_to_no_sidechain() (+7 more)

### Community 81 - "COM Device Watcher Guards"
Cohesion: 0.18
Nodes (11): check(), ComGuard, Enumerator, NotificationClient, start(), watcher_registers_and_unregisters_cleanly(), WatchError, Com (+3 more)

### Community 82 - "CLAP Plugin Hosting"
Cohesion: 0.15
Nodes (3): ClapPlugin, Prepare, Retire

### Community 83 - "Editor Mirror Messages"
Cohesion: 0.21
Nodes (8): Block, CAPACITY, editor_drains_stereo_and_discards_old_monitor_audio(), Feed, FRAMES, pump(), Session, Tap

### Community 84 - "Driver Cable Slots"
Cohesion: 0.22
Nodes (12): acquire(), connected(), decode(), encode(), endpoint(), increment(), ProcessLifetime(), publish() (+4 more)

### Community 85 - "Driver Adapter Device"
Cohesion: 0.23
Nodes (12): AstralStop(), AddDevice(), DriverEntry(), DriverUnload(), fnPcDriverUnload, InstallAllCaptureFilters(), InstallAllRenderFilters(), InstallEndpointCaptureFilters() (+4 more)

### Community 86 - "Chain Sidechain Processing"
Cohesion: 0.20
Nodes (13): ChainError, Incompatible, InvalidBlock, InvalidConfig, Shared, Affine, backpressure_preserves_retired_chains(), bypass_is_live() (+5 more)

### Community 87 - "Built-In Audio Cue Synthesis"
Cohesion: 0.14
Nodes (16): append_tone(), built_in_cues_are_finite_bounded_and_expected_duration(), CUE_SAMPLE_RATE, decode_sample(), DEFAULT_CUE_VOLUME_DB, envelope(), KSDATAFORMAT_SUBTYPE_IEEE_FLOAT, KSDATAFORMAT_SUBTYPE_PCM (+8 more)

### Community 88 - "Audio Clock Thread"
Cohesion: 0.16
Nodes (3): ClockThread, StopSignal, WinClockSleeper

### Community 89 - "Preset Slot Plugin Resolution"
Cohesion: 0.16
Nodes (11): PresetSlot, Resolution, Found, MissingPlugin, resolution_priority(), default_paths(), index(), inspect() (+3 more)

### Community 90 - "VST Host Control Commands"
Cohesion: 0.15
Nodes (4): Command, Control, Handle, Reload

### Community 91 - "Usage and Troubleshooting Docs"
Cohesion: 0.18
Nodes (18): App Does Not Switch Output Immediately After Source Selection, All 8 Virtual Cables In Use or Cable Conflicts, Windows Default Device Change Rebind, Mix Mic and App into a Virtual Mic, Usage and Troubleshooting Document, Audio Dropouts, XRuns, or Missing Devices, Plugin Editor Blocks Other Actions, Everyday Mixer Shortcuts and Controls (+10 more)

### Community 92 - "Topology Miniport"
Cohesion: 0.21
Nodes (8): CMiniportTopology::DataRangeIntersection(), CMiniportTopology::GetDescription(), CMiniportTopology::Init(), CMiniportTopology::NonDelegatingQueryInterface(), CMiniportTopology::PropertyHandlerJackDescription(), CMiniportTopology::PropertyHandlerJackDescription2(), CreateMiniportTopologySimpleAudioSample(), PropertyHandler_Topology()

### Community 93 - "CLAP Plugin Scanner"
Cohesion: 0.18
Nodes (7): discover(), discovers_nested_files_and_treats_bundles_as_leaves(), filters_clap_audio_effect_features(), inspect_effects(), is_audio_effect(), open(), open_filtered()

### Community 94 - "CLAP Plugin Instance Lifecycle"
Cohesion: 0.18
Nodes (12): activate(), Activation, Load, Command, Close, ControlJob, Exclusive, initialize() (+4 more)

### Community 95 - "VST3 Hosting Errors"
Cohesion: 0.21
Nodes (3): capture(), restore(), Stream

### Community 96 - "Configuration and Persistence Docs"
Cohesion: 0.27
Nodes (15): active_app_routes.json, app_state.json, Startup Run Registry Entry, BindingCue, BindingTarget, bindings.json, ChainPreset and PresetSlot Schema, AstralAudio Config Directory (+7 more)

### Community 98 - "Bindings Store Persistence"
Cohesion: 0.17
Nodes (9): Binding, bindings_json_round_trip_replace_remove_and_fallback(), BindingsStore, ChannelMute, LoadScene, BindingTrigger, Hotkey, Midi (+1 more)

### Community 99 - "Cue WAV Codec"
Cohesion: 0.17
Nodes (14): CueError, FileTooLarge, InvalidWav, Io, QueueFull, Rate, TooLong, UnsupportedRate (+6 more)

### Community 100 - "Session Preset Persistence"
Cohesion: 0.27
Nodes (10): atomic_preset_saves(), mixed_chain_round_trip(), PresetError, Invalid, Io, Json, Version, SessionPreset (+2 more)

### Community 101 - "VST3 Editor Resize"
Cohesion: 0.23
Nodes (3): Frame, resize(), run()

### Community 102 - "VST Host Control Commands"
Cohesion: 0.30
Nodes (5): Client, Worker, exchange(), Result, supervise()

### Community 103 - "Topology Property Handler"
Cohesion: 0.38
Nodes (12): CMiniportTopologySimpleAudioSample::PropertyHandlerGeneric(), GetWaveFormatEx(), PropertyHandler_BasicSupport(), PropertyHandler_BasicSupportMute(), PropertyHandler_BasicSupportPeakMeter2(), PropertyHandler_BasicSupportVolume(), PropertyHandler_CpuResources(), PropertyHandler_Mute() (+4 more)

### Community 104 - "Adapter Common Cleanup"
Cohesion: 0.15
Nodes (6): CAdapterCommon::Cleanup(), CAdapterCommon::EmptySubdeviceCache(), CAdapterCommon::QueryDeviceCapabilities(), CopyRegistryKey(), CopyRegistryValues(), MINIPAIR_UNKNOWN

### Community 105 - "Cue Playback Engine"
Cohesion: 0.24
Nodes (5): cue_player_mixes_once_and_stops_at_end(), CueControl, CuePlayer, db_to_linear(), pair()

### Community 106 - "Build and Verification Docs"
Cohesion: 0.21
Nodes (14): astral-vst-host tests, Crash-Recovery Test Example, Build and Install Document, AstralAudioVad Driver Package Build, Ignored Live and Plugin Tests, Install, Update, and Uninstall Driver, Legacy ABI v1 Probe Examples, Desktop App and Rust Workspace Prerequisites (+6 more)

### Community 107 - "Driver Format Tables"
Cohesion: 0.14
Nodes (6): CableNames, captureTopo, captureWave, renderTopo, renderWave, InitializeCableEndpoints()

### Community 108 - "Live Timing Diagnostics"
Cohesion: 0.25
Nodes (6): calibrate(), counter(), Diagnostics, DurationUs, Stats, Timing

### Community 109 - "Virtual ASIO Driver State"
Cohesion: 0.19
Nodes (4): ActiveBuffer, bump_objects(), DriverState, VirtualAsioDriver

### Community 110 - "Binding Target Migration"
Cohesion: 0.19
Nodes (11): BindingTarget, ChannelFader, ChannelFxBypass, ChannelPan, ChannelSolo, InsertBypass, InsertWet, SendLevel (+3 more)

### Community 111 - "MIDI CC Mappings"
Cohesion: 0.19
Nodes (12): format_midi_label(), midi_cc_to_fader(), midi_cc_to_pan(), midi_cc_to_unit(), midi_cc_to_wet(), midi_in_proc(), midi_is_toggle_on(), midi_mapping_curves_parse_and_thresholds() (+4 more)

### Community 112 - "Frontend Cable Routing"
Cohesion: 0.22
Nodes (5): CableStatus, assigned(), astralCable(), cableSlots(), xrunSummary()

### Community 113 - "Resampling Delay Lines"
Cohesion: 0.36
Nodes (6): cubic(), fill_steers_consumption_smoothly(), InvalidRate, one_second_in_common_rate_pairs(), set_rates_clears_history_and_drift_state(), StereoResampler

### Community 114 - "Default Change Debouncer"
Cohesion: 0.24
Nodes (4): debouncer_merges_bursts_and_fires_once_after_window(), DefaultChange, .NONE, DefaultChangeDebouncer

### Community 115 - "Plugin Host Documentation"
Cohesion: 0.33
Nodes (12): CLAP Adapter, VST3 Control Thread, CLAP and VST3 Hosting README, Plugin Host Known Limitations, Native Win32 Plugin Editors, Offline Plugin Test, CLAP and VST3 Hosting, PluginInfo (+4 more)

### Community 116 - "CLAP Audio Buffers"
Cohesion: 0.26
Nodes (8): AuxBuffers, AuxInput, Buffers, build_audio_buffers(), constant_mask_for(), InputPortLayout, insufficient_scratch_skips_native_call(), stereo_and_aux_buffers_isolate_main_and_silence_unrouted()

### Community 117 - "VST Host Worker Tests"
Cohesion: 0.24
Nodes (10): BIN, control_session(), crash_and_reload(), early_exit_is_reported(), LIMIT, load(), pro_q_state(), sandbox_load_errors() (+2 more)

### Community 119 - "MIDI Manager Callbacks"
Cohesion: 0.18
Nodes (9): list_midi_inputs(), midi_trigger_matches(), MidiCallback, MidiCallbackCtx, MidiEvent, MidiManager, OpenMidi, utf16_cstr() (+1 more)

### Community 120 - "Routing Matrix UI"
Cohesion: 0.30
Nodes (11): gainDb(), roleBadge(), RoutingMatrix(), shortDb(), trimGain(), wouldCreateCycle(), adjust(), control() (+3 more)

### Community 121 - "Engine FX Chain Swap"
Cohesion: 0.30
Nodes (7): Node, inherit_sends(), mix(), Plan, SendOp, Sidechain, Step

### Community 123 - "Driver Interfaces and Properties"
Cohesion: 0.17
Nodes (9): DECLARE_INTERFACE_(), ENDPOINT_MINIPAIR, PENDPOINT_MINIPAIR, PFNCREATEMINIPORT, PIN_DEVICE_FORMATS_AND_MODES, PMODE_AND_DEFAULT_FORMAT, PPIN_DEVICE_FORMATS_AND_MODES, PSIMPLEAUDIOSAMPLE_DEVPROPERTY (+1 more)

### Community 124 - "Plugin Audio Bus Buffers"
Cohesion: 0.24
Nodes (3): AuxBuffers, Buffers, reuses_stereo_buses_and_resets_silence_flags()

### Community 125 - "App and UI Documentation"
Cohesion: 0.29
Nodes (11): Optional ASIO Backend (astral-app), astral-app README, Headless Glitch Test, In-Process vs Sandboxed Plugin Editors, Keybind Audio Cues Commands, live_three_cables Live Isolation Test, AstralAudio for Windows Mixer UI, v1 Session Model (+3 more)

### Community 126 - "Cue Definitions and Cache"
Cohesion: 0.22
Nodes (7): BuiltInCue, .ALL, MuteOff, MuteOn, Toggle, CueCache, CueClip

### Community 128 - "Driver Solution Layout"
Cohesion: 0.22
Nodes (5): package, Filters, Inc, Main, Utilities

### Community 129 - "Adapter Subdevice Cache"
Cohesion: 0.22
Nodes (4): CAdapterCommon::GetCachedSubdevice(), CAdapterCommon::GetFilters(), CAdapterCommon::InstallEndpointFilters(), CAdapterCommon::RemoveEndpointFilters()

### Community 130 - "App Scene Files"
Cohesion: 0.33
Nodes (8): delete_scene(), existing_scene_path(), is_reserved_windows_name(), MAX_SCENE_NAME_LEN, sanitize_blocks_traversal_strips_invalid_and_rejects_empty(), sanitize_scene_name(), save_scene(), scene_path()

### Community 131 - "Frontend TypeScript Config"
Cohesion: 0.20
Nodes (9): compilerOptions, jsx, module, moduleResolution, skipLibCheck, strict, target, types (+1 more)

### Community 134 - "Driver Interfaces and Properties"
Cohesion: 0.20
Nodes (5): _SIMPLEAUDIOSAMPLE_DEVPROPERTY, Buffer, BufferSize, PropertyKey, Type

### Community 135 - "Plugin Host Architecture Docs"
Cohesion: 0.44
Nodes (9): astral-plugin-host Crate, astral-vst-host Crate, CLAP Hosting, VST3 Crash Detection and Reload Recovery, Native Plugin Editor Lifecycle, Plugin Scanning and Discovery, Sidechain Routing, VST3 Hosting (+1 more)

### Community 137 - "Miniport List Entries"
Cohesion: 0.20
Nodes (6): _MINIPAIR_UNKNOWN, ListEntry, MiniportInterface, Name, PortInterface, PowerInterface

### Community 138 - "WaveRT Notification Lists"
Cohesion: 0.20
Nodes (7): CMiniportWaveRT, NotificationListEntry, _NotificationListEntry, ListEntry, NotificationEvent, PCMiniportWaveRT, PCMiniportWaveRTStream

### Community 139 - "CLAP Editor Lifecycle"
Cohesion: 0.33
Nodes (3): flush_inactive(), Requests, run()

### Community 140 - "Hotkey Manager"
Cohesion: 0.22
Nodes (4): HotkeyCallback, HotkeyManager, HotkeySpec, HotkeyState

### Community 141 - "Engine Mixer Layout"
Cohesion: 0.28
Nodes (3): BusId, Output, MixerGraph

### Community 142 - "Engine Mixer Channels"
Cohesion: 0.25
Nodes (5): ChannelMode, Left, Mono, Right, Stereo

### Community 144 - "VST Host Worker Docs"
Cohesion: 0.36
Nodes (8): astral-vst-host worker crate, Bounded timeout and dry bypass, Named Pipe JSON control plane, Crash/hang detection, state caching and reload, astral-vst-host deployment alongside astral-app.exe, Worker-internal SHM v3 transport, kAux sidechain transport, Standalone editor windows

### Community 145 - "Driver Interfaces and Properties"
Cohesion: 0.22
Nodes (8): MODE_AND_DEFAULT_FORMAT, _PIN_DEVICE_FORMATS_AND_MODES, ModeAndDefaultFormat, ModeAndDefaultFormatCount, PinType, WaveFormats, WaveFormatsCount, PINTYPE

### Community 146 - "VST Host Control Commands"
Cohesion: 0.25
Nodes (6): Error, Closed, Io, Protocol, Spawn, State

### Community 147 - "Virtual Output Clock Selection"
Cohesion: 0.29
Nodes (8): ClockChoice, Bound, Default, Timer, VirtualDevice, Timer, select_clock(), select_clock_falls_back_to_timer_without_48k_endpoint()

### Community 151 - "VST3 Hosting Errors"
Cohesion: 0.29
Nodes (7): Vst3Error, Config, Disconnected, Io, Layout, Library, Missing

### Community 154 - "Adapter Subdevice Install"
Cohesion: 0.33
Nodes (3): PADAPTERCOMMON, CAdapterCommon::NonDelegatingQueryInterface(), CAdapterCommon::WriteEtwEvent()

### Community 155 - "Workspace Crate Dependencies"
Cohesion: 0.60
Nodes (6): astral-app, astral-engine, astral-io, astral-plugin-host, astral-virtual-asio, astral-vst-host

### Community 156 - "Binding Cue Types"
Cohesion: 0.40
Nodes (3): BindingCue, BuiltIn, Custom

### Community 157 - "VST Host Control Commands"
Cohesion: 0.40
Nodes (4): Health, Crashed, Ok, Reloading

### Community 159 - "Driver Interfaces and Properties"
Cohesion: 0.40
Nodes (3): _MODE_AND_DEFAULT_FORMAT, DefaultFormat, Mode

### Community 161 - "Driver and SHM ABI Docs"
Cohesion: 0.50
Nodes (4): AstralAudioVad Kernel Driver, Driver Package Build (build.ps1 / MSBuild + InfVerif), Known Driver-Side WaveRT Packet Skipping, Driver Test Signing and Certificate Trust

### Community 162 - "WaveRT Header Declarations"
Cohesion: 0.50
Nodes (3): CMiniportWaveRTStream, PCMiniportWaveRT, PCMiniportWaveRTStream

### Community 164 - "Frontend Entry HTML"
Cohesion: 1.00
Nodes (3): Mixer HTML Entry Document, main.tsx Module Script Entry, Root Div Mount Point (#root)

## Knowledge Gaps
- **372 isolated node(s):** `Busy`, `Failed`, `Processed`, `Closed`, `Io` (+367 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1168 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **24 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `_MODE_AND_DEFAULT_FORMAT` connect `Driver Interfaces and Properties` to `Driver Interfaces and Properties`?**
  _High betweenness centrality (0.149) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `CMiniportWaveRT` (e.g. with `CreateMiniportWaveRTSimpleAudioSample()` and `PropertyHandler_GenericPin()`) actually correct?**
  _`CMiniportWaveRT` has 4 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Busy`, `Failed`, `Processed` to the rest of the system?**
  _372 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `App Audio Session Endpoints` be split into smaller, more focused modules?**
  _Cohesion score 0.052659716653301256 - nodes in this community are weakly interconnected._
- **Why does `PADAPTERCOMMON` connect `Adapter Subdevice Install` to `WaveRT Miniport Core`, `Driver Interfaces and Properties`, `Adapter Subdevice Install`, `Sample Topology`?**
  _High betweenness centrality (0.028) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `Audio` (e.g. with `Fader` and `Console`) actually correct?**
  _`Audio` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `VST Host Audio Worker SHM` be split into smaller, more focused modules?**
  _Cohesion score 0.05277777777777778 - nodes in this community are weakly interconnected._