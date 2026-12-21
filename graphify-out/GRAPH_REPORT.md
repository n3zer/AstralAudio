# Graph Report - AstralAudio  (2026-12-21)

## Corpus Check
- 90 files · ~86,985 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 2210 nodes · 4649 edges · 114 communities (94 shown, 20 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 263 edges (avg confidence: 0.77)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Minwavertstream CMiniportWaveRTStream GetSignalProcessingMode
- App Console ChannelMode ChannelPreset
- Hw MixerReset UINT
- App Mixer AddBus AddInput
- App Model Modelts Act
- Minwavert Acquireslock PADAPTERCOMMON
- App Mixer AppHandle Cancelbindinglearn
- Astral Bridge NTSTATUS Assert
- Plugin Host Mirror AtomicU64 AtomicU8
- Plugin Host Module MODE SAMPLE
- Minwavertstream GetPositions GetPresentationPosition
- Engine Mixer Astralenginesrcmixerrs ChannelMode
- Plugin Host Edits Arc Editsrs
- Io Shared Memory Acqrel Acquire
- App Entry Handle Iconstsx
- Io Library Formats Name
- App Mixer Checkmenuitembuilder Astralappsrcmixerrs
- App Strip Refresh useDropSide
- Basetopo AddEventToEventList DataRangeIntersection
- App Bindings Cvoid Callbackfunction
- Engine Tests Output MixerGraph
- Plugin Host Preset Presetrs ChainPreset
- Plugin Host Instance Drop Controller
- Mintopo In Astralformatsh
- Micarraytopo In Inopt
- Engine Swap New Process
- App Package Packagejson Dependencies
- Io Shm Loopback Probe Main
- App Mixer Deletescene Listscenes
- Plugin Host Scanner PluginFormat Btreeset
- Minwavertstream Unpublished Skipped
- Plugin Host Clap Audioportinfobuffer Clapaudiobuffer
- Plugin Host Instance ComWrapper New
- App Bindings Binding BindingsStore
- Engine Tests Prepare Latencysamples
- Common DEVICEPOWERSTATE CAdapterCommon
- App Entry AtomicBool Audiodevice
- Plugin Host Clap Getstate Openeditor
- Common ENDPOINTMINIPAIR DeviceFlags
- Minwavert IsFormatSupported StreamClosed
- Plugin Host Window Adjustwindowrectexfordpi Windowrs
- Io Live BufferSize BuildStreamError
- Common CacheSubdevice ConnectTopologies
- App Menu Menutsx closeMenu
- Engine Library Latencysamples Reset
- Plugin Host Library Load Format
- Plugin Host Message Attributes Get
- Plugin Host Module Cchar Modulers
- App Autostart Autostartrs Isenabled
- Engine Mixer Item Layout
- Definitions Definitionsh CONNECTIONTYPE
- Common Commoncpp bDevSpecificRead
- Plugin Host Editor AtomicPtr Vst3Editorrs
- Common Commonh ENDPOINTMINIPAIR
- Mintopo Mintopocpp CMiniportTopologyInit
- Plugin Host Stream Streamrs Capture
- Plugin Host Message Messagers
- Io Diagnostics Read AtomicI32
- Io Live Counter Livers
- App Matrix useTarget Power
- Io Live InputSource Default
- Io Shared Memory Create Render
- Plugin Host Clap ClapPlugin Drop
- Kshelper Kshelpercpp In
- App Chain Run Chainpreset
- Engine Mixer BusId Group
- Plugin Host Preset Load Save
- Definitions DECLAREINTERFACE PDEVICEOBJECT
- Minwavert IsBridgePin IsSystemCapturePin
- Plugin Host Readmemd CLAP and VST3 Hosting FxSlot
- Io Live FeedTarget Group
- Io Shared Memory AstralShm Capture
- App Bindings Formatmidilabel Midicctofader
- App Drag Dragtsx ChainDragContext
- Plugin Host Clap Declareextensions
- Packagevcxproj Filters Inc
- App Bindings Miditriggermatches MidiCallback
- App Tsconfig Tsconfigjson compilerOptions
- Engine Plan Node Planrs
- Engine Resample Resamplers Cubic
- Io Shared Memory Mappingerror HANDLE
- Plugin Host Clap Activate Load
- Common DEVPROPKEY DEVPROPTYPE
- Newdelete NewDeleteh NewDeletecpp
- Common LISTENTRY MINIPAIRUNKNOWN
- Minwavertstream CMiniportWaveRT Minwavertstreamh
- Readmemd
- App Bindings HotkeyCallback HotkeyManager
- Plugin Host Scanner Settings Settingsandindex
- Io Live Bestconfig Configuration
- Plugin Host Module Vst3Error Call
- Readmemd Buildps1 RequireFile
- Minwavert CMiniportWaveRT GetSystemPinId
- Engine Delay Delayrs DEFAULTMAXPDC
- App Readmemd Tauri Launch Mode WebView and Tray Lifecycle
- Plugin Host Module AudioBusBuffers Buffers
- App Mixer Drag Channel
- Engine Tests Latent Latencysamples
- Common GUID MODEANDDEFAULTFORMAT
- App Bindings Listmidiinputs Configure
- Minwavert CMiniportWaveRTStream Minwaverth
- App Cargo Astralapp Astralengine
- Plugin Host Preset Resolution Found
- Minwavert CMiniportWaveRTGetModes Inout
- Plugin Host Readmemd
- Plugin Host Readmemd
- Agentsmd
- App Readmemd

## God Nodes (most connected - your core abstractions)
1. `CMiniportWaveRTStream` - 86 edges
2. `CMiniportWaveRT` - 80 edges
3. `CAdapterCommon` - 57 edges
4. `locked()` - 37 edges
5. `CSimpleAudioSampleHW` - 37 edges
6. `Action` - 33 edges
7. `LiveError` - 30 edges
8. `Vst3Plugin` - 29 edges
9. `_ENDPOINT_MINIPAIR` - 29 edges
10. `ClapError` - 28 edges

## Surprising Connections (you probably didn't know these)
- `Crate Dependency Direction (astral-app to astral-io, astral-plugin-host, astral-engine)` --conceptually_related_to--> `CLAP and VST3 Hosting`  [INFERRED]
  AGENTS.md → crates/astral-plugin-host/README.md
- `Virtual Device Session Fields (expose_as_virtual_device, virtual_device_name)` --conceptually_related_to--> `AstralAudio Stage 5 Virtual Audio Driver (AstralAudioVad, ROOT\ASTRALAUDIO_VAD)`  [INFERRED]
  crates/astral-app/README.md → driver/sysvad/README.md
- `Real-Time Audio Safety (Zero Exceptions)` --conceptually_related_to--> `CLAP Stereo Paired Ports and Scratch Space`  [INFERRED]
  AGENTS.md → crates/astral-plugin-host/README.md
- `Real-Time Audio Safety (Zero Exceptions)` --conceptually_related_to--> `Shared failure_flag and Infallible Engine prepare`  [INFERRED]
  AGENTS.md → crates/astral-plugin-host/README.md
- `Real-Time Audio Safety (Zero Exceptions)` --conceptually_related_to--> `VST3 Stereo Bus Negotiation and Buffer Aliasing`  [INFERRED]
  AGENTS.md → crates/astral-plugin-host/README.md

## Import Cycles
- 1-file cycle: `crates/astral-plugin-host/src/window.rs -> crates/astral-plugin-host/src/window.rs`
- 1-file cycle: `crates/astral-plugin-host/src/lib.rs -> crates/astral-plugin-host/src/lib.rs`
- 1-file cycle: `crates/astral-app/src/autostart.rs -> crates/astral-app/src/autostart.rs`
- 1-file cycle: `crates/astral-app/src/bindings.rs -> crates/astral-app/src/bindings.rs`
- 2-file cycle: `crates/astral-engine/src/mixer.rs -> crates/astral-engine/src/mixer/plan.rs -> crates/astral-engine/src/mixer.rs`
- 2-file cycle: `crates/astral-engine/src/lib.rs -> crates/astral-engine/src/swap.rs -> crates/astral-engine/src/lib.rs`
- 2-file cycle: `crates/astral-plugin-host/src/clap.rs -> crates/astral-plugin-host/src/scan.rs -> crates/astral-plugin-host/src/clap.rs`
- 2-file cycle: `crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/module.rs -> crates/astral-plugin-host/src/vst3/mod.rs`
- 2-file cycle: `crates/astral-plugin-host/src/vst3/instance.rs -> crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/instance.rs`
- 2-file cycle: `crates/astral-plugin-host/src/vst3/edits.rs -> crates/astral-plugin-host/src/vst3/instance.rs -> crates/astral-plugin-host/src/vst3/edits.rs`
- 3-file cycle: `crates/astral-plugin-host/src/vst3/instance.rs -> crates/astral-plugin-host/src/vst3/module.rs -> crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/instance.rs`
- 3-file cycle: `crates/astral-plugin-host/src/vst3/edits.rs -> crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/instance.rs -> crates/astral-plugin-host/src/vst3/edits.rs`

## Hyperedges (group relationships)
- **Native Plugin Host Lifecycle** — crates_astral_plugin_host_readme_vst3_control_thread, crates_astral_plugin_host_readme_clap_control_thread, crates_astral_plugin_host_readme_parameter_snapshots, crates_astral_plugin_host_readme_fxslot [INFERRED 0.75]
- **Phase 5 Virtual Audio Device Endpoints** — crates_astral_app_readme_virtual_device_fields, driver_sysvad_readme_stage5_driver, driver_sysvad_readme_audio_bridge, driver_sysvad_readme_shm_abi_v1 [INFERRED 0.75]
- **Real-Time-Safe Plugin Audio Path** — agents_realtime_audio_safety, crates_astral_plugin_host_readme_failure_flag, crates_astral_plugin_host_readme_stereo_bus_negotiation, crates_astral_plugin_host_readme_clap_ports [INFERRED 0.85]

## Communities (114 total, 20 thin omitted)

### Community 0 - "Minwavertstream CMiniportWaveRTStream GetSignalProcessingMode"
Cohesion: 0.03
Nodes (44): CMiniportWaveRTStream, m_bCapture, m_bEoSReceived, m_bLastBufferRendered, m_bLfxEnabled, m_bUnregisterStream, m_captureGeneration, m_capturePackets (+36 more)

### Community 1 - "App Console ChannelMode ChannelPreset"
Cohesion: 0.08
Nodes (29): Audio, BLOCK, channel(), channel_input_source(), channel_mode(), channel_output_source(), compute_latency(), Device (+21 more)

### Community 2 - "Hw MixerReset UINT"
Cohesion: 0.05
Nodes (15): CSimpleAudioSampleHW::bGetDevSpecific(), CSimpleAudioSampleHW::GetMixerMux(), CSimpleAudioSampleHW::iGetDevSpecific(), CSimpleAudioSampleHW::MixerReset(), CSimpleAudioSampleHW::uiGetDevSpecific(), CSimpleAudioSampleHW, CSimpleAudioSampleHW::CSimpleAudioSampleHW(), m_bDevSpecific (+7 more)

### Community 3 - "App Mixer AddBus AddInput"
Cohesion: 0.10
Nodes (46): Action, AddBus, AddInput, AddOutput, ChannelColor, ChannelFxBypass, DeleteBus, Device (+38 more)

### Community 4 - "App Model Modelts Act"
Cohesion: 0.09
Nodes (50): act(), Action, adjust(), Binding, bindingListeners, BindingsState, bindingsState, BindingTrigger (+42 more)

### Community 5 - "Minwavert Acquireslock PADAPTERCOMMON"
Cohesion: 0.04
Nodes (26): PADAPTERCOMMON, CMiniportWaveRT, m_bGfxEnabled, m_DeviceFlags, m_DeviceFormatsAndModes, m_DeviceFormatsAndModesCount, m_DeviceFormatsAndModesIrql, m_DeviceFormatsAndModesLock (+18 more)

### Community 6 - "App Mixer AppHandle Cancelbindinglearn"
Cohesion: 0.16
Nodes (39): cancel_binding_learn(), change(), clear_all_bindings(), configure_midi(), copy_insert(), create_empty_scene(), delete_scene(), dispatch_binding_target() (+31 more)

### Community 7 - "Astral Bridge NTSTATUS Assert"
Cohesion: 0.10
Nodes (23): acquire(), AstralStart(), AstralStop(), connected(), decode(), encode(), increment(), MapSection() (+15 more)

### Community 8 - "Plugin Host Mirror AtomicU64 AtomicU8"
Cohesion: 0.09
Nodes (12): flush_inactive(), Host, Requests, run(), Block, CAPACITY, editor_drains_stereo_and_discards_old_monitor_audio(), Feed (+4 more)

### Community 9 - "Plugin Host Module MODE SAMPLE"
Cohesion: 0.11
Nodes (10): MODE, SAMPLE, Control, control(), inspect(), Job, lifecycle_jobs_share_a_dedicated_thread(), Result (+2 more)

### Community 10 - "Minwavertstream GetPositions GetPresentationPosition"
Cohesion: 0.13
Nodes (20): CMiniportWaveRTStream::AllocateAudioBuffer(), CMiniportWaveRTStream::AllocateBufferWithNotification(), CMiniportWaveRTStream::FreeAudioBuffer(), CMiniportWaveRTStream::FreeBufferWithNotification(), CMiniportWaveRTStream::GetClockRegister(), CMiniportWaveRTStream::GetHWLatency(), CMiniportWaveRTStream::GetOutputStreamPresentationPosition(), CMiniportWaveRTStream::GetPacketCount() (+12 more)

### Community 11 - "Engine Mixer Astralenginesrcmixerrs ChannelMode"
Cohesion: 0.08
Nodes (15): ChannelMode, Left, Mono, Right, Stereo, ChannelStrip, Fader, Meter (+7 more)

### Community 12 - "Plugin Host Edits Arc Editsrs"
Cohesion: 0.10
Nodes (6): Changes, Edits, EMPTY, Point, EnumValue, signed()

### Community 13 - "Io Shared Memory Acqrel Acquire"
Cohesion: 0.06
Nodes (9): ABI_VERSION, CAPACITY, CHANNELS, CLIENT, telemetry!, MAGIC, NAME, SAMPLE_RATE (+1 more)

### Community 14 - "App Entry Handle Iconstsx"
Cohesion: 0.12
Nodes (27): Handle(), AudioLines, FolderOpen, GripVertical, Headphones, LayoutGrid, PanelLeft, Plus (+19 more)

### Community 15 - "Io Library Formats Name"
Cohesion: 0.11
Nodes (21): AudioDevice, default_device(), DeviceError, Backend, Enumeration, Formats, Name, DeviceInfo (+13 more)

### Community 16 - "App Mixer Checkmenuitembuilder Astralappsrcmixerrs"
Cohesion: 0.07
Nodes (10): AUTOSAVE_DEBOUNCE, build_tray_menu(), get_state_snapshot(), list_input_devices(), list_output_devices(), ManagedHotkeys, ManagedMidi, SCENE_MENU_PREFIX (+2 more)

### Community 17 - "App Strip Refresh useDropSide"
Cohesion: 0.11
Nodes (28): useDropSide(), Cable, Pin, Route, Channel, InputDeviceInfo, Level, listInputDevices() (+20 more)

### Community 18 - "Basetopo AddEventToEventList DataRangeIntersection"
Cohesion: 0.11
Nodes (14): CMiniportTopologySimpleAudioSample, m_AdapterCommon, m_DeviceMaxChannels, m_FilterDescriptor, m_PortEvents, CMiniportTopologySimpleAudioSample::AddEventToEventList(), CMiniportTopologySimpleAudioSample::CMiniportTopologySimpleAudioSample(), CMiniportTopologySimpleAudioSample::DataRangeIntersection() (+6 more)

### Community 19 - "App Bindings Cvoid Callbackfunction"
Cohesion: 0.06
Nodes (3): ALLOWED_MODS, WM_RELOAD_HOTKEYS, WM_STOP_HOTKEYS

### Community 20 - "Engine Tests Output MixerGraph"
Cohesion: 0.21
Nodes (24): Output, MixerGraph, chain(), channel_merge_aligns_capture_with_cumulative_upstream_latency(), channel_modes_apply_before_inserts(), compensation_clamps_at_ceiling(), fx_bypass_skips_chain_and_preserves_slot_bypass(), graph() (+16 more)

### Community 21 - "Plugin Host Preset Presetrs ChainPreset"
Cohesion: 0.09
Nodes (18): ChainPreset, CHANNEL_COLORS, ChannelPreset, RawChannelPreset, Role, Group, Input, Output (+10 more)

### Community 22 - "Plugin Host Instance Drop Controller"
Cohesion: 0.13
Nodes (7): Controller, Instance, pro_q_editor_state_reaches_playback(), pro_q_live_gain(), processing(), check(), Vst3State

### Community 23 - "Mintopo In Astralformatsh"
Cohesion: 0.08
Nodes (6): PCMicArrayMiniportTopology, PropertyHandler_SpeakerTopoFilter(), PropertyHandler_SpeakerTopology(), CMiniportTopology, m_DeviceType, PCMiniportTopology

### Community 24 - "Micarraytopo In Inopt"
Cohesion: 0.14
Nodes (11): CMicArrayMiniportTopology, CMicArrayMiniportTopology::DataRangeIntersection(), CMicArrayMiniportTopology::GetDescription(), CMicArrayMiniportTopology::Init(), m_DeviceType, CMicArrayMiniportTopology::NonDelegatingQueryInterface(), CreateMicArrayMiniportTopology(), FloatToFixedPoint16_16() (+3 more)

### Community 25 - "Engine Swap New Process"
Cohesion: 0.13
Nodes (8): FxChain, MixerFxControl, AudioChain, Chain, ChainControl, ChainPublisher, Handoff, Handoff<T>

### Community 26 - "App Package Packagejson Dependencies"
Cohesion: 0.09
Nodes (27): dependencies, @dnd-kit/core@^6.3.1, react@^19.3.1, react-dom@^19.3.1, @tauri-apps/api@^2.13.0, devDependencies, prettier@^3.10.3, tailwindcss@^4.3.5 (+19 more)

### Community 27 - "Io Shm Loopback Probe Main"
Cohesion: 0.13
Nodes (10): main(), print_snapshot(), fill_tone(), main(), report(), tone_is_continuous_across_batches(), USAGE, main() (+2 more)

### Community 28 - "App Mixer Deletescene Listscenes"
Cohesion: 0.13
Nodes (10): Console, delete_scene(), existing_scene_path(), is_reserved_windows_name(), list_scenes(), MAX_SCENE_NAME_LEN, sanitize_blocks_traversal_strips_invalid_and_rejects_empty(), sanitize_scene_name() (+2 more)

### Community 29 - "Plugin Host Scanner PluginFormat Btreeset"
Cohesion: 0.13
Nodes (11): PresetSlot, resolution_priority(), default_paths(), discover(), discovers_nested_files_and_treats_bundles_as_leaves(), index(), inspect(), normalize() (+3 more)

### Community 30 - "Minwavertstream Unpublished Skipped"
Cohesion: 0.09
Nodes (23): CapturePacket, counter, firstSignal, startQpc, unpublished, CaptureStats, busyReads, busyTimers (+15 more)

### Community 31 - "Plugin Host Clap Audioportinfobuffer Clapaudiobuffer"
Cohesion: 0.10
Nodes (7): Activation, Exclusive, insufficient_scratch_skips_native_call(), Main, Processor, stereo_ports_respect_pairing_and_block_length(), with_stereo_buffers()

### Community 32 - "Plugin Host Instance ComWrapper New"
Cohesion: 0.11
Nodes (6): AUDIO, editor_processes_normalized_gestures_and_idle_blocks_without_monitor(), Host, INPUT, open_editor_gain_reaches_next_block_and_survives_close(), OUTPUT

### Community 33 - "App Bindings Binding BindingsStore"
Cohesion: 0.10
Nodes (19): Binding, bindings_json_round_trip_replace_remove_and_fallback(), BindingsStore, BindingTarget, ChannelFader, ChannelFxBypass, ChannelMute, ChannelPan (+11 more)

### Community 34 - "Engine Tests Prepare Latencysamples"
Cohesion: 0.14
Nodes (13): ChainError, Incompatible, InvalidBlock, InvalidConfig, Shared, Affine, backpressure_preserves_retired_chains(), bypass_is_live() (+5 more)

### Community 35 - "Common DEVICEPOWERSTATE CAdapterCommon"
Cohesion: 0.09
Nodes (11): CAdapterCommon, m_AdapterInstances, m_dwIdleRequests, m_pDeviceObject, m_pHW, m_PowerState, m_pPhysicalDeviceObject, m_pPortClsEtwHelper (+3 more)

### Community 36 - "App Entry AtomicBool Audiodevice"
Cohesion: 0.13
Nodes (8): Gain, list_devices(), main(), monitor(), run(), smoke(), test_plugin(), timing()

### Community 37 - "Plugin Host Clap Getstate Openeditor"
Cohesion: 0.13
Nodes (16): ClapEditor, ClapError, Config, Disconnected, Editor, Io, Layout, Missing (+8 more)

### Community 38 - "Common ENDPOINTMINIPAIR DeviceFlags"
Cohesion: 0.09
Nodes (20): _ENDPOINT_MINIPAIR, DeviceFlags, DeviceMaxChannels, DeviceType, PhysicalConnectionCount, PhysicalConnections, PinDeviceFormatsAndModes, PinDeviceFormatsAndModesCount (+12 more)

### Community 39 - "Minwavert IsFormatSupported StreamClosed"
Cohesion: 0.23
Nodes (8): CMiniportWaveRT::DataRangeIntersection(), CMiniportWaveRT::GetDescription(), CMiniportWaveRT::GetDeviceDescription(), CMiniportWaveRT::NewStream(), CMiniportWaveRT::NonDelegatingQueryInterface(), CreateMiniportWaveRTSimpleAudioSample(), PropertyHandler_GenericPin(), PropertyHandler_WaveFilter()

### Community 40 - "Plugin Host Window Adjustwindowrectexfordpi Windowrs"
Cohesion: 0.11
Nodes (6): client_correction_preserves_measured_chrome(), corrected_outer(), procedure(), resize(), STYLE, Window

### Community 41 - "Io Live BufferSize BuildStreamError"
Cohesion: 0.14
Nodes (17): capture(), LiveError, Buffer, Build, Chain, Formats, Play, Rate (+9 more)

### Community 42 - "Common CacheSubdevice ConnectTopologies"
Cohesion: 0.23
Nodes (3): CAdapterCommon::Init(), NewAdapterCommon(), SimpleAudioSampleIoSetDeviceInterfacePropertyDataMultiple()

### Community 43 - "App Menu Menutsx closeMenu"
Cohesion: 0.12
Nodes (18): closeMenu(), ColorSwatch, ContextMenu(), controlMenuProps(), onAltLeftDown(), emit(), hasOpenMenu(), isEditableTarget() (+10 more)

### Community 44 - "Engine Library Latencysamples Reset"
Cohesion: 0.14
Nodes (4): AudioPlugin, FxSlot, SlotControls, Capture

### Community 45 - "Plugin Host Library Load Format"
Cohesion: 0.12
Nodes (8): ClapLoader, Parameter, PluginFormat, Clap, Vst3, PluginInfo, PluginLoader, Vst3Loader

### Community 46 - "Plugin Host Message Attributes Get"
Cohesion: 0.24
Nodes (6): Attributes, Value, Binary, Float, Integer, Text

### Community 47 - "Plugin Host Module Cchar Modulers"
Cohesion: 0.17
Nodes (7): binary(), enter_bundle(), Exit, Loaded, Module, string(), uid()

### Community 48 - "App Autostart Autostartrs Isenabled"
Cohesion: 0.12
Nodes (7): is_enabled(), RUN_KEY, set_enabled(), startup_command(), VALUE_NAME, wide(), get_autostart()

### Community 49 - "Engine Mixer Item Layout"
Cohesion: 0.13
Nodes (6): Layout, MixerControl, RoutingError, Busy, Cycle, InvalidRoute

### Community 50 - "Definitions Definitionsh CONNECTIONTYPE"
Cohesion: 0.12
Nodes (10): CONNECTIONTYPE, CONTOSO_SUPPORTEDPATTERNSVALUE, PHYSICALCONNECTIONTABLE, _PHYSICALCONNECTIONTABLE, eType, ulTopology, ulWave, PortClassDeviceContext (+2 more)

### Community 51 - "Common Commoncpp bDevSpecificRead"
Cohesion: 0.12
Nodes (7): CAdapterCommon::NonDelegatingQueryInterface(), CAdapterCommon::PowerChangeState(), CAdapterCommon::QueryDeviceCapabilities(), CAdapterCommon::QueryPowerChangeState(), CopyRegistryKey(), CopyRegistryValues(), MINIPAIR_UNKNOWN

### Community 52 - "Plugin Host Editor AtomicPtr Vst3Editorrs"
Cohesion: 0.18
Nodes (4): Frame, resize(), run(), pump()

### Community 53 - "Common Commonh ENDPOINTMINIPAIR"
Cohesion: 0.12
Nodes (16): ENDPOINT_MINIPAIR, MODE_AND_DEFAULT_FORMAT, PENDPOINT_MINIPAIR, PFNCREATEMINIPORT, PIN_DEVICE_FORMATS_AND_MODES, _PIN_DEVICE_FORMATS_AND_MODES, ModeAndDefaultFormat, ModeAndDefaultFormatCount (+8 more)

### Community 54 - "Mintopo Mintopocpp CMiniportTopologyInit"
Cohesion: 0.21
Nodes (8): CMiniportTopology::DataRangeIntersection(), CMiniportTopology::GetDescription(), CMiniportTopology::Init(), CMiniportTopology::NonDelegatingQueryInterface(), CMiniportTopology::PropertyHandlerJackDescription(), CMiniportTopology::PropertyHandlerJackDescription2(), CreateMiniportTopologySimpleAudioSample(), PropertyHandler_Topology()

### Community 55 - "Plugin Host Stream Streamrs Capture"
Cohesion: 0.21
Nodes (3): capture(), restore(), Stream

### Community 57 - "Io Diagnostics Read AtomicI32"
Cohesion: 0.24
Nodes (6): calibrate(), counter(), Diagnostics, DurationUs, Stats, Timing

### Community 58 - "Io Live Counter Livers"
Cohesion: 0.22
Nodes (6): CaptureSlot, Frame, OutputSink, Playback, SinkPlayback, StripFeed

### Community 59 - "App Matrix useTarget Power"
Cohesion: 0.28
Nodes (14): useTarget(), Power, gainDb(), roleBadge(), RoutingMatrix(), shortDb(), trimGain(), wouldCreateCycle() (+6 more)

### Community 60 - "Io Live InputSource Default"
Cohesion: 0.19
Nodes (5): InputSource, Default, Device, None, LiveStream

### Community 61 - "Io Shared Memory Create Render"
Cohesion: 0.29
Nodes (7): AstralShmServer, create(), observe(), open(), shm_duplex(), validated_view(), View

### Community 62 - "Plugin Host Clap ClapPlugin Drop"
Cohesion: 0.19
Nodes (3): ClapPlugin, Prepare, Retire

### Community 63 - "Kshelper Kshelpercpp In"
Cohesion: 0.40
Nodes (11): GetWaveFormatEx(), PropertyHandler_BasicSupport(), PropertyHandler_BasicSupportMute(), PropertyHandler_BasicSupportPeakMeter2(), PropertyHandler_BasicSupportVolume(), PropertyHandler_CpuResources(), PropertyHandler_Mute(), PropertyHandler_PeakMeter2() (+3 more)

### Community 64 - "App Chain Run Chainpreset"
Cohesion: 0.19
Nodes (6): Editor, Clap, Vst3, instantiate(), Loaded, run()

### Community 65 - "Engine Mixer BusId Group"
Cohesion: 0.23
Nodes (10): BusId, Group, ChannelId, NodeId, Bus, Input, Route, SendTap (+2 more)

### Community 66 - "Plugin Host Preset Load Save"
Cohesion: 0.30
Nodes (8): mixed_chain_round_trip(), PresetError, Invalid, Io, Json, Version, SessionPreset, version()

### Community 67 - "Definitions DECLAREINTERFACE PDEVICEOBJECT"
Cohesion: 0.14
Nodes (10): DECLARE_INTERFACE_(), IAdapterCommon, _PortClassDeviceContext, m_DoNotUsePhysicalDeviceObject, m_pCommon, m_pulReserved1, m_pvReserved2, m_pvReserved3 (+2 more)

### Community 69 - "Plugin Host Readmemd CLAP and VST3 Hosting FxSlot"
Cohesion: 0.17
Nodes (12): Crate Dependency Direction (astral-app to astral-io, astral-plugin-host, astral-engine), Pre-allocated Buffers and Lock-Free Primitives (&mut [f32], rtrb, arc-swap, atomics), Structured Errors with thiserror, CLAP Stereo Paired Ports and Scratch Space, CLAP and VST3 Hosting, Shared failure_flag and Infallible Engine prepare, FxSlot, Offline Plugin Test (48 kHz strip, latency cap, 256/128/64/1 frames) (+4 more)

### Community 70 - "Io Live FeedTarget Group"
Cohesion: 0.18
Nodes (12): FeedTarget, Group, Input, Missing, NoFormat, OutputPlan, OutputSource, Default (+4 more)

### Community 71 - "Io Shared Memory AstralShm Capture"
Cohesion: 0.24
Nodes (5): AstralShm, AstralShmClient, Counter, Ring, Samples

### Community 72 - "App Bindings Formatmidilabel Midicctofader"
Cohesion: 0.21
Nodes (12): format_midi_label(), midi_cc_to_fader(), midi_cc_to_pan(), midi_cc_to_unit(), midi_cc_to_wet(), midi_in_proc(), midi_is_toggle_on(), midi_mapping_curves_parse_and_thresholds() (+4 more)

### Community 73 - "App Drag Dragtsx ChainDragContext"
Cohesion: 0.18
Nodes (9): ChainDragContext, computeSide(), Drags(), DropContext, DropSide, Indicator, SlotCopyContext, Drag (+1 more)

### Community 75 - "Packagevcxproj Filters Inc"
Cohesion: 0.22
Nodes (5): package, Filters, Inc, Main, Utilities

### Community 76 - "App Bindings Miditriggermatches MidiCallback"
Cohesion: 0.24
Nodes (6): midi_trigger_matches(), MidiCallback, MidiCallbackCtx, MidiEvent, MidiManager, OpenMidi

### Community 77 - "App Tsconfig Tsconfigjson compilerOptions"
Cohesion: 0.20
Nodes (9): compilerOptions, jsx, module, moduleResolution, skipLibCheck, strict, target, types (+1 more)

### Community 78 - "Engine Plan Node Planrs"
Cohesion: 0.36
Nodes (6): Node, inherit_sends(), mix(), Plan, SendOp, Step

### Community 79 - "Engine Resample Resamplers Cubic"
Cohesion: 0.40
Nodes (5): cubic(), fill_steers_consumption_smoothly(), InvalidRate, one_second_in_both_directions(), StereoResampler

### Community 80 - "Io Shared Memory Mappingerror HANDLE"
Cohesion: 0.29
Nodes (8): mapping_error(), ShmError, AccessDenied, Busy, Incompatible, Mapping, Missing, Unsupported

### Community 81 - "Plugin Host Clap Activate Load"
Cohesion: 0.27
Nodes (4): activate(), Load, initialize(), parameters()

### Community 82 - "Common DEVPROPKEY DEVPROPTYPE"
Cohesion: 0.20
Nodes (5): _SIMPLEAUDIOSAMPLE_DEVPROPERTY, Buffer, BufferSize, PropertyKey, Type

### Community 84 - "Common LISTENTRY MINIPAIRUNKNOWN"
Cohesion: 0.20
Nodes (6): _MINIPAIR_UNKNOWN, ListEntry, MiniportInterface, Name, PortInterface, PowerInterface

### Community 85 - "Minwavertstream CMiniportWaveRT Minwavertstreamh"
Cohesion: 0.20
Nodes (7): CMiniportWaveRT, NotificationListEntry, _NotificationListEntry, ListEntry, NotificationEvent, PCMiniportWaveRT, PCMiniportWaveRTStream

### Community 86 - "Readmemd"
Cohesion: 0.25
Nodes (9): Virtual Device Session Fields (expose_as_virtual_device, virtual_device_name), AstralAudio Shared-Memory Audio Bridge (\BaseNamedObjects\AstralAudio_Shm_v1), User-Mode Ring bridge_test.cpp, DebugView Kernel Diagnostics (AstralAudio: filter, IHVDRIVER 0x9), Microsoft Windows-driver-samples at bc620750 (MS-PL), Two-Endpoint PortCls/WaveRT Implementation, SHM ABI v1 (astral_shm.h, 66048 bytes, magic 1 to 3 claim), AstralAudio Stage 5 Virtual Audio Driver (AstralAudioVad, ROOT\ASTRALAUDIO_VAD) (+1 more)

### Community 87 - "App Bindings HotkeyCallback HotkeyManager"
Cohesion: 0.22
Nodes (4): HotkeyCallback, HotkeyManager, HotkeySpec, HotkeyState

### Community 89 - "Io Live Bestconfig Configuration"
Cohesion: 0.32
Nodes (5): best_config(), configuration(), open_sink(), Sink, negotiation_accepts_independent_rates()

### Community 90 - "Plugin Host Module Vst3Error Call"
Cohesion: 0.25
Nodes (8): Vst3Error, Call, Config, Disconnected, Io, Layout, Library, Missing

### Community 91 - "Readmemd Buildps1 RequireFile"
Cohesion: 0.29
Nodes (6): Windows 11 x64 Driver Build Tools (VS 2022 Build Tools, SDK/WDK 10.0.26100), Test Certificate Trust in Root and TrustedPublisher Stores, install_vm.ps1 Install/Update/Uninstall, Test Signing Activation (bcdedit, Secure Boot disabled), Driver Build and Install Troubleshooting (MSB8020, CERT_E_UNTRUSTEDROOT, MSB4062), Driver Install Verification (sc.exe query, Get-PnpDevice)

### Community 94 - "App Readmemd Tauri Launch Mode WebView and Tray Lifecycle"
Cohesion: 0.33
Nodes (5): Embedded Mixer Frontend Build (Node 24, WebView2), Mixer Strip Interactions (rename, drag, keyboard, sends, presets), Tauri Launch Mode, WebView and Tray Lifecycle, AstralAudio HTML Entry Point (root div, /main.tsx module)

### Community 96 - "App Mixer Drag Channel"
Cohesion: 0.40
Nodes (5): Drag, Channel, Plugin, Send, Slot

### Community 99 - "Common GUID MODEANDDEFAULTFORMAT"
Cohesion: 0.40
Nodes (3): _MODE_AND_DEFAULT_FORMAT, DefaultFormat, Mode

### Community 100 - "App Bindings Listmidiinputs Configure"
Cohesion: 0.50
Nodes (3): list_midi_inputs(), utf16_cstr(), list_midi_inputs()

### Community 101 - "Minwavert CMiniportWaveRTStream Minwaverth"
Cohesion: 0.50
Nodes (3): CMiniportWaveRTStream, PCMiniportWaveRT, PCMiniportWaveRTStream

### Community 103 - "App Cargo Astralapp Astralengine"
Cohesion: 0.83
Nodes (4): astral-app, astral-engine, astral-io, astral-plugin-host

### Community 104 - "Plugin Host Preset Resolution Found"
Cohesion: 0.67
Nodes (3): Resolution, Found, MissingPlugin

## Knowledge Gaps
- **270 isolated node(s):** `Clap`, `Vst3`, `ChannelSolo`, `ChannelFxBypass`, `ChannelFader` (+265 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 807 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **20 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `PluginInfo` connect `Plugin Host Scanner PluginFormat Btreeset` to `Plugin Host Module MODE SAMPLE`, `App Mixer Checkmenuitembuilder Astralappsrcmixerrs`, `Plugin Host Preset Presetrs ChainPreset`, `Plugin Host Instance Drop Controller`, `App Mixer Deletescene Listscenes`, `Plugin Host Clap Audioportinfobuffer Clapaudiobuffer`, `Plugin Host Instance ComWrapper New`, `Plugin Host Module Cchar Modulers`, `Plugin Host Clap ClapPlugin Drop`, `Plugin Host Clap Activate Load`?**
  _High betweenness centrality (0.024) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `CMiniportWaveRT` (e.g. with `CreateMiniportWaveRTSimpleAudioSample()` and `PropertyHandler_GenericPin()`) actually correct?**
  _`CMiniportWaveRT` has 4 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Clap`, `Vst3`, `ChannelSolo` to the rest of the system?**
  _270 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Minwavertstream CMiniportWaveRTStream GetSignalProcessingMode` be split into smaller, more focused modules?**
  _Cohesion score 0.029411764705882353 - nodes in this community are weakly interconnected._
- **Why does `AudioPlugin` connect `Engine Library Latencysamples Reset` to `Plugin Host Module MODE SAMPLE`, `Engine Tests Output MixerGraph`, `Plugin Host Clap Audioportinfobuffer Clapaudiobuffer`, `Engine Tests Prepare Latencysamples`, `Plugin Host Library Load Format`, `Plugin Host Clap ClapPlugin Drop`, `Engine Tests Latent Latencysamples`?**
  _High betweenness centrality (0.020) - this node is a cross-community bridge._
- **Should `App Console ChannelMode ChannelPreset` be split into smaller, more focused modules?**
  _Cohesion score 0.0763000852514919 - nodes in this community are weakly interconnected._
- **Why does `CMiniportWaveRT` connect `Minwavert Acquireslock PADAPTERCOMMON` to `Minwavertstream GetPositions GetPresentationPosition`, `Micarraytopo In Inopt`, `Minwavert IsFormatSupported StreamClosed`, `Common Commonh ENDPOINTMINIPAIR`, `Minwavert IsBridgePin IsSystemCapturePin`, `Minwavert CMiniportWaveRT GetSystemPinId`, `Minwavert CMiniportWaveRTStream Minwaverth`?**
  _High betweenness centrality (0.018) - this node is a cross-community bridge._