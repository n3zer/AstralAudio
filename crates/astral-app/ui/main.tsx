import { cableStatus } from "./model";
import { xrunSummary } from "./xruns";
import { createRoot } from "react-dom/client";
import {
  memo,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import {
  AudioLines,
  FolderOpen,
  Headphones,
  GripVertical,
  LayoutGrid,
  PanelLeft,
  Play,
  Plus,
  RefreshCw,
  Save,
  Settings2,
  X,
} from "./icons";
import {
  type BindingCue,
  type Snapshot,
  act,
  bindingTargetKey,
  cancelBindingLearn,
  choose,
  clearAllBindings,
  connect,
  createEmptyScene,
  deleteScene,
  fail,
  file,
  formatBindingTarget,
  getAutostart,
  keyEventToHotkey,
  listAsioDrivers,
  listMidiInputs,
  listScenes,
  loadScene,
  revealScenesInExplorer,
  saveCurrentScene,
  openAsioDownloadPage,
  previewCue,
  removeBinding,
  saveScene,
  setAutostart,
  setBinding,
  setBindingCue,
  setMidiInput,
  triggerLabel,
  useBindings,
  useMixer,
} from "./model";
import { Drags, Handle } from "./drag";
import {
  ContextMenu,
  bindingMenuItems,
  hasOpenMenu,
  isEditableTarget,
  openMenu,
} from "./menu";
import { RoutingMatrix } from "./matrix";
import { Strip } from "./strip";
import { assigned } from "./routing";
import "./style.css";

type SidebarTab = "plugins" | "scenes";

function nextEmptySceneName(scenes: string[]): string {
  const taken = new Set(scenes.map((s) => s.toLowerCase()));
  if (!taken.has("empty")) return "Empty";
  let n = 2;
  while (taken.has(`empty ${n}`)) n += 1;
  return `Empty ${n}`;
}

function ScenesPanel({
  scenes,
  activeScene,
  focusSaveNonce,
  refresh,
}: {
  scenes: string[];
  activeScene: string | null;
  focusSaveNonce: number;
  refresh: () => void;
}) {
  const [search, setSearch] = useState("");
  const [name, setName] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const nameRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    refresh();
  }, [refresh]);

  useEffect(() => {
    if (focusSaveNonce > 0) {
      nameRef.current?.focus();
      nameRef.current?.select();
    }
  }, [focusSaveNonce]);

  const results = useMemo(() => {
    const q = search.trim().toLowerCase();
    return q ? scenes.filter((s) => s.toLowerCase().includes(q)) : scenes;
  }, [scenes, search]);

  async function run(task: () => Promise<void>, clearInput = false) {
    setBusy(true);
    setError("");
    try {
      await task();
      if (clearInput) setName("");
      refresh();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <>
      <input
        type="search"
        aria-label="Search scenes"
        placeholder="Search scenes..."
        value={search}
        onChange={(e) => setSearch(e.target.value)}
      />
      <div className="scene-save">
        <input
          ref={nameRef}
          type="text"
          aria-label="Scene name"
          placeholder="Scene name..."
          value={name}
          disabled={busy}
          onChange={(e) => setName(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter" && !e.nativeEvent.isComposing) {
              e.preventDefault();
              void run(() => saveScene(name), true);
            }
          }}
        />
        <div className="scene-save-actions">
          <button
            type="button"
            disabled={busy}
            onClick={() => void run(() => saveScene(name), true)}
          >
            Save
          </button>
          <button
            type="button"
            disabled={busy}
            title="Create and load a blank scene with one clean Master output"
            onClick={() => {
              const target = name.trim() || nextEmptySceneName(scenes);
              void run(() => createEmptyScene(target), name.trim().length > 0);
            }}
          >
            New Empty
          </button>
        </div>
      </div>
      {error && (
        <p className="scene-error warn" role="alert">
          {error}
        </p>
      )}
      <div
        className="library scene-browser"
        onContextMenu={(e) => {
          if (isEditableTarget(e.target)) return;
          e.preventDefault();
          e.stopPropagation();
          openMenu(e.clientX, e.clientY, [
            {
              kind: "item",
              label: "New Empty Scene",
              action: () =>
                void run(() => createEmptyScene(nextEmptySceneName(scenes))),
            },
          ]);
        }}
      >
        {!results.length ? (
          <p>{scenes.length ? "No matching scenes" : "No saved scenes yet"}</p>
        ) : (
          <ul className="scene-list">
            {results.map((scene) => {
              const isActive =
                activeScene !== null &&
                activeScene.toLowerCase() === scene.toLowerCase();
              return (
                <li
                  key={scene}
                  className="scene-row"
                  data-active={isActive || undefined}
                  onContextMenu={(e) => {
                    e.preventDefault();
                    e.stopPropagation();
                    openMenu(e.clientX, e.clientY, [
                      {
                        kind: "item",
                        label: "Load Scene",
                        action: () => void run(() => loadScene(scene)),
                      },
                      {
                        kind: "item",
                        label: "Overwrite with Current",
                        action: () => void run(() => saveScene(scene)),
                      },
                      {
                        kind: "item",
                        label: "Show in Explorer",
                        action: () => void revealScenesInExplorer(scene),
                      },
                      ...bindingMenuItems({ LoadScene: scene }),
                      { kind: "divider" },
                      {
                        kind: "item",
                        label: "Delete Scene",
                        action: () => void run(() => deleteScene(scene)),
                      },
                    ]);
                  }}
                >
                  <button
                    type="button"
                    className="scene-load truncate"
                    disabled={busy}
                    title={"Load scene " + scene}
                    aria-current={isActive ? "true" : undefined}
                    onClick={() => void run(() => loadScene(scene))}
                  >
                    <span className="scene-dot" aria-hidden="true" />
                    <span className="truncate">{scene}</span>
                  </button>
                  <button
                    type="button"
                    className="scene-delete"
                    disabled={busy}
                    aria-label={"Delete scene " + scene}
                    title={"Delete " + scene}
                    onClick={() => void run(() => deleteScene(scene))}
                  >
                    <X />
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </div>
    </>
  );
}
function LearnOverlay() {
  const { learning } = useBindings();
  const channels = useMixer().data?.channels ?? [];
  const [error, setError] = useState("");

  useEffect(() => {
    setError("");
    if (!learning) return;
    const onKeyDown = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (
        e.key === "Escape" &&
        !e.ctrlKey &&
        !e.altKey &&
        !e.shiftKey &&
        !e.metaKey
      ) {
        void cancelBindingLearn();
        return;
      }
      const trigger = keyEventToHotkey(e);
      if (!trigger) return;
      void setBinding(learning, trigger).catch((err) => setError(String(err)));
    };
    window.addEventListener("keydown", onKeyDown, true);
    return () => window.removeEventListener("keydown", onKeyDown, true);
  }, [learning]);

  if (!learning) return null;
  return (
    <div
      className="learn-banner"
      role="dialog"
      aria-modal="true"
      aria-label="Learn hotkey or MIDI binding"
    >
      <div className="learn-text">
        <strong>Press key combo or move MIDI control…</strong>
        <span>{formatBindingTarget(learning, channels)}</span>
        {error && (
          <small className="warn" role="alert">
            {error}
          </small>
        )}
      </div>
      <button type="button" onClick={() => void cancelBindingLearn()}>
        Cancel <kbd>Esc</kbd>
      </button>
    </div>
  );
}

function BindingsSection() {
  const { bindings, midi_input } = useBindings();
  const channels = useMixer().data?.channels ?? [];
  const [midiDevices, setMidiDevices] = useState<string[]>([]);
  const refreshMidi = useCallback(() => {
    void listMidiInputs()
      .then(setMidiDevices)
      .catch(() => {});
  }, []);
  useEffect(() => {
    refreshMidi();
  }, [refreshMidi]);
  const selected = midi_input === null ? "__all__" : midi_input;
  const offlineSaved =
    !!midi_input && midi_input.length > 0 && !midiDevices.includes(midi_input);
  return (
    <section className="bindings-section" aria-label="Bindings">
      <div className="row justify-between bindings-head">
        <h3>Bindings</h3>
        {bindings.length > 0 && (
          <button
            type="button"
            className="bindings-clear"
            onClick={() => void clearAllBindings()}
          >
            Clear All
          </button>
        )}
      </div>
      <label className="midi-row">
        <span>MIDI Input</span>
        <select
          className="input-select"
          aria-label="MIDI input device"
          value={selected}
          onFocus={refreshMidi}
          onPointerDown={refreshMidi}
          onChange={(e) => {
            const v = e.target.value;
            void setMidiInput(v === "__all__" ? null : v);
          }}
        >
          <option value="__all__">All MIDI Inputs</option>
          <option value="">None (Disabled)</option>
          {offlineSaved && (
            <option value={midi_input!}>{midi_input} (Offline)</option>
          )}
          {midiDevices.map((d) => (
            <option key={d} value={d}>
              {d}
            </option>
          ))}
        </select>
      </label>
      {!bindings.length ? (
        <p className="binding-empty">
          No bindings yet. Right-click any control or scene to bind.
        </p>
      ) : (
        <ul className="binding-list">
          {bindings.map((b) => {
            const targetLabel = formatBindingTarget(b.target, channels);
            const cue = b.cue ?? null;
            const cueValue = !cue
              ? ""
              : "BuiltIn" in cue
                ? cue.BuiltIn
                : "__custom__";
            const customName =
              cue && "Custom" in cue
                ? (cue.Custom.split(/[\\/]/).pop() ?? cue.Custom)
                : "";
            return (
              <li key={bindingTargetKey(b.target)} className="binding-row">
                <span className="truncate binding-target">{targetLabel}</span>
                <kbd className="binding-trigger">{triggerLabel(b.trigger)}</kbd>
                <select
                  aria-label={"Sound cue for " + targetLabel}
                  title={
                    cue && "Custom" in cue
                      ? cue.Custom
                      : "Audio cue (plays locally in headphones only; Mute On auto-pairs Mute Off)"
                  }
                  value={cueValue}
                  onChange={(e) => {
                    const next = e.target.value;
                    if (next === "") {
                      void setBindingCue(b.target, null).catch(fail);
                    } else if (next === "__pick__") {
                      void choose("cue")
                        .then((path) => {
                          if (!path) return;
                          return setBindingCue(b.target, { Custom: path });
                        })
                        .catch(fail);
                    } else if (next === "__custom__") {
                      return;
                    } else {
                      void setBindingCue(b.target, {
                        BuiltIn: next as "mute_on" | "mute_off" | "toggle",
                      }).catch(fail);
                    }
                  }}
                >
                  <option value="">No cue</option>
                  <option value="mute_on">Mute On</option>
                  <option value="mute_off">Mute Off</option>
                  <option value="toggle">Toggle</option>
                  {customName && <option value="__custom__">{customName}</option>}
                  <option value="__pick__">Custom file...</option>
                </select>
                <button
                  type="button"
                  aria-label={"Preview cue for " + targetLabel}
                  title="Preview cue locally"
                  disabled={!cue}
                  onClick={() => {
                    if (cue) void previewCue(cue).catch(fail);
                  }}
                >
                  <Play />
                </button>
                <button
                  type="button"
                  className="binding-delete"
                  aria-label={"Remove binding for " + targetLabel}
                  title="Remove binding"
                  onClick={() => void removeBinding(b.target)}
                >
                  <X />
                </button>
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}

function useCableMonitor(enabled: boolean) {
  const [summary, setSummary] = useState<ReturnType<typeof xrunSummary>>();
  const [error, setError] = useState("");
  const epochRef = useRef(0);
  const seqRef = useRef(0);
  useEffect(() => {
    if (!enabled) {
      setSummary(undefined);
      setError("");
      return;
    }
    let closed = false;
    let timer: number;
    async function poll() {
      const epoch = epochRef.current;
      const seq = ++seqRef.current;
      try {
        const next = await cableStatus();
        if (!closed && epoch === epochRef.current && seq === seqRef.current) {
          setSummary((previous) => xrunSummary(next, previous));
          setError("");
        }
      } catch (err) {
        if (!closed && epoch === epochRef.current && seq === seqRef.current) {
          setError(String(err));
        }
      } finally {
        if (!closed) timer = window.setTimeout(poll, 1000);
      }
    }
    void poll();
    return () => {
      closed = true;
      epochRef.current += 1;
      clearTimeout(timer);
    };
  }, [enabled]);
  const reset = useCallback(() => {
    // Discard in-flight pre-reset polls, zero immediately, then re-baseline against live SHM.
    const epoch = ++epochRef.current;
    const seq = ++seqRef.current;
    setSummary((s) => s && xrunSummary(s.slots));
    void cableStatus()
      .then((fresh) => {
        if (epoch === epochRef.current && seq === seqRef.current) {
          setSummary(xrunSummary(fresh));
          setError("");
        }
      })
      .catch(() => {});
  }, []);
  return { summary, error, reset };
}

type CableMonitorState = ReturnType<typeof useCableMonitor>;

function XrunIndicator({ summary, error, reset }: CableMonitorState) {
  if (error) return <span title={error}>XRuns unavailable</span>;
  if (!summary) return null;
  const { delta, cables, rawCables } = summary;
  return (
    <div className="row min-w-0 text-[var(--label)]">
      <strong
        className={delta ? "warn" : ""}
        title="Total since first sample or reset"
      >
        XRuns +{delta}
      </strong>
      {cables && (
        <span
          className="truncate"
          title={`Since first sample or reset · Raw totals: ${rawCables}`}
        >
          {cables}
        </span>
      )}
      <button
        type="button"
        className="h-5 shrink-0"
        onClick={reset}
        title="Reset xrun and cable counters"
      >
        Reset
      </button>
    </div>
  );
}

function CableMonitor({ summary, error }: CableMonitorState) {
  return (
    <>
      <h3>Virtual cables</h3>
      <p>
        Choose Playback In on an input, send it to a bus or output, and choose
        Virtual Mic on the destination. Cables run whenever the audio engine is
        active, even with Monitor off.
      </p>
      {error ? (
        <p>{error}</p>
      ) : (
        <table className="w-full text-left">
          <thead>
            <tr>
              <th>Cable</th>
              <th>State</th>
              <th title="1 render, 2 capture, 3 both">Active flags</th>
              <th title="Only playback advances this counter">Render heartbeat</th>
              <th>XRuns</th>
            </tr>
          </thead>
          <tbody>
            {summary?.slots.map((s, i) => (
              <tr key={i}>
                <td>{i + 1}</td>
                <td>{s.enabled ? "On" : "Off"}</td>
                <td>{s.active_flags}</td>
                <td>{s.heartbeat}</td>
                <td>{s.xrun_count}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </>
  );
}
function Settings({
  close,
  cables,
}: {
  close: () => void;
  cables: CableMonitorState;
}) {
  const data = useMixer().data!;
  const ref = useRef<HTMLDialogElement>(null);
  const [paths, set] = useState(data.paths);
  const [autostart, setAutostartState] = useState(data.start_with_windows);
  const [autostartBusy, setAutostartBusy] = useState(false);
  const [asioDrivers, setAsioDrivers] = useState<string[]>([]);
  const [asioRefreshing, setAsioRefreshing] = useState(false);
  const refreshAsioDrivers = useCallback(async () => {
    setAsioRefreshing(true);
    try {
      const drivers = await listAsioDrivers();
      setAsioDrivers(drivers);
    } catch {
      setAsioDrivers([]);
    } finally {
      setAsioRefreshing(false);
    }
  }, []);
  useEffect(() => {
    ref.current?.showModal();
    let active = true;
    getAutostart()
      .then((enabled) => {
        if (active) setAutostartState(enabled);
      })
      .catch(fail);
    void refreshAsioDrivers();
    return () => {
      active = false;
    };
  }, [refreshAsioDrivers]);
  const selectedAsioDriver =
    data.asio_device && asioDrivers.includes(data.asio_device)
      ? data.asio_device
      : (asioDrivers[0] ?? "");
  const asioDisabled = !data.asio_supported || asioDrivers.length === 0;
  const asioTooltip = !data.asio_supported
    ? "ASIO support is not enabled in this build"
    : asioDrivers.length === 0
      ? "No ASIO drivers installed"
      : "Use an ASIO audio interface";
  async function toggleAutostart(enabled: boolean) {
    setAutostartBusy(true);
    setAutostartState(enabled);
    try {
      await setAutostart(enabled);
    } catch (e) {
      setAutostartState(!enabled);
      fail(e);
    } finally {
      setAutostartBusy(false);
    }
  }
  async function add() {
    try {
      const path = await choose("folder");
      if (path && !paths.includes(path) && !data.defaults.includes(path))
        set([...paths, path]);
    } catch (e) {
      fail(e);
    }
  }
  return (
    <dialog ref={ref} aria-labelledby="settings" onClose={close}>
      <div className="row justify-between">
        <h2 id="settings">Settings</h2>
        <button aria-label="Close settings" onClick={close}>
          <X />
        </button>
      </div>
      <h3>Startup</h3>
      <label className="setting-toggle">
        <input
          type="checkbox"
          checked={autostart}
          disabled={autostartBusy}
          onChange={(e) => void toggleAutostart(e.target.checked)}
        />
        <span>
          Launch on Windows startup
          <small>Starts minimized in the system tray</small>
        </span>
      </label>
      <label className="setting-toggle mt-2">
        <input
          type="checkbox"
          checked={data.start_engine_on_launch}
          onChange={(e) =>
            void act({ StartEngineOnLaunch: e.target.checked })
          }
        />
        <span>
          Start engine on launch
          <small>Keeps routing and virtual cables active automatically</small>
        </span>
      </label>
      <label
        className="setting-toggle mt-2"
        title="Each newly loaded VST3 runs in a separate astral-vst-host.exe process. Audio passes through dry on timeout or crash. Cross-process polling may use slightly more CPU."
      >
        <input
          type="checkbox"
          checked={data.sandbox_vst3}
          onChange={(e) => void act({ SandboxVst3: e.target.checked })}
        />
        <span>
          Sandbox VST3 (experimental)
          <small>New VST3 loads only. Editors open in separate windows.</small>
        </span>
      </label>
      <h3>Audio</h3>
      <div className="setting-toggle justify-between mb-2">
        <span>
          Audio engine · {data.engine_running ? "Active" : "Stopped"}
          <small>
            {data.engine_running
              ? data.rate
                ? data.rate + " Hz · Virtual cables active"
                : "Virtual cables active"
              : data.engine_error || "Stopped"}
          </small>
        </span>
        <button
          type="button"
          onClick={() => void act({ Engine: !data.engine_running })}
        >
          {data.engine_running ? "Stop Engine" : "Start Engine"}
        </button>
      </div>
      <div className="midi-row mb-2">
        <span>Backend</span>
        <div className="row" role="group" aria-label="Audio backend">
          <button
            type="button"
            aria-pressed={data.audio_backend === "wasapi"}
            onClick={() =>
              void act({
                AudioBackend: {
                  backend: "wasapi",
                  asio_device: data.asio_device,
                },
              })
            }
          >
            WASAPI
          </button>
          <button
            type="button"
            aria-pressed={data.audio_backend === "asio"}
            disabled={asioDisabled}
            title={asioTooltip}
            onClick={() =>
              void act({
                AudioBackend: {
                  backend: "asio",
                  asio_device: data.asio_device ?? asioDrivers[0] ?? null,
                },
              })
            }
          >
            ASIO
          </button>
        </div>
      </div>
      {(data.audio_backend === "asio" || data.asio_supported) && (
        <div className="midi-row mb-2">
          <span>ASIO driver</span>
          <select
            aria-label="ASIO driver"
            disabled={asioDrivers.length === 0}
            value={selectedAsioDriver}
            onChange={(e) =>
              void act({
                AudioBackend: {
                  backend: data.audio_backend,
                  asio_device: e.target.value || null,
                },
              })
            }
          >
            {asioDrivers.length === 0 ? (
              <option value="">No ASIO drivers found</option>
            ) : (
              asioDrivers.map((name) => (
                <option key={name} value={name}>
                  {name}
                </option>
              ))
            )}
          </select>
          <button
            type="button"
            aria-label="Refresh ASIO drivers"
            title="Refresh installed ASIO drivers"
            disabled={asioRefreshing}
            onClick={() => void refreshAsioDrivers()}
          >
            <RefreshCw />
          </button>
        </div>
      )}
      {(data.audio_backend === "asio" || asioDrivers.length === 0) && (
        <div className="setting-toggle justify-between mb-2">
          <span>
            <small>
              For external audio interfaces, prefer your manufacturer&apos;s
              native ASIO driver.
            </small>
          </span>
          <button
            type="button"
            title="Open official FlexASIO releases page in your default browser"
            onClick={() => void openAsioDownloadPage().catch(fail)}
          >
            Get ASIO driver
          </button>
        </div>
      )}
      <label className="setting-toggle">
        <input
          type="checkbox"
          checked={data.safety_limiter}
          onChange={(e) => void act({ SafetyLimiter: e.target.checked })}
        />
        <span>
          Safety Limiter (−0.3 dB)
          <small>Smoothly caps output peaks and zeros NaN/Inf</small>
        </span>
      </label>
      <label className="setting-toggle mt-2">
        <input
          type="checkbox"
          checked={data.cues_enabled}
          onChange={(e) =>
            void act({
              CueSettings: {
                enabled: e.target.checked,
                volume_db: data.cue_volume_db,
              },
            })
          }
        />
        <span>
          Sound cues
          <small>Keybind audio cues play in headphones only (never cables)</small>
        </span>
      </label>
      <div className="midi-row mt-2 mb-2">
        <span>Cue volume</span>
        <input
          type="range"
          aria-label="Sound cue volume"
          min={-48}
          max={0}
          step={1}
          value={Math.round(data.cue_volume_db)}
          disabled={!data.cues_enabled}
          onChange={(e) =>
            void act({
              CueSettings: {
                enabled: data.cues_enabled,
                volume_db: Number(e.target.value),
              },
            })
          }
        />
        <small>{Math.round(data.cue_volume_db)} dB</small>
        <button
          type="button"
          aria-label="Preview sound cue"
          title="Preview sound cue locally"
          disabled={!data.cues_enabled || !data.engine_running}
          onClick={() =>
            void previewCue({ BuiltIn: "toggle" } as BindingCue).catch(fail)
          }
        >
          <Play />
        </button>
      </div>
      <CableMonitor {...cables} />
      <BindingsSection />
      <h3>System folders</h3>
      <p>Scan trusted VST3 and CLAP folders only. Scanning runs native code.</p>
      {data.defaults.map((path) => (
        <p key={path}>{path}</p>
      ))}
      <h3>Custom folders</h3>
      {paths.map((path) => (
        <div className="row justify-between" key={path}>
          <span>{path}</span>
          <button
            aria-label={"Remove " + path}
            onClick={() => set(paths.filter((x) => x !== path))}
          >
            <X />
          </button>
        </div>
      ))}
      <div className="row mt-6 justify-between">
        <button onClick={add}>
          <Plus />
          Add folder
        </button>
        <button
          className="primary"
          onClick={() => {
            close();
            void act({ Scan: paths }, "Plugin scan complete");
          }}
        >
          Save &amp; Rescan
        </button>
      </div>
    </dialog>
  );
}
const Browser = memo(function Browser({
  plugins,
  scenes,
  activeScene,
  tab,
  onTab,
  focusSaveNonce,
  refreshScenes,
}: {
  plugins: Snapshot["plugins"];
  scenes: string[];
  activeScene: string | null;
  tab: SidebarTab;
  onTab: (tab: SidebarTab) => void;
  focusSaveNonce: number;
  refreshScenes: () => void;
}) {
  const [search, set] = useState("");
  const results = useMemo(
    () =>
      plugins
        .map((p, i) => ({ ...p, i }))
        .filter((p) =>
          (p.name + " " + p.vendor + " " + p.format)
            .toLowerCase()
            .includes(search.trim().toLowerCase()),
        ),
    [plugins, search],
  );
  return (
    <aside aria-label={tab === "plugins" ? "Plugin browser" : "Scene browser"}>
      <div className="sidebar-tabs" role="tablist" aria-label="Sidebar">
        <button
          type="button"
          role="tab"
          aria-selected={tab === "plugins"}
          onClick={() => onTab("plugins")}
        >
          Plugins <small>{plugins.length}</small>
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={tab === "scenes"}
          onClick={() => onTab("scenes")}
        >
          Scenes <small>{scenes.length}</small>
        </button>
      </div>
      {tab === "plugins" ? (
        <>
          <input
            type="search"
            aria-label="Search plugins"
            placeholder="Search name, vendor, format"
            value={search}
            onChange={(e) => set(e.target.value)}
          />
          <div className="library">
            {!results.length && (
              <p>
                {plugins.length
                  ? "No matching plugins"
                  : "Add plugin folders in Settings, then rescan."}
              </p>
            )}
            {results.map((p) => (
              <Handle
                key={p.i}
                drag={{ Plugin: p.i }}
                label={"Insert " + p.name}
              >
                <GripVertical />
                <span className="min-w-0 truncate">
                  {p.name}
                  <small className="block truncate">{p.vendor}</small>
                </span>
                <small className="tag">{p.format.toUpperCase()}</small>
              </Handle>
            ))}
          </div>
        </>
      ) : (
        <ScenesPanel
          scenes={scenes}
          activeScene={activeScene}
          focusSaveNonce={focusSaveNonce}
          refresh={refreshScenes}
        />
      )}
    </aside>
  );
});
function LatencyReadout({
  latency,
}: {
  latency: Snapshot["latency"];
}) {
  if (!latency || latency.sample_rate <= 0) {
    return (
      <span className="latency" title="Audio engine stopped">
        —
      </span>
    );
  }
  const hasPdc = latency.pdc_latency_samples > 0;
  const label = hasPdc
    ? latency.total_latency_ms.toFixed(1) +
      " ms · PDC " +
      latency.pdc_latency_ms.toFixed(1) +
      " ms"
    : latency.total_latency_ms.toFixed(1) + " ms";
  const tooltip = [
    latency.sample_rate + " Hz / " + latency.buffer_size + " frames",
    "Buffer: " +
      latency.buffer_latency_ms.toFixed(2) +
      " ms (" +
      latency.buffer_size +
      " samples)",
    "PDC: " +
      latency.pdc_latency_ms.toFixed(2) +
      " ms (" +
      latency.pdc_latency_samples +
      " samples)",
    "Total: " + latency.total_latency_ms.toFixed(2) + " ms",
  ].join("\n");
  return (
    <span className="latency" title={tooltip}>
      {label}
    </span>
  );
}
function App() {
  const { data, error, message } = useMixer();
  const [prefs, settings] = useState(false);
  const cables = useCableMonitor(prefs || !!data?.engine_running);
  const [open, browser] = useState(true);
  const [showMatrix, setShowMatrix] = useState(false);
  const [tab, setTab] = useState<SidebarTab>("plugins");
  const { learning } = useBindings();
  useEffect(() => {
    if (!showMatrix) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || e.defaultPrevented) return;
      if (prefs || learning || hasOpenMenu() || isEditableTarget(e.target)) {
        return;
      }
      setShowMatrix(false);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [showMatrix, prefs, learning]);
  const [scenes, setScenes] = useState<string[]>([]);
  const [focusSaveNonce, setFocusSaveNonce] = useState(0);
  const [notice, showNotice] = useState("");
  const activeScene = data?.active_scene ?? null;
  const hasData = Boolean(data);
  useEffect(() => {
    if (!hasData) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (
        !e.ctrlKey ||
        e.shiftKey ||
        e.altKey ||
        e.metaKey ||
        e.code !== "KeyS" ||
        e.repeat ||
        e.defaultPrevented
      ) {
        return;
      }
      if (learning) return;
      // Always block WebView2's built-in Save Page dialog on Ctrl+S.
      e.preventDefault();
      if (isEditableTarget(e.target)) return;
      void saveCurrentScene();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [hasData, learning]);
  const refreshScenes = useCallback(() => {
    void listScenes()
      .then(setScenes)
      .catch(() => {});
  }, []);
  useEffect(() => {
    refreshScenes();
  }, [activeScene, refreshScenes]);
  const requestSaveScene = useCallback(() => {
    browser(true);
    setTab("scenes");
    setFocusSaveNonce((n) => n + 1);
  }, []);
  const handleTab = useCallback((next: SidebarTab) => {
    setFocusSaveNonce(0);
    setTab(next);
  }, []);
  useEffect(() => {
    const text = error || message;
    showNotice(text);
    if (!text) return;
    const timer = window.setTimeout(() => showNotice(""), 9000);
    return () => window.clearTimeout(timer);
  }, [error, message]);
  if (!data)
    return (
      <div className="p-6" role="status">
        {error || "Opening mixer…"}
      </div>
    );
  const hasCables = data.channels.some(assigned);
  return (
    <Drags>
      <nav>
        <h1>
          <AudioLines />
          AstralAudio
        </h1>
        <button aria-pressed={open} onClick={() => browser(!open)}>
          <PanelLeft />
          Plugins
        </button>
        <button
          aria-pressed={showMatrix}
          title="Toggle Routing Matrix (Esc to return to mixer)"
          onClick={() => setShowMatrix((v) => !v)}
        >
          <LayoutGrid />
          Matrix
        </button>
        <span className="divider" />
        <button
          title="Add a hardware Input strip (e.g. Mic, Instrument, Line In)"
          onClick={() => act("AddInput")}
        >
          <Plus />
          Add Input
        </button>
        <button onClick={() => act("AddBus")}>
          <Plus />
          Add Bus
        </button>
        <button
          title="Add an Output bus (e.g. Headphones, Monitors, Stream)"
          onClick={() => act("AddOutput")}
        >
          <Plus />
          Add Output
        </button>
        <button
          className="ml-auto"
          title="Save scene (Ctrl+S). Right-click to show in Explorer"
          aria-label="Save scene"
          onClick={() => void saveCurrentScene()}
          onContextMenu={(e) => {
            e.preventDefault();
            e.stopPropagation();
            void revealScenesInExplorer();
          }}
        >
          <Save />
          <span>Save</span>
        </button>
        <button
          title="Load session"
          aria-label="Load session"
          onClick={() => file("load")}
        >
          <FolderOpen />
          <span>Load</span>
        </button>
        <button
          aria-label="Settings"
          title="Settings"
          onClick={() => settings(true)}
        >
          <Settings2 />
          <span>Settings</span>
        </button>
        <span className="divider" />
        <button
          className="monitor"
          aria-pressed={data.monitor_enabled}
          title={
            data.monitor_enabled
              ? "Mute physical output (virtual cables keep running)"
              : "Unmute physical output"
          }
          onClick={() => act("Monitor")}
          onContextMenu={(e) => {
            e.preventDefault();
            e.stopPropagation();
            openMenu(e.clientX, e.clientY, [
              {
                kind: "item",
                label: data.monitor_enabled ? "Mute Monitor" : "Unmute Monitor",
                action: () => void act("Monitor"),
              },
              ...bindingMenuItems("ToggleMonitor"),
            ]);
          }}
        >
          <Headphones />
          Monitor
        </button>
      </nav>
      <div className="flex min-h-0 flex-1">
        {open && (
          <Browser
            plugins={data.plugins}
            scenes={scenes}
            activeScene={activeScene}
            tab={tab}
            onTab={handleTab}
            focusSaveNonce={focusSaveNonce}
            refreshScenes={refreshScenes}
          />
        )}
        <main
          className="workspace"
          data-matrix={showMatrix || undefined}
          aria-label={showMatrix ? "Routing matrix" : "Mixer workspace"}
          onContextMenu={(e) => {
            if (showMatrix || isEditableTarget(e.target)) return;
            e.preventDefault();
            e.stopPropagation();
            openMenu(e.clientX, e.clientY, [
              {
                kind: "item",
                label: "Save Current as Scene...",
                action: requestSaveScene,
              },
              {
                kind: "item",
                label: "New Empty Scene",
                action: () => {
                  const target = nextEmptySceneName(scenes);
                  void createEmptyScene(target)
                    .then(refreshScenes)
                    .catch(fail);
                },
              },
              { kind: "divider" },
              {
                kind: "item",
                label: "Add Input",
                action: () => void act("AddInput"),
              },
              {
                kind: "item",
                label: "Add Bus",
                action: () => void act("AddBus"),
              },
              {
                kind: "item",
                label: "Add Output",
                action: () => void act("AddOutput"),
              },
            ]);
          }}
        >
          {showMatrix ? (
            <RoutingMatrix channels={data.channels} />
          ) : (
            <>
              <div
                className="zone zone-main"
                role="region"
                aria-label="Channels"
              >
                {data.channels.map(
                  (c, i) =>
                    !c.pinned_right && (
                      <Strip
                        i={i}
                        key={c.id}
                        channels={data.channels}
                        online={data.engine_running}
                        onSaveScene={requestSaveScene}
                      />
                    ),
                )}
              </div>
              {data.channels.some((c) => c.pinned_right) && (
                <div
                  className="zone zone-pinned"
                  role="region"
                  aria-label="Pinned channels"
                >
                  {data.channels.map(
                    (c, i) =>
                      c.pinned_right && (
                        <Strip
                          i={i}
                          key={c.id}
                          channels={data.channels}
                          online={data.engine_running}
                          onSaveScene={requestSaveScene}
                        />
                      ),
                  )}
                </div>
              )}
            </>
          )}
        </main>
      </div>
      <footer>
        <span
          className="monitor-state"
          data-live={data.engine_running}
          title={
            data.engine_running
              ? "Audio engine running"
              : data.engine_error || "Audio engine stopped"
          }
        >
          {data.engine_running
            ? (hasCables ? "Cables active" : "Engine active") +
              (data.rate ? " · " + data.rate + " Hz" : "")
            : data.engine_error
              ? "Engine error"
              : "Engine stopped"}
        </span>
        <span
          className="monitor-state"
          data-live={data.engine_running && data.monitor_enabled}
          title={
            data.monitor_enabled
              ? "Physical output unmuted"
              : "Physical output muted (virtual cables keep running)"
          }
        >
          {data.monitor_enabled ? "Monitor on" : "Monitor off"}
        </span>
        <span
          className={error && notice ? "truncate warn flex-1" : "truncate flex-1"}
          role={error && notice ? "alert" : "status"}
          title={error || notice}
        >
          {notice ||
            "Drag a grip to move · Double-click or Alt+Left-Click a fader to reset"}
        </span>
        {data.engine_running && <XrunIndicator {...cables} />}
        <LatencyReadout latency={data.latency} />
        <span>{data.channels.length} channels</span>
      </footer>
      {prefs && <Settings cables={cables} close={() => settings(false)} />}
      <LearnOverlay />
      <ContextMenu />
    </Drags>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
void connect().catch(fail);
