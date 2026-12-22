# Graph Report - AstralAudio  (2026-12-22)

## Corpus Check
- 20 files · ~118,996 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 3075 nodes · 6581 edges · 149 communities (128 shown, 21 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 392 edges (avg confidence: 0.79)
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
- Community 51
- Community 52
- Community 53
- Community 54
- Community 55
- Community 56
- Community 57
- Community 58
- Community 59
- Community 60
- Community 61
- Community 62
- Community 63
- Community 64
- Community 65
- Community 66
- Community 67
- Community 68
- Community 69
- Community 70
- Community 71
- Community 72
- Community 73
- Community 74
- Community 75
- Community 76
- Community 77
- Community 78
- Community 79
- Community 80
- Community 81
- Community 82
- Community 83
- Community 84
- Community 85
- Community 86
- Community 87
- Community 88
- Community 89
- Community 90
- Community 91
- Community 92
- Community 93
- Community 94
- Community 95
- Community 96
- Community 97
- Community 98
- Community 99
- Community 100
- Community 101
- Community 102
- Community 105
- Community 106
- Community 107
- Community 108
- Community 109
- Community 110
- Community 111
- Community 112
- Community 113
- Community 114
- Community 115
- Community 116
- Community 117
- Community 118
- Community 119
- Community 120
- Community 121
- Community 122
- Community 123
- Community 124
- Community 125
- Community 126
- Community 128
- Community 129
- Community 130
- Community 131
- Community 132
- Community 133
- Community 134
- Community 135
- Community 137
- Community 138
- Community 139
- Community 140
- Community 141
- Community 148

## God Nodes (most connected - your core abstractions)
1. `CMiniportWaveRTStream` - 88 edges
2. `CMiniportWaveRT` - 79 edges
3. `CAdapterCommon` - 59 edges
4. `Action` - 41 edges
5. `locked()` - 38 edges
6. `Audio` - 36 edges
7. `Vst3Plugin` - 36 edges
8. `LiveError` - 33 edges
9. `AppAudioError` - 33 edges
10. `Console` - 33 edges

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
- 1-file cycle: `crates/astral-app/src/autostart.rs -> crates/astral-app/src/autostart.rs`
- 2-file cycle: `crates/astral-plugin-host/src/vst3/instance.rs -> crates/astral-plugin-host/src/vst3/mod.rs -> crates/astral-plugin-host/src/vst3/instance.rs`
- 2-file cycle: `crates/astral-plugin-host/src/clap.rs -> crates/astral-plugin-host/src/scan.rs -> crates/astral-plugin-host/src/clap.rs`
- 2-file cycle: `crates/astral-io/src/live.rs -> crates/astral-io/src/live/cables.rs -> crates/astral-io/src/live.rs`
- 2-file cycle: `crates/astral-engine/src/lib.rs -> crates/astral-engine/src/swap.rs -> crates/astral-engine/src/lib.rs`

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

## Communities (149 total, 21 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.03
Nodes (46): CMiniportWaveRTStream, m_bCapture, m_bEoSReceived, m_bLastBufferRendered, m_bLfxEnabled, m_bUnregisterStream, m_CableIndex, m_captureGeneration (+38 more)

### Community 1 - "Community 1"
Cohesion: 0.06
Nodes (36): attach_bounds_and_fault(), AudioClient, CAP, CreateEventW(), CreateFileMappingW(), Event, fifo_wrap(), GetLastError() (+28 more)

### Community 2 - "Community 2"
Cohesion: 0.10
Nodes (16): Command, Control, decode(), editor_and_crash_notifications_are_independent(), Worker, exchange(), Handle, handle() (+8 more)

### Community 3 - "Community 3"
Cohesion: 0.04
Nodes (26): CMiniportWaveRT, m_bGfxEnabled, m_CableIndex, m_DeviceFlags, m_DeviceFormatsAndModes, m_DeviceFormatsAndModesCount, m_DeviceFormatsAndModesIrql, m_DeviceFormatsAndModesLock (+18 more)

### Community 4 - "Community 4"
Cohesion: 0.15
Nodes (39): cancel_binding_learn(), change(), clear_all_bindings(), configure_midi(), copy_insert(), create_empty_scene(), delete_scene(), dispatch_binding_target() (+31 more)

### Community 5 - "Community 5"
Cohesion: 0.10
Nodes (11): MODE, SAMPLE, Control, control(), inspect(), Job, lifecycle_jobs_share_a_dedicated_thread(), Result (+3 more)

### Community 6 - "Community 6"
Cohesion: 0.09
Nodes (10): AUDIO, Controller, INPUT, Instance, open_editor_gain_reaches_next_block_and_survives_close(), OUTPUT, pro_q_editor_state_reaches_playback(), pro_q_live_gain() (+2 more)

### Community 7 - "Community 7"
Cohesion: 0.12
Nodes (32): write_atomic(), ChannelColor, DeleteBus, InputDevice, Mode, OutputDevice, Pan, Rename (+24 more)

### Community 8 - "Community 8"
Cohesion: 0.09
Nodes (38): AudioLines, FolderOpen, GripVertical, Headphones, LayoutGrid, PanelLeft, Plus, Save (+30 more)

### Community 9 - "Community 9"
Cohesion: 0.11
Nodes (40): ScenesPanel(), Action, AppBinding, AppSelection, Binding, bindingListeners, BindingsState, bindingsState (+32 more)

### Community 10 - "Community 10"
Cohesion: 0.08
Nodes (15): CSimpleAudioSampleHW::bGetDevSpecific(), CSimpleAudioSampleHW::GetMixerMux(), CSimpleAudioSampleHW::iGetDevSpecific(), CSimpleAudioSampleHW::MixerReset(), CSimpleAudioSampleHW::uiGetDevSpecific(), CSimpleAudioSampleHW, CSimpleAudioSampleHW::CSimpleAudioSampleHW(), m_bDevSpecific (+7 more)

### Community 11 - "Community 11"
Cohesion: 0.06
Nodes (15): CLSID_MMDEVICE_ENUMERATOR, display_name_prefers_literal_then_exe_stem_then_pid(), format_policy_endpoint_id(), formats_policy_endpoint_id_idempotently(), guid(), IID_IAUDIO_SESSION_CONTROL2, IID_IAUDIO_SESSION_MANAGER2, IID_IMMDEVICE_ENUMERATOR (+7 more)

### Community 12 - "Community 12"
Cohesion: 0.08
Nodes (16): ChannelMode, Left, Mono, Right, Stereo, ChannelStrip, Fader, Meter (+8 more)

### Community 13 - "Community 13"
Cohesion: 0.06
Nodes (16): compute_latency(), LatencyInfo, AUTOSAVE_DEBOUNCE, build_tray_menu(), cable_status(), get_state_snapshot(), latency_calculation_and_zero_rate_fallback(), list_app_audio_sessions() (+8 more)

### Community 14 - "Community 14"
Cohesion: 0.06
Nodes (13): ABI_VERSION, CLIENT, telemetry!, ABI_VERSION, CABLE_COUNT, CAPTURE_ACTIVE, ENABLED, MAPPING_SIZE (+5 more)

### Community 15 - "Community 15"
Cohesion: 0.10
Nodes (21): isolated_scene(), live_three_cables(), loaded(), AMP, clean_quantized_tones_survive_wrap(), device(), endpoints(), Frame (+13 more)

### Community 16 - "Community 16"
Cohesion: 0.13
Nodes (20): CMiniportWaveRTStream::AllocateAudioBuffer(), CMiniportWaveRTStream::AllocateBufferWithNotification(), CMiniportWaveRTStream::FreeAudioBuffer(), CMiniportWaveRTStream::FreeBufferWithNotification(), CMiniportWaveRTStream::GetClockRegister(), CMiniportWaveRTStream::GetHWLatency(), CMiniportWaveRTStream::GetOutputStreamPresentationPosition(), CMiniportWaveRTStream::GetPacketCount() (+12 more)

### Community 17 - "Community 17"
Cohesion: 0.10
Nodes (35): Cable, Mic, Pin, Power, RefreshCw, Route, useCableMonitor(), poll() (+27 more)

### Community 18 - "Community 18"
Cohesion: 0.10
Nodes (6): Changes, Edits, EMPTY, Point, EnumValue, signed()

### Community 19 - "Community 19"
Cohesion: 0.17
Nodes (18): app(), AppBinding, AppPool, AppSelection, assign_to(), EndpointRouter, falls_back_to_duplex_cable_when_all_others_busy(), hot_swap_recovers_stale_pid_via_exe_path_and_resets_multi_process_app() (+10 more)

### Community 20 - "Community 20"
Cohesion: 0.07
Nodes (31): Action, AddBus, AddInput, AddOutput, AppSource, ChannelFxBypass, Device, Disconnect (+23 more)

### Community 21 - "Community 21"
Cohesion: 0.13
Nodes (7): Attributes, Message, Value, Binary, Float, Integer, Text

### Community 22 - "Community 22"
Cohesion: 0.11
Nodes (22): list_devices(), AudioDevice, default_device(), DeviceError, Backend, Enumeration, Formats, Name (+14 more)

### Community 23 - "Community 23"
Cohesion: 0.07
Nodes (13): CAdapterCommon, CAdapterCommon::ConnectTopologies(), m_AdapterInstances, m_dwIdleRequests, m_pDeviceObject, m_PowerState, m_pPhysicalDeviceObject, m_pPortClsEtwHelper (+5 more)

### Community 24 - "Community 24"
Cohesion: 0.07
Nodes (20): CONNECTIONTYPE, CONTOSO_SUPPORTEDPATTERNSVALUE, IAdapterCommon, PHYSICALCONNECTIONTABLE, _PHYSICALCONNECTIONTABLE, eType, ulTopology, ulWave (+12 more)

### Community 25 - "Community 25"
Cohesion: 0.12
Nodes (8): FxChain, MixerFxControl, AudioChain, Chain, ChainControl, ChainPublisher, Handoff, Handoff<T>

### Community 26 - "Community 26"
Cohesion: 0.13
Nodes (7): Audio, Counter, Key, Prepared, Processor, publication_keeps_neighbor_dsp_state(), Recovery

### Community 27 - "Community 27"
Cohesion: 0.13
Nodes (12): CMicArrayMiniportTopology, CMicArrayMiniportTopology::DataRangeIntersection(), CMicArrayMiniportTopology::GetDescription(), CMicArrayMiniportTopology::Init(), m_DeviceType, CMicArrayMiniportTopology::NonDelegatingQueryInterface(), CreateMicArrayMiniportTopology(), FloatToFixedPoint16_16() (+4 more)

### Community 28 - "Community 28"
Cohesion: 0.10
Nodes (14): CMiniportTopologySimpleAudioSample, m_AdapterCommon, m_DeviceMaxChannels, m_FilterDescriptor, m_Hardware, m_PortEvents, CMiniportTopologySimpleAudioSample::AddEventToEventList(), CMiniportTopologySimpleAudioSample::CMiniportTopologySimpleAudioSample() (+6 more)

### Community 29 - "Community 29"
Cohesion: 0.06
Nodes (3): ALLOWED_MODS, WM_RELOAD_HOTKEYS, WM_STOP_HOTKEYS

### Community 30 - "Community 30"
Cohesion: 0.18
Nodes (14): append_monitor_routes(), file_targets_and_slot_moves(), follow_monitor_keeps_independent_output_and_cables_active_when_monitor_off(), graph(), monitor_mute_silences_shadow_output_without_muting_cable_bus(), move_slot(), reorder_and_feedback(), restore_session() (+6 more)

### Community 31 - "Community 31"
Cohesion: 0.09
Nodes (29): dependencies, @dnd-kit/core@^6.3.1, react@^19.3.1, react-dom@^19.3.1, @tauri-apps/api@^2.13.0, devDependencies, prettier@^3.10.3, tailwindcss@^4.3.5 (+21 more)

### Community 32 - "Community 32"
Cohesion: 0.11
Nodes (11): Client, ClientError, Closed, Exited, Frame, Io, Shutdown, Timeout (+3 more)

### Community 33 - "Community 33"
Cohesion: 0.11
Nodes (15): arc-swap, astral-app, astral-engine, astral-io, astral-plugin-host, AstralAudio Agent Guidelines & Skills, cargo clippy --workspace --all-targets -- -D warnings, cargo fmt --check (+7 more)

### Community 34 - "Community 34"
Cohesion: 0.09
Nodes (19): CHANNEL_COLORS, ChannelPreset, deserialize(), RawChannelPreset, Role, Group, Input, Output (+11 more)

### Community 35 - "Community 35"
Cohesion: 0.13
Nodes (15): main(), malformed_command_does_not_desynchronize_pipe(), serve(), buffer(), encode(), FrameError, Io, Json (+7 more)

### Community 36 - "Community 36"
Cohesion: 0.12
Nodes (13): Group, Layout, MixerGraph, Node, inherit_sends(), mix(), Plan, SendOp (+5 more)

### Community 37 - "Community 37"
Cohesion: 0.12
Nodes (9): enable(), load(), main(), route(), run(), store(), View, pool (+1 more)

### Community 38 - "Community 38"
Cohesion: 0.10
Nodes (7): Activation, Exclusive, insufficient_scratch_skips_native_call(), Main, Processor, stereo_ports_respect_pairing_and_block_length(), with_stereo_buffers()

### Community 39 - "Community 39"
Cohesion: 0.10
Nodes (22): AstralAudio Windows Mixer (Tauri App), Embedded Mixer Asset Build (npm ui build), astral-io glitch_test Example, live_three_cables Isolation Test, Strip Reorder and Send Drag Routing UX, test-3-cables.json Three-Cable Loopback Scene, v1 Session Format, Virtual Cable Strip Assignment (+14 more)

### Community 40 - "Community 40"
Cohesion: 0.23
Nodes (23): Output, chain(), channel_merge_aligns_capture_with_cumulative_upstream_latency(), channel_modes_apply_before_inserts(), compensation_clamps_at_ceiling(), fx_bypass_skips_chain_and_preserves_slot_bypass(), graph(), group_input_sums_with_sends_before_mode_and_fx() (+15 more)

### Community 41 - "Community 41"
Cohesion: 0.14
Nodes (17): Binding, cable_status(), CableError, Capture, Driver, Full, Invalid, Rate (+9 more)

### Community 42 - "Community 42"
Cohesion: 0.08
Nodes (14): Port, bleed, capture, client, device, frames, hits, oldLevel (+6 more)

### Community 43 - "Community 43"
Cohesion: 0.09
Nodes (23): CapturePacket, counter, firstSignal, startQpc, unpublished, CaptureStats, busyReads, busyTimers (+15 more)

### Community 44 - "Community 44"
Cohesion: 0.12
Nodes (19): pool(), LiveError, Buffer, Build, Cable, Chain, Formats, NoFormat (+11 more)

### Community 45 - "Community 45"
Cohesion: 0.10
Nodes (19): Binding, bindings_json_round_trip_replace_remove_and_fallback(), BindingsStore, BindingTarget, ChannelFader, ChannelFxBypass, ChannelMute, ChannelPan (+11 more)

### Community 46 - "Community 46"
Cohesion: 0.12
Nodes (4): AudioPlugin, FxSlot, SlotControls, Capture

### Community 47 - "Community 47"
Cohesion: 0.12
Nodes (13): FeedTarget, Group, Input, InputSource, Default, Device, None, Missing (+5 more)

### Community 48 - "Community 48"
Cohesion: 0.17
Nodes (7): AstralShm, AstralShmClient, AstralShmServer, Ring, Samples, shm_duplex(), View

### Community 49 - "Community 49"
Cohesion: 0.12
Nodes (16): ClapEditor, ClapError, Config, Disconnected, Editor, Io, Layout, Missing (+8 more)

### Community 50 - "Community 50"
Cohesion: 0.08
Nodes (21): _ENDPOINT_MINIPAIR, CableIndex, DeviceFlags, DeviceMaxChannels, DeviceType, PhysicalConnectionCount, PhysicalConnections, PinDeviceFormatsAndModes (+13 more)

### Community 51 - "Community 51"
Cohesion: 0.19
Nodes (9): CMiniportWaveRT::DataRangeIntersection(), CMiniportWaveRT::GetDescription(), CMiniportWaveRT::GetDeviceDescription(), CMiniportWaveRT::GetModes(), CMiniportWaveRT::NewStream(), CMiniportWaveRT::NonDelegatingQueryInterface(), CreateMiniportWaveRTSimpleAudioSample(), PropertyHandler_GenericPin() (+1 more)

### Community 52 - "Community 52"
Cohesion: 0.14
Nodes (9): binary(), enter_bundle(), Exit, Loaded, Module, normalize_path(), string(), strip_windows_verbatim() (+1 more)

### Community 53 - "Community 53"
Cohesion: 0.15
Nodes (15): best_config(), capture(), CaptureSlot, configuration(), Frame, open_sink(), OutputPlan, OutputSink (+7 more)

### Community 54 - "Community 54"
Cohesion: 0.13
Nodes (20): astral-app --list-plugins / --test-plugin, clack-host / clack-extensions 0.2.0 and clap-sys 0.5.0, CLAP Hosting, CLAP and VST3 Hosting, CLAP Stereo Port Requirement, ClapPlugin, Per-Instance Control Thread, FxSlot (+12 more)

### Community 55 - "Community 55"
Cohesion: 0.15
Nodes (14): main(), print_snapshot(), fill_tone(), main(), report(), tone_is_continuous_across_batches(), USAGE, main() (+6 more)

### Community 56 - "Community 56"
Cohesion: 0.13
Nodes (7): Editor, Clap, Sandbox, Vst3, instantiate(), Loaded, run()

### Community 57 - "Community 57"
Cohesion: 0.18
Nodes (15): acquire(), AstralStart(), AstralStop(), connected(), decode(), encode(), endpoint(), increment() (+7 more)

### Community 58 - "Community 58"
Cohesion: 0.10
Nodes (5): PropertyHandler_SpeakerTopoFilter(), PropertyHandler_SpeakerTopology(), CMiniportTopology, m_DeviceType, PCMiniportTopology

### Community 59 - "Community 59"
Cohesion: 0.11
Nodes (6): client_correction_preserves_measured_chrome(), corrected_outer(), procedure(), resize(), STYLE, Window

### Community 60 - "Community 60"
Cohesion: 0.23
Nodes (11): active_render_devices(), check(), ComPtr, create_enumerator(), device_friendly_name(), device_id(), for_each_app_session(), PolicyConfig (+3 more)

### Community 61 - "Community 61"
Cohesion: 0.19
Nodes (5): Counter, CableId, Client, MockServer, Slot

### Community 62 - "Community 62"
Cohesion: 0.14
Nodes (7): Gain, main(), monitor(), run(), smoke(), test_plugin(), timing()

### Community 63 - "Community 63"
Cohesion: 0.12
Nodes (5): activate(), Load, Host, initialize(), parameters()

### Community 64 - "Community 64"
Cohesion: 0.12
Nodes (8): ClapLoader, Parameter, PluginFormat, Clap, Vst3, PluginInfo, PluginLoader, Vst3Loader

### Community 65 - "Community 65"
Cohesion: 0.18
Nodes (4): check(), capture(), restore(), Stream

### Community 66 - "Community 66"
Cohesion: 0.12
Nodes (6): is_enabled(), RUN_KEY, set_enabled(), startup_command(), VALUE_NAME, wide()

### Community 67 - "Community 67"
Cohesion: 0.16
Nodes (19): bindingMenuItems(), closeMenu(), ColorSwatch, ContextMenu(), controlMenuProps(), emit(), hasOpenMenu(), isEditableTarget() (+11 more)

### Community 68 - "Community 68"
Cohesion: 0.17
Nodes (10): mapping_error(), probe(), ShmError, AccessDenied, Busy, Incompatible, Mapping, Missing (+2 more)

### Community 69 - "Community 69"
Cohesion: 0.19
Nodes (8): Block, CAPACITY, editor_drains_stereo_and_discards_old_monitor_audio(), Feed, FRAMES, pump(), Session, Tap

### Community 70 - "Community 70"
Cohesion: 0.23
Nodes (4): Audio, Editor, Slot, Session

### Community 71 - "Community 71"
Cohesion: 0.17
Nodes (13): CAdapterCommon::CacheSubdevice(), CAdapterCommon::CreateAudioInterfaceWithProperties(), CAdapterCommon::DisconnectTopologies(), CAdapterCommon::Init(), CAdapterCommon::InstallSubdevice(), CAdapterCommon::MigrateDeviceInterfaceTemplateParameters(), CAdapterCommon::PowerChangeState(), CAdapterCommon::QueryPowerChangeState() (+5 more)

### Community 72 - "Community 72"
Cohesion: 0.15
Nodes (10): BLOCK, channel_input_source(), channel_output_source(), Device, DeviceSettings, empty_session(), move_channel(), move_channel_index() (+2 more)

### Community 73 - "Community 73"
Cohesion: 0.19
Nodes (16): AppAudioError, CableEndpointNotFound, Com, InvalidCable, InvalidEndpoint, PolicyUnavailable, Unsupported, AppAudioSession (+8 more)

### Community 74 - "Community 74"
Cohesion: 0.20
Nodes (13): ChainError, Incompatible, InvalidBlock, InvalidConfig, Shared, Affine, backpressure_preserves_retired_chains(), bypass_is_live() (+5 more)

### Community 75 - "Community 75"
Cohesion: 0.24
Nodes (11): AddDevice(), DriverEntry(), DriverUnload(), fnPcDriverUnload, InstallAllCaptureFilters(), InstallAllRenderFilters(), InstallEndpointCaptureFilters(), InstallEndpointRenderFilters() (+3 more)

### Community 76 - "Community 76"
Cohesion: 0.21
Nodes (8): CMiniportTopology::DataRangeIntersection(), CMiniportTopology::GetDescription(), CMiniportTopology::Init(), CMiniportTopology::NonDelegatingQueryInterface(), CMiniportTopology::PropertyHandlerJackDescription(), CMiniportTopology::PropertyHandlerJackDescription2(), CreateMiniportTopologySimpleAudioSample(), PropertyHandler_Topology()

### Community 78 - "Community 78"
Cohesion: 0.12
Nodes (5): .NAME, Layout, .NAME, Pool, .NAME

### Community 79 - "Community 79"
Cohesion: 0.16
Nodes (15): control(), error(), plugin_error(), Param, Payload, Ack, Editor, Info (+7 more)

### Community 80 - "Community 80"
Cohesion: 0.18
Nodes (15): Architecture Document, astral-app Crate, astral-engine Crate, astral-io Crate, astral-plugin-host Crate, CLAP Hosting per-Instance Control Thread, Single Native Editor Lifecycle, Handoff Retired Ring and Deferred Drop (+7 more)

### Community 81 - "Community 81"
Cohesion: 0.17
Nodes (6): default_paths(), discover(), discovers_nested_files_and_treats_bundles_as_leaves(), index(), normalize(), open()

### Community 82 - "Community 82"
Cohesion: 0.23
Nodes (6): endpoints(), main(), Meter, mixer(), Result, Worker

### Community 83 - "Community 83"
Cohesion: 0.23
Nodes (3): Frame, resize(), run()

### Community 84 - "Community 84"
Cohesion: 0.38
Nodes (12): CMiniportTopologySimpleAudioSample::PropertyHandlerGeneric(), GetWaveFormatEx(), PropertyHandler_BasicSupport(), PropertyHandler_BasicSupportMute(), PropertyHandler_BasicSupportPeakMeter2(), PropertyHandler_BasicSupportVolume(), PropertyHandler_CpuResources(), PropertyHandler_Mute() (+4 more)

### Community 85 - "Community 85"
Cohesion: 0.15
Nodes (6): CAdapterCommon::Cleanup(), CAdapterCommon::EmptySubdeviceCache(), CAdapterCommon::QueryDeviceCapabilities(), CopyRegistryKey(), CopyRegistryValues(), MINIPAIR_UNKNOWN

### Community 86 - "Community 86"
Cohesion: 0.15
Nodes (3): Audio, map_monitor_output_ids(), shadow_is_muted()

### Community 87 - "Community 87"
Cohesion: 0.18
Nodes (7): CableStatus, Channel, Level, assigned(), astralCable(), cableSlots(), xrunSummary()

### Community 88 - "Community 88"
Cohesion: 0.19
Nodes (3): ClapPlugin, Prepare, Retire

### Community 89 - "Community 89"
Cohesion: 0.28
Nodes (8): ChainPreset, mixed_chain_round_trip(), PresetError, Invalid, Io, Json, Version, version()

### Community 91 - "Community 91"
Cohesion: 0.13
Nodes (15): Request, AttachAudio, CloseEditor, DetachAudio, EditorStatus, GetInfo, GetParam, GetState (+7 more)

### Community 92 - "Community 92"
Cohesion: 0.17
Nodes (14): Embedded Mixer Frontend (React/Vite/Tailwind), Tauri IPC Commands and Backend Events, Build and Install Document, build.ps1 Driver Package Build, Test Certificate Trust (Root + TrustedPublisher), Ignored Live and Plugin Tests, install_vm.ps1 Install/Update/Uninstall, Build Prerequisites (Rust 2024, Node 24, WebView2, WDK) (+6 more)

### Community 93 - "Community 93"
Cohesion: 0.14
Nodes (6): CableNames, captureTopo, captureWave, renderTopo, renderWave, InitializeCableEndpoints()

### Community 94 - "Community 94"
Cohesion: 0.26
Nodes (6): calibrate(), counter(), Diagnostics, DurationUs, Stats, Timing

### Community 95 - "Community 95"
Cohesion: 0.19
Nodes (3): channel_mode(), lookup(), node()

### Community 96 - "Community 96"
Cohesion: 0.15
Nodes (11): ChainDragContext, computeSide(), Drags(), DropContext, DropSide, Handle(), Indicator, SlotCopyContext (+3 more)

### Community 97 - "Community 97"
Cohesion: 0.20
Nodes (14): AppPool Cable Pool Selection and Rollback, CableRoutes Single Render/Capture Owner Rule, 48 kHz Clock Selection and Block Size Negotiation, Windows.Media.Internal.AudioPolicyConfig Endpoint Switching, IAudioSessionManager2 Session Enumeration, Resetting Per-App Audio Endpoints After Crash, CableError::Rate 48 kHz Clock Failure, All 8 Virtual Cables in Use (+6 more)

### Community 98 - "Community 98"
Cohesion: 0.20
Nodes (13): Atomic JSON Writes (temp + sync_all + rename), HKCU Run Key Autostart Entry, bindings.json Hotkeys and MIDI, Settings::config_dir Base Directory, Configuration Reference Document, last_session.json Auto-Saved Session, PresetSlot Plugin State Serialization, Named Scenes Directory and Sanitization (+5 more)

### Community 99 - "Community 99"
Cohesion: 0.18
Nodes (8): list_midi_inputs(), midi_trigger_matches(), MidiCallback, MidiCallbackCtx, MidiEvent, MidiManager, OpenMidi, utf16_cstr()

### Community 100 - "Community 100"
Cohesion: 0.26
Nodes (9): BusId, ChannelId, NodeId, Bus, Input, Route, SendTap, PostFader (+1 more)

### Community 102 - "Community 102"
Cohesion: 0.22
Nodes (7): PresetSlot, Resolution, Found, MissingPlugin, resolution_priority(), inspect(), PluginInfo

### Community 105 - "Community 105"
Cohesion: 0.21
Nodes (12): format_midi_label(), midi_cc_to_fader(), midi_cc_to_pan(), midi_cc_to_unit(), midi_cc_to_wet(), midi_in_proc(), midi_is_toggle_on(), midi_mapping_curves_parse_and_thresholds() (+4 more)

### Community 106 - "Community 106"
Cohesion: 0.24
Nodes (3): flush_inactive(), Host, run()

### Community 107 - "Community 107"
Cohesion: 0.24
Nodes (9): BIN, control_session(), crash_and_reload(), LIMIT, load(), pro_q_state(), sandbox_load_errors(), sandbox_pro_q_insert() (+1 more)

### Community 108 - "Community 108"
Cohesion: 0.17
Nodes (12): AstralAudioVad Driver and 8 Endpoint Pairs, Capture Ring Priming (960 frames), Generation-Acked Enable/Disable Handshake, Legacy SHM ABI v1 Layout, SHM ABI v2 Layout, Single-Client SHM Ownership (pool_flags + owner_pid), StereoResampler with Drift Control, Cable Recovery Crash Test (+4 more)

### Community 109 - "Community 109"
Cohesion: 0.17
Nodes (9): DECLARE_INTERFACE_(), ENDPOINT_MINIPAIR, PENDPOINT_MINIPAIR, PFNCREATEMINIPORT, PIN_DEVICE_FORMATS_AND_MODES, PMODE_AND_DEFAULT_FORMAT, PPIN_DEVICE_FORMATS_AND_MODES, PSIMPLEAUDIOSAMPLE_DEVPROPERTY (+1 more)

### Community 110 - "Community 110"
Cohesion: 0.20
Nodes (12): astral-app Desktop Mixer, astral-engine Lock-Free DSP Engine, astral-io Hardware I/O Crate, astral-plugin-host VST3/CLAP Host, Automatic Cable Pooling, astral-app CLI Modes, Per-Path Plugin Delay Compensation, Per-App Source Routing (+4 more)

### Community 111 - "Community 111"
Cohesion: 0.35
Nodes (10): gainDb(), roleBadge(), RoutingMatrix(), shortDb(), trimGain(), wouldCreateCycle(), adjust(), control() (+2 more)

### Community 112 - "Community 112"
Cohesion: 0.24
Nodes (6): probe(), A, all_eight_duplex_rings_wrap_and_isolate_xruns(), B, disabled_and_rapid_transitions_gate_each_direction(), ownership_validation_and_read_only_probe()

### Community 113 - "Community 113"
Cohesion: 0.22
Nodes (5): package, Filters, Inc, Main, Utilities

### Community 114 - "Community 114"
Cohesion: 0.22
Nodes (4): CAdapterCommon::GetCachedSubdevice(), CAdapterCommon::GetFilters(), CAdapterCommon::InstallEndpointFilters(), CAdapterCommon::RemoveEndpointFilters()

### Community 115 - "Community 115"
Cohesion: 0.33
Nodes (8): delete_scene(), existing_scene_path(), is_reserved_windows_name(), MAX_SCENE_NAME_LEN, sanitize_blocks_traversal_strips_invalid_and_rejects_empty(), sanitize_scene_name(), save_scene(), scene_path()

### Community 116 - "Community 116"
Cohesion: 0.20
Nodes (9): compilerOptions, jsx, module, moduleResolution, skipLibCheck, strict, target, types (+1 more)

### Community 117 - "Community 117"
Cohesion: 0.40
Nodes (5): cubic(), fill_steers_consumption_smoothly(), InvalidRate, one_second_in_both_directions(), StereoResampler

### Community 118 - "Community 118"
Cohesion: 0.36
Nodes (3): scan_plugins(), Settings, settings_and_index()

### Community 119 - "Community 119"
Cohesion: 0.20
Nodes (5): _SIMPLEAUDIOSAMPLE_DEVPROPERTY, Buffer, BufferSize, PropertyKey, Type

### Community 121 - "Community 121"
Cohesion: 0.20
Nodes (6): _MINIPAIR_UNKNOWN, ListEntry, MiniportInterface, Name, PortInterface, PowerInterface

### Community 122 - "Community 122"
Cohesion: 0.20
Nodes (7): CMiniportWaveRT, NotificationListEntry, _NotificationListEntry, ListEntry, NotificationEvent, PCMiniportWaveRT, PCMiniportWaveRTStream

### Community 123 - "Community 123"
Cohesion: 0.22
Nodes (4): HotkeyCallback, HotkeyManager, HotkeySpec, HotkeyState

### Community 124 - "Community 124"
Cohesion: 0.22
Nodes (8): MODE_AND_DEFAULT_FORMAT, _PIN_DEVICE_FORMATS_AND_MODES, ModeAndDefaultFormat, ModeAndDefaultFormatCount, PinType, WaveFormats, WaveFormatsCount, PINTYPE

### Community 125 - "Community 125"
Cohesion: 0.25
Nodes (7): Error, Client, Closed, Io, Protocol, Spawn, State

### Community 130 - "Community 130"
Cohesion: 0.43
Nodes (6): HString, OwnedHString, take_hstring(), WindowsCreateString(), WindowsDeleteString(), WindowsGetStringRawBuffer()

### Community 131 - "Community 131"
Cohesion: 0.29
Nodes (7): Vst3Error, Config, Disconnected, Io, Layout, Library, Missing

### Community 132 - "Community 132"
Cohesion: 0.33
Nodes (3): PADAPTERCOMMON, CAdapterCommon::NonDelegatingQueryInterface(), CAdapterCommon::WriteEtwEvent()

### Community 134 - "Community 134"
Cohesion: 0.40
Nodes (4): Health, Crashed, Ok, Reloading

### Community 135 - "Community 135"
Cohesion: 0.40
Nodes (5): Real vs Shadow Output Buses, app_state.json Global Preferences, Independent Headphones Output Bus, Mix Mic + App into a Virtual Mic, Output Monitoring Split (Shadow Buses)

### Community 137 - "Community 137"
Cohesion: 0.40
Nodes (3): _MODE_AND_DEFAULT_FORMAT, DefaultFormat, Mode

### Community 138 - "Community 138"
Cohesion: 0.80
Nodes (5): astral-app, astral-engine, astral-io, astral-plugin-host, astral-vst-host

### Community 141 - "Community 141"
Cohesion: 0.50
Nodes (3): CMiniportWaveRTStream, PCMiniportWaveRT, PCMiniportWaveRTStream

## Knowledge Gaps
- **355 isolated node(s):** `m_bCapture`, `m_bEoSReceived`, `m_bLastBufferRendered`, `m_bLfxEnabled`, `m_bUnregisterStream` (+350 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1057 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `_MODE_AND_DEFAULT_FORMAT` connect `Community 137` to `Community 109`?**
  _High betweenness centrality (0.312) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `CMiniportWaveRT` (e.g. with `CreateMiniportWaveRTSimpleAudioSample()` and `PropertyHandler_GenericPin()`) actually correct?**
  _`CMiniportWaveRT` has 4 INFERRED edges - model-reasoned connections that need verification._
- **What connects `m_bCapture`, `m_bEoSReceived`, `m_bLastBufferRendered` to the rest of the system?**
  _355 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.02857142857142857 - nodes in this community are weakly interconnected._
- **Why does `CMiniportWaveRT` connect `Community 3` to `Community 132`, `Community 103`, `Community 109`, `Community 141`, `Community 16`, `Community 51`, `Community 27`, `Community 126`?**
  _High betweenness centrality (0.070) - this node is a cross-community bridge._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.06095481670929241 - nodes in this community are weakly interconnected._
- **Why does `CableId` connect `Community 61` to `Community 112`, `Community 41`, `Community 11`, `Community 14`?**
  _High betweenness centrality (0.038) - this node is a cross-community bridge._