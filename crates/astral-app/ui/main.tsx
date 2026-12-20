import { createRoot } from "react-dom/client";
import { memo, useMemo, useEffect, useRef, useState } from "react";
import {
  AudioLines,
  FolderOpen,
  Headphones,
  GripVertical,
  PanelLeft,
  Plus,
  Save,
  Settings2,
  X,
} from "./icons";
import {
  type Snapshot,
  act,
  choose,
  connect,
  fail,
  file,
  getAutostart,
  setAutostart,
  useMixer,
} from "./model";
import { Drags, Handle } from "./drag";
import { ContextMenu } from "./menu";
import { Strip } from "./strip";
import "./style.css";

function Settings({ close }: { close: () => void }) {
  const data = useMixer().data!;
  const ref = useRef<HTMLDialogElement>(null);
  const [paths, set] = useState(data.paths);
  const [autostart, setAutostartState] = useState(data.start_with_windows);
  const [autostartBusy, setAutostartBusy] = useState(false);
  useEffect(() => {
    ref.current?.showModal();
    let active = true;
    getAutostart()
      .then((enabled) => {
        if (active) setAutostartState(enabled);
      })
      .catch(fail);
    return () => {
      active = false;
    };
  }, []);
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
        <h2 id="settings">Plugin settings</h2>
        <button aria-label="Close settings" onClick={close}>
          <X />
        </button>
      </div>
      <p>Scan trusted VST3 and CLAP folders only. Scanning runs native code.</p>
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
      <h3>Audio</h3>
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
      <h3>System folders</h3>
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
}: {
  plugins: Snapshot["plugins"];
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
    <aside aria-label="Plugin browser">
      <h2>
        Plugins <small>{results.length}</small>
      </h2>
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
          <Handle key={p.i} drag={{ Plugin: p.i }} label={"Insert " + p.name}>
            <GripVertical />
            <span className="min-w-0 truncate">
              {p.name}
              <small className="block truncate">{p.vendor}</small>
            </span>
            <small className="tag">{p.format.toUpperCase()}</small>
          </Handle>
        ))}
      </div>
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
      <span className="latency" title="Monitoring offline">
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
  const [open, browser] = useState(true);
  const [notice, showNotice] = useState("");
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
        <span className="divider" />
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
          title="Save session"
          aria-label="Save session"
          onClick={() => file("save")}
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
          aria-pressed={!!data.rate}
          onClick={() => act("Monitor")}
        >
          <Headphones />
          Monitor
        </button>
      </nav>
      <div className="flex min-h-0 flex-1">
        {open && <Browser plugins={data.plugins} />}
        <main className="workspace" aria-label="Mixer workspace">
          <div className="zone zone-main" role="region" aria-label="Channels">
            {data.channels.map(
              (c, i) =>
                !c.pinned_right && (
                  <Strip
                    i={i}
                    key={c.id}
                    channels={data.channels}
                    online={!!data.rate}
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
                      online={!!data.rate}
                    />
                  ),
              )}
            </div>
          )}
        </main>
      </div>
      <footer>
        <span className="monitor-state" data-live={!!data.rate}>
          {data.rate ? "Monitoring · " + data.rate + " Hz" : "Monitor off"}
        </span>
        <span
          className={error && notice ? "truncate warn flex-1" : "truncate flex-1"}
          role={error && notice ? "alert" : "status"}
          title={error || notice}
        >
          {notice ||
            "Drag a grip to move · Double-click or Alt+Left-Click a fader to reset"}
        </span>
        <LatencyReadout latency={data.latency} />
        <span>{data.channels.length} channels</span>
      </footer>
      {prefs && <Settings close={() => settings(false)} />}
      <ContextMenu />
    </Drags>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
void connect().catch(fail);
