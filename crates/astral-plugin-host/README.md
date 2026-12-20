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

Phase 3.2 pins vst3 0.3.0 for its generated SDK interfaces, ABI-specific
class IDs and reference-counted COM pointers. This keeps handwritten
vtables out of the host and lets the audio path call IAudioProcessor
directly. libloading 0.8.9 supplies the module loader already used by CLAP.

One VST3 control thread owns factories, components, controllers and module
handles. Instances of the same canonical path share a module. Combined
controllers share component initialization. Separate controllers have
their own lifecycle and connect through IConnectionPoint when available.
Parameter ranges and defaults use normalized VST3 values. The adapter
negotiates stereo main buses with 32-bit float samples and disables extra
audio buses. Prepared bus arrays and fixed stack channel pointers alias
the engine buffers in place. Activation caches getLatencySamples(). Reset
toggles setProcessing when supported. The last instance releases its COM
references before the module exit hook and library unload.

## CLAP

Phase 3.1 pins clack-host and clack-extensions to 0.2.0 and clap-sys to
0.5.0 for the stereo buffer descriptors. Each instance has a dedicated
control thread for initialization, activation, callbacks and teardown.
Effects must expose one stereo input and one stereo output. Paired ports
share sample memory. Otherwise the host copies inputs into prepared scratch
space. Latency is queried at activation and reset uses the core CLAP callback.

Both formats expose parameter snapshots at load time. Dynamic restarts,
automation, MIDI and native windows are outside this phase.
