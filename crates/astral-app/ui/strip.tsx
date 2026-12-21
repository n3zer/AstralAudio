import { useEffect, useRef, useState, type CSSProperties } from "react";
import { Cable, GripVertical, Pin, Power, Route, Save, X } from "./icons";
import {
  act,
  adjust,
  copyInsert,
  duplicateInsert,
  edit,
  file,
  listInputDevices,
  listOutputDevices,
  mix,
  pasteInsert,
  setChannelColor,
  setChannelInput,
  setChannelOutput,
  setFxBypass,
  setMode,
  setPan,
  setSolo,
  useMixer,
  type Channel,
  type InputDeviceInfo,
  type Level,
  type OutputDeviceInfo,
  type SignalMode,
} from "./model";
import { Handle, useDropSide, useTarget } from "./drag";
import {
  bindingMenuItems,
  controlMenuProps,
  isEditableTarget,
  openMenu,
  type ColorSwatch,
  type MenuItem,
} from "./menu";

const CHANNEL_COLORS: readonly ColorSwatch[] = [
  { label: "Default", value: null },
  { label: "Steel Blue", value: "#4A7BA7" },
  { label: "Sage", value: "#4E8A6E" },
  { label: "Amber", value: "#B0833E" },
  { label: "Rose", value: "#A85458" },
  { label: "Violet", value: "#7B66A3" },
  { label: "Slate", value: "#6E7B85" },
  { label: "Teal", value: "#3F878C" },
];

function Inline({
  value,
  label,
  save,
  editing = false,
  editNonce = 0,
  onDone,
}: {
  value: string;
  label: string;
  save: (v: string) => void;
  editing?: boolean;
  editNonce?: number;
  onDone?: () => void;
}) {
  const cancel = useRef(false);
  const [draft, set] = useState<string | null>(editing ? value : null);
  useEffect(() => {
    if (editNonce > 0) {
      cancel.current = false;
      set(value);
    }
  }, [editNonce, value]);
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
        label === "Cable alias" ? "windowsDeviceName" : "channelName"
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
          onDone?.();
          return;
        }
        if (e.key === "Enter") e.currentTarget.blur();
      }}
      onBlur={(e) => {
        const v = e.target.value.trim();
        set(null);
        if (!cancel.current && v && v !== value) save(v);
        onDone?.();
      }}
    />
  );
}
type Props = { c: Channel; i: number };
const DEFAULT_INPUT_VALUE = "__default__";

function describeDevice(info: InputDeviceInfo) {
  return (
    info.name +
    (info.sample_rate
      ? " · " + Math.round(info.sample_rate / 1000) + " kHz"
      : "") +
    (info.channels ? " · " + info.channels + " ch" : "")
  );
}

function InputDeviceSelect({ c, i }: Props) {
  const [devices, setDevices] = useState<InputDeviceInfo[]>([]);
  const refresh = () => {
    void listInputDevices()
      .then(setDevices)
      .catch(() => {});
  };
  useEffect(() => {
    refresh();
  }, []);
  const isGroup = c.role === "Group";
  const selectedValue =
    c.input_device === null
      ? isGroup
        ? ""
        : DEFAULT_INPUT_VALUE
      : c.input_device;
  const currentInfo =
    c.input_device &&
    c.input_device.length > 0 &&
    c.input_device !== DEFAULT_INPUT_VALUE
      ? devices.find((d) => d.id === c.input_device)
      : undefined;
  const missingSaved =
    !!c.input_device &&
    c.input_device.length > 0 &&
    c.input_device !== DEFAULT_INPUT_VALUE &&
    !currentInfo;
  const isDefault =
    selectedValue === DEFAULT_INPUT_VALUE;
  const isNone = selectedValue === "";
  const tooltip = isDefault
    ? "System Default input"
    : isNone
      ? isGroup
        ? "No direct input (pure summing bus)"
        : "No input assigned (silent)"
      : c.input_missing || missingSaved
        ? c.input_device + " (unavailable — outputting silence)"
        : currentInfo
          ? describeDevice(currentInfo)
          : c.input_device!;
  return (
    <select
      className="input-select"
      aria-label={c.name + " input device"}
      title={tooltip}
      data-missing={c.input_missing || undefined}
      value={selectedValue}
      onFocus={refresh}
      onPointerDown={refresh}
      onChange={(e) => {
        const value = e.target.value;
        const next = isGroup
          ? value === ""
            ? null
            : value
          : value === DEFAULT_INPUT_VALUE
            ? null
            : value;
        void setChannelInput(i, next);
      }}
    >
      {isGroup ? (
        <>
          <option value="">None</option>
          <option value={DEFAULT_INPUT_VALUE}>System Default</option>
        </>
      ) : (
        <>
          <option value={DEFAULT_INPUT_VALUE}>System Default</option>
          <option value="">None</option>
        </>
      )}
      {missingSaved && (
        <option value={c.input_device!}>
          {c.input_device} (Offline)
        </option>
      )}
      {devices.map((d) => (
        <option key={d.id} value={d.id}>
          {d.name}
          {d.is_default ? " (Default)" : ""}
        </option>
      ))}
    </select>
  );
}

function OutputDeviceSelect({ c, i }: Props) {
  const [devices, setDevices] = useState<OutputDeviceInfo[]>([]);
  const refresh = () => {
    void listOutputDevices()
      .then(setDevices)
      .catch(() => {});
  };
  useEffect(() => {
    refresh();
  }, []);
  // `null` follows the system default; "" is an intentionally silent bus.
  const selectedValue =
    c.output_device === null ? DEFAULT_INPUT_VALUE : c.output_device;
  const named = !!c.output_device;
  const currentInfo = named
    ? devices.find((d) => d.id === c.output_device)
    : undefined;
  const missingSaved = named && !currentInfo;
  const tooltip =
    selectedValue === DEFAULT_INPUT_VALUE
      ? "System Default output"
      : selectedValue === ""
        ? "No output device (bus reaches no hardware)"
        : c.output_missing || missingSaved
          ? c.output_device + " (unavailable — feed silenced)"
          : currentInfo
            ? describeDevice(currentInfo)
            : c.output_device!;
  return (
    <select
      className="input-select"
      aria-label={c.name + " output device"}
      title={tooltip}
      data-missing={c.output_missing || undefined}
      value={selectedValue}
      onFocus={refresh}
      onPointerDown={refresh}
      onChange={(e) => {
        const value = e.target.value;
        void setChannelOutput(i, value === DEFAULT_INPUT_VALUE ? null : value);
      }}
    >
      <option value={DEFAULT_INPUT_VALUE}>System Default</option>
      <option value="">None</option>
      {missingSaved && (
        <option value={c.output_device!}>{c.output_device} (Offline)</option>
      )}
      {devices.map((d) => (
        <option key={d.id} value={d.id}>
          {d.name}
          {d.is_default ? " (Default)" : ""}
        </option>
      ))}
    </select>
  );
}

function CableControls({ c, i, renameNonce }: Props & { renameNonce: number }) {
  const [renaming, setRenaming] = useState(false);
  const d = c.device;
  const active = d.expose_as_virtual_device && d.virtual_cable_id != null;
  const name = d.virtual_device_name || c.name;
  useEffect(() => {
    if (renameNonce > 0) setRenaming(true);
  }, [renameNonce]);
  const direction = c.role === "Input" ? "Render" : "Capture";
  const choose = (index: number) =>
    void act({
      Device: [
        i,
        {
          ...d,
          virtual_cable_id: index,
          expose_as_virtual_device: true,
        },
      ],
    });
  const menu = (x: number, y: number) =>
    openMenu(x, y, [
      ...Array.from({ length: 8 }, (_, index) => ({
        kind: "item" as const,
        label:
          direction +
          " " +
          (index + 1) +
          (active && index === d.virtual_cable_id ? " (current)" : ""),
        action: () => choose(index),
      })),
      ...(d.virtual_cable_id != null
        ? [
            {
              kind: "item" as const,
              label: active
                ? c.role === "Input"
                  ? "Disable and use hardware input"
                  : "Disable capture"
                : "Enable cable",
              action: () =>
                void act({
                  Device: [i, { ...d, expose_as_virtual_device: !active }],
                }),
            },
            {
              kind: "item" as const,
              label: "Rename cable alias...",
              action: () => setRenaming(true),
            },
          ]
        : []),
    ]);
  if (renaming)
    return (
      <div className="device device-rename">
        <Inline
          label="Cable alias"
          value={name}
          editing
          onDone={() => setRenaming(false)}
          save={(v) => act({ Device: [i, { ...d, virtual_device_name: v }] })}
        />
      </div>
    );
  return (
    <>
      {c.role === "Output" ? (
        <OutputDeviceSelect c={c} i={i} />
      ) : (
        <InputDeviceSelect c={c} i={i} />
      )}
      <button
        type="button"
        className="cable-btn"
        aria-pressed={active}
        aria-label={direction + " cable for " + name}
        title={
          direction +
          " cable " +
          (d.virtual_cable_id == null
            ? "unassigned"
            : d.virtual_cable_id + 1 + " - " + name + (active ? "" : " (off)"))
        }
        onClick={(e) => menu(e.clientX, e.clientY)}
        onContextMenu={(e) => {
          e.preventDefault();
          e.stopPropagation();
          menu(e.clientX, e.clientY);
        }}
      >
        {active && d.virtual_cable_id != null ? d.virtual_cable_id + 1 : <Cable />}
      </button>
    </>
  );
}
function Insert({
  c,
  i,
  j,
  channels,
}: { j: number; channels: Channel[] } & Props) {
  const s = c.slots[j];
  const wetMenu = controlMenuProps(
    () => mix(i, j, { wet: 1 }),
    () => [
      {
        kind: "item",
        label: "Reset to 100%",
        hint: "Alt+Click",
        action: () => mix(i, j, { wet: 1 }),
      },
      { kind: "item", label: "Set 50%", action: () => mix(i, j, { wet: 0.5 }) },
      {
        kind: "item",
        label: "Set 0% (Dry)",
        action: () => mix(i, j, { wet: 0 }),
      },
      ...bindingMenuItems({ InsertWet: [i, j] }),
    ],
  );
  const insertMenu = (e: React.MouseEvent) => {
    e.preventDefault();
    e.stopPropagation();
    const otherTargets: MenuItem[] = channels
      .map((ch, idx) => ({ ch, idx }))
      .filter(({ idx }) => idx !== i)
      .map(({ ch, idx }) => ({
        kind: "item",
        label: ch.name,
        action: () => void duplicateInsert(i, j, idx, null),
      }));
    const copyItems: MenuItem[] = [
      {
        kind: "item",
        label: "Copy Plugin",
        action: () => void copyInsert(i, j),
      },
      {
        kind: "item",
        label: "Duplicate",
        hint: "Ctrl+Drag",
        action: () => void duplicateInsert(i, j, i, j + 1),
      },
      ...(otherTargets.length > 0
        ? [
            {
              kind: "submenu" as const,
              label: "Duplicate to…",
              items: otherTargets,
            },
          ]
        : []),
    ];
    const items: MenuItem[] = s.missing
      ? [
          {
            kind: "item",
            label: "Locate Plugin…",
            action: () => void file("plugin", i, j),
          },
          { kind: "divider" },
          ...copyItems,
          { kind: "divider" },
          {
            kind: "item",
            label: "Remove",
            action: () => void act({ Remove: [i, j] }),
          },
        ]
      : [
          {
            kind: "item",
            label: "Open Editor",
            action: () => void edit(i, j),
          },
          {
            kind: "item",
            label: s.bypass ? "Enable Effect" : "Bypass Effect",
            action: () => mix(i, j, { bypass: !s.bypass }),
          },
          {
            kind: "item",
            label: "Reset Wet (100%)",
            hint: "Alt+Click",
            action: () => mix(i, j, { wet: 1 }),
          },
          { kind: "divider" },
          ...copyItems,
          ...bindingMenuItems({ InsertBypass: [i, j] }),
          { kind: "divider" },
          {
            kind: "item",
            label: "Remove",
            action: () => void act({ Remove: [i, j] }),
          },
        ];
    openMenu(e.clientX, e.clientY, items);
  };
  return (
    <section
      {...useTarget(i, j)}
      className="slot"
      data-bypassed={s.bypass}
      onContextMenu={insertMenu}
    >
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
        <div className="mix" {...wetMenu}>
          <button
            className="power"
            title={s.bypass ? "Enable effect" : "Bypass effect"}
            aria-label={"Bypass " + s.name}
            aria-pressed={s.bypass}
            onClick={() => mix(i, j, { bypass: !s.bypass })}
            onContextMenu={(e) => {
              e.preventDefault();
              e.stopPropagation();
              openMenu(e.clientX, e.clientY, [
                {
                  kind: "item",
                  label: s.bypass ? "Enable Effect" : "Bypass Effect",
                  action: () => mix(i, j, { bypass: !s.bypass }),
                },
                ...bindingMenuItems({ InsertBypass: [i, j] }),
              ]);
            }}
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
            title="Double-click or Alt+Left-Click to reset to 100%"
            onChange={(e) => mix(i, j, { wet: e.target.valueAsNumber })}
          />
          <output>{Math.round(s.wet * 100)}%</output>
        </div>
      )}
    </section>
  );
}
function Rack({
  c,
  i,
  channels,
  copiedInsert,
}: Props & { channels: Channel[]; copiedInsert: string | null }) {
  const end = useTarget(i, c.slots.length);
  const openInsertsMenu = (e: React.MouseEvent) => {
    if (!copiedInsert) return;
    e.preventDefault();
    e.stopPropagation();
    openMenu(e.clientX, e.clientY, [
      {
        kind: "item",
        label: "Paste Plugin: " + copiedInsert,
        action: () => void pasteInsert(i, null),
      },
      { kind: "divider" },
      {
        kind: "item",
        label: c.fx_bypass ? "Enable FX Chain" : "Toggle FX Bypass",
        action: () => setFxBypass(i, !c.fx_bypass),
      },
    ]);
  };
  return (
    <>
      <div className="row section-title" onContextMenu={openInsertsMenu}>
        <h3>Inserts · {c.slots.length}</h3>
        <button
          type="button"
          className="ml-auto fx-bypass"
          aria-label={
            c.fx_bypass
              ? "Enable all FX on " + c.name
              : "Bypass all FX on " + c.name
          }
          aria-pressed={c.fx_bypass}
          title={
            c.fx_bypass
              ? "FX Bypassed — Click to enable all inserts"
              : "Bypass all inserts (preserves individual bypass states)"
          }
          onClick={() => setFxBypass(i, !c.fx_bypass)}
          onContextMenu={(e) => {
            e.preventDefault();
            e.stopPropagation();
            openMenu(e.clientX, e.clientY, [
              {
                kind: "item",
                label: c.fx_bypass ? "Enable FX Chain" : "Bypass FX Chain",
                action: () => setFxBypass(i, !c.fx_bypass),
              },
              ...bindingMenuItems({ ChannelFxBypass: i }),
            ]);
          }}
        >
          FX
        </button>
        <Handle
          drag={{ Chain: i }}
          className="save-chain handle"
          label={
            c.slots.length > 0
              ? "Save FX Chain · Drag to another strip to duplicate"
              : "Save FX Chain"
          }
          ghost={"Duplicate " + c.name + " FX chain"}
          disabled={c.slots.length === 0}
          onClick={() => file("save", i)}
        >
          <Save />
        </Handle>
      </div>
      <div
        className="inserts-list"
        data-fx-bypassed={c.fx_bypass || undefined}
      >
        {c.slots.map((s, j) => (
          <Insert c={c} i={i} j={j} channels={channels} key={s.name + j} />
        ))}
      </div>
      <div {...end} className="well" onContextMenu={openInsertsMenu}>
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

function panLabel(pan: number) {
  const pct = Math.round(Math.abs(pan) * 100);
  if (pct === 0) return "C";
  return pct + (pan < 0 ? "L" : "R");
}

const gainDb = (dB: number) => 10 ** (dB / 20);

function Fader({
  level,
  i,
  j = null,
  name,
  solo,
  pan,
  showSolo,
}: {
  level: Level;
  i: number;
  j?: number | null;
  name: string;
  solo?: boolean;
  pan?: number;
  showSolo?: boolean;
}) {
  const { gain, mute } = level;
  const channel = j === null;
  const value =
    gain > 0
      ? Math.min(ceiling, Math.max(floor + 0.01, 20 * Math.log10(gain)))
      : floor;
  const faderMenu = controlMenuProps(
    () => adjust(i, j, { gain: 1 }),
    (): MenuItem[] =>
      channel
        ? [
            {
              kind: "item",
              label: "Reset to 0.0 dB",
              hint: "Alt+Click",
              action: () => adjust(i, j, { gain: 1 }),
            },
            {
              kind: "item",
              label: "Set -6.0 dB",
              action: () => adjust(i, j, { gain: gainDb(-6) }),
            },
            {
              kind: "item",
              label: "Set -12.0 dB",
              action: () => adjust(i, j, { gain: gainDb(-12) }),
            },
            {
              kind: "item",
              label: "Set -∞ dB",
              action: () => adjust(i, j, { gain: 0 }),
            },
            { kind: "divider" },
            {
              kind: "item",
              label: "Toggle Mute",
              action: () => adjust(i, j, { mute: !mute }),
            },
            ...(showSolo
              ? [
                  {
                    kind: "item" as const,
                    label: "Toggle Solo",
                    action: () => setSolo(i, !solo),
                  },
                ]
              : []),
            ...bindingMenuItems({ ChannelFader: i }),
          ]
        : [
            {
              kind: "item",
              label: "Reset to 0.0 dB",
              hint: "Alt+Click",
              action: () => adjust(i, j, { gain: 1 }),
            },
            {
              kind: "item",
              label: "Set -6.0 dB",
              action: () => adjust(i, j, { gain: gainDb(-6) }),
            },
            {
              kind: "item",
              label: "Set -12.0 dB",
              action: () => adjust(i, j, { gain: gainDb(-12) }),
            },
            { kind: "divider" },
            {
              kind: "item",
              label: "Toggle Pre / Post",
              action: () => void act({ Tap: [i, j!] }),
            },
            {
              kind: "item",
              label: "Toggle Mute",
              action: () => adjust(i, j, { mute: !mute }),
            },
            ...bindingMenuItems({ SendLevel: [i, j!] }),
            { kind: "divider" },
            {
              kind: "item",
              label: "Remove Send",
              action: () => void act({ Disconnect: [i, j!] }),
            },
          ],
  );
  const panMenu = controlMenuProps(
    () => setPan(i, 0),
    () => [
      {
        kind: "item",
        label: "Center (C)",
        hint: "Alt+Click",
        action: () => setPan(i, 0),
      },
      { kind: "item", label: "Hard Left (L)", action: () => setPan(i, -1) },
      { kind: "item", label: "Hard Right (R)", action: () => setPan(i, 1) },
      ...bindingMenuItems({ ChannelPan: i }),
    ],
  );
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
      title="Double-click or Alt+Left-Click to reset to 0 dB"
      onChange={(e) => {
        const n = e.target.valueAsNumber;
        const next = !channel
          ? n
          : n === floor
            ? 0
            : n === ceiling
              ? 2
              : gainDb(n);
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
      onContextMenu={(e) => {
        e.preventDefault();
        e.stopPropagation();
        openMenu(e.clientX, e.clientY, [
          {
            kind: "item",
            label: mute ? "Unmute" : "Toggle Mute",
            action: () => adjust(i, j, { mute: !mute }),
          },
          ...bindingMenuItems(
            channel ? { ChannelMute: i } : { SendMute: [i, j!] },
          ),
        ]);
      }}
    >
      {channel ? (mute ? (showSolo ? "M" : "Muted") : showSolo ? "M" : "Mute") : "M"}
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
  const p = pan ?? 0;
  const label = panLabel(p);
  return (
    <>
      <div className="rail" {...faderMenu}>
        {slider}
        <span className="cap" style={{ bottom: position(value) }} />
      </div>
      <div className="pan-row" {...panMenu}>
        <span>L</span>
        <input
          type="range"
          min="-1"
          max="1"
          step="0.01"
          value={p}
          aria-label={name + " pan"}
          aria-valuetext={label}
          title={"Pan: " + label + " (Double-click or Alt+Left-Click to center)"}
          onChange={(e) => setPan(i, e.target.valueAsNumber)}
        />
        <span>R</span>
      </div>
      <div className="readout">
        <output {...faderMenu}>{db(gain)}</output>
        <div className="readout-actions">
          {toggle}
          {showSolo && (
            <button
              type="button"
              className="solo"
              title={"Solo " + name}
              aria-label={"Solo " + name}
              aria-pressed={!!solo}
              onClick={() => setSolo(i, !solo)}
              onContextMenu={(e) => {
                e.preventDefault();
                e.stopPropagation();
                openMenu(e.clientX, e.clientY, [
                  {
                    kind: "item",
                    label: solo ? "Unsolo" : "Toggle Solo",
                    action: () => setSolo(i, !solo),
                  },
                  ...bindingMenuItems({ ChannelSolo: i }),
                ]);
              }}
            >
              S
            </button>
          )}
        </div>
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
      <Fader
        level={c}
        name={c.name}
        i={i}
        solo={c.solo}
        pan={c.pan}
        showSolo={c.role !== "Output"}
      />
    </div>
  );
}

export function Strip({
  channels,
  i,
  online,
  onSaveScene,
}: {
  channels: Channel[];
  i: number;
  online: boolean;
  onSaveScene: () => void;
}) {
  const c = channels[i];
  const copiedInsert = useMixer().data?.copied_insert ?? null;
  const dropSide = useDropSide(i);
  const [renameNonce, setRenameNonce] = useState(0);
  const [cableRenameNonce, setCableRenameNonce] = useState(0);
  const deletable =
    c.role === "Group" || channels.filter((x) => x.role === c.role).length > 1;
  const openStripMenu = (e: React.MouseEvent) => {
    if (isEditableTarget(e.target)) return;
    e.preventDefault();
    e.stopPropagation();
    const items: MenuItem[] = [
      {
        kind: "item",
        label: "Rename",
        action: () => setRenameNonce((n) => n + 1),
      },
      { kind: "divider" },
      {
        kind: "swatches",
        label: "Header Color",
        selected: c.color,
        swatches: CHANNEL_COLORS,
        onSelect: (color) => setChannelColor(i, color),
      },
      { kind: "divider" },
      {
        kind: "item",
        label: c.mute ? "Unmute" : "Toggle Mute",
        action: () => adjust(i, null, { mute: !c.mute }),
      },
      ...(c.role !== "Output"
        ? [
            {
              kind: "item" as const,
              label: c.solo ? "Unsolo" : "Toggle Solo",
              action: () => setSolo(i, !c.solo),
            },
          ]
        : []),
      {
        kind: "item",
        label: c.fx_bypass ? "Enable FX Chain" : "Toggle FX Bypass",
        action: () => setFxBypass(i, !c.fx_bypass),
      },
      {
        kind: "item",
        label: c.pinned_right ? "Unpin from Right" : "Pin to Right",
        action: () => void act({ Pin: [i, !c.pinned_right] }),
      },
      ...(c.device.virtual_cable_id != null && c.device.expose_as_virtual_device
        ? [
            {
              kind: "item" as const,
              label: "Rename cable alias…",
              action: () => setCableRenameNonce((n) => n + 1),
            },
          ]
        : []),
      ...(copiedInsert
        ? [
            { kind: "divider" as const },
            {
              kind: "item" as const,
              label: "Paste Plugin: " + copiedInsert,
              action: () => void pasteInsert(i, null),
            },
          ]
        : []),
      ...bindingMenuItems({ ChannelMute: i }),
      { kind: "divider" },
      {
        kind: "item",
        label: "Save Current as Scene...",
        action: onSaveScene,
      },
      ...(deletable
        ? [
            {
              kind: "item" as const,
              label: "Delete " + c.name,
              action: () => void act({ DeleteBus: i }),
            },
          ]
        : []),
    ];
    openMenu(e.clientX, e.clientY, items);
  };
  const style = c.color
    ? ({ "--channel-accent": c.color } as CSSProperties)
    : undefined;
  return (
    <article
      {...useTarget(i)}
      data-strip={i}
      data-drop-side={dropSide}
      data-accent={c.color ? "true" : undefined}
      className={c.role}
      style={style}
      aria-label={c.name}
      onContextMenu={openStripMenu}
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
              <CableControls c={c} i={i} renameNonce={cableRenameNonce} />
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
              {deletable && (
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
              editNonce={renameNonce}
              save={(name) => act({ Rename: [i, name] })}
            />
            <SignalModeControl c={c} i={i} />
          </div>
        </div>
      </header>
      <div className="routing">
        <Rack i={i} c={c} channels={channels} copiedInsert={copiedInsert} />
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
          const sendMenu = controlMenuProps(
            () => adjust(i, j, { gain: 1 }),
            () => [
              {
                kind: "item",
                label: "Reset to 0.0 dB",
                hint: "Alt+Click",
                action: () => adjust(i, j, { gain: 1 }),
              },
              {
                kind: "item",
                label: "Set -6.0 dB",
                action: () => adjust(i, j, { gain: gainDb(-6) }),
              },
              {
                kind: "item",
                label: "Set -12.0 dB",
                action: () => adjust(i, j, { gain: gainDb(-12) }),
              },
              { kind: "divider" },
              {
                kind: "item",
                label: "Toggle Pre / Post",
                action: () => void act({ Tap: [i, j] }),
              },
              {
                kind: "item",
                label: "Toggle Mute",
                action: () => adjust(i, j, { mute: !s.mute }),
              },
              ...bindingMenuItems({ SendLevel: [i, j] }),
              { kind: "divider" },
              {
                kind: "item",
                label: "Remove Send",
                action: () => void act({ Disconnect: [i, j] }),
              },
            ],
          );
          return (
            <section className="send" key={s.destination} {...sendMenu}>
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
