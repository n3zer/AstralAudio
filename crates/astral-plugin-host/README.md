# CLAP and VST3 hosting

Run from the workspace root.

    cargo run -p astral-app -- --list-plugins
    cargo run -p astral-app -- --list-plugins "D:\Audio\Plugins"
    cargo run -p astral-app -- --test-plugin "D:\Audio\Plugins\Gain.clap"
    cargo run -p astral-app -- --test-plugin "D:\Audio\Plugins\Gain.vst3"

Scanning and testing execute native code in-process. Use trusted plugins
only. A faulty plugin can crash or block the host or violate real-time
constraints. Discovery skips unreadable directories and unloadable entries.
On Windows the scanner checks CLAP and VST3 subdirectories under both
%COMMONPROGRAMFILES% and %LOCALAPPDATA%\Programs\Common. The optional path
adds a directory, bundle or file. Each audio class gets its own PluginInfo.
PluginInfo::load selects its format and exact ID.

The offline test selects the first audio descriptor and uses a 48 kHz strip
routed to one bus. It processes the reported latency (capped at ten seconds),
then blocks of 256, 128, 64 and 1 frames. It checks processing status and
finite output throughout. Silence is valid.

For detailed errors, use ClapPlugin::load or Vst3Plugin::load with an
optional ID, then call try_prepare before moving the plugin into an FxSlot.
Inspect info() and parameters() on the control thread. The engine's
infallible prepare method bypasses failed activations and sets the shared
failure_flag(). Collect retired chains and drop them on the control side.
Stop audio before dropping the active graph. Both adapters wait for native
teardown in Drop.

## VST3

Uses `vst3` `0.3.0` for generated SDK interfaces, ABI-specific class IDs, and
reference-counted COM pointers (no handwritten vtables in the host), and
`libloading` `0.8.9` for module loading.

One `"VST3 control"` thread (Per-Monitor v2 DPI-aware on Windows) owns
factories, components, controllers, editor loops, and module handles. Instances
of the same normalized canonical path share one `Rc<Module>`. On Windows,
`strip_windows_verbatim()` strips `\\?\` from drive paths and `\\?\UNC\` paths
shorter than 260 UTF-16 code units while keeping `\\?\` for longer paths and
`\\?\Volume{...}\` paths. Combined controllers share component initialization;
separate controllers have their own lifecycle and connect through
`IConnectionPoint` when available. Parameter ranges and defaults use normalized
VST3 values.

The adapter negotiates stereo (`kStereo`) main buses with 32-bit float samples
(`kSample32`, `kRealtime`), detects and activates the first stereo or mono `kAux`
audio input bus (`1..count.min(64)`) for playback sidechain (falling back to
silent zeroed input with `silenceFlags` when disconnected, and mono `(L + R) * 0.5`
downmix), and disables all other extra audio buses. Prepared bus arrays alias the
engine's main buffers in place; auxiliary key audio is copied into isolated
preallocated buffers. Activation caches `getLatencySamples()`. Reset toggles
`setProcessing` when supported (`kNotImplemented` is accepted). The last instance
releases its COM references before the module exit hook and library unload.

Native Win32 editors (`window.rs`, `vst3/editor.rs`) run in standalone DPI-aware
windows (`WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX`, no `SetParent` embedding)
with a dedicated editor `Instance` (`editor_messages: true`), lock-free live
parameter edit forwarding (`edits.rs`), and mirrored audio (`mirror.rs`). For
optional out-of-process VST3 isolation, see [../astral-vst-host/README.md](../astral-vst-host/README.md).

## CLAP

Uses `clack-host` and `clack-extensions` `0.2.0` and `clap-sys` `0.5.0` for the
audio buffer descriptors. Each instance has a dedicated control thread for
initialization, activation, callbacks, native Win32 GUI (`clap/editor.rs`), and
teardown. `classify_ports()` requires a stereo main input (port `0`) and a
single stereo output, and accepts the first mono or stereo non-main auxiliary
input port (`>= 1`) for playback sidechain (falling back to zeroed silent input
with `constant_mask` when disconnected, and mono `(l + r) * 0.5` downmix).
Preallocated `AuxBuffers` and `extra_planes` are filled via stack-allocated
pointer tables inside `build_audio_buffers()` with zero allocations on the audio
path. Paired main ports share sample memory; otherwise the host copies main
inputs into prepared scratch space. Latency is queried at activation and reset
uses the core CLAP callback.

## Effect Filtering & Settings

- **Scanner filtering (`Settings::scan()`)**: Discovery keeps audio effects only.
  VST3 classes are read via `IPluginFactory2::getClassInfo2` and retained only
  when `subCategories` contains the case-insensitive `|`-delimited token `"Fx"`
  (`src/vst3/module.rs::effect_classes`; classes/modules without
  `IPluginFactory2` or failing `getClassInfo2` are skipped). CLAP descriptors are
  retained only when `features` contains `"audio-effect"` case-insensitively
  (`src/scan.rs`). Explicit-path loading (`Vst3Plugin::load`,
  `ClapPlugin::load`, `scan::inspect` used by preset fallback and `Locate`)
  remains unfiltered.
- **Safe & atomic `settings.json` (`src/scan.rs`)**: `plugin_search_paths` uses
  `#[serde(default)]`, `Settings::read()` logs a warning to `stderr` and falls
  back to `Settings::default()` on corrupt JSON, and `Settings::save()` writes
  atomically via a unique temp file + `sync_all()` + `fs::rename()`.

## Known Limitations

- **Legacy VST3 factories**: Modules lacking `IPluginFactory2` are skipped by
  `Settings::scan()` because `subCategories` cannot be checked for `Fx`.
- **Not yet implemented**: Host automation lanes, MIDI note/CC routing to plugins,
  and dynamic plugin sample-rate restarts without rebuilding the chain.
- **Ignored hardware/commercial tests**: `pro_q_editor_state_reaches_playback`,
  `pro_q_live_gain`, and `pro_q_sidechain` require `ASTRAL_PRO_Q4` pointing to a
  trusted Pro-Q 4 `.vst3`.
