# Graph Report - AstralAudio  (2026-12-22)

## Corpus Check
- 89 files · ~100,310 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 2651 nodes · 5769 edges · 128 communities (109 shown, 19 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 318 edges (avg confidence: 0.78)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Engine Plugin Runtime
- WaveRT Stream Processing
- Live Timing Diagnostics
- WaveRT Miniport Core
- App Binding Triggers
- Sample Hardware Registers
- WASAPI Audio Sessions
- Engine Mixer Channels
- Plugin Module Modes
- WaveRT Stream Buffers
- Engine Preset Resolution
- App Tray and Mixer
- Engine Mixer Tests
- VST3 Message Attributes
- Audio Device Enumeration
- VST3 Parameter Edits
- App Channel Routing Types
- Frontend Startup Bindings
- Engine Channel Presets
- Driver Adapter Lifecycle
- Driver Common Definitions
- MicArray Topology
- Sample Topology
- App Hotkey Bindings
- Engine Mixer Control
- Shared Memory Client
- Glitch Test Harness
- Console Routing Monitor
- Plugin Host Controller
- Agent Guidelines Docs
- Frontend Control Primitives
- Frontend Dependencies
- Frontend App Actions
- Frontend Cable Monitor
- App Cable Status
- Shared Memory ABI v2
- Frontend Icons
- Shared Memory v2 Client
- Mixer README Docs
- Driver COM Pointers
- WaveRT Capture Packets
- CLAP Audio Buffers
- Live Stream Buffers
- Plugin Module Binary
- Bindings Store Persistence
- CLAP Editor Hosting
- Driver Endpoint Minipairs
- WaveRT Miniport Pins
- SHM Active Probe
- SHM Client Telemetry
- App Session Encoding
- Plugin Hosting Docs
- Window DPI Chrome
- Driver Stream Start Stop
- Speaker Topology Filter
- Frontend Scenes Panel
- Frontend Layout Groups
- SHM Open Errors
- Cable Client Counters
- Plugin Host Loader
- Plugin Instance Editor
- Cable Routes Snapshot
- App Autostart Registry
- App State Persistence
- App Audio Errors
- Editor Mirror Messages
- Adapter Interface Creation
- IO Audio Device Example
- App Pool Assignment
- Render Device Checks
- COM Wrapper Streams
- Driver Adapter Device
- Topology Miniport
- VST3 Editor Resize
- Latency Calculation
- Frontend Context Menu
- App Binding Pool
- Topology Property Handler
- Adapter Common Cleanup
- Plugin Chain Preset
- CLAP Plugin Hosting
- Chain Preset Persistence
- Driver Format Tables
- Frontend Drag Context
- Routing Matrix UI
- MIDI CC Mappings
- Mixer Node IDs
- Host Lifecycle Messages
- Driver Interfaces
- Channel Preset Slots
- Host Extension Callbacks
- Driver Solution Layout
- Adapter Subdevice Cache
- MIDI Manager Callbacks
- Frontend TypeScript Config
- Resampling Delay Lines
- VST3 Load Process
- Driver Device Properties
- Driver NewDelete
- Miniport List Entries
- WaveRT Notification Lists
- Cable Scene Tests
- Audio Bus Buffers
- Hotkey Manager
- Driver Mode Formats
- HString Ownership
- Shared Memory Layout
- VST3 Error Config
- WaveRT Miniport Init
- Delay Line PDC
- Adapter COM Query
- Frontend Send Drag
- Driver Format GUIDs
- Windows Endpoint Router
- MIDI Input Discovery
- Process Handle Utils
- WaveRT Header Declarations
- Workspace Crate Dependencies
- Engine Signal Modes
- SysVAD Stage 5 Reference

## God Nodes (most connected - your core abstractions)
1. `CMiniportWaveRTStream` - 88 edges
2. `CMiniportWaveRT` - 79 edges
3. `CAdapterCommon` - 59 edges
4. `Action` - 39 edges
5. `locked()` - 38 edges
6. `LiveError` - 34 edges
7. `Console` - 33 edges
8. `AppAudioError` - 33 edges
9. `CSimpleAudioSampleHW` - 32 edges
10. `App()` - 32 edges

## Surprising Connections (you probably didn't know these)
- `live_three_cables Isolation Test` --semantically_similar_to--> `astral-io cable_recovery Example`  [INFERRED] [semantically similar]
  crates/astral-app/README.md → driver/sysvad/README.md
- `astral-io glitch_test Example` --semantically_similar_to--> `astral-io cable_recovery Example`  [INFERRED] [semantically similar]
  crates/astral-app/README.md → driver/sysvad/README.md
- `negotiation_accepts_independent_rates()` --calls--> `configuration()`  [INFERRED]
  crates/astral-io/src/live/tests.rs → crates/astral-io/src/live.rs
- `DriverEntry()` --calls--> `InitializeCableEndpoints()`  [INFERRED]
  driver/sysvad/SimpleAudioSample/Source/Main/adapter.cpp → driver/sysvad/SimpleAudioSample/Source/Filters/minipairs.h
- `test-3-cables.json Three-Cable Loopback Scene` --conceptually_related_to--> `AstralAudioVad Virtual Audio Driver`  [INFERRED]
  crates/astral-app/README.md → driver/sysvad/README.md

## Import Cycles
- 1-file cycle: `crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/lib.rs`
- 1-file cycle: `crates/astral-plugin-host/src/window.rs -> crates/astral-plugin-host/src/window.rs`
- 1-file cycle: `crates/astral-io/src/apps.rs -> crates/astral-io/src/apps.rs`
- 1-file cycle: `crates/astral-io/src/shm/v2.rs -> crates/astral-io/src/shm/v2.rs`
- 1-file cycle: `crates/astral-app/src/mixer.rs -> crates/astral-app/src/mixer.rs`
- 1-file cycle: `crates/astral-app/src/autostart.rs -> crates/astral-app/src/autostart.rs`
- 1-file cycle: `crates/astral-app/src/bindings.rs -> crates/astral-app/src/bindings.rs`
- 2-file cycle: `crates/astral-io/src/live.rs -> crates/astral-io/src/live/cables.rs -> crates/astral-io/src/live.rs`
- 2-file cycle: `crates/astral-plugin-host/src/vst3/edits.rs -> crates/astral-plugin-host/src/vst3/instance.rs -> crates/astral-plugin-host/src/vst3/edits.rs`
- 2-file cycle: `crates/astral-plugin-host/src/vst3/instance.rs -> crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/instance.rs`
- 2-file cycle: `crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/module.rs -> crates/astral-plugin-host/src/vst3/mod.rs`
- 2-file cycle: `crates/astral-plugin-host/src/clap.rs -> crates/astral-plugin-host/src/scan.rs -> crates/astral-plugin-host/src/clap.rs`
- 2-file cycle: `crates/astral-engine/src/lib.rs -> crates/astral-engine/src/swap.rs -> crates/astral-engine/src/lib.rs`
- 3-file cycle: `crates/astral-plugin-host/src/vst3/edits.rs -> crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/instance.rs -> crates/astral-plugin-host/src/vst3/edits.rs`
- 3-file cycle: `crates/astral-plugin-host/src/vst3/instance.rs -> crates/astral-plugin-host/src/vst3/module.rs -> crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/instance.rs`

## Hyperedges (group relationships)
- **Real-Time Audio Safety Constraint Set** — agents_real_time_audio_safety, agents_zero_heap_allocation_rule, agents_zero_lock_rule, agents_zero_syscall_io_panic_rule, agents_retired_object_off_thread_drop, agents_preallocated_f32_slices [EXTRACTED 1.00]
- **AstralAudio Crate Boundary Layering** — agents_dependency_direction, agents_astral_app, agents_astral_engine, agents_astral_io, agents_astral_plugin_host [EXTRACTED 1.00]
- **Zero-Warning Verification Gate** — agents_verification_loop, agents_cargo_fmt_check, agents_cargo_clippy_deny_warnings, agents_cargo_test_workspace [EXTRACTED 1.00]
- **Embedded WebView Frontend Pipeline** — crates_astral_app_ui_index_html_document, crates_astral_app_ui_index_main_tsx_entry [INFERRED 0.85]
- **VST3 Hosting Pipeline** — crates_astral_plugin_host_readme_vst3, crates_astral_plugin_host_readme_vst3plugin, crates_astral_plugin_host_readme_module_sharing, crates_astral_plugin_host_readme_vst3_adapter_details, crates_astral_plugin_host_readme_vst3_crate [EXTRACTED 1.00]
- **CLAP Hosting Pipeline** — crates_astral_plugin_host_readme_clap, crates_astral_plugin_host_readme_clapplugin, crates_astral_plugin_host_readme_clap_stereo_io, crates_astral_plugin_host_readme_clack_host [EXTRACTED 1.00]
- **Safe Plugin Lifecycle and Teardown** — crates_astral_plugin_host_readme_try_prepare, crates_astral_plugin_host_readme_fxslot, crates_astral_plugin_host_readme_infallible_prepare, crates_astral_plugin_host_readme_failure_flag, crates_astral_plugin_host_readme_retired_chain, crates_astral_plugin_host_readme_control_thread, crates_astral_plugin_host_readme_realtime_constraints [INFERRED 0.85]
- **Virtual Cable Bridge Loop (mixer strips -> shared mapping -> driver endpoints)** — crates_astral_app_readme_virtual_cable_strip_assignment, driver_sysvad_readme_audio_bridge_shared_memory, driver_sysvad_readme_astral_shm_h, driver_sysvad_readme_client_claim_crash_recovery, driver_sysvad_readme_astralaudiovad_driver [INFERRED 0.85]
- **Headless Audio Validation Examples and Tests** — crates_astral_app_readme_glitch_test_example, crates_astral_app_readme_live_three_cables_test, driver_sysvad_readme_cable_recovery_example, driver_sysvad_readme_bridge_test_cpp [INFERRED 0.75]
- **Driver Package Build, Signing Trust, and Install Chain** — driver_sysvad_readme_build_ps1, driver_sysvad_readme_test_signing_and_certificate_trust, driver_sysvad_readme_install_vm_ps1, driver_sysvad_readme_astralaudiovad_driver [EXTRACTED 1.00]

## Communities (128 total, 19 thin omitted)

### Community 0 - "Engine Plugin Runtime"
Cohesion: 0.05
Nodes (24): AudioPlugin, ChainError, Incompatible, InvalidBlock, InvalidConfig, Shared, FxChain, FxSlot (+16 more)

### Community 1 - "WaveRT Stream Processing"
Cohesion: 0.03
Nodes (46): CMiniportWaveRTStream, m_bCapture, m_bEoSReceived, m_bLastBufferRendered, m_bLfxEnabled, m_bUnregisterStream, m_CableIndex, m_captureGeneration (+38 more)

### Community 2 - "Live Timing Diagnostics"
Cohesion: 0.08
Nodes (31): output_label(), timing(), best_config(), capture(), CaptureSlot, configuration(), calibrate(), counter() (+23 more)

### Community 3 - "WaveRT Miniport Core"
Cohesion: 0.04
Nodes (26): CMiniportWaveRT, m_bGfxEnabled, m_CableIndex, m_DeviceFlags, m_DeviceFormatsAndModes, m_DeviceFormatsAndModesCount, m_DeviceFormatsAndModesIrql, m_DeviceFormatsAndModesLock (+18 more)

### Community 4 - "App Binding Triggers"
Cohesion: 0.16
Nodes (37): cancel_binding_learn(), change(), clear_all_bindings(), configure_midi(), copy_insert(), create_empty_scene(), delete_scene(), dispatch_binding_target() (+29 more)

### Community 5 - "Sample Hardware Registers"
Cohesion: 0.08
Nodes (15): CSimpleAudioSampleHW::bGetDevSpecific(), CSimpleAudioSampleHW::GetMixerMux(), CSimpleAudioSampleHW::iGetDevSpecific(), CSimpleAudioSampleHW::MixerReset(), CSimpleAudioSampleHW::uiGetDevSpecific(), CSimpleAudioSampleHW, CSimpleAudioSampleHW::CSimpleAudioSampleHW(), m_bDevSpecific (+7 more)

### Community 6 - "WASAPI Audio Sessions"
Cohesion: 0.06
Nodes (16): AppAudioSession, CLSID_MMDEVICE_ENUMERATOR, display_name_prefers_literal_then_exe_stem_then_pid(), format_policy_endpoint_id(), formats_policy_endpoint_id_idempotently(), guid(), IID_IAUDIO_SESSION_CONTROL2, IID_IAUDIO_SESSION_MANAGER2 (+8 more)

### Community 7 - "Engine Mixer Channels"
Cohesion: 0.08
Nodes (16): ChannelMode, Left, Mono, Right, Stereo, ChannelStrip, Fader, Meter (+8 more)

### Community 8 - "Plugin Module Modes"
Cohesion: 0.11
Nodes (10): MODE, SAMPLE, Control, control(), inspect(), Job, lifecycle_jobs_share_a_dedicated_thread(), Result (+2 more)

### Community 9 - "WaveRT Stream Buffers"
Cohesion: 0.13
Nodes (20): CMiniportWaveRTStream::AllocateAudioBuffer(), CMiniportWaveRTStream::AllocateBufferWithNotification(), CMiniportWaveRTStream::FreeAudioBuffer(), CMiniportWaveRTStream::FreeBufferWithNotification(), CMiniportWaveRTStream::GetClockRegister(), CMiniportWaveRTStream::GetHWLatency(), CMiniportWaveRTStream::GetOutputStreamPresentationPosition(), CMiniportWaveRTStream::GetPacketCount() (+12 more)

### Community 10 - "Engine Preset Resolution"
Cohesion: 0.10
Nodes (13): PresetSlot, resolution_priority(), default_paths(), discover(), discovers_nested_files_and_treats_bundles_as_leaves(), index(), inspect(), normalize() (+5 more)

### Community 11 - "App Tray and Mixer"
Cohesion: 0.07
Nodes (13): AUTOSAVE_DEBOUNCE, build_tray_menu(), cable_status(), get_state_snapshot(), list_app_audio_sessions(), list_bindings(), list_input_devices(), list_output_devices() (+5 more)

### Community 12 - "Engine Mixer Tests"
Cohesion: 0.14
Nodes (25): Output, Capture, chain(), channel_merge_aligns_capture_with_cumulative_upstream_latency(), channel_modes_apply_before_inserts(), compensation_clamps_at_ceiling(), fx_bypass_skips_chain_and_preserves_slot_bypass(), graph() (+17 more)

### Community 13 - "VST3 Message Attributes"
Cohesion: 0.12
Nodes (7): Attributes, Message, Value, Binary, Float, Integer, Text

### Community 14 - "Audio Device Enumeration"
Cohesion: 0.11
Nodes (22): list_devices(), AudioDevice, default_device(), DeviceError, Backend, Enumeration, Formats, Name (+14 more)

### Community 15 - "VST3 Parameter Edits"
Cohesion: 0.10
Nodes (6): Changes, Edits, EMPTY, Point, EnumValue, signed()

### Community 16 - "App Channel Routing Types"
Cohesion: 0.17
Nodes (28): ChannelColor, DeleteBus, InputDevice, Mode, OutputDevice, Pan, Rename, Save (+20 more)

### Community 17 - "Frontend Startup Bindings"
Cohesion: 0.09
Nodes (32): BindingsSection(), LearnOverlay(), Action, AppBinding, AppSelection, Binding, bindingListeners, BindingsState (+24 more)

### Community 18 - "Engine Channel Presets"
Cohesion: 0.08
Nodes (22): CHANNEL_COLORS, ChannelPreset, deserialize(), RawChannelPreset, Resolution, Found, MissingPlugin, Role (+14 more)

### Community 19 - "Driver Adapter Lifecycle"
Cohesion: 0.07
Nodes (13): CAdapterCommon, CAdapterCommon::ConnectTopologies(), m_AdapterInstances, m_dwIdleRequests, m_pDeviceObject, m_PowerState, m_pPhysicalDeviceObject, m_pPortClsEtwHelper (+5 more)

### Community 20 - "Driver Common Definitions"
Cohesion: 0.07
Nodes (20): CONNECTIONTYPE, CONTOSO_SUPPORTEDPATTERNSVALUE, IAdapterCommon, PHYSICALCONNECTIONTABLE, _PHYSICALCONNECTIONTABLE, eType, ulTopology, ulWave (+12 more)

### Community 21 - "MicArray Topology"
Cohesion: 0.13
Nodes (12): CMicArrayMiniportTopology, CMicArrayMiniportTopology::DataRangeIntersection(), CMicArrayMiniportTopology::GetDescription(), CMicArrayMiniportTopology::Init(), m_DeviceType, CMicArrayMiniportTopology::NonDelegatingQueryInterface(), CreateMicArrayMiniportTopology(), FloatToFixedPoint16_16() (+4 more)

### Community 22 - "Sample Topology"
Cohesion: 0.10
Nodes (14): CMiniportTopologySimpleAudioSample, m_AdapterCommon, m_DeviceMaxChannels, m_FilterDescriptor, m_Hardware, m_PortEvents, CMiniportTopologySimpleAudioSample::AddEventToEventList(), CMiniportTopologySimpleAudioSample::CMiniportTopologySimpleAudioSample() (+6 more)

### Community 23 - "App Hotkey Bindings"
Cohesion: 0.06
Nodes (3): ALLOWED_MODS, WM_RELOAD_HOTKEYS, WM_STOP_HOTKEYS

### Community 24 - "Engine Mixer Control"
Cohesion: 0.10
Nodes (7): MixerControl, MixerGraph, InputSource, Default, Device, None, LiveStream

### Community 25 - "Shared Memory Client"
Cohesion: 0.15
Nodes (8): AstralShm, AstralShmClient, AstralShmServer, probe(), Ring, Samples, shm_duplex(), View<T>

### Community 26 - "Glitch Test Harness"
Cohesion: 0.13
Nodes (18): AMP, clean_quantized_tones_survive_wrap(), device(), endpoints(), Frame, gaps_ignore_idle_polls_and_coalesced_ticks(), HZ, main() (+10 more)

### Community 27 - "Console Routing Monitor"
Cohesion: 0.16
Nodes (20): append_monitor_routes(), BLOCK, DeviceSettings, empty_session(), follow_monitor_keeps_independent_output_and_cables_active_when_monitor_off(), graph(), initial(), map_monitor_output_ids() (+12 more)

### Community 28 - "Plugin Host Controller"
Cohesion: 0.12
Nodes (7): Controller, Instance, open_editor_gain_reaches_next_block_and_survives_close(), pro_q_editor_state_reaches_playback(), pro_q_live_gain(), processing(), Vst3State

### Community 29 - "Agent Guidelines Docs"
Cohesion: 0.11
Nodes (15): arc-swap, astral-app, astral-engine, astral-io, astral-plugin-host, AstralAudio Agent Guidelines & Skills, cargo clippy --workspace --all-targets -- -D warnings, cargo fmt --check (+7 more)

### Community 30 - "Frontend Control Primitives"
Cohesion: 0.16
Nodes (28): Handle(), useTarget(), GripVertical, Pin, Power, Route, X, Browser (+20 more)

### Community 31 - "Frontend Dependencies"
Cohesion: 0.09
Nodes (27): dependencies, @dnd-kit/core@^6.3.1, react@^19.3.1, react-dom@^19.3.1, @tauri-apps/api@^2.13.0, devDependencies, prettier@^3.10.3, tailwindcss@^4.3.5 (+19 more)

### Community 32 - "Frontend App Actions"
Cohesion: 0.09
Nodes (25): Action, AddBus, AddInput, AddOutput, AppSource, ChannelFxBypass, Device, Disconnect (+17 more)

### Community 33 - "Frontend Cable Monitor"
Cohesion: 0.12
Nodes (20): Cable, Mic, RefreshCw, useCableMonitor(), poll(), actWithError(), CableStatus, cableStatus() (+12 more)

### Community 34 - "App Cable Status"
Cohesion: 0.12
Nodes (18): Binding, cable_status(), CableError, Capture, Driver, Full, Invalid, Rate (+10 more)

### Community 35 - "Shared Memory ABI v2"
Cohesion: 0.08
Nodes (11): ABI_VERSION, CAPTURE_ACTIVE, ENABLED, MAPPING_SIZE, Pool, .NAME, PoolSnapshot, RENDER_ACTIVE (+3 more)

### Community 36 - "Frontend Icons"
Cohesion: 0.16
Nodes (23): AudioLines, FolderOpen, Headphones, LayoutGrid, PanelLeft, Plus, Save, Settings2 (+15 more)

### Community 37 - "Shared Memory v2 Client"
Cohesion: 0.12
Nodes (9): enable(), load(), main(), route(), run(), store(), View, pool (+1 more)

### Community 38 - "Mixer README Docs"
Cohesion: 0.10
Nodes (22): AstralAudio Windows Mixer (Tauri App), Embedded Mixer Asset Build (npm ui build), astral-io glitch_test Example, live_three_cables Isolation Test, Strip Reorder and Send Drag Routing UX, test-3-cables.json Three-Cable Loopback Scene, v1 Session Format, Virtual Cable Strip Assignment (+14 more)

### Community 39 - "Driver COM Pointers"
Cohesion: 0.08
Nodes (14): Port, bleed, capture, client, device, frames, hits, oldLevel (+6 more)

### Community 40 - "WaveRT Capture Packets"
Cohesion: 0.09
Nodes (23): CapturePacket, counter, firstSignal, startQpc, unpublished, CaptureStats, busyReads, busyTimers (+15 more)

### Community 41 - "CLAP Audio Buffers"
Cohesion: 0.10
Nodes (7): Activation, Exclusive, insufficient_scratch_skips_native_call(), Main, Processor, stereo_ports_respect_pairing_and_block_length(), with_stereo_buffers()

### Community 42 - "Live Stream Buffers"
Cohesion: 0.12
Nodes (19): pool(), LiveError, Buffer, Build, Cable, Chain, Formats, Play (+11 more)

### Community 43 - "Plugin Module Binary"
Cohesion: 0.13
Nodes (9): binary(), enter_bundle(), Exit, Loaded, Module, normalize_path(), string(), strip_windows_verbatim() (+1 more)

### Community 44 - "Bindings Store Persistence"
Cohesion: 0.10
Nodes (19): Binding, bindings_json_round_trip_replace_remove_and_fallback(), BindingsStore, BindingTarget, ChannelFader, ChannelFxBypass, ChannelMute, ChannelPan (+11 more)

### Community 45 - "CLAP Editor Hosting"
Cohesion: 0.12
Nodes (16): ClapEditor, ClapError, Config, Disconnected, Editor, Io, Layout, Missing (+8 more)

### Community 46 - "Driver Endpoint Minipairs"
Cohesion: 0.08
Nodes (21): _ENDPOINT_MINIPAIR, CableIndex, DeviceFlags, DeviceMaxChannels, DeviceType, PhysicalConnectionCount, PhysicalConnections, PinDeviceFormatsAndModes (+13 more)

### Community 47 - "WaveRT Miniport Pins"
Cohesion: 0.19
Nodes (9): CMiniportWaveRT::DataRangeIntersection(), CMiniportWaveRT::GetDescription(), CMiniportWaveRT::GetDeviceDescription(), CMiniportWaveRT::GetModes(), CMiniportWaveRT::NewStream(), CMiniportWaveRT::NonDelegatingQueryInterface(), CreateMiniportWaveRTSimpleAudioSample(), PropertyHandler_GenericPin() (+1 more)

### Community 48 - "SHM Active Probe"
Cohesion: 0.14
Nodes (14): main(), print_snapshot(), fill_tone(), main(), report(), tone_is_continuous_across_batches(), USAGE, main() (+6 more)

### Community 49 - "SHM Client Telemetry"
Cohesion: 0.09
Nodes (4): ABI_VERSION, CLIENT, telemetry!, View

### Community 50 - "App Session Encoding"
Cohesion: 0.20
Nodes (7): Audio, channel_input_source(), channel_output_source(), Device, file_targets_and_slot_moves(), move_slot(), restore_session()

### Community 51 - "Plugin Hosting Docs"
Cohesion: 0.13
Nodes (20): astral-app --list-plugins / --test-plugin, clack-host / clack-extensions 0.2.0 and clap-sys 0.5.0, CLAP Hosting, CLAP and VST3 Hosting, CLAP Stereo Port Requirement, ClapPlugin, Per-Instance Control Thread, FxSlot (+12 more)

### Community 52 - "Window DPI Chrome"
Cohesion: 0.10
Nodes (6): client_correction_preserves_measured_chrome(), corrected_outer(), procedure(), resize(), STYLE, Window

### Community 53 - "Driver Stream Start Stop"
Cohesion: 0.18
Nodes (15): acquire(), AstralStart(), AstralStop(), connected(), decode(), encode(), endpoint(), increment() (+7 more)

### Community 54 - "Speaker Topology Filter"
Cohesion: 0.10
Nodes (5): PropertyHandler_SpeakerTopoFilter(), PropertyHandler_SpeakerTopology(), CMiniportTopology, m_DeviceType, PCMiniportTopology

### Community 55 - "Frontend Scenes Panel"
Cohesion: 0.20
Nodes (21): ScenesPanel(), connect(), copyInsert(), createEmptyScene(), deleteScene(), duplicateFxChain(), duplicateInsert(), edit() (+13 more)

### Community 56 - "Frontend Layout Groups"
Cohesion: 0.13
Nodes (12): Group, Layout, Node, inherit_sends(), mix(), Plan, SendOp, Step (+4 more)

### Community 57 - "SHM Open Errors"
Cohesion: 0.13
Nodes (14): mapping_error(), ShmError, AccessDenied, Busy, Incompatible, Mapping, Missing, Unsupported (+6 more)

### Community 58 - "Cable Client Counters"
Cohesion: 0.19
Nodes (5): Counter, CableId, Client, MockServer, Slot

### Community 59 - "Plugin Host Loader"
Cohesion: 0.12
Nodes (8): ClapLoader, Parameter, PluginFormat, Clap, Vst3, PluginInfo, PluginLoader, Vst3Loader

### Community 60 - "Plugin Instance Editor"
Cohesion: 0.13
Nodes (4): AUDIO, Host, INPUT, OUTPUT

### Community 61 - "Cable Routes Snapshot"
Cohesion: 0.17
Nodes (6): endpoints(), main(), Meter, mixer(), Result, Worker

### Community 62 - "App Autostart Registry"
Cohesion: 0.12
Nodes (7): is_enabled(), RUN_KEY, set_enabled(), startup_command(), VALUE_NAME, wide(), get_autostart()

### Community 64 - "App Audio Errors"
Cohesion: 0.18
Nodes (16): AppAudioError, CableEndpointNotFound, Com, InvalidCable, InvalidEndpoint, PolicyUnavailable, Unsupported, cable_render_endpoint_id() (+8 more)

### Community 65 - "Editor Mirror Messages"
Cohesion: 0.20
Nodes (8): Block, CAPACITY, editor_drains_stereo_and_discards_old_monitor_audio(), Feed, FRAMES, pump(), Session, Tap

### Community 66 - "Adapter Interface Creation"
Cohesion: 0.17
Nodes (13): CAdapterCommon::CacheSubdevice(), CAdapterCommon::CreateAudioInterfaceWithProperties(), CAdapterCommon::DisconnectTopologies(), CAdapterCommon::Init(), CAdapterCommon::InstallSubdevice(), CAdapterCommon::MigrateDeviceInterfaceTemplateParameters(), CAdapterCommon::PowerChangeState(), CAdapterCommon::QueryPowerChangeState() (+5 more)

### Community 67 - "IO Audio Device Example"
Cohesion: 0.15
Nodes (6): Gain, main(), monitor(), run(), smoke(), test_plugin()

### Community 68 - "App Pool Assignment"
Cohesion: 0.29
Nodes (12): app(), AppSelection, assign_to(), falls_back_to_duplex_cable_when_all_others_busy(), hot_swap_recovers_stale_pid_via_exe_path_and_resets_multi_process_app(), hot_swap_reuses_cable_and_resets_previous_app(), manual(), pool_errors_when_all_eight_cables_are_taken() (+4 more)

### Community 69 - "Render Device Checks"
Cohesion: 0.25
Nodes (10): active_render_devices(), check(), ComPtr, create_enumerator(), device_friendly_name(), device_id(), for_each_app_session(), RoGetActivationFactory() (+2 more)

### Community 70 - "COM Wrapper Streams"
Cohesion: 0.21
Nodes (4): check(), capture(), restore(), Stream

### Community 71 - "Driver Adapter Device"
Cohesion: 0.24
Nodes (11): AddDevice(), DriverEntry(), DriverUnload(), fnPcDriverUnload, InstallAllCaptureFilters(), InstallAllRenderFilters(), InstallEndpointCaptureFilters(), InstallEndpointRenderFilters() (+3 more)

### Community 72 - "Topology Miniport"
Cohesion: 0.21
Nodes (8): CMiniportTopology::DataRangeIntersection(), CMiniportTopology::GetDescription(), CMiniportTopology::Init(), CMiniportTopology::NonDelegatingQueryInterface(), CMiniportTopology::PropertyHandlerJackDescription(), CMiniportTopology::PropertyHandlerJackDescription2(), CreateMiniportTopologySimpleAudioSample(), PropertyHandler_Topology()

### Community 73 - "VST3 Editor Resize"
Cohesion: 0.20
Nodes (4): Frame, resize(), run(), pump()

### Community 74 - "Latency Calculation"
Cohesion: 0.17
Nodes (15): compute_latency(), LatencyInfo, write_atomic(), latency_calculation_and_zero_rate_fallback(), list_scenes(), service(), delete_scene(), existing_scene_path() (+7 more)

### Community 75 - "Frontend Context Menu"
Cohesion: 0.18
Nodes (16): bindingMenuItems(), closeMenu(), ColorSwatch, ContextMenu(), emit(), isEditableTarget(), listeners, MenuItem (+8 more)

### Community 76 - "App Binding Pool"
Cohesion: 0.25
Nodes (5): AppBinding, AppPool, EndpointRouter, MockRouter, reset_binding()

### Community 77 - "Topology Property Handler"
Cohesion: 0.38
Nodes (12): CMiniportTopologySimpleAudioSample::PropertyHandlerGeneric(), GetWaveFormatEx(), PropertyHandler_BasicSupport(), PropertyHandler_BasicSupportMute(), PropertyHandler_BasicSupportPeakMeter2(), PropertyHandler_BasicSupportVolume(), PropertyHandler_CpuResources(), PropertyHandler_Mute() (+4 more)

### Community 78 - "Adapter Common Cleanup"
Cohesion: 0.15
Nodes (6): CAdapterCommon::Cleanup(), CAdapterCommon::EmptySubdeviceCache(), CAdapterCommon::QueryDeviceCapabilities(), CopyRegistryKey(), CopyRegistryValues(), MINIPAIR_UNKNOWN

### Community 79 - "Plugin Chain Preset"
Cohesion: 0.18
Nodes (6): Editor, Clap, Vst3, instantiate(), Loaded, run()

### Community 80 - "CLAP Plugin Hosting"
Cohesion: 0.19
Nodes (3): ClapPlugin, Prepare, Retire

### Community 81 - "Chain Preset Persistence"
Cohesion: 0.28
Nodes (8): ChainPreset, mixed_chain_round_trip(), PresetError, Invalid, Io, Json, Version, version()

### Community 82 - "Driver Format Tables"
Cohesion: 0.14
Nodes (6): CableNames, captureTopo, captureWave, renderTopo, renderWave, InitializeCableEndpoints()

### Community 83 - "Frontend Drag Context"
Cohesion: 0.18
Nodes (10): ChainDragContext, computeSide(), Drags(), DropContext, DropSide, Indicator, SlotCopyContext, useDropSide() (+2 more)

### Community 84 - "Routing Matrix UI"
Cohesion: 0.27
Nodes (12): gainDb(), roleBadge(), RoutingMatrix(), shortDb(), trimGain(), wouldCreateCycle(), adjust(), control() (+4 more)

### Community 86 - "MIDI CC Mappings"
Cohesion: 0.21
Nodes (12): format_midi_label(), midi_cc_to_fader(), midi_cc_to_pan(), midi_cc_to_unit(), midi_cc_to_wet(), midi_in_proc(), midi_is_toggle_on(), midi_mapping_curves_parse_and_thresholds() (+4 more)

### Community 87 - "Mixer Node IDs"
Cohesion: 0.29
Nodes (9): BusId, ChannelId, NodeId, Bus, Input, Route, SendTap, PostFader (+1 more)

### Community 88 - "Host Lifecycle Messages"
Cohesion: 0.24
Nodes (3): flush_inactive(), Host, run()

### Community 89 - "Driver Interfaces"
Cohesion: 0.17
Nodes (9): DECLARE_INTERFACE_(), ENDPOINT_MINIPAIR, PENDPOINT_MINIPAIR, PFNCREATEMINIPORT, PIN_DEVICE_FORMATS_AND_MODES, PMODE_AND_DEFAULT_FORMAT, PPIN_DEVICE_FORMATS_AND_MODES, PSIMPLEAUDIOSAMPLE_DEVPROPERTY (+1 more)

### Community 92 - "Driver Solution Layout"
Cohesion: 0.22
Nodes (5): package, Filters, Inc, Main, Utilities

### Community 93 - "Adapter Subdevice Cache"
Cohesion: 0.22
Nodes (4): CAdapterCommon::GetCachedSubdevice(), CAdapterCommon::GetFilters(), CAdapterCommon::InstallEndpointFilters(), CAdapterCommon::RemoveEndpointFilters()

### Community 94 - "MIDI Manager Callbacks"
Cohesion: 0.24
Nodes (6): midi_trigger_matches(), MidiCallback, MidiCallbackCtx, MidiEvent, MidiManager, OpenMidi

### Community 95 - "Frontend TypeScript Config"
Cohesion: 0.20
Nodes (9): compilerOptions, jsx, module, moduleResolution, skipLibCheck, strict, target, types (+1 more)

### Community 96 - "Resampling Delay Lines"
Cohesion: 0.40
Nodes (5): cubic(), fill_steers_consumption_smoothly(), InvalidRate, one_second_in_both_directions(), StereoResampler

### Community 97 - "VST3 Load Process"
Cohesion: 0.27
Nodes (4): activate(), Load, initialize(), parameters()

### Community 98 - "Driver Device Properties"
Cohesion: 0.20
Nodes (5): _SIMPLEAUDIOSAMPLE_DEVPROPERTY, Buffer, BufferSize, PropertyKey, Type

### Community 100 - "Miniport List Entries"
Cohesion: 0.20
Nodes (6): _MINIPAIR_UNKNOWN, ListEntry, MiniportInterface, Name, PortInterface, PowerInterface

### Community 101 - "WaveRT Notification Lists"
Cohesion: 0.20
Nodes (7): CMiniportWaveRT, NotificationListEntry, _NotificationListEntry, ListEntry, NotificationEvent, PCMiniportWaveRT, PCMiniportWaveRTStream

### Community 102 - "Cable Scene Tests"
Cohesion: 0.28
Nodes (3): isolated_scene(), live_three_cables(), loaded()

### Community 104 - "Hotkey Manager"
Cohesion: 0.22
Nodes (4): HotkeyCallback, HotkeyManager, HotkeySpec, HotkeyState

### Community 105 - "Driver Mode Formats"
Cohesion: 0.22
Nodes (8): MODE_AND_DEFAULT_FORMAT, _PIN_DEVICE_FORMATS_AND_MODES, ModeAndDefaultFormat, ModeAndDefaultFormatCount, PinType, WaveFormats, WaveFormatsCount, PINTYPE

### Community 106 - "HString Ownership"
Cohesion: 0.39
Nodes (6): HString, OwnedHString, take_hstring(), WindowsCreateString(), WindowsDeleteString(), WindowsGetStringRawBuffer()

### Community 107 - "Shared Memory Layout"
Cohesion: 0.25
Nodes (3): .NAME, Layout, .NAME

### Community 108 - "VST3 Error Config"
Cohesion: 0.25
Nodes (8): Vst3Error, Call, Config, Disconnected, Io, Layout, Library, Missing

### Community 112 - "Adapter COM Query"
Cohesion: 0.33
Nodes (3): PADAPTERCOMMON, CAdapterCommon::NonDelegatingQueryInterface(), CAdapterCommon::WriteEtwEvent()

### Community 113 - "Frontend Send Drag"
Cohesion: 0.40
Nodes (5): Drag, Channel, Plugin, Send, Slot

### Community 115 - "Driver Format GUIDs"
Cohesion: 0.40
Nodes (3): _MODE_AND_DEFAULT_FORMAT, DefaultFormat, Mode

### Community 117 - "MIDI Input Discovery"
Cohesion: 0.50
Nodes (3): list_midi_inputs(), utf16_cstr(), list_midi_inputs()

### Community 119 - "WaveRT Header Declarations"
Cohesion: 0.50
Nodes (3): CMiniportWaveRTStream, PCMiniportWaveRT, PCMiniportWaveRTStream

### Community 121 - "Workspace Crate Dependencies"
Cohesion: 0.83
Nodes (4): astral-app, astral-engine, astral-io, astral-plugin-host

## Knowledge Gaps
- **293 isolated node(s):** `m_bDevSpecific`, `m_iDevSpecific`, `m_MuteControls`, `m_PeakMeterControls`, `m_uiDevSpecific` (+288 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 930 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **19 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `_MODE_AND_DEFAULT_FORMAT` connect `Driver Format GUIDs` to `Driver Interfaces`?**
  _High betweenness centrality (0.323) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `CMiniportWaveRT` (e.g. with `CreateMiniportWaveRTSimpleAudioSample()` and `PropertyHandler_GenericPin()`) actually correct?**
  _`CMiniportWaveRT` has 4 INFERRED edges - model-reasoned connections that need verification._
- **What connects `m_bDevSpecific`, `m_iDevSpecific`, `m_MuteControls` to the rest of the system?**
  _293 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Engine Plugin Runtime` be split into smaller, more focused modules?**
  _Cohesion score 0.05228070175438596 - nodes in this community are weakly interconnected._
- **Why does `CMiniportWaveRT` connect `WaveRT Miniport Core` to `WaveRT Stream Buffers`, `WaveRT Miniport Init`, `WaveRT Miniport Pins`, `Adapter COM Query`, `WaveRT Pin Formats`, `MicArray Topology`, `WaveRT Header Declarations`, `Driver Interfaces`?**
  _High betweenness centrality (0.072) - this node is a cross-community bridge._
- **Should `WaveRT Stream Processing` be split into smaller, more focused modules?**
  _Cohesion score 0.02857142857142857 - nodes in this community are weakly interconnected._
- **Why does `CMiniportWaveRTStream` connect `WaveRT Stream Processing` to `WaveRT Notification Lists`, `WaveRT Capture Packets`, `WaveRT Stream Buffers`, `WaveRT Miniport Pins`, `Capture Packet Stats`?**
  _High betweenness centrality (0.054) - this node is a cross-community bridge._