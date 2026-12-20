import { useRef, useState } from "react";
import { Cable, GripVertical, Pin, Power, Route, Save, X } from "./icons";
import {
  act,
  adjust,
  edit,
  file,
  mix,
  setMode,
  type Channel,
  type Level,
  type SignalMode,
} from "./model";
import { Handle, useDropSide, useTarget } from "./drag";

function Inline({
  value,
  label,
  save,
}: {
  value: string;
  label: string;
  save: (v: string) => void;
}) {
  const cancel = useRef(false);
  const [draft, set] = useState<string | null>(null);
  if (draft === null)
    return (
      <button
        className="name truncate"
        title={"Rename " + value}
        aria-label={label + ": " + value}
        onClick={() => {
          cancel.current = false;
          set(value);
        }}
      >
        {value}
      </button>
    );
  return (
    <input
      className="name"
      name={
        label === "Windows device name" ? "windowsDeviceName" : "channelName"
      }
      aria-label={label}
      value={draft}
      autoFocus
      onFocus={(e) => e.target.select()}
      onChange={(e) => set(e.target.value)}
      onKeyDown={(e) => {
        if (e.nativeEvent.isComposing) return;
        if (e.key === "Escape") {
          cancel.current = true;
          set(null);
          return;
        }
        if (e.key === "Enter") e.currentTarget.blur();
      }}
      onBlur={(e) => {
        const v = e.target.value.trim();
        set(null);
        if (!cancel.current && v && v !== value) save(v);
      }}
    />
  );
}
type Props = { c: Channel; i: number };
function DeviceControl({ c, i }: Props) {
  const d = c.device;
  const active = d.expose_as_virtual_device;
  return (
    <div className="device">
      <button
        aria-pressed={active}
        aria-label="Virtual cable"
        title="Windows device naming only. Driver arriving in Phase 5."
        onClick={() =>
          act({ Device: [i, { ...d, expose_as_virtual_device: !active }] })
        }
      >
        <Cable />
        <span>{active ? "Cable" : "Virtual cable"}</span>
        {!active && <small>Driver · Phase 5</small>}
      </button>
      {active && (
        <Inline
          label="Windows device name"
          value={d.virtual_device_name || c.name}
          save={(v) => act({ Device: [i, { ...d, virtual_device_name: v }] })}
        />
      )}
    </div>
  );
}
function Insert({ c, i, j }: { j: number } & Props) {
  const s = c.slots[j];
  return (
    <section {...useTarget(i, j)} className="slot" data-bypassed={s.bypass}>
      <div className="slot-head">
        <Handle drag={{ Slot: [i, j] }} label={"Move " + s.name}>
          <GripVertical />
        </Handle>
        {s.missing ? (
          <strong className="warn truncate" title={s.name}>
            Missing: {s.name}
          </strong>
        ) : (
          <button
            className="plugin-name truncate"
            title={"Open " + s.name + " editor"}
            onClick={() => edit(i, j)}
          >
            {s.editing ? "Editing · " : ""}
            {s.name}
          </button>
        )}
        {!s.missing && (
          <button
            className="remove"
            aria-label={"Remove " + s.name}
            title="Remove"
            onClick={() => act({ Remove: [i, j] })}
          >
            <X />
          </button>
        )}
      </div>
      {s.missing ? (
        <div className="row">
          <button onClick={() => file("plugin", i, j)}>Locate</button>
          <button onClick={() => act({ Remove: [i, j] })}>Remove</button>
        </div>
      ) : (
        <div className="mix">
          <button
            className="power"
            title={s.bypass ? "Enable effect" : "Bypass effect"}
            aria-label={"Bypass " + s.name}
            aria-pressed={s.bypass}
            onClick={() => mix(i, j, { bypass: !s.bypass })}
          >
            <Power />
          </button>
          <small>Wet</small>
          <input
            type="range"
            min="0"
            max="1"
            step=".01"
            value={s.wet}
            aria-label={s.name + " wet mix"}
            aria-valuetext={Math.round(100 * s.wet) + "% wet"}
            title="Double-click or Alt+Right-Click to reset to 100%"
            onDoubleClick={() => mix(i, j, { wet: 1 })}
            onContextMenu={(e) => {
              if (!e.altKey) return;
              e.preventDefault();
              mix(i, j, { wet: 1 });
            }}
            onChange={(e) => mix(i, j, { wet: e.target.valueAsNumber })}
          />
          <output>{Math.round(s.wet * 100)}%</output>
        </div>
      )}
    </section>
  );
}
function Rack({ c, i }: Props) {
  const end = useTarget(i, c.slots.length);
  return (
    <>
      <div className="row section-title">
        <h3>Inserts · {c.slots.length}</h3>
        <button
          className="ml-auto"
          title="Save FX chain"
          aria-label="Save FX chain"
          onClick={() => file("save", i)}
        >
          <Save />
        </button>
      </div>
      {c.slots.map((s, j) => (
        <Insert c={c} i={i} j={j} key={s.name + j} />
      ))}
      <div {...end} className="well">
        Drop plugin here
      </div>
    </>
  );
}
function db(gain: number) {
  return (gain === 0 ? "−∞" : (20 * Math.log10(gain)).toFixed(1)) + " dB";
}
// Keep the model in linear gain. The bottom interval gives silence its
// own stop below the meter's -60 dB floor.
const floor = -66;
const ceiling = 6.02;
const position = (dB: number) => ((dB - floor) / (ceiling - floor)) * 100 + "%";
const marks = [ceiling, 0, -12, -24, -48, floor];

const signalModes: [SignalMode, string, string][] = [
  ["Stereo", "ST", "Stereo"],
  ["Left", "L", "Left -> Mono"],
  ["Right", "R", "Right -> Mono"],
  ["Mono", "M", "Mono Sum"],
];

function SignalModeControl({ c, i }: Props) {
  return (
    <div
      className="signal-mode"
      role="group"
      aria-label={c.name + " signal mode"}
    >
      {signalModes.map(([mode, label, hint]) => (
        <button
          key={mode}
          type="button"
          title={hint}
          aria-label={c.name + " " + hint}
          aria-pressed={c.signal_mode === mode}
          onClick={() => setMode(i, mode)}
        >
          {label}
        </button>
      ))}
    </div>
  );
}

function Fader({
  level,
  i,
  j = null,
  name,
}: {
  level: Level;
  i: number;
  j?: number | null;
  name: string;
}) {
  const { gain, mute } = level;
  const channel = j === null;
  const value =
    gain > 0
      ? Math.min(ceiling, Math.max(floor + 0.01, 20 * Math.log10(gain)))
      : floor;
  const slider = (
    <input
      type="range"
      min={channel ? floor : 0}
      max={channel ? ceiling : 2}
      step={channel ? 0.01 : 0.001}
      value={channel ? value : gain}
      aria-orientation={channel ? "vertical" : "horizontal"}
      aria-label={name + " gain"}
      aria-valuetext={db(gain)}
      title="Double-click or Alt+Right-Click to reset to 0 dB"
      onDoubleClick={() => adjust(i, j, { gain: 1 })}
      onContextMenu={(e) => {
        if (!e.altKey) return;
        e.preventDefault();
        adjust(i, j, { gain: 1 });
      }}
      onChange={(e) => {
        const n = e.target.valueAsNumber;
        const next = !channel
          ? n
          : n === floor
            ? 0
            : n === ceiling
              ? 2
              : 10 ** (n / 20);
        adjust(i, j, { gain: next });
      }}
    />
  );
  const toggle = (
    <button
      className="mute"
      title={"Mute " + name}
      aria-label={"Mute " + name}
      aria-pressed={mute}
      onClick={() => adjust(i, j, { mute: !mute })}
    >
      {channel ? (mute ? "Muted" : "Mute") : "M"}
    </button>
  );
  if (!channel)
    return (
      <>
        {toggle}
        {slider}
        <output>{db(gain)}</output>
      </>
    );
  return (
    <>
      <div className="rail">
        {slider}
        <span className="cap" style={{ bottom: position(value) }} />
      </div>
      <div className="readout">
        <output>{db(gain)}</output>
        {toggle}
      </div>
    </>
  );
}

function Deck({ c, i, online }: Props & { online: boolean }) {
  return (
    <div className="deck">
      <div className="scale" aria-hidden="true">
        {marks.map((mark) => (
          <span
            key={mark}
            style={{ bottom: position(mark) }}
            data-unity={mark === 0}
          >
            {mark === floor
              ? "−∞"
              : mark === ceiling
                ? "+6"
                : String(mark).replace("-", "−")}
          </span>
        ))}
      </div>
      <div
        key={String(online)}
        id={"meter-" + c.id}
        className="meter"
        role="img"
        aria-label="Stereo peak, −60 to 0 dB"
      >
        <div className="clips">
          <i />
          <i />
        </div>
        <div
          className="bars"
          style={{ bottom: position(-60), top: `calc(100% - ${position(0)})` }}
        >
          <i>
            <b />
          </i>
          <i>
            <b />
          </i>
        </div>
      </div>
      <Fader level={c} name={c.name} i={i} />
    </div>
  );
}

export function Strip({
  channels,
  i,
  online,
}: {
  channels: Channel[];
  i: number;
  online: boolean;
}) {
  const c = channels[i];
  const dropSide = useDropSide(i);
  return (
    <article
      {...useTarget(i)}
      data-strip={i}
      data-drop-side={dropSide}
      className={c.role}
      aria-label={c.name}
    >
      <header className="row">
        <Handle drag={{ Channel: i }} label={"Move " + c.name}>
          <GripVertical />
        </Handle>
        <div className="flex-1 min-w-0">
          <div className="identity">
            <h3>
              <span>
                {c.role === "Input" ? "IN" : c.role === "Group" ? "BUS" : "OUT"}
              </span>
              {String(i + 1).padStart(2, "0")}
            </h3>
            <div className="identity-actions">
              {c.role !== "Input" && <DeviceControl c={c} i={i} />}
              <button
                type="button"
                className="pin-btn"
                aria-pressed={c.pinned_right}
                aria-label={
                  c.pinned_right ? "Unpin " + c.name : "Pin " + c.name + " to right"
                }
                title={c.pinned_right ? "Unpin from right" : "Pin to right"}
                onClick={() => act({ Pin: [i, !c.pinned_right] })}
              >
                <Pin />
              </button>
              {c.role === "Group" && (
                <button
                  type="button"
                  className="remove delete-bus"
                  aria-label={"Delete " + c.name}
                  title={"Delete " + c.name}
                  onClick={() => act({ DeleteBus: i })}
                >
                  <X />
                </button>
              )}
            </div>
          </div>
          <div className="name-row">
            <Inline
              value={c.name}
              label="Channel name"
              save={(name) => act({ Rename: [i, name] })}
            />
            <SignalModeControl c={c} i={i} />
          </div>
        </div>
      </header>
      <div className="routing">
        <Rack i={i} c={c} />
        <div className="row section-title sends justify-between">
          <h3>Sends · {c.sends.length}</h3>
          <Handle drag={{ Send: i }} label={"Drag to route " + c.name}>
            <Route />
            Send
          </Handle>
        </div>
        {c.sends.map((s, j) => {
          const target =
            channels.find((x) => x.id === s.destination)?.name ?? "Unknown";
          return (
            <section className="send" key={s.destination}>
              <strong className="truncate flex-1" title={target}>
                {target}
              </strong>
              <button
                className="tap"
                aria-label={"Post-fader send to " + target}
                aria-pressed={s.tap === "Post"}
                title="Switch pre/post fader"
                onClick={() => act({ Tap: [i, j] })}
              >
                {s.tap}
              </button>
              <Fader level={s} i={i} j={j} name={"send to " + target} />
              <button
                className="remove"
                aria-label={"Remove send to " + target}
                onClick={() => act({ Disconnect: [i, j] })}
              >
                <X />
              </button>
            </section>
          );
        })}
        {!c.sends.length && <p>Drag Send to another strip</p>}
      </div>
      <Deck c={c} i={i} online={online} />
    </article>
  );
}
