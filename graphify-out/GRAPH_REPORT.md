# Graph Report - AstralAudio  (2026-12-22)

## Corpus Check
- 13 files · ~122,474 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 3165 nodes · 6780 edges · 151 communities (131 shown, 20 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 392 edges (avg confidence: 0.78)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- WaveRT Stream Processing
- VST Host Shared Audio Memory
- VST Host Worker Control
- WaveRT Miniport Core
- Cable Client Counters
- App Binding Triggers
- WASAPI Audio Sessions
- Engine Console Routing
- Frontend Icons
- Frontend Scene Actions
- Sample Hardware Registers
- Engine Mixer Channels
- App Session Editing
- Glitch Test Harness
- Plugin Module Inspection
- WaveRT Stream Buffers
- Frontend App Actions
- App Tray and Latency
- App State and Editing
- Engine Mixer Tests
- Plugin Instance Controller
- Frontend Cable Controls
- VST3 Parameter Edits
- VST Host IPC Client
- App Pool Assignment
- IO Audio Devices
- Engine Plugin Runtime
- Chain Sidechain Processing
- Console Recovery
- Driver Adapter Lifecycle
- Driver Common Definitions
- MicArray Topology
- Sample Topology
- VST Host IPC Protocol
- Frontend Dependencies
- VST Host Audio Control
- Sandboxed Plugin Chain
- App Hotkey Bindings
- Workspace Crate Docs
- Engine Chain Presets
- Engine Mixer Layout
- VST3 Sidechain Tests
- SHM Active Probe
- VST3 Instance Host
- Mixer README Docs
- Live Stream Input Routing
- SHM Server Claim
- Driver COM Pointers
- WaveRT Capture Packets
- Shared Memory v2 Client
- Bindings Store Persistence
- Driver Endpoint Minipairs
- WaveRT Miniport Pins
- App State Persistence
- Live Stream Buffers
- Live Timing Diagnostics
- Plugin Hosting Docs
- Engine FX Chain Swap
- Audio Device Plugin Chain
- CLAP Audio Buffers
- IO Shared Memory ABI
- App Audio Errors
- Cable Client Counters
- Speaker Topology Filter
- Window DPI Chrome
- CLAP Editor Hosting
- VST3 Message Attributes
- Editor Mirror Messages
- Frontend Context Menu
- Adapter Subdevice Install
- Plugin Audio Bus Buffers
- App Autostart Registry
- Render Device Checks
- CLAP Plugin Hosting
- COM Wrapper Streams
- Driver Cable Slots
- Driver Adapter Device
- IO Shared Memory ABI
- Plugin Scan Defaults
- Topology Miniport
- Architecture Document
- Shared Memory Layout
- VST3 Editor Resize
- Topology Property Handler
- Adapter Common Cleanup
- Live Timing Diagnostics
- Cable Scene Tests
- Frontend Cable Routing
- Shared Memory Client
- Plugin Host Loader
- Engine Chain Presets
- VST3 Message Attributes
- VST Host Protocol Messages
- Build and Install Docs
- Driver Format Tables
- Frontend Drag Context
- Usage and Troubleshooting Docs
- Configuration Docs
- Channel Preset Encoding
- MIDI Manager Callbacks
- Engine Plan Layout
- MIDI CC Mappings
- VST Host Control Commands
- CLAP Editor Lifecycle
- Driver Architecture Docs
- Driver Interfaces
- Crate Overview Docs
- Routing Matrix UI
- HString Ownership
- SHM Open Errors
- Plugin Resolution and Presets
- Host Extension Callbacks
- VST3 Hosting Errors
- VST Host Worker Tests
- Driver Solution Layout
- Adapter Subdevice Cache
- Sandboxed Plugin Chain
- App State Persistence
- Frontend TypeScript Config
- Resampling Delay Lines
- Driver Device Properties
- Driver NewDelete
- Miniport List Entries
- WaveRT Notification Lists
- Hotkey Manager
- Plugin Scan Defaults
- Driver Mode Formats
- VST Host Parameter Protocol
- WaveRT Miniport Init
- Delay Line PDC
- Engine Plugin Runtime
- Adapter Power and Interface
- Offline Plugin Slot
- VST Host Worker Health
- Usage and Troubleshooting Docs
- Driver Format GUIDs
- Workspace Crate Dependencies
- Frontend Send Drag
- WaveRT Header Declarations
- Driver Cable Slots
- SysVAD Stage 5 Reference

## God Nodes (most connected - your core abstractions)
1. `CMiniportWaveRTStream` - 88 edges
2. `CMiniportWaveRT` - 79 edges
3. `CAdapterCommon` - 59 edges
4. `Audio` - 44 edges
5. `Action` - 43 edges
6. `Vst3Plugin` - 41 edges
7. `locked()` - 38 edges
8. `Console` - 34 edges
9. `LiveError` - 33 edges
10. `AppAudioError` - 33 edges

## Surprising Connections (you probably didn't know these)
- `astral-io glitch_test Example` --semantically_similar_to--> `astral-io cable_recovery Example`  [INFERRED] [semantically similar]
  crates/astral-app/README.md → driver/sysvad/README.md
- `live_three_cables Isolation Test` --semantically_similar_to--> `astral-io cable_recovery Example`  [INFERRED] [semantically similar]
  crates/astral-app/README.md → driver/sysvad/README.md
- `DriverEntry()` --calls--> `InitializeCableEndpoints()`  [INFERRED]
  driver/sysvad/SimpleAudioSample/Source/Main/adapter.cpp → driver/sysvad/SimpleAudioSample/Source/Filters/minipairs.h
- `Mix Mic + App into a Virtual Mic` --conceptually_related_to--> `Output Monitoring Split (Shadow Buses)`  [INFERRED]
  docs/usage-and-troubleshooting.md → README.md
- `test-3-cables.json Three-Cable Loopback Scene` --conceptually_related_to--> `AstralAudioVad Virtual Audio Driver`  [INFERRED]
  crates/astral-app/README.md → driver/sysvad/README.md

## Import Cycles
- 1-file cycle: `crates/astral-io/src/shm/v2.rs -> crates/astral-io/src/shm/v2.rs`
- 1-file cycle: `crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/lib.rs`
- 1-file cycle: `crates/astral-io/src/apps.rs -> crates/astral-io/src/apps.rs`
- 1-file cycle: `crates/astral-app/src/bindings.rs -> crates/astral-app/src/bindings.rs`
- 1-file cycle: `crates/astral-plugin-host/src/window.rs -> crates/astral-plugin-host/src/window.rs`
- 1-file cycle: `crates/astral-io/src/live/cables.rs -> crates/astral-io/src/live/cables.rs`
- 1-file cycle: `crates/astral-app/src/autostart.rs -> crates/astral-app/src/autostart.rs`
- 2-file cycle: `crates/astral-plugin-host/src/clap.rs -> crates/astral-plugin-host/src/scan.rs -> crates/astral-plugin-host/src/clap.rs`
- 2-file cycle: `crates/astral-plugin-host/src/vst3/instance.rs -> crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/instance.rs`

## Hyperedges (group relationships)
- **AstralAudio Crate Boundary Layering** — agents_dependency_direction, agents_astral_app, agents_astral_engine, agents_astral_io, agents_astral_plugin_host [EXTRACTED 1.00]
- **CLAP Hosting Pipeline** — crates_astral_plugin_host_readme_clap, crates_astral_plugin_host_readme_clapplugin, crates_astral_plugin_host_readme_clap_stereo_io, crates_astral_plugin_host_readme_clack_host [EXTRACTED 1.00]
- **Driver Package Build, Signing Trust, and Install Chain** — driver_sysvad_readme_build_ps1, driver_sysvad_readme_test_signing_and_certificate_trust, driver_sysvad_readme_install_vm_ps1, driver_sysvad_readme_astralaudiovad_driver [EXTRACTED 1.00]
- **Real-Time Audio Safety Constraint Set** — agents_real_time_audio_safety, agents_zero_heap_allocation_rule, agents_zero_lock_rule, agents_zero_syscall_io_panic_rule, agents_retired_object_off_thread_drop, agents_preallocated_f32_slices [EXTRACTED 1.00]
- **SHM ABI v2 Shared Contract Across Driver and Host** — docs_architecture_shm_abi_v2, docs_architecture_astralaudio_vad, docs_architecture_astral_io, docs_architecture_single_client_ownership, docs_architecture_generation_handshake [EXTRACTED 1.00]
- **VST3 Hosting Pipeline** — crates_astral_plugin_host_readme_vst3, crates_astral_plugin_host_readme_vst3plugin, crates_astral_plugin_host_readme_module_sharing, crates_astral_plugin_host_readme_vst3_adapter_details, crates_astral_plugin_host_readme_vst3_crate [EXTRACTED 1.00]
- **Zero-Warning Verification Gate** — agents_verification_loop, agents_cargo_fmt_check, agents_cargo_clippy_deny_warnings, agents_cargo_test_workspace [EXTRACTED 1.00]
- **Headless Audio Validation Examples and Tests** — crates_astral_app_readme_glitch_test_example, crates_astral_app_readme_live_three_cables_test, driver_sysvad_readme_cable_recovery_example, driver_sysvad_readme_bridge_test_cpp [INFERRED 0.75]
- **Driver Build, Install and Live Verification Pipeline** — docs_build_and_install_build_ps1, docs_build_and_install_install_vm_ps1, docs_build_and_install_check_endpoints_ps1, docs_build_and_install_glitch_test, docs_build_and_install_cable_recovery_test [INFERRED 0.85]
- **Embedded WebView Frontend Pipeline** — crates_astral_app_ui_index_html_document, crates_astral_app_ui_index_main_tsx_entry [INFERRED 0.85]
- **Monitor Toggle vs Virtual Mic / Independent Output Flow** — docs_architecture_shadow_output_buses, docs_usage_and_troubleshooting_virtual_mic_workflow, docs_usage_and_troubleshooting_independent_output_workflow, readme_output_monitoring_split [INFERRED 0.85]
- **Safe Plugin Lifecycle and Teardown** — crates_astral_plugin_host_readme_try_prepare, crates_astral_plugin_host_readme_fxslot, crates_astral_plugin_host_readme_infallible_prepare, crates_astral_plugin_host_readme_failure_flag, crates_astral_plugin_host_readme_retired_chain, crates_astral_plugin_host_readme_control_thread, crates_astral_plugin_host_readme_realtime_constraints [INFERRED 0.85]
- **Virtual Cable Bridge Loop (mixer strips -> shared mapping -> driver endpoints)** — crates_astral_app_readme_virtual_cable_strip_assignment, driver_sysvad_readme_audio_bridge_shared_memory, driver_sysvad_readme_astral_shm_h, driver_sysvad_readme_client_claim_crash_recovery, driver_sysvad_readme_astralaudiovad_driver [INFERRED 0.85]

## Communities (151 total, 20 thin omitted)

### Community 0 - "WaveRT Stream Processing"
Cohesion: 0.03
Nodes (46): CMiniportWaveRTStream, m_bCapture, m_bEoSReceived, m_bLastBufferRendered, m_bLfxEnabled, m_bUnregisterStream, m_CableIndex, m_captureGeneration (+38 more)

### Community 1 - "VST Host Shared Audio Memory"
Cohesion: 0.06
Nodes (36): attach_bounds_and_fault(), AudioClient, CAP, CreateEventW(), CreateFileMappingW(), Event, fifo_wrap(), GetLastError() (+28 more)

### Community 2 - "VST Host Worker Control"
Cohesion: 0.10
Nodes (16): Command, Control, decode(), editor_and_crash_notifications_are_independent(), Worker, exchange(), Handle, handle() (+8 more)

### Community 3 - "WaveRT Miniport Core"
Cohesion: 0.04
Nodes (26): CMiniportWaveRT, m_bGfxEnabled, m_CableIndex, m_DeviceFlags, m_DeviceFormatsAndModes, m_DeviceFormatsAndModesCount, m_DeviceFormatsAndModesIrql, m_DeviceFormatsAndModesLock (+18 more)

### Community 4 - "Cable Client Counters"
Cohesion: 0.08
Nodes (26): BusId, ChannelId, NodeId, Bus, Input, Binding, cable_status(), CableError (+18 more)

### Community 5 - "App Binding Triggers"
Cohesion: 0.14
Nodes (38): cancel_binding_learn(), change(), clear_all_bindings(), configure_midi(), copy_insert(), create_empty_scene(), delete_scene(), dispatch_binding_target() (+30 more)

### Community 6 - "WASAPI Audio Sessions"
Cohesion: 0.06
Nodes (17): CLSID_MMDEVICE_ENUMERATOR, display_name_prefers_literal_then_exe_stem_then_pid(), format_policy_endpoint_id(), formats_policy_endpoint_id_idempotently(), guid(), IID_IAUDIO_SESSION_CONTROL2, IID_IAUDIO_SESSION_MANAGER2, IID_IMMDEVICE_ENUMERATOR (+9 more)

### Community 7 - "Engine Console Routing"
Cohesion: 0.09
Nodes (26): append_monitor_routes(), BLOCK, ChainSettings, channel_input_source(), channel_mode(), channel_output_source(), ChannelSettings, Device (+18 more)

### Community 8 - "Frontend Icons"
Cohesion: 0.09
Nodes (38): AudioLines, FolderOpen, GripVertical, Headphones, LayoutGrid, PanelLeft, Plus, Save (+30 more)

### Community 9 - "Frontend Scene Actions"
Cohesion: 0.11
Nodes (40): ScenesPanel(), Action, AppBinding, AppSelection, Binding, bindingListeners, BindingsState, bindingsState (+32 more)

### Community 10 - "Sample Hardware Registers"
Cohesion: 0.08
Nodes (15): CSimpleAudioSampleHW::bGetDevSpecific(), CSimpleAudioSampleHW::GetMixerMux(), CSimpleAudioSampleHW::iGetDevSpecific(), CSimpleAudioSampleHW::MixerReset(), CSimpleAudioSampleHW::uiGetDevSpecific(), CSimpleAudioSampleHW, CSimpleAudioSampleHW::CSimpleAudioSampleHW(), m_bDevSpecific (+7 more)

### Community 11 - "Engine Mixer Channels"
Cohesion: 0.08
Nodes (16): ChannelMode, Left, Mono, Right, Stereo, ChannelStrip, Fader, Meter (+8 more)

### Community 12 - "App Session Editing"
Cohesion: 0.13
Nodes (5): Audio, file_targets_and_slot_moves(), move_slot(), restore_session(), Result

### Community 13 - "Glitch Test Harness"
Cohesion: 0.09
Nodes (21): isolated_scene(), live_three_cables(), loaded(), AMP, clean_quantized_tones_survive_wrap(), device(), endpoints(), Frame (+13 more)

### Community 14 - "Plugin Module Inspection"
Cohesion: 0.12
Nodes (8): control(), inspect(), lifecycle_jobs_share_a_dedicated_thread(), pro_q_sidechain(), Result, Vst3Editor, Call, Vst3Plugin

### Community 15 - "WaveRT Stream Buffers"
Cohesion: 0.13
Nodes (20): CMiniportWaveRTStream::AllocateAudioBuffer(), CMiniportWaveRTStream::AllocateBufferWithNotification(), CMiniportWaveRTStream::FreeAudioBuffer(), CMiniportWaveRTStream::FreeBufferWithNotification(), CMiniportWaveRTStream::GetClockRegister(), CMiniportWaveRTStream::GetHWLatency(), CMiniportWaveRTStream::GetOutputStreamPresentationPosition(), CMiniportWaveRTStream::GetPacketCount() (+12 more)

### Community 16 - "Frontend App Actions"
Cohesion: 0.07
Nodes (33): Action, AddBus, AddInput, AddOutput, AppSource, ChannelColor, ChannelFxBypass, Device (+25 more)

### Community 17 - "App Tray and Latency"
Cohesion: 0.06
Nodes (13): AUTOSAVE_DEBOUNCE, build_tray_menu(), cable_status(), get_state_snapshot(), list_app_audio_sessions(), list_bindings(), list_input_devices(), list_output_devices() (+5 more)

### Community 18 - "App State and Editing"
Cohesion: 0.14
Nodes (30): DeleteBus, OutputDevice, Rename, Save, add_persist_and_delete_extra_inputs(), AppState, cable_identity_survives_alias_edits_and_conflicts_are_atomic(), channel_color_persists_defaults_and_rejects_invalid() (+22 more)

### Community 19 - "Engine Mixer Tests"
Cohesion: 0.15
Nodes (30): Group, Output, MixerGraph, chain(), channel_merge_aligns_capture_with_cumulative_upstream_latency(), channel_modes_apply_before_inserts(), compensation_clamps_at_ceiling(), fx_bypass_skips_chain_and_preserves_slot_bypass() (+22 more)

### Community 20 - "Plugin Instance Controller"
Cohesion: 0.10
Nodes (7): Controller, Instance, pro_q_editor_state_reaches_playback(), pro_q_live_gain(), processing(), AuxInput, Vst3State

### Community 21 - "Frontend Cable Controls"
Cohesion: 0.10
Nodes (35): Cable, Mic, Pin, Power, RefreshCw, Route, useCableMonitor(), poll() (+27 more)

### Community 22 - "VST3 Parameter Edits"
Cohesion: 0.10
Nodes (6): Changes, Edits, EMPTY, Point, EnumValue, signed()

### Community 23 - "VST Host IPC Client"
Cohesion: 0.09
Nodes (17): Client, ClientError, Closed, Exited, Frame, Io, Shutdown, Timeout (+9 more)

### Community 24 - "App Pool Assignment"
Cohesion: 0.17
Nodes (18): app(), AppBinding, AppPool, AppSelection, assign_to(), EndpointRouter, falls_back_to_duplex_cable_when_all_others_busy(), hot_swap_recovers_stale_pid_via_exe_path_and_resets_multi_process_app() (+10 more)

### Community 25 - "IO Audio Devices"
Cohesion: 0.11
Nodes (23): list_devices(), smoke(), AudioDevice, default_device(), DeviceError, Backend, Enumeration, Formats (+15 more)

### Community 26 - "Engine Plugin Runtime"
Cohesion: 0.08
Nodes (6): AudioPlugin, FxSlot, SlotControls, KeyProbe, Latent, PluginInfo

### Community 27 - "Chain Sidechain Processing"
Cohesion: 0.11
Nodes (15): ChainError, Incompatible, InvalidBlock, InvalidConfig, Shared, FxChain, MixerFxControl, Affine (+7 more)

### Community 28 - "Console Recovery"
Cohesion: 0.12
Nodes (7): Audio, Counter, Key, Prepared, Processor, publication_keeps_neighbor_dsp_state(), Recovery

### Community 29 - "Driver Adapter Lifecycle"
Cohesion: 0.07
Nodes (13): CAdapterCommon, CAdapterCommon::ConnectTopologies(), m_AdapterInstances, m_dwIdleRequests, m_pDeviceObject, m_PowerState, m_pPhysicalDeviceObject, m_pPortClsEtwHelper (+5 more)

### Community 30 - "Driver Common Definitions"
Cohesion: 0.07
Nodes (20): CONNECTIONTYPE, CONTOSO_SUPPORTEDPATTERNSVALUE, IAdapterCommon, PHYSICALCONNECTIONTABLE, _PHYSICALCONNECTIONTABLE, eType, ulTopology, ulWave (+12 more)

### Community 31 - "MicArray Topology"
Cohesion: 0.13
Nodes (12): CMicArrayMiniportTopology, CMicArrayMiniportTopology::DataRangeIntersection(), CMicArrayMiniportTopology::GetDescription(), CMicArrayMiniportTopology::Init(), m_DeviceType, CMicArrayMiniportTopology::NonDelegatingQueryInterface(), CreateMicArrayMiniportTopology(), FloatToFixedPoint16_16() (+4 more)

### Community 32 - "Sample Topology"
Cohesion: 0.10
Nodes (14): CMiniportTopologySimpleAudioSample, m_AdapterCommon, m_DeviceMaxChannels, m_FilterDescriptor, m_Hardware, m_PortEvents, CMiniportTopologySimpleAudioSample::AddEventToEventList(), CMiniportTopologySimpleAudioSample::CMiniportTopologySimpleAudioSample() (+6 more)

### Community 33 - "VST Host IPC Protocol"
Cohesion: 0.11
Nodes (17): exchange(), main(), malformed_command_does_not_desynchronize_pipe(), serve(), buffer(), encode(), FrameError, Io (+9 more)

### Community 34 - "Frontend Dependencies"
Cohesion: 0.09
Nodes (29): dependencies, @dnd-kit/core@^6.3.1, react@^19.3.1, react-dom@^19.3.1, @tauri-apps/api@^2.13.0, devDependencies, prettier@^3.10.3, tailwindcss@^4.3.5 (+21 more)

### Community 35 - "VST Host Audio Control"
Cohesion: 0.15
Nodes (10): Audio, Editor, Slot, control(), error(), plugin_error(), Session, Response (+2 more)

### Community 36 - "Sandboxed Plugin Chain"
Cohesion: 0.10
Nodes (9): binary(), enter_bundle(), Exit, Loaded, Module, normalize_path(), string(), strip_windows_verbatim() (+1 more)

### Community 37 - "App Hotkey Bindings"
Cohesion: 0.07
Nodes (3): ALLOWED_MODS, WM_RELOAD_HOTKEYS, WM_STOP_HOTKEYS

### Community 38 - "Workspace Crate Docs"
Cohesion: 0.11
Nodes (15): arc-swap, astral-app, astral-engine, astral-io, astral-plugin-host, AstralAudio Agent Guidelines & Skills, cargo clippy --workspace --all-targets -- -D warnings, cargo fmt --check (+7 more)

### Community 39 - "Engine Chain Presets"
Cohesion: 0.09
Nodes (19): CHANNEL_COLORS, ChannelPreset, deserialize(), RawChannelPreset, Role, Group, Input, Output (+11 more)

### Community 40 - "Engine Mixer Layout"
Cohesion: 0.11
Nodes (11): Layout, MixerControl, Route, RoutingError, Busy, Cycle, InvalidRoute, SendTap (+3 more)

### Community 41 - "VST3 Sidechain Tests"
Cohesion: 0.10
Nodes (6): ALLOCATOR, Counter, mixer_to_vst3_does_not_allocate(), Probe, probe(), stereo_and_aux_blocks_do_not_allocate()

### Community 42 - "SHM Active Probe"
Cohesion: 0.14
Nodes (14): main(), print_snapshot(), fill_tone(), main(), report(), tone_is_continuous_across_batches(), USAGE, main() (+6 more)

### Community 43 - "VST3 Instance Host"
Cohesion: 0.11
Nodes (6): AUDIO, Host, INPUT, MODE, open_editor_gain_reaches_next_block_and_survives_close(), OUTPUT

### Community 44 - "Mixer README Docs"
Cohesion: 0.10
Nodes (22): AstralAudio Windows Mixer (Tauri App), Embedded Mixer Asset Build (npm ui build), astral-io glitch_test Example, live_three_cables Isolation Test, Strip Reorder and Send Drag Routing UX, test-3-cables.json Three-Cable Loopback Scene, v1 Session Format, Virtual Cable Strip Assignment (+14 more)

### Community 45 - "Live Stream Input Routing"
Cohesion: 0.12
Nodes (14): FeedTarget, Group, Input, InputSource, Default, Device, None, Missing (+6 more)

### Community 46 - "SHM Server Claim"
Cohesion: 0.17
Nodes (12): AstralShmServer, mapping_error(), probe(), shm_duplex(), ShmError, AccessDenied, Busy, Incompatible (+4 more)

### Community 47 - "Driver COM Pointers"
Cohesion: 0.08
Nodes (14): Port, bleed, capture, client, device, frames, hits, oldLevel (+6 more)

### Community 48 - "WaveRT Capture Packets"
Cohesion: 0.09
Nodes (23): CapturePacket, counter, firstSignal, startQpc, unpublished, CaptureStats, busyReads, busyTimers (+15 more)

### Community 49 - "Shared Memory v2 Client"
Cohesion: 0.13
Nodes (9): enable(), load(), main(), route(), run(), store(), View, pool (+1 more)

### Community 50 - "Bindings Store Persistence"
Cohesion: 0.10
Nodes (19): Binding, bindings_json_round_trip_replace_remove_and_fallback(), BindingsStore, BindingTarget, ChannelFader, ChannelFxBypass, ChannelMute, ChannelPan (+11 more)

### Community 51 - "Driver Endpoint Minipairs"
Cohesion: 0.08
Nodes (21): _ENDPOINT_MINIPAIR, CableIndex, DeviceFlags, DeviceMaxChannels, DeviceType, PhysicalConnectionCount, PhysicalConnections, PinDeviceFormatsAndModes (+13 more)

### Community 52 - "WaveRT Miniport Pins"
Cohesion: 0.19
Nodes (9): CMiniportWaveRT::DataRangeIntersection(), CMiniportWaveRT::GetDescription(), CMiniportWaveRT::GetDeviceDescription(), CMiniportWaveRT::GetModes(), CMiniportWaveRT::NewStream(), CMiniportWaveRT::NonDelegatingQueryInterface(), CreateMiniportWaveRTSimpleAudioSample(), PropertyHandler_GenericPin() (+1 more)

### Community 53 - "App State Persistence"
Cohesion: 0.12
Nodes (5): compute_latency(), LatencyInfo, Console, latency_calculation_and_zero_rate_fallback(), service()

### Community 54 - "Live Stream Buffers"
Cohesion: 0.12
Nodes (18): pool(), LiveError, Buffer, Build, Cable, Chain, Formats, Play (+10 more)

### Community 55 - "Live Timing Diagnostics"
Cohesion: 0.15
Nodes (15): best_config(), capture(), CaptureSlot, configuration(), Frame, open_sink(), OutputPlan, OutputSink (+7 more)

### Community 56 - "Plugin Hosting Docs"
Cohesion: 0.13
Nodes (20): astral-app --list-plugins / --test-plugin, clack-host / clack-extensions 0.2.0 and clap-sys 0.5.0, CLAP Hosting, CLAP and VST3 Hosting, CLAP Stereo Port Requirement, ClapPlugin, Per-Instance Control Thread, FxSlot (+12 more)

### Community 57 - "Engine FX Chain Swap"
Cohesion: 0.18
Nodes (6): AudioChain, Chain, ChainControl, ChainPublisher, Handoff, Handoff<T>

### Community 58 - "Audio Device Plugin Chain"
Cohesion: 0.11
Nodes (7): run(), Gain, main(), monitor(), run(), test_plugin(), timing()

### Community 59 - "CLAP Audio Buffers"
Cohesion: 0.11
Nodes (4): insufficient_scratch_skips_native_call(), Main, stereo_ports_respect_pairing_and_block_length(), with_stereo_buffers()

### Community 60 - "IO Shared Memory ABI"
Cohesion: 0.09
Nodes (4): ABI_VERSION, CLIENT, telemetry!, View

### Community 61 - "App Audio Errors"
Cohesion: 0.15
Nodes (17): WindowsEndpointRouter, AppAudioError, CableEndpointNotFound, Com, InvalidCable, InvalidEndpoint, PolicyUnavailable, Unsupported (+9 more)

### Community 62 - "Cable Client Counters"
Cohesion: 0.17
Nodes (5): Samples, CableId, Client, MockServer, Slot

### Community 63 - "Speaker Topology Filter"
Cohesion: 0.10
Nodes (5): PropertyHandler_SpeakerTopoFilter(), PropertyHandler_SpeakerTopology(), CMiniportTopology, m_DeviceType, PCMiniportTopology

### Community 64 - "Window DPI Chrome"
Cohesion: 0.11
Nodes (6): client_correction_preserves_measured_chrome(), corrected_outer(), procedure(), resize(), STYLE, Window

### Community 65 - "CLAP Editor Hosting"
Cohesion: 0.13
Nodes (13): ClapEditor, ClapError, Config, Disconnected, Editor, Io, Layout, Missing (+5 more)

### Community 66 - "VST3 Message Attributes"
Cohesion: 0.24
Nodes (6): Attributes, Value, Binary, Float, Integer, Text

### Community 67 - "Editor Mirror Messages"
Cohesion: 0.18
Nodes (8): Block, CAPACITY, editor_drains_stereo_and_discards_old_monitor_audio(), Feed, FRAMES, pump(), Session, Tap

### Community 68 - "Frontend Context Menu"
Cohesion: 0.16
Nodes (19): bindingMenuItems(), closeMenu(), ColorSwatch, ContextMenu(), controlMenuProps(), emit(), hasOpenMenu(), isEditableTarget() (+11 more)

### Community 69 - "Adapter Subdevice Install"
Cohesion: 0.17
Nodes (13): CAdapterCommon::CacheSubdevice(), CAdapterCommon::CreateAudioInterfaceWithProperties(), CAdapterCommon::DisconnectTopologies(), CAdapterCommon::Init(), CAdapterCommon::InstallSubdevice(), CAdapterCommon::MigrateDeviceInterfaceTemplateParameters(), CAdapterCommon::PowerChangeState(), CAdapterCommon::QueryPowerChangeState() (+5 more)

### Community 70 - "Plugin Audio Bus Buffers"
Cohesion: 0.14
Nodes (6): SAMPLE, AuxBuffers, Buffers, Control, Job, reuses_stereo_buses_and_resets_silence_flags()

### Community 71 - "App Autostart Registry"
Cohesion: 0.12
Nodes (6): is_enabled(), RUN_KEY, set_enabled(), startup_command(), VALUE_NAME, wide()

### Community 72 - "Render Device Checks"
Cohesion: 0.27
Nodes (10): active_render_devices(), check(), ComPtr, create_enumerator(), device_friendly_name(), device_id(), for_each_app_session(), PolicyConfig (+2 more)

### Community 73 - "CLAP Plugin Hosting"
Cohesion: 0.15
Nodes (4): ClapPlugin, Prepare, Retire, parameters()

### Community 74 - "COM Wrapper Streams"
Cohesion: 0.19
Nodes (4): check(), capture(), restore(), Stream

### Community 75 - "Driver Cable Slots"
Cohesion: 0.22
Nodes (12): acquire(), connected(), decode(), encode(), endpoint(), increment(), ProcessLifetime(), publish() (+4 more)

### Community 76 - "Driver Adapter Device"
Cohesion: 0.23
Nodes (12): AstralStop(), AddDevice(), DriverEntry(), DriverUnload(), fnPcDriverUnload, InstallAllCaptureFilters(), InstallAllRenderFilters(), InstallEndpointCaptureFilters() (+4 more)

### Community 77 - "IO Shared Memory ABI"
Cohesion: 0.12
Nodes (10): ABI_VERSION, CABLE_COUNT, CAPTURE_ACTIVE, ENABLED, MAPPING_SIZE, PoolSnapshot, RENDER_ACTIVE, SECTION (+2 more)

### Community 78 - "Plugin Scan Defaults"
Cohesion: 0.15
Nodes (7): default_paths(), discover(), discovers_nested_files_and_treats_bundles_as_leaves(), index(), normalize(), open(), scan_plugins()

### Community 79 - "Topology Miniport"
Cohesion: 0.21
Nodes (8): CMiniportTopology::DataRangeIntersection(), CMiniportTopology::GetDescription(), CMiniportTopology::Init(), CMiniportTopology::NonDelegatingQueryInterface(), CMiniportTopology::PropertyHandlerJackDescription(), CMiniportTopology::PropertyHandlerJackDescription2(), CreateMiniportTopologySimpleAudioSample(), PropertyHandler_Topology()

### Community 80 - "Architecture Document"
Cohesion: 0.18
Nodes (15): Architecture Document, astral-app Crate, astral-engine Crate, astral-io Crate, astral-plugin-host Crate, CLAP Hosting per-Instance Control Thread, Single Native Editor Lifecycle, Handoff Retired Ring and Deferred Drop (+7 more)

### Community 81 - "Shared Memory Layout"
Cohesion: 0.12
Nodes (5): .NAME, Layout, .NAME, Pool, .NAME

### Community 82 - "VST3 Editor Resize"
Cohesion: 0.23
Nodes (3): Frame, resize(), run()

### Community 83 - "Topology Property Handler"
Cohesion: 0.38
Nodes (12): CMiniportTopologySimpleAudioSample::PropertyHandlerGeneric(), GetWaveFormatEx(), PropertyHandler_BasicSupport(), PropertyHandler_BasicSupportMute(), PropertyHandler_BasicSupportPeakMeter2(), PropertyHandler_BasicSupportVolume(), PropertyHandler_CpuResources(), PropertyHandler_Mute() (+4 more)

### Community 84 - "Adapter Common Cleanup"
Cohesion: 0.15
Nodes (6): CAdapterCommon::Cleanup(), CAdapterCommon::EmptySubdeviceCache(), CAdapterCommon::QueryDeviceCapabilities(), CopyRegistryKey(), CopyRegistryValues(), MINIPAIR_UNKNOWN

### Community 85 - "Live Timing Diagnostics"
Cohesion: 0.24
Nodes (6): calibrate(), counter(), Diagnostics, DurationUs, Stats, Timing

### Community 86 - "Cable Scene Tests"
Cohesion: 0.25
Nodes (6): endpoints(), main(), Meter, mixer(), Result, Worker

### Community 87 - "Frontend Cable Routing"
Cohesion: 0.18
Nodes (7): CableStatus, Channel, Level, assigned(), astralCable(), cableSlots(), xrunSummary()

### Community 88 - "Shared Memory Client"
Cohesion: 0.21
Nodes (4): AstralShm, AstralShmClient, Counter, Ring

### Community 89 - "Plugin Host Loader"
Cohesion: 0.15
Nodes (6): ClapLoader, PluginFormat, Clap, Vst3, PluginLoader, Vst3Loader

### Community 90 - "Engine Chain Presets"
Cohesion: 0.28
Nodes (8): ChainPreset, mixed_chain_round_trip(), PresetError, Invalid, Io, Json, Version, version()

### Community 92 - "VST Host Protocol Messages"
Cohesion: 0.13
Nodes (15): Request, AttachAudio, CloseEditor, DetachAudio, EditorStatus, GetInfo, GetParam, GetState (+7 more)

### Community 93 - "Build and Install Docs"
Cohesion: 0.17
Nodes (14): Embedded Mixer Frontend (React/Vite/Tailwind), Tauri IPC Commands and Backend Events, Build and Install Document, build.ps1 Driver Package Build, Test Certificate Trust (Root + TrustedPublisher), Ignored Live and Plugin Tests, install_vm.ps1 Install/Update/Uninstall, Build Prerequisites (Rust 2024, Node 24, WebView2, WDK) (+6 more)

### Community 94 - "Driver Format Tables"
Cohesion: 0.14
Nodes (6): CableNames, captureTopo, captureWave, renderTopo, renderWave, InitializeCableEndpoints()

### Community 95 - "Frontend Drag Context"
Cohesion: 0.15
Nodes (11): ChainDragContext, computeSide(), Drags(), DropContext, DropSide, Handle(), Indicator, SlotCopyContext (+3 more)

### Community 96 - "Usage and Troubleshooting Docs"
Cohesion: 0.20
Nodes (14): AppPool Cable Pool Selection and Rollback, CableRoutes Single Render/Capture Owner Rule, 48 kHz Clock Selection and Block Size Negotiation, Windows.Media.Internal.AudioPolicyConfig Endpoint Switching, IAudioSessionManager2 Session Enumeration, Resetting Per-App Audio Endpoints After Crash, CableError::Rate 48 kHz Clock Failure, All 8 Virtual Cables in Use (+6 more)

### Community 97 - "Configuration Docs"
Cohesion: 0.20
Nodes (13): Atomic JSON Writes (temp + sync_all + rename), HKCU Run Key Autostart Entry, bindings.json Hotkeys and MIDI, Settings::config_dir Base Directory, Configuration Reference Document, last_session.json Auto-Saved Session, PresetSlot Plugin State Serialization, Named Scenes Directory and Sanitization (+5 more)

### Community 98 - "Channel Preset Encoding"
Cohesion: 0.21
Nodes (5): lookup(), node(), write_atomic(), Fader, autosave_atomic_restore_and_corrupt_fallback()

### Community 99 - "MIDI Manager Callbacks"
Cohesion: 0.18
Nodes (8): list_midi_inputs(), midi_trigger_matches(), MidiCallback, MidiCallbackCtx, MidiEvent, MidiManager, OpenMidi, utf16_cstr()

### Community 100 - "Engine Plan Layout"
Cohesion: 0.27
Nodes (7): Node, inherit_sends(), mix(), Plan, SendOp, Sidechain, Step

### Community 102 - "MIDI CC Mappings"
Cohesion: 0.21
Nodes (12): format_midi_label(), midi_cc_to_fader(), midi_cc_to_pan(), midi_cc_to_unit(), midi_cc_to_wet(), midi_in_proc(), midi_is_toggle_on(), midi_mapping_curves_parse_and_thresholds() (+4 more)

### Community 103 - "VST Host Control Commands"
Cohesion: 0.26
Nodes (9): activate(), Activation, Load, Command, Close, ControlJob, Exclusive, initialize() (+1 more)

### Community 104 - "CLAP Editor Lifecycle"
Cohesion: 0.24
Nodes (3): flush_inactive(), Host, run()

### Community 105 - "Driver Architecture Docs"
Cohesion: 0.17
Nodes (12): AstralAudioVad Driver and 8 Endpoint Pairs, Capture Ring Priming (960 frames), Generation-Acked Enable/Disable Handshake, Legacy SHM ABI v1 Layout, SHM ABI v2 Layout, Single-Client SHM Ownership (pool_flags + owner_pid), StereoResampler with Drift Control, Cable Recovery Crash Test (+4 more)

### Community 106 - "Driver Interfaces"
Cohesion: 0.17
Nodes (9): DECLARE_INTERFACE_(), ENDPOINT_MINIPAIR, PENDPOINT_MINIPAIR, PFNCREATEMINIPORT, PIN_DEVICE_FORMATS_AND_MODES, PMODE_AND_DEFAULT_FORMAT, PPIN_DEVICE_FORMATS_AND_MODES, PSIMPLEAUDIOSAMPLE_DEVPROPERTY (+1 more)

### Community 107 - "Crate Overview Docs"
Cohesion: 0.20
Nodes (12): astral-app Desktop Mixer, astral-engine Lock-Free DSP Engine, astral-io Hardware I/O Crate, astral-plugin-host VST3/CLAP Host, Automatic Cable Pooling, astral-app CLI Modes, Per-Path Plugin Delay Compensation, Per-App Source Routing (+4 more)

### Community 108 - "Routing Matrix UI"
Cohesion: 0.35
Nodes (10): gainDb(), roleBadge(), RoutingMatrix(), shortDb(), trimGain(), wouldCreateCycle(), adjust(), control() (+2 more)

### Community 109 - "HString Ownership"
Cohesion: 0.25
Nodes (7): HString, OwnedHString, RoGetActivationFactory(), take_hstring(), WindowsCreateString(), WindowsDeleteString(), WindowsGetStringRawBuffer()

### Community 110 - "SHM Open Errors"
Cohesion: 0.24
Nodes (6): probe(), A, all_eight_duplex_rings_wrap_and_isolate_xruns(), B, disabled_and_rapid_transitions_gate_each_direction(), ownership_validation_and_read_only_probe()

### Community 111 - "Plugin Resolution and Presets"
Cohesion: 0.27
Nodes (7): PresetSlot, Resolution, Found, MissingPlugin, resolution_priority(), inspect(), PluginInfo

### Community 113 - "VST3 Hosting Errors"
Cohesion: 0.18
Nodes (8): Parameter, Vst3Error, Config, Disconnected, Io, Layout, Library, Missing

### Community 114 - "VST Host Worker Tests"
Cohesion: 0.27
Nodes (9): BIN, control_session(), crash_and_reload(), LIMIT, load(), pro_q_state(), sandbox_load_errors(), sandbox_pro_q_insert() (+1 more)

### Community 115 - "Driver Solution Layout"
Cohesion: 0.22
Nodes (5): package, Filters, Inc, Main, Utilities

### Community 116 - "Adapter Subdevice Cache"
Cohesion: 0.22
Nodes (4): CAdapterCommon::GetCachedSubdevice(), CAdapterCommon::GetFilters(), CAdapterCommon::InstallEndpointFilters(), CAdapterCommon::RemoveEndpointFilters()

### Community 117 - "Sandboxed Plugin Chain"
Cohesion: 0.24
Nodes (6): Editor, Clap, Sandbox, Vst3, instantiate(), Loaded

### Community 119 - "App State Persistence"
Cohesion: 0.33
Nodes (8): delete_scene(), existing_scene_path(), is_reserved_windows_name(), MAX_SCENE_NAME_LEN, sanitize_blocks_traversal_strips_invalid_and_rejects_empty(), sanitize_scene_name(), save_scene(), scene_path()

### Community 120 - "Frontend TypeScript Config"
Cohesion: 0.20
Nodes (9): compilerOptions, jsx, module, moduleResolution, skipLibCheck, strict, target, types (+1 more)

### Community 121 - "Resampling Delay Lines"
Cohesion: 0.40
Nodes (5): cubic(), fill_steers_consumption_smoothly(), InvalidRate, one_second_in_both_directions(), StereoResampler

### Community 122 - "Driver Device Properties"
Cohesion: 0.20
Nodes (5): _SIMPLEAUDIOSAMPLE_DEVPROPERTY, Buffer, BufferSize, PropertyKey, Type

### Community 124 - "Miniport List Entries"
Cohesion: 0.20
Nodes (6): _MINIPAIR_UNKNOWN, ListEntry, MiniportInterface, Name, PortInterface, PowerInterface

### Community 125 - "WaveRT Notification Lists"
Cohesion: 0.20
Nodes (7): CMiniportWaveRT, NotificationListEntry, _NotificationListEntry, ListEntry, NotificationEvent, PCMiniportWaveRT, PCMiniportWaveRTStream

### Community 126 - "Hotkey Manager"
Cohesion: 0.22
Nodes (4): HotkeyCallback, HotkeyManager, HotkeySpec, HotkeyState

### Community 128 - "Driver Mode Formats"
Cohesion: 0.22
Nodes (8): MODE_AND_DEFAULT_FORMAT, _PIN_DEVICE_FORMATS_AND_MODES, ModeAndDefaultFormat, ModeAndDefaultFormatCount, PinType, WaveFormats, WaveFormatsCount, PINTYPE

### Community 129 - "VST Host Parameter Protocol"
Cohesion: 0.25
Nodes (8): Payload, Ack, Editor, Info, Params, Pong, State, Value

### Community 134 - "Adapter Power and Interface"
Cohesion: 0.33
Nodes (3): PADAPTERCOMMON, CAdapterCommon::NonDelegatingQueryInterface(), CAdapterCommon::WriteEtwEvent()

### Community 136 - "VST Host Worker Health"
Cohesion: 0.40
Nodes (4): Health, Crashed, Ok, Reloading

### Community 137 - "Usage and Troubleshooting Docs"
Cohesion: 0.40
Nodes (5): Real vs Shadow Output Buses, app_state.json Global Preferences, Independent Headphones Output Bus, Mix Mic + App into a Virtual Mic, Output Monitoring Split (Shadow Buses)

### Community 139 - "Driver Format GUIDs"
Cohesion: 0.40
Nodes (3): _MODE_AND_DEFAULT_FORMAT, DefaultFormat, Mode

### Community 140 - "Workspace Crate Dependencies"
Cohesion: 0.80
Nodes (5): astral-app, astral-engine, astral-io, astral-plugin-host, astral-vst-host

### Community 141 - "Frontend Send Drag"
Cohesion: 0.50
Nodes (4): Drag, Channel, Plugin, Send

### Community 142 - "WaveRT Header Declarations"
Cohesion: 0.50
Nodes (3): CMiniportWaveRTStream, PCMiniportWaveRT, PCMiniportWaveRTStream

## Knowledge Gaps
- **355 isolated node(s):** `m_bCapture`, `m_bEoSReceived`, `m_bLastBufferRendered`, `m_bLfxEnabled`, `m_bUnregisterStream` (+350 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1086 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **20 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `_MODE_AND_DEFAULT_FORMAT` connect `Driver Format GUIDs` to `Driver Interfaces`?**
  _High betweenness centrality (0.195) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `CMiniportWaveRT` (e.g. with `CreateMiniportWaveRTSimpleAudioSample()` and `PropertyHandler_GenericPin()`) actually correct?**
  _`CMiniportWaveRT` has 4 INFERRED edges - model-reasoned connections that need verification._
- **What connects `m_bCapture`, `m_bEoSReceived`, `m_bLastBufferRendered` to the rest of the system?**
  _355 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `WaveRT Stream Processing` be split into smaller, more focused modules?**
  _Cohesion score 0.02857142857142857 - nodes in this community are weakly interconnected._
- **Why does `CMiniportWaveRTStream` connect `WaveRT Stream Processing` to `WaveRT Capture Publish`, `WaveRT Capture Packets`, `WaveRT Stream Buffers`, `WaveRT Miniport Pins`, `WaveRT Notification Lists`?**
  _High betweenness centrality (0.033) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `Audio` (e.g. with `Fader` and `Console`) actually correct?**
  _`Audio` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `VST Host Shared Audio Memory` be split into smaller, more focused modules?**
  _Cohesion score 0.05921325051759834 - nodes in this community are weakly interconnected._