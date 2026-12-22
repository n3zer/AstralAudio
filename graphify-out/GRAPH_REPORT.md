# Graph Report - AstralAudio  (2026-12-22)

## Corpus Check
- 26 files · ~134,842 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 3348 nodes · 7185 edges · 162 communities (142 shown, 20 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 400 edges (avg confidence: 0.78)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- VST Host Audio Worker SHM
- VST Host Control Commands
- WaveRT Stream Processing
- Console Recovery and Reload
- Plugin Module Inspection
- Frontend Icons
- WaveRT Miniport Core
- App Bindings and Scene Commands
- Mixer Actions and Engine Commands
- Cable Client Counters
- Tauri Mixer Commands and Tray
- Audio Session Route Control
- Frontend Icons
- Engine Mixer Layout
- Sample Hardware Registers
- Default Device Watcher COM
- WaveRT Stream Buffers
- VST3 Parameter Edits
- Engine Plugin Runtime
- App Hotkey Bindings
- Frontend Model Actions
- Engine Mixer Channels
- Engine Mixer Tests
- Plugin Instance Controller
- WASAPI Audio Sessions
- Frontend Dependencies
- Mixer Actions and Engine Commands
- Audio Backend Device Enumeration
- Driver Adapter Lifecycle
- Driver Common Definitions
- Shared Memory Client
- MicArray Topology
- Sample Topology
- Glitch Test Harness
- Console Session and Channel Settings
- Live Stream Input Output
- App Pool Routing
- VST Host IPC Client
- Engine Mixer Control
- IO Shared Memory ABI
- Plugin Module Binary
- VST3 Sidechain Tests
- Channel and Chain Presets
- VST3 Hosting Errors
- Driver COM Pointers
- WaveRT Capture Packets
- Shared Memory v2 Client
- COM Device Watcher Guards
- VST3 Instance Host
- Driver Endpoint Minipairs
- WaveRT Miniport Pins
- Console Scene Commands
- Window DPI Chrome
- Engine FX Chain Swap
- CLAP Audio Buffers
- CLAP Plugin Scanner
- Live Timing Diagnostics
- Speaker Topology Filter
- SHM Active Probe
- IO Shared Memory ABI
- Chain Sidechain Processing
- Render Device Checks
- Cable Client Counters
- ASIO Output and Watch
- SHM Mapping Errors and Tests
- CLAP Plugin Hosting
- Plugin Host Loader
- VST3 Parameter Edits
- VST Host Audio Controller
- App Autostart Registry
- VST Host Worker Main
- Adapter Subdevice Install
- Render Device Checks
- CLAP Editor Hosting
- Editor Mirror Messages
- Driver Cable Slots
- Driver Adapter Device
- CLAP Editor Lifecycle
- Cable Scene Tests
- Resampling Delay Lines
- App and Plugin Documentation
- VST Host Protocol Codec
- Topology Miniport
- Workspace Crates and Rules
- Plugin Chain Editors
- App Pool Assignment Tests
- Testing and Driver Verification Docs
- Bindings Store Persistence
- Frontend Drag Context
- Session Preset Persistence
- VST3 Editor Resize
- Topology Property Handler
- Adapter Common Cleanup
- Frontend Context Menu
- Frontend Cable Routing
- VST3 Parameter Edits
- VST Host RPC Requests
- Driver Format Tables
- Workspace Crate Docs
- Live Timing Diagnostics
- Audio Clock Thread
- CLAP Plugin Instance Lifecycle
- Plugin Chain Insert Control
- Engine FX Chain Swap
- Default Change Debouncer
- VST Host Worker Tests
- Driver and SHM ABI Docs
- Binding Target Migration
- MIDI CC Mappings
- Monitor Output Routing
- WASAPI ASIO Backend Switch
- Driver Interfaces and Properties
- Host Extension Callbacks
- Config and Persistence Docs
- Driver Solution Layout
- Adapter Subdevice Cache
- Plugin Audio Bus Buffers
- MIDI Manager Callbacks
- Cable Scene Tests
- App Scene Files
- Frontend TypeScript Config
- Preset Slot Plugin Resolution
- App Settings Persistence
- VST Host Protocol Codec
- Driver Interfaces and Properties
- Driver NewDelete
- Miniport List Entries
- WaveRT Notification Lists
- Workspace Crate Docs
- Mixer Control Node Values
- Routing Matrix UI
- Virtual Output Clock Selection
- Live Timing Diagnostics
- VST Host Worker Docs
- Driver Interfaces and Properties
- Hotkey Manager
- HString Ownership
- Shared Memory Layout
- Per-App Routing Docs
- WaveRT Miniport Init
- Delay Line PDC
- Documentation Concepts
- Schema and Scene Documentation
- Adapter Subdevice Install
- Engine Plugin Runtime
- Documentation Concepts
- Driver Interfaces and Properties
- Workspace Crate Dependencies
- Drag Targets
- WaveRT Header Declarations
- Frontend Entry HTML
- Driver Cable Slots
- SysVAD Stage 5 Reference

## God Nodes (most connected - your core abstractions)
1. `CMiniportWaveRTStream` - 88 edges
2. `CMiniportWaveRT` - 79 edges
3. `CAdapterCommon` - 59 edges
4. `Audio` - 45 edges
5. `Action` - 45 edges
6. `LiveError` - 44 edges
7. `Vst3Plugin` - 38 edges
8. `locked()` - 38 edges
9. `Console` - 34 edges
10. `offline()` - 33 edges

## Surprising Connections (you probably didn't know these)
- `Effect-Only Scanner Filtering & Settings` --conceptually_related_to--> `VST3 hosting (control thread, module cache, kAux, PDC)`  [INFERRED]
  crates/astral-plugin-host/README.md → docs/architecture.md
- `Driver Audio Bridge (SHM v2 Section, Ownership & Crash Recovery)` --semantically_similar_to--> `SHM ABI v2`  [INFERRED] [semantically similar]
  driver/sysvad/README.md → README.md
- `Driver Test Signing and Certificate Trust` --semantically_similar_to--> `Driver fails to load / Test signing is inactive / 0x800b0109`  [INFERRED] [semantically similar]
  driver/sysvad/README.md → docs/usage-and-troubleshooting.md
- `Optional ASIO backend toggle and commands` --conceptually_related_to--> `Optional switchable WASAPI/ASIO backend`  [INFERRED]
  crates/astral-app/README.md → README.md
- `AstralAudio for Windows (astral-app)` --conceptually_related_to--> `astral-app`  [INFERRED]
  crates/astral-app/README.md → AGENTS.md

## Import Cycles
- 1-file cycle: `crates/astral-io/src/live/cables.rs -> crates/astral-io/src/live/cables.rs`
- 1-file cycle: `crates/astral-io/src/shm/v2.rs -> crates/astral-io/src/shm/v2.rs`
- 1-file cycle: `crates/astral-io/src/apps.rs -> crates/astral-io/src/apps.rs`
- 1-file cycle: `crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/lib.rs`
- 1-file cycle: `crates/astral-app/src/bindings.rs -> crates/astral-app/src/bindings.rs`
- 1-file cycle: `crates/astral-io/src/default_watch.rs -> crates/astral-io/src/default_watch.rs`
- 1-file cycle: `crates/astral-vst-host/src/insert.rs -> crates/astral-vst-host/src/insert.rs`
- 1-file cycle: `crates/astral-plugin-host/src/window.rs -> crates/astral-plugin-host/src/window.rs`
- 1-file cycle: `crates/astral-app/src/autostart.rs -> crates/astral-app/src/autostart.rs`
- 2-file cycle: `crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/module.rs -> crates/astral-plugin-host/src/vst3/mod.rs`

## Hyperedges (group relationships)
- **AstralAudio Crate Boundary Layering** — agents_dependency_direction, agents_astral_app, agents_astral_engine, agents_astral_io, agents_astral_plugin_host [EXTRACTED 1.00]
- **Atomic Persistent Configuration and Session Files** — docs_configuration_write_atomic, docs_configuration_app_state_json, docs_configuration_settings_json, docs_configuration_last_session_json, docs_configuration_scenes_dir, docs_configuration_bindings_json, docs_configuration_active_app_routes_json [EXTRACTED 1.00]
- **Real-Time Audio Safety Constraint Set** — agents_real_time_audio_safety, agents_zero_heap_allocation_rule, agents_zero_lock_rule, agents_zero_syscall_io_panic_rule, agents_retired_object_off_thread_drop, agents_preallocated_f32_slices [EXTRACTED 1.00]
- **Zero-Warning Verification Gate** — agents_verification_loop, agents_cargo_fmt_check, agents_cargo_clippy_deny_warnings, agents_cargo_test_workspace [EXTRACTED 1.00]
- **Embedded WebView Frontend Pipeline** — crates_astral_app_ui_index_html_document, crates_astral_app_ui_index_main_tsx_entry [INFERRED 0.85]
- **Out-of-process VST3 isolation architecture** — crates_astral_vst_host_readme_astral_vst_host, crates_astral_vst_host_readme_control_plane, crates_astral_vst_host_readme_shm_v3, crates_astral_vst_host_readme_hybrid_waiting, crates_astral_vst_host_readme_bounded_timeout_dry_bypass, crates_astral_vst_host_readme_crash_detection_reload, crates_astral_vst_host_readme_sidechain_transport, crates_astral_vst_host_readme_standalone_editors [EXTRACTED 1.00]
- **Output monitoring split across architecture and usage docs** — readme_output_monitoring_split, docs_architecture_output_monitoring_split, docs_usage_and_troubleshooting_virtual_mic_streaming, docs_usage_and_troubleshooting_independent_headphones [INFERRED 0.85]
- **ASIO backend and default-device rebind behavior** — readme_asio_backend, docs_architecture_asio_backend, docs_architecture_default_device_watcher, docs_usage_and_troubleshooting_asio_switch, docs_usage_and_troubleshooting_default_device_rebind [INFERRED 0.85]

## Communities (162 total, 20 thin omitted)

### Community 0 - "VST Host Audio Worker SHM"
Cohesion: 0.05
Nodes (34): attach_bounds_and_fault(), AudioClient, CAP, CreateEventW(), CreateFileMappingW(), Event, fifo_wrap(), GetLastError() (+26 more)

### Community 1 - "VST Host Control Commands"
Cohesion: 0.06
Nodes (33): Command, Control, decode(), editor_and_crash_notifications_are_independent(), Error, Client, Closed, Io (+25 more)

### Community 2 - "WaveRT Stream Processing"
Cohesion: 0.03
Nodes (46): CMiniportWaveRTStream, m_bCapture, m_bEoSReceived, m_bLastBufferRendered, m_bLfxEnabled, m_bUnregisterStream, m_CableIndex, m_captureGeneration (+38 more)

### Community 3 - "Console Recovery and Reload"
Cohesion: 0.06
Nodes (17): Audio, Counter, Key, Prepared, Processor, publication_keeps_neighbor_dsp_state(), Recovery, acquire_single_instance() (+9 more)

### Community 4 - "Plugin Module Inspection"
Cohesion: 0.09
Nodes (11): Control, control(), inspect(), inspect_effects(), inspect_filtered(), Job, lifecycle_jobs_share_a_dedicated_thread(), pro_q_sidechain() (+3 more)

### Community 5 - "Frontend Icons"
Cohesion: 0.10
Nodes (46): App(), BindingsSection(), Browser, CableMonitor(), CableMonitorState, LatencyReadout(), LearnOverlay(), nextEmptySceneName() (+38 more)

### Community 6 - "WaveRT Miniport Core"
Cohesion: 0.04
Nodes (26): CMiniportWaveRT, m_bGfxEnabled, m_CableIndex, m_DeviceFlags, m_DeviceFormatsAndModes, m_DeviceFormatsAndModesCount, m_DeviceFormatsAndModesIrql, m_DeviceFormatsAndModesLock (+18 more)

### Community 7 - "App Bindings and Scene Commands"
Cohesion: 0.14
Nodes (38): cancel_binding_learn(), change(), clear_all_bindings(), configure_midi(), copy_insert(), create_empty_scene(), delete_scene(), dispatch_binding_target() (+30 more)

### Community 8 - "Mixer Actions and Engine Commands"
Cohesion: 0.12
Nodes (41): write_atomic(), ChannelColor, DeleteBus, InputDevice, Mode, OutputDevice, Pan, Rename (+33 more)

### Community 9 - "Cable Client Counters"
Cohesion: 0.09
Nodes (22): Binding, cable_status(), CableError, Capture, Driver, Full, Invalid, Rate (+14 more)

### Community 10 - "Tauri Mixer Commands and Tray"
Cohesion: 0.05
Nodes (16): ASIO_DOWNLOAD_URL, AUTOSAVE_DEBOUNCE, build_tray_menu(), cable_status(), DEFAULT_DEVICE_DEBOUNCE, get_state_snapshot(), list_app_audio_sessions(), list_bindings() (+8 more)

### Community 11 - "Audio Session Route Control"
Cohesion: 0.13
Nodes (11): Audio, file_targets_and_slot_moves(), graph(), move_slot(), node(), reorder_and_feedback(), restore_session(), Result (+3 more)

### Community 12 - "Frontend Icons"
Cohesion: 0.08
Nodes (41): AudioLines, Cable, FolderOpen, GripVertical, Headphones, LayoutGrid, Mic, PanelLeft (+33 more)

### Community 13 - "Engine Mixer Layout"
Cohesion: 0.08
Nodes (18): BusId, Output, ChannelId, Layout, MixerControl, MixerGraph, NodeId, Bus (+10 more)

### Community 14 - "Sample Hardware Registers"
Cohesion: 0.08
Nodes (15): CSimpleAudioSampleHW::bGetDevSpecific(), CSimpleAudioSampleHW::GetMixerMux(), CSimpleAudioSampleHW::iGetDevSpecific(), CSimpleAudioSampleHW::MixerReset(), CSimpleAudioSampleHW::uiGetDevSpecific(), CSimpleAudioSampleHW, CSimpleAudioSampleHW::CSimpleAudioSampleHW(), m_bDevSpecific (+7 more)

### Community 15 - "Default Device Watcher COM"
Cohesion: 0.08
Nodes (23): PKEY_DEVICE_FRIENDLY_NAME, add_ref(), classify_default_change(), CLSID_MMDEVICE_ENUMERATOR, filters_flow_and_role_to_console_render_and_capture(), guid(), guid_eq(), IID_IMMDEVICE_ENUMERATOR (+15 more)

### Community 16 - "WaveRT Stream Buffers"
Cohesion: 0.13
Nodes (20): CMiniportWaveRTStream::AllocateAudioBuffer(), CMiniportWaveRTStream::AllocateBufferWithNotification(), CMiniportWaveRTStream::FreeAudioBuffer(), CMiniportWaveRTStream::FreeBufferWithNotification(), CMiniportWaveRTStream::GetClockRegister(), CMiniportWaveRTStream::GetHWLatency(), CMiniportWaveRTStream::GetOutputStreamPresentationPosition(), CMiniportWaveRTStream::GetPacketCount() (+12 more)

### Community 17 - "VST3 Parameter Edits"
Cohesion: 0.09
Nodes (6): Changes, Edits, EMPTY, Point, EnumValue, signed()

### Community 18 - "Engine Plugin Runtime"
Cohesion: 0.09
Nodes (6): AudioPlugin, FxChain, FxSlot, SlotControls, MixerFxControl, Capture

### Community 19 - "App Hotkey Bindings"
Cohesion: 0.06
Nodes (6): ALLOWED_MODS, BINDINGS_SCHEMA_VERSION, list_midi_inputs(), utf16_cstr(), WM_RELOAD_HOTKEYS, WM_STOP_HOTKEYS

### Community 20 - "Frontend Model Actions"
Cohesion: 0.10
Nodes (34): Action, actWithError(), AppBinding, AppSelection, AudioBackend, Binding, bindingListeners, BindingsState (+26 more)

### Community 21 - "Engine Mixer Channels"
Cohesion: 0.09
Nodes (15): ChannelMode, Left, Mono, Right, Stereo, ChannelStrip, Fader, Meter (+7 more)

### Community 22 - "Engine Mixer Tests"
Cohesion: 0.16
Nodes (29): Group, chain(), channel_merge_aligns_capture_with_cumulative_upstream_latency(), channel_modes_apply_before_inserts(), compensation_clamps_at_ceiling(), fx_bypass_skips_chain_and_preserves_slot_bypass(), graph(), group_input_sums_with_sends_before_mode_and_fx() (+21 more)

### Community 23 - "Plugin Instance Controller"
Cohesion: 0.11
Nodes (6): Controller, Instance, pro_q_editor_state_reaches_playback(), processing(), AuxInput, Vst3State

### Community 24 - "WASAPI Audio Sessions"
Cohesion: 0.08
Nodes (16): CLSID_MMDEVICE_ENUMERATOR, display_name_prefers_literal_then_exe_stem_then_pid(), format_policy_endpoint_id(), formats_policy_endpoint_id_idempotently(), guid(), IID_IAUDIO_SESSION_CONTROL2, IID_IAUDIO_SESSION_MANAGER2, IID_IMMDEVICE_ENUMERATOR (+8 more)

### Community 25 - "Frontend Dependencies"
Cohesion: 0.08
Nodes (32): author, dependencies, @dnd-kit/core@^6.3.1, react@^19.3.1, react-dom@^19.3.1, @tauri-apps/api@^2.13.0, devDependencies, prettier@^3.10.3 (+24 more)

### Community 26 - "Mixer Actions and Engine Commands"
Cohesion: 0.07
Nodes (29): Action, AddBus, AddInput, AddOutput, AppSource, AudioBackend, ChannelFxBypass, Device (+21 more)

### Community 27 - "Audio Backend Device Enumeration"
Cohesion: 0.11
Nodes (21): AudioDevice, default_device(), DeviceError, Backend, Enumeration, Formats, Name, DeviceInfo (+13 more)

### Community 28 - "Driver Adapter Lifecycle"
Cohesion: 0.07
Nodes (13): CAdapterCommon, CAdapterCommon::ConnectTopologies(), m_AdapterInstances, m_dwIdleRequests, m_pDeviceObject, m_PowerState, m_pPhysicalDeviceObject, m_pPortClsEtwHelper (+5 more)

### Community 29 - "Driver Common Definitions"
Cohesion: 0.07
Nodes (20): CONNECTIONTYPE, CONTOSO_SUPPORTEDPATTERNSVALUE, IAdapterCommon, PHYSICALCONNECTIONTABLE, _PHYSICALCONNECTIONTABLE, eType, ulTopology, ulWave (+12 more)

### Community 30 - "Shared Memory Client"
Cohesion: 0.14
Nodes (8): AstralShm, AstralShmClient, AstralShmServer, probe(), Ring, Samples, shm_duplex(), View<T>

### Community 31 - "MicArray Topology"
Cohesion: 0.13
Nodes (12): CMicArrayMiniportTopology, CMicArrayMiniportTopology::DataRangeIntersection(), CMicArrayMiniportTopology::GetDescription(), CMicArrayMiniportTopology::Init(), m_DeviceType, CMicArrayMiniportTopology::NonDelegatingQueryInterface(), CreateMicArrayMiniportTopology(), FloatToFixedPoint16_16() (+4 more)

### Community 32 - "Sample Topology"
Cohesion: 0.10
Nodes (14): CMiniportTopologySimpleAudioSample, m_AdapterCommon, m_DeviceMaxChannels, m_FilterDescriptor, m_Hardware, m_PortEvents, CMiniportTopologySimpleAudioSample::AddEventToEventList(), CMiniportTopologySimpleAudioSample::CMiniportTopologySimpleAudioSample() (+6 more)

### Community 33 - "Glitch Test Harness"
Cohesion: 0.13
Nodes (19): AMP, clean_quantized_tones_survive_wrap(), device(), endpoints(), Frame, gaps_ignore_idle_polls_and_coalesced_ticks(), HZ, main() (+11 more)

### Community 34 - "Console Session and Channel Settings"
Cohesion: 0.10
Nodes (15): BLOCK, ChainSettings, channel_input_source(), channel_mode(), channel_output_source(), ChannelSettings, default_device_rebind_checks_active_default_sources(), default_device_rebind_needed() (+7 more)

### Community 35 - "Live Stream Input Output"
Cohesion: 0.14
Nodes (10): output_label(), InputSource, Default, Device, None, LiveStream, OutputSource, Default (+2 more)

### Community 36 - "App Pool Routing"
Cohesion: 0.16
Nodes (9): ActiveRoute, AppBinding, AppPool, EndpointRouter, journal_tracks_assign_swap_rollback_and_release(), MockRouter, reset_binding(), WindowsEndpointRouter (+1 more)

### Community 37 - "VST Host IPC Client"
Cohesion: 0.12
Nodes (10): Client, ClientError, Closed, Exited, Frame, Io, Shutdown, Timeout (+2 more)

### Community 38 - "Engine Mixer Control"
Cohesion: 0.10
Nodes (24): capture(), LiveError, Asio, AsioDriverNotFound, AsioUnsupported, Buffer, Build, Cable (+16 more)

### Community 39 - "IO Shared Memory ABI"
Cohesion: 0.08
Nodes (11): ABI_VERSION, CAPTURE_ACTIVE, ENABLED, MAPPING_SIZE, Pool, .NAME, PoolSnapshot, RENDER_ACTIVE (+3 more)

### Community 40 - "Plugin Module Binary"
Cohesion: 0.13
Nodes (10): binary(), enter_bundle(), Exit, is_fx_subcategory(), Loaded, Module, normalize_path(), string() (+2 more)

### Community 41 - "VST3 Sidechain Tests"
Cohesion: 0.10
Nodes (6): ALLOCATOR, Counter, mixer_to_vst3_does_not_allocate(), Probe, probe(), stereo_and_aux_blocks_do_not_allocate()

### Community 42 - "Channel and Chain Presets"
Cohesion: 0.11
Nodes (20): ChainPreset, CHANNEL_COLORS, ChannelPreset, deserialize(), RawChannelPreset, Role, Group, Input (+12 more)

### Community 43 - "VST3 Hosting Errors"
Cohesion: 0.12
Nodes (12): check(), Vst3Error, Call, Config, Disconnected, Io, Layout, Library (+4 more)

### Community 44 - "Driver COM Pointers"
Cohesion: 0.08
Nodes (14): Port, bleed, capture, client, device, frames, hits, oldLevel (+6 more)

### Community 45 - "WaveRT Capture Packets"
Cohesion: 0.09
Nodes (23): CapturePacket, counter, firstSignal, startQpc, unpublished, CaptureStats, busyReads, busyTimers (+15 more)

### Community 46 - "Shared Memory v2 Client"
Cohesion: 0.13
Nodes (9): enable(), load(), main(), route(), run(), store(), View, pool (+1 more)

### Community 47 - "COM Device Watcher Guards"
Cohesion: 0.13
Nodes (12): check(), ComGuard, DefaultDeviceWatcher, Enumerator, NotificationClient, start(), watcher_registers_and_unregisters_cleanly(), WatchError (+4 more)

### Community 48 - "VST3 Instance Host"
Cohesion: 0.11
Nodes (8): AUDIO, Host, INPUT, MODE, open_editor_gain_reaches_next_block_and_survives_close(), OUTPUT, pro_q_live_gain(), SAMPLE

### Community 49 - "Driver Endpoint Minipairs"
Cohesion: 0.08
Nodes (21): _ENDPOINT_MINIPAIR, CableIndex, DeviceFlags, DeviceMaxChannels, DeviceType, PhysicalConnectionCount, PhysicalConnections, PinDeviceFormatsAndModes (+13 more)

### Community 50 - "WaveRT Miniport Pins"
Cohesion: 0.19
Nodes (9): CMiniportWaveRT::DataRangeIntersection(), CMiniportWaveRT::GetDescription(), CMiniportWaveRT::GetDeviceDescription(), CMiniportWaveRT::GetModes(), CMiniportWaveRT::NewStream(), CMiniportWaveRT::NonDelegatingQueryInterface(), CreateMiniportWaveRTSimpleAudioSample(), PropertyHandler_GenericPin() (+1 more)

### Community 51 - "Console Scene Commands"
Cohesion: 0.12
Nodes (5): compute_latency(), LatencyInfo, Console, latency_calculation_and_zero_rate_fallback(), service()

### Community 52 - "Window DPI Chrome"
Cohesion: 0.10
Nodes (6): client_correction_preserves_measured_chrome(), corrected_outer(), procedure(), resize(), STYLE, Window

### Community 53 - "Engine FX Chain Swap"
Cohesion: 0.18
Nodes (6): AudioChain, Chain, ChainControl, ChainPublisher, Handoff, Handoff<T>

### Community 54 - "CLAP Audio Buffers"
Cohesion: 0.11
Nodes (4): insufficient_scratch_skips_native_call(), Main, stereo_ports_respect_pairing_and_block_length(), with_stereo_buffers()

### Community 55 - "CLAP Plugin Scanner"
Cohesion: 0.17
Nodes (12): default_paths(), discover(), discovers_nested_files_and_treats_bundles_as_leaves(), filters_clap_audio_effect_features(), index(), inspect_effects(), is_audio_effect(), normalize() (+4 more)

### Community 56 - "Live Timing Diagnostics"
Cohesion: 0.13
Nodes (11): best_config(), configuration(), open_sink(), OutputPlan, OutputSink, plan_outputs(), Sink, fixed_buffer_rejection_retries_default() (+3 more)

### Community 57 - "Speaker Topology Filter"
Cohesion: 0.10
Nodes (5): PropertyHandler_SpeakerTopoFilter(), PropertyHandler_SpeakerTopology(), CMiniportTopology, m_DeviceType, PCMiniportTopology

### Community 58 - "SHM Active Probe"
Cohesion: 0.16
Nodes (14): main(), print_snapshot(), fill_tone(), main(), report(), tone_is_continuous_across_batches(), USAGE, main() (+6 more)

### Community 59 - "IO Shared Memory ABI"
Cohesion: 0.10
Nodes (4): ABI_VERSION, CLIENT, telemetry!, View

### Community 60 - "Chain Sidechain Processing"
Cohesion: 0.16
Nodes (13): ChainError, Incompatible, InvalidBlock, InvalidConfig, Shared, Affine, backpressure_preserves_retired_chains(), bypass_is_live() (+5 more)

### Community 61 - "Render Device Checks"
Cohesion: 0.23
Nodes (11): active_render_devices(), check(), ComPtr, create_enumerator(), device_friendly_name(), device_id(), for_each_app_session(), PolicyConfig (+3 more)

### Community 62 - "Cable Client Counters"
Cohesion: 0.19
Nodes (5): Counter, CableId, Client, MockServer, Slot

### Community 63 - "ASIO Output and Watch"
Cohesion: 0.20
Nodes (7): AsioOutput, AsioWatch, build_input_any(), build_output_any(), clamp_buffer(), start(), Stream

### Community 64 - "SHM Mapping Errors and Tests"
Cohesion: 0.14
Nodes (14): mapping_error(), ShmError, AccessDenied, Busy, Incompatible, Mapping, Missing, Unsupported (+6 more)

### Community 65 - "CLAP Plugin Hosting"
Cohesion: 0.13
Nodes (4): ClapPlugin, Prepare, Retire, parameters()

### Community 66 - "Plugin Host Loader"
Cohesion: 0.12
Nodes (8): ClapLoader, Parameter, PluginFormat, Clap, Vst3, PluginInfo, PluginLoader, Vst3Loader

### Community 67 - "VST3 Parameter Edits"
Cohesion: 0.24
Nodes (6): Attributes, Value, Binary, Float, Integer, Text

### Community 68 - "VST Host Audio Controller"
Cohesion: 0.23
Nodes (3): Audio, Editor, Slot

### Community 69 - "App Autostart Registry"
Cohesion: 0.12
Nodes (6): is_enabled(), RUN_KEY, set_enabled(), startup_command(), VALUE_NAME, wide()

### Community 70 - "VST Host Worker Main"
Cohesion: 0.18
Nodes (10): control(), error(), main(), malformed_command_does_not_desynchronize_pipe(), plugin_error(), serve(), Session, Response (+2 more)

### Community 71 - "Adapter Subdevice Install"
Cohesion: 0.17
Nodes (13): CAdapterCommon::CacheSubdevice(), CAdapterCommon::CreateAudioInterfaceWithProperties(), CAdapterCommon::DisconnectTopologies(), CAdapterCommon::Init(), CAdapterCommon::InstallSubdevice(), CAdapterCommon::MigrateDeviceInterfaceTemplateParameters(), CAdapterCommon::PowerChangeState(), CAdapterCommon::QueryPowerChangeState() (+5 more)

### Community 72 - "Render Device Checks"
Cohesion: 0.19
Nodes (16): AppAudioError, CableEndpointNotFound, Com, InvalidCable, InvalidEndpoint, PolicyUnavailable, Unsupported, AppAudioSession (+8 more)

### Community 73 - "CLAP Editor Hosting"
Cohesion: 0.16
Nodes (11): ClapEditor, ClapError, Config, Disconnected, Editor, Io, Layout, Missing (+3 more)

### Community 74 - "Editor Mirror Messages"
Cohesion: 0.21
Nodes (8): Block, CAPACITY, editor_drains_stereo_and_discards_old_monitor_audio(), Feed, FRAMES, pump(), Session, Tap

### Community 75 - "Driver Cable Slots"
Cohesion: 0.22
Nodes (12): acquire(), connected(), decode(), encode(), endpoint(), increment(), ProcessLifetime(), publish() (+4 more)

### Community 76 - "Driver Adapter Device"
Cohesion: 0.23
Nodes (12): AstralStop(), AddDevice(), DriverEntry(), DriverUnload(), fnPcDriverUnload, InstallAllCaptureFilters(), InstallAllRenderFilters(), InstallEndpointCaptureFilters() (+4 more)

### Community 77 - "CLAP Editor Lifecycle"
Cohesion: 0.16
Nodes (4): flush_inactive(), Host, Requests, run()

### Community 78 - "Cable Scene Tests"
Cohesion: 0.19
Nodes (6): endpoints(), main(), Meter, mixer(), Result, Worker

### Community 79 - "Resampling Delay Lines"
Cohesion: 0.23
Nodes (9): cubic(), fill_steers_consumption_smoothly(), InvalidRate, one_second_in_common_rate_pairs(), set_rates_clears_history_and_drift_state(), StereoResampler, CaptureSlot, Frame (+1 more)

### Community 80 - "App and Plugin Documentation"
Cohesion: 0.17
Nodes (18): Optional ASIO backend toggle and commands, AstralAudio for Windows (astral-app), astral-app CLI modes, In-process editor structural mutation lock, Settings -> Sandbox VST3 (experimental), SC sidechain source selector, test-3-cables.json loopback scene, CLAP hosting (+10 more)

### Community 81 - "VST Host Protocol Codec"
Cohesion: 0.20
Nodes (11): buffer(), encode(), FrameError, Io, Json, TooLarge, MAX_FRAME, oversized() (+3 more)

### Community 82 - "Topology Miniport"
Cohesion: 0.21
Nodes (8): CMiniportTopology::DataRangeIntersection(), CMiniportTopology::GetDescription(), CMiniportTopology::Init(), CMiniportTopology::NonDelegatingQueryInterface(), CMiniportTopology::PropertyHandlerJackDescription(), CMiniportTopology::PropertyHandlerJackDescription2(), CreateMiniportTopologySimpleAudioSample(), PropertyHandler_Topology()

### Community 83 - "Workspace Crates and Rules"
Cohesion: 0.22
Nodes (15): astral-app, astral-engine, astral-io, astral-plugin-host, ASIO backend (backend.rs, live/asio.rs), DefaultDeviceWatcher (IMMNotificationClient), Switching between WASAPI and ASIO, Windows default device change auto-rebind troubleshooting (+7 more)

### Community 84 - "Plugin Chain Editors"
Cohesion: 0.17
Nodes (7): Editor, Clap, Sandbox, Vst3, instantiate(), Loaded, run()

### Community 85 - "App Pool Assignment Tests"
Cohesion: 0.36
Nodes (15): app(), AppSelection, assign_to(), corrupt_journal_is_discarded_without_resets(), falls_back_to_duplex_cable_when_all_others_busy(), hot_swap_recovers_stale_pid_via_exe_path_and_resets_multi_process_app(), hot_swap_reuses_cable_and_resets_previous_app(), journal_path() (+7 more)

### Community 86 - "Testing and Driver Verification Docs"
Cohesion: 0.14
Nodes (16): glitch_test headless example, live_three_cables live isolation test, astral-vst-host tests, Optional ASIO SDK build setup, cable_recovery crash-recovery example, check_endpoints.ps1 INF/miniport consistency check, Driver build.ps1 and install_vm.ps1 scripts, Driver toolchain (VS Build Tools, Windows SDK, WDK, Spectre libs) (+8 more)

### Community 87 - "Bindings Store Persistence"
Cohesion: 0.17
Nodes (9): Binding, bindings_json_round_trip_replace_remove_and_fallback(), BindingsStore, ChannelMute, LoadScene, BindingTrigger, Hotkey, Midi (+1 more)

### Community 88 - "Frontend Drag Context"
Cohesion: 0.15
Nodes (13): ChainDragContext, computeSide(), Drags(), DropContext, DropSide, Handle(), Indicator, SlotCopyContext (+5 more)

### Community 89 - "Session Preset Persistence"
Cohesion: 0.27
Nodes (10): atomic_preset_saves(), mixed_chain_round_trip(), PresetError, Invalid, Io, Json, Version, SessionPreset (+2 more)

### Community 90 - "VST3 Editor Resize"
Cohesion: 0.23
Nodes (3): Frame, resize(), run()

### Community 91 - "Topology Property Handler"
Cohesion: 0.38
Nodes (12): CMiniportTopologySimpleAudioSample::PropertyHandlerGeneric(), GetWaveFormatEx(), PropertyHandler_BasicSupport(), PropertyHandler_BasicSupportMute(), PropertyHandler_BasicSupportPeakMeter2(), PropertyHandler_BasicSupportVolume(), PropertyHandler_CpuResources(), PropertyHandler_Mute() (+4 more)

### Community 92 - "Adapter Common Cleanup"
Cohesion: 0.15
Nodes (6): CAdapterCommon::Cleanup(), CAdapterCommon::EmptySubdeviceCache(), CAdapterCommon::QueryDeviceCapabilities(), CopyRegistryKey(), CopyRegistryValues(), MINIPAIR_UNKNOWN

### Community 93 - "Frontend Context Menu"
Cohesion: 0.20
Nodes (14): closeMenu(), ColorSwatch, ContextMenu(), controlMenuProps(), emit(), hasOpenMenu(), isEditableTarget(), listeners (+6 more)

### Community 94 - "Frontend Cable Routing"
Cohesion: 0.18
Nodes (7): CableStatus, Channel, Level, assigned(), astralCable(), cableSlots(), xrunSummary()

### Community 96 - "VST Host RPC Requests"
Cohesion: 0.13
Nodes (15): Request, AttachAudio, CloseEditor, DetachAudio, EditorStatus, GetInfo, GetParam, GetState (+7 more)

### Community 97 - "Driver Format Tables"
Cohesion: 0.14
Nodes (6): CableNames, captureTopo, captureWave, renderTopo, renderWave, InitializeCableEndpoints()

### Community 98 - "Workspace Crate Docs"
Cohesion: 0.20
Nodes (7): AstralAudio Agent Guidelines & Skills, cargo clippy --workspace --all-targets -- -D warnings, cargo fmt --check, cargo test --workspace, Pre-generated graphify Architecture Graph, Future Mixer UI, Native Plugin Editors (GUI)

### Community 99 - "Live Timing Diagnostics"
Cohesion: 0.25
Nodes (6): calibrate(), counter(), Diagnostics, DurationUs, Stats, Timing

### Community 100 - "Audio Clock Thread"
Cohesion: 0.19
Nodes (3): ClockThread, StopSignal, WinClockSleeper

### Community 101 - "CLAP Plugin Instance Lifecycle"
Cohesion: 0.21
Nodes (11): activate(), Activation, Load, Command, Close, Control, Editor, ControlJob (+3 more)

### Community 103 - "Engine FX Chain Swap"
Cohesion: 0.27
Nodes (7): Node, inherit_sends(), mix(), Plan, SendOp, Sidechain, Step

### Community 104 - "Default Change Debouncer"
Cohesion: 0.24
Nodes (4): debouncer_merges_bursts_and_fires_once_after_window(), DefaultChange, .NONE, DefaultChangeDebouncer

### Community 105 - "VST Host Worker Tests"
Cohesion: 0.24
Nodes (10): BIN, control_session(), crash_and_reload(), early_exit_is_reported(), LIMIT, load(), pro_q_state(), sandbox_load_errors() (+2 more)

### Community 106 - "Driver and SHM ABI Docs"
Cohesion: 0.23
Nodes (13): AstralAudioVad 8 virtual cables, Capture priming and occupancy-based ASRC, Legacy SHM ABI v1, Driver fails to load / Test signing is inactive / 0x800b0109, Audio dropouts, XRuns, or missing devices, AstralAudioVad Kernel Driver, Driver Audio Bridge (SHM v2 Section, Ownership & Crash Recovery), Driver Package Build (build.ps1 / MSBuild + InfVerif) (+5 more)

### Community 108 - "Binding Target Migration"
Cohesion: 0.21
Nodes (11): BindingTarget, ChannelFader, ChannelFxBypass, ChannelPan, ChannelSolo, InsertBypass, InsertWet, SendLevel (+3 more)

### Community 109 - "MIDI CC Mappings"
Cohesion: 0.21
Nodes (12): format_midi_label(), midi_cc_to_fader(), midi_cc_to_pan(), midi_cc_to_unit(), midi_cc_to_wet(), midi_in_proc(), midi_is_toggle_on(), midi_mapping_curves_parse_and_thresholds() (+4 more)

### Community 110 - "Monitor Output Routing"
Cohesion: 0.20
Nodes (7): append_monitor_routes(), follow_monitor_keeps_independent_output_and_cables_active_when_monitor_off(), map_monitor_output_ids(), monitor_mute_silences_shadow_output_without_muting_cable_bus(), send(), set_shadow_mute(), shadow_is_muted()

### Community 111 - "WASAPI ASIO Backend Switch"
Cohesion: 0.24
Nodes (8): asio_disabled_enumeration_and_default_watch_suppression(), asio_supported(), AudioBackend, Asio, Wasapi, Holder, list_asio_drivers(), should_rebind_on_default_change()

### Community 112 - "Driver Interfaces and Properties"
Cohesion: 0.17
Nodes (9): DECLARE_INTERFACE_(), ENDPOINT_MINIPAIR, PENDPOINT_MINIPAIR, PFNCREATEMINIPORT, PIN_DEVICE_FORMATS_AND_MODES, PMODE_AND_DEFAULT_FORMAT, PPIN_DEVICE_FORMATS_AND_MODES, PSIMPLEAUDIOSAMPLE_DEVPROPERTY (+1 more)

### Community 114 - "Config and Persistence Docs"
Cohesion: 0.31
Nodes (9): active_app_routes.json Recovery Journal, AppPool Runtime-Only App Routing, app_state.json, HKCU Run Autostart Registry Value, bindings.json, Config Directory (%APPDATA%\AstralAudio), last_session.json, Named Scene Files (scenes/<Name>.json) (+1 more)

### Community 115 - "Driver Solution Layout"
Cohesion: 0.22
Nodes (5): package, Filters, Inc, Main, Utilities

### Community 116 - "Adapter Subdevice Cache"
Cohesion: 0.22
Nodes (4): CAdapterCommon::GetCachedSubdevice(), CAdapterCommon::GetFilters(), CAdapterCommon::InstallEndpointFilters(), CAdapterCommon::RemoveEndpointFilters()

### Community 117 - "Plugin Audio Bus Buffers"
Cohesion: 0.27
Nodes (3): AuxBuffers, Buffers, reuses_stereo_buses_and_resets_silence_flags()

### Community 118 - "MIDI Manager Callbacks"
Cohesion: 0.22
Nodes (6): midi_trigger_matches(), MidiCallback, MidiCallbackCtx, MidiEvent, MidiManager, OpenMidi

### Community 119 - "Cable Scene Tests"
Cohesion: 0.24
Nodes (3): isolated_scene(), live_three_cables(), loaded()

### Community 120 - "App Scene Files"
Cohesion: 0.33
Nodes (8): delete_scene(), existing_scene_path(), is_reserved_windows_name(), MAX_SCENE_NAME_LEN, sanitize_blocks_traversal_strips_invalid_and_rejects_empty(), sanitize_scene_name(), save_scene(), scene_path()

### Community 121 - "Frontend TypeScript Config"
Cohesion: 0.20
Nodes (9): compilerOptions, jsx, module, moduleResolution, skipLibCheck, strict, target, types (+1 more)

### Community 122 - "Preset Slot Plugin Resolution"
Cohesion: 0.22
Nodes (6): PresetSlot, Resolution, Found, MissingPlugin, resolution_priority(), inspect()

### Community 124 - "VST Host Protocol Codec"
Cohesion: 0.20
Nodes (10): Param, Payload, Ack, Editor, Info, Params, Pong, State (+2 more)

### Community 125 - "Driver Interfaces and Properties"
Cohesion: 0.20
Nodes (5): _SIMPLEAUDIOSAMPLE_DEVPROPERTY, Buffer, BufferSize, PropertyKey, Type

### Community 127 - "Miniport List Entries"
Cohesion: 0.20
Nodes (6): _MINIPAIR_UNKNOWN, ListEntry, MiniportInterface, Name, PortInterface, PowerInterface

### Community 128 - "WaveRT Notification Lists"
Cohesion: 0.20
Nodes (7): CMiniportWaveRT, NotificationListEntry, _NotificationListEntry, ListEntry, NotificationEvent, PCMiniportWaveRT, PCMiniportWaveRTStream

### Community 129 - "Workspace Crate Docs"
Cohesion: 0.28
Nodes (4): arc-swap, Pre-allocated &mut [f32] Slices, rtrb, std::sync::atomic

### Community 131 - "Routing Matrix UI"
Cohesion: 0.44
Nodes (8): gainDb(), roleBadge(), RoutingMatrix(), shortDb(), trimGain(), wouldCreateCycle(), adjust(), setSolo()

### Community 132 - "Virtual Output Clock Selection"
Cohesion: 0.25
Nodes (9): ClockChoice, Bound, Default, Timer, VirtualDevice, OutputDriver, Timer, select_clock() (+1 more)

### Community 133 - "Live Timing Diagnostics"
Cohesion: 0.28
Nodes (5): FeedTarget, Group, Input, Playback, StripFeed

### Community 134 - "VST Host Worker Docs"
Cohesion: 0.36
Nodes (8): astral-vst-host worker crate, Bounded timeout and dry bypass, Named Pipe JSON control plane, Crash/hang detection, state caching and reload, astral-vst-host deployment alongside astral-app.exe, Worker-internal SHM v3 transport, kAux sidechain transport, Standalone editor windows

### Community 135 - "Driver Interfaces and Properties"
Cohesion: 0.22
Nodes (8): MODE_AND_DEFAULT_FORMAT, _PIN_DEVICE_FORMATS_AND_MODES, ModeAndDefaultFormat, ModeAndDefaultFormatCount, PinType, WaveFormats, WaveFormatsCount, PINTYPE

### Community 136 - "Hotkey Manager"
Cohesion: 0.25
Nodes (4): HotkeyCallback, HotkeyManager, HotkeySpec, HotkeyState

### Community 137 - "HString Ownership"
Cohesion: 0.36
Nodes (6): HString, OwnedHString, take_hstring(), WindowsCreateString(), WindowsDeleteString(), WindowsGetStringRawBuffer()

### Community 138 - "Shared Memory Layout"
Cohesion: 0.25
Nodes (3): .NAME, Layout, .NAME

### Community 139 - "Per-App Routing Docs"
Cohesion: 0.36
Nodes (8): active_app_routes.json crash-cleanup journal, Windows.Media.Internal.AudioPolicyConfig endpoint switching, Route a music player or browser into an input strip, All 8 virtual cables in use or cable conflicts, Independent headphones output bus, Second GUI instance exits immediately, Mix mic and app into a virtual mic for Discord or streaming, Per-app source routing and automatic cable pooling

### Community 143 - "Documentation Concepts"
Cohesion: 0.29
Nodes (5): Clock selection and sample-rate negotiation, Output routing and monitoring split, Plan::render block processing order, StereoResampler drift control, Output monitoring split

### Community 144 - "Schema and Scene Documentation"
Cohesion: 0.40
Nodes (6): BindingsStore / BindingTarget / BindingTrigger, FX Chain Schema (ChainPreset / PresetSlot), Channel Entry Schema (ChannelPreset), Send Schema (SendPreset), Session and Scene Schema (SessionPreset), test-3-cables.json Scene

### Community 145 - "Adapter Subdevice Install"
Cohesion: 0.33
Nodes (3): PADAPTERCOMMON, CAdapterCommon::NonDelegatingQueryInterface(), CAdapterCommon::WriteEtwEvent()

### Community 147 - "Documentation Concepts"
Cohesion: 0.40
Nodes (5): CLAP Adapter (clack-host, clap-sys), CLAP and VST3 Hosting, Effect-Only Scanner Filtering & Settings, VST3 Adapter (vst3 0.3.0, libloading), Single VST3 Control Thread

### Community 149 - "Driver Interfaces and Properties"
Cohesion: 0.40
Nodes (3): _MODE_AND_DEFAULT_FORMAT, DefaultFormat, Mode

### Community 150 - "Workspace Crate Dependencies"
Cohesion: 0.80
Nodes (5): astral-app, astral-engine, astral-io, astral-plugin-host, astral-vst-host

### Community 151 - "Drag Targets"
Cohesion: 0.50
Nodes (4): Drag, Channel, Plugin, Send

### Community 152 - "WaveRT Header Declarations"
Cohesion: 0.50
Nodes (3): CMiniportWaveRTStream, PCMiniportWaveRT, PCMiniportWaveRTStream

### Community 154 - "Frontend Entry HTML"
Cohesion: 1.00
Nodes (3): Mixer HTML Entry Document, main.tsx Module Script Entry, Root Div Mount Point (#root)

## Knowledge Gaps
- **364 isolated node(s):** `m_bCapture`, `m_bEoSReceived`, `m_bLastBufferRendered`, `m_bLfxEnabled`, `m_bUnregisterStream` (+359 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1121 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **20 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `_MODE_AND_DEFAULT_FORMAT` connect `Driver Interfaces and Properties` to `Driver Interfaces and Properties`?**
  _High betweenness centrality (0.183) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `CMiniportWaveRT` (e.g. with `CreateMiniportWaveRTSimpleAudioSample()` and `PropertyHandler_GenericPin()`) actually correct?**
  _`CMiniportWaveRT` has 4 INFERRED edges - model-reasoned connections that need verification._
- **What connects `m_bCapture`, `m_bEoSReceived`, `m_bLastBufferRendered` to the rest of the system?**
  _364 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `VST Host Audio Worker SHM` be split into smaller, more focused modules?**
  _Cohesion score 0.051791629027401385 - nodes in this community are weakly interconnected._
- **Why does `CMiniportWaveRT` connect `WaveRT Miniport Core` to `WaveRT Pin Formats`, `WaveRT Miniport Init`, `Driver Interfaces and Properties`, `Adapter Subdevice Install`, `WaveRT Miniport Pins`, `WaveRT Stream Buffers`, `WaveRT Header Declarations`, `MicArray Topology`?**
  _High betweenness centrality (0.053) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `Audio` (e.g. with `Fader` and `Console`) actually correct?**
  _`Audio` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `VST Host Control Commands` be split into smaller, more focused modules?**
  _Cohesion score 0.056962025316455694 - nodes in this community are weakly interconnected._