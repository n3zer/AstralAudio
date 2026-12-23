import { useEffect, useRef, useState, type CSSProperties } from "react";
import {
  AudioLines,
  Cable,
  Headphones,
  Mic,
  GripVertical,
  Pin,
  Power,
  RefreshCw,
  Route,
  Save,
  X,
} from "./icons";
import {
  act,
  actWithError,
  cableStatus,
  adjust,
  copyInsert,
  duplicateInsert,
  edit,
  file,
  listAppAudioSessions,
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
  type AppAudioSession,
  type Channel,
  type InputDeviceInfo,
  type Level,
  type SignalMode,
} from "./model";
import { assigned, astralCable, cableSlots } from "./routing";
import {
  FADER_MARKS,
  FLOOR_DB,
  MAX_GAIN,
  MAX_GAIN_DB,
  dbToGain as gainDb,
  dbToPos,
  formatDb as db,
  formatDbDraft,
  gainToPos,
  parseDbInput,
  posToGain,
} from "./fader";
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

function DeviceSelect({ c, i }: Props) {
  const output = c.role === "Output";
  const group = c.role === "Group";
  const overridden = c.role === "Input" && assigned(c);
  const [devices, setDevices] = useState<InputDeviceInfo[]>([]);
  const refresh = () => {
    void (output ? listOutputDevices() : listInputDevices())
      .then(setDevices)
      .catch(() => {});
  };
  useEffect(refresh, [output]);

  // A group sums sends by default. Other strips follow Windows by default.
  const fallback = group ? "" : DEFAULT_INPUT_VALUE;
  const selected = (output ? c.output_device : c.input_device) ?? fallback;
  const system = selected === DEFAULT_INPUT_VALUE;
  const current = devices.find((d) =>
    system ? d.is_default : d.id === selected,
  );
  const offline = !!selected && !system && !current;
  const missing = offline || (output ? c.output_missing : c.input_missing);
  const label = output
    ? "Playback Out"
    : overridden
      ? "Standby In"
      : group
        ? "Direct In"
        : current && astralCable(current.name)
          ? "Virtual Mic In"
          : "Windows In";
  const tooltip = overridden
    ? "Playback In replaces this input. Turn it off to use the Windows device."
    : missing
      ? selected + " (unavailable — silent)"
      : current
        ? describeDevice(current)
        : system
          ? "Windows system default"
          : "None";
  const option = (d: InputDeviceInfo) => {
    const number = astralCable(d.name);
    return (
      <option key={d.id} value={d.id}>
        {number && "Cable " + number + " · "}
        {d.name}
        {d.is_default && " (Default)"}
      </option>
    );
  };
  const virtual = devices.filter((d) => astralCable(d.name));
  const others = devices.filter((d) => !astralCable(d.name));
  const defaultDevice = devices.find((d) => d.is_default);
  const number = defaultDevice && astralCable(defaultDevice.name);
  return (
    <label className="device-row" title={tooltip}>
      {label}
      <select
        className="input-select"
        aria-label={c.name + " " + label}
        disabled={overridden}
        data-missing={(!overridden && missing) || undefined}
        value={selected}
        onFocus={refresh}
        onPointerDown={refresh}
        onChange={(e) => {
          const value = e.target.value;
          const setDevice = output ? setChannelOutput : setChannelInput;
          void setDevice(i, value === fallback ? null : value);
        }}
      >
        <option value={DEFAULT_INPUT_VALUE}>
          {number
            ? "Cable " + number + " (Default)"
            : defaultDevice
              ? "Default · " + defaultDevice.name
              : "System Default"}
        </option>
        <option value="">None</option>
        {offline && <option value={selected}>{selected} (Offline)</option>}
        {others.length > 0 && (
          <optgroup label="Hardware & other Windows devices">
            {others.map(option)}
          </optgroup>
        )}
        {virtual.length > 0 && (
          <optgroup
            label={
              output ? "Astral virtual playback" : "Astral virtual microphones"
            }
          >
            {virtual.map(option)}
          </optgroup>
        )}
      </select>
    </label>
  );
}

function InputSourcePicker({
  c,
  i,
  channels,
  renameNonce,
  onError,
}: Props & {
  channels: Channel[];
  renameNonce: number;
  onError: (msg: string) => void;
}) {
  const [renaming, setRenaming] = useState(false);
  const [devices, setDevices] = useState<InputDeviceInfo[]>([]);
  const [apps, setApps] = useState<AppAudioSession[]>([]);
  const [refreshing, setRefreshing] = useState(false);

  const refreshDevices = () => {
    void listInputDevices()
      .then(setDevices)
      .catch(() => {});
  };
  const refreshApps = () => {
    setRefreshing(true);
    void listAppAudioSessions()
      .then(setApps)
      .catch((e) => onError(String(e)))
      .finally(() => setRefreshing(false));
  };
  const refreshAll = () => {
    refreshDevices();
    refreshApps();
  };
  useEffect(refreshAll, []);
  useEffect(() => {
    if (renameNonce > 0) setRenaming(true);
  }, [renameNonce]);

  const d = c.device;
  const app = c.app_source;
  const manualActive = !app && assigned(c);
  const name = d.virtual_device_name || c.name;
  const slots = cableSlots(channels, c);
  const others = devices.filter((dev) => !astralCable(dev.name));
  const defaultDevice = devices.find((dev) => dev.is_default);
  const defaultNumber = defaultDevice && astralCable(defaultDevice.name);
  const offlineHw =
    !!c.input_device &&
    c.input_device !== DEFAULT_INPUT_VALUE &&
    !devices.some((dev) => dev.id === c.input_device);

  const selectedValue = app
    ? "app:" + app.pid
    : manualActive && d.virtual_cable_id != null
      ? "cable:" + d.virtual_cable_id
      : c.input_device === ""
        ? ""
        : c.input_device
          ? "hw:" + c.input_device
          : DEFAULT_INPUT_VALUE;

  const missing =
    !app &&
    !manualActive &&
    (offlineHw || c.input_missing);

  const appInList = app ? apps.some((a) => a.pid === app.pid) : true;
  const appOwner = (pid: number) =>
    channels.find((ch) => ch.id !== c.id && ch.app_source?.pid === pid);

  const runAction = (action: Parameters<typeof actWithError>[0]) => {
    onError("");
    void actWithError(action).catch((e) => onError(String(e)));
  };

  const openCableMenu = async (x: number, y: number) => {
    if (app) {
      openMenu(x, y, [
        {
          kind: "item",
          label: "Refresh Apps",
          action: refreshApps,
        },
        {
          kind: "item",
          label: "Clear App Source",
          action: () => runAction({ AppSource: [i, null] }),
        },
      ]);
      return;
    }
    const status = await cableStatus().catch(() => undefined);
    openMenu(x, y, [
      ...slots.map(({ index, label, taken, status: ownership }) => ({
        kind: "item" as const,
        label,
        hint:
          ownership +
          " · " +
          (!status?.[index]
            ? "Slot unknown"
            : status[index].enabled
              ? "Slot enabled"
              : "Slot disabled"),
        disabled: taken,
        action: () =>
          runAction({
            Device: [
              i,
              { ...d, virtual_cable_id: index, expose_as_virtual_device: true },
            ],
          }),
      })),
      { kind: "divider" },
      ...(d.virtual_cable_id != null
        ? [
            {
              kind: "item" as const,
              label: manualActive
                ? "Turn off Playback In"
                : "Enable Playback In on Cable " + (d.virtual_cable_id + 1),
              disabled: slots[d.virtual_cable_id]?.taken,
              action: () =>
                runAction({
                  Device: [i, { ...d, expose_as_virtual_device: !manualActive }],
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
  };

  const summary =
    manualActive && d.virtual_cable_id != null
      ? "Playback In: Cable " +
        (d.virtual_cable_id + 1) +
        (d.virtual_device_name ? " (" + name + ")" : "")
      : "Playback In: Off";

  if (renaming && !app) {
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
  }

  return (
    <>
      <div className="device-row source-row">
        <label className="source-label" htmlFor={"source-" + c.id}>
          Source
        </label>
        <select
          id={"source-" + c.id}
          className="input-select"
          aria-label={c.name + " source"}
          data-missing={missing || undefined}
          title={
            app
              ? app.name +
                " · auto-assigned Cable " +
                (app.cable_id + 1) +
                " (some apps may need a restart to switch playback device)"
              : missing
                ? (c.input_device ?? "") + " (unavailable — silent)"
                : "Choose an active app, hardware input, or manual cable. Some apps may need a restart to switch playback device."
          }
          value={selectedValue}
          onFocus={refreshAll}
          onPointerDown={refreshAll}
          onChange={(e) => {
            const val = e.target.value;
            if (val.startsWith("app:")) {
              const pid = Number(val.slice(4));
              const found =
                apps.find((a) => a.pid === pid) ??
                (app && app.pid === pid ? app : undefined);
              if (found) {
                runAction({
                  AppSource: [
                    i,
                    {
                      pid: found.pid,
                      name: found.name,
                      exe_path: found.exe_path,
                    },
                  ],
                });
              }
              return;
            }
            if (val.startsWith("cable:")) {
              const index = Number(val.slice(6));
              runAction({
                Device: [
                  i,
                  {
                    ...d,
                    virtual_cable_id: index,
                    expose_as_virtual_device: true,
                  },
                ],
              });
              return;
            }
            if (
              val === DEFAULT_INPUT_VALUE ||
              val === "" ||
              val.startsWith("hw:")
            ) {
              const deviceId =
                val === DEFAULT_INPUT_VALUE
                  ? null
                  : val === ""
                    ? ""
                    : val.slice(3);
              onError("");
              void (async () => {
                if (manualActive) {
                  await actWithError({
                    Device: [i, { ...d, expose_as_virtual_device: false }],
                  });
                }
                await actWithError({ InputDevice: [i, deviceId] });
              })().catch((err) => onError(String(err)));
            }
          }}
        >
          <option value={DEFAULT_INPUT_VALUE}>
            {defaultNumber
              ? "Cable " + defaultNumber + " (Default)"
              : defaultDevice
                ? "Default · " + defaultDevice.name
                : "System Default"}
          </option>
          <option value="">None</option>
          <optgroup label="Apps (auto cable)">
            {app && !appInList && (
              <option value={"app:" + app.pid}>
                {app.name} (Inactive · C{app.cable_id + 1})
              </option>
            )}
            {apps.map((entry) => {
              const owner = appOwner(entry.pid);
              return (
                <option
                  key={entry.pid}
                  value={"app:" + entry.pid}
                  disabled={!!owner}
                >
                  {entry.name}
                  {owner
                    ? " (in use by " + owner.name + ")"
                    : app && app.pid === entry.pid
                      ? " · auto C" + (app.cable_id + 1)
                      : ""}
                </option>
              );
            })}
            {!apps.length && !app && (
              <option disabled value="__no_apps__">
                No active audio apps
              </option>
            )}
          </optgroup>
          <optgroup label="Hardware Inputs">
            {offlineHw && (
              <option value={"hw:" + c.input_device}>
                {c.input_device} (Offline)
              </option>
            )}
            {others.map((dev) => (
              <option key={dev.id} value={"hw:" + dev.id}>
                {dev.name}
                {dev.is_default ? " (Default)" : ""}
              </option>
            ))}
          </optgroup>
          <optgroup label="Manual Cables (C1–C8)">
            {slots.map(({ index, label, taken, status }) => (
              <option
                key={index}
                value={"cable:" + index}
                disabled={taken}
              >
                {label}
                {taken ? " (" + status + ")" : ""}
              </option>
            ))}
          </optgroup>
        </select>
        <button
          type="button"
          className="source-refresh"
          aria-label={"Refresh active audio apps for " + c.name}
          title="Refresh active audio apps"
          data-busy={refreshing || undefined}
          onClick={refreshAll}
        >
          <RefreshCw />
        </button>
      </div>
      <button
        type="button"
        className={app ? "cable-btn app-source-btn" : "cable-btn"}
        aria-pressed={!!app || manualActive}
        aria-haspopup="menu"
        aria-label={
          app
            ? c.name + " app source " + app.name + " auto C" + (app.cable_id + 1)
            : c.name + " " + summary
        }
        title={
          app
            ? app.name +
              " — auto-assigned Cable " +
              (app.cable_id + 1) +
              ". Some apps may need a restart to switch playback device."
            : summary + " — replaces Windows input"
        }
        onClick={(e) => {
          const rect = e.currentTarget.getBoundingClientRect();
          void openCableMenu(rect.left, rect.bottom);
        }}
        onContextMenu={(e) => {
          e.preventDefault();
          e.stopPropagation();
          void openCableMenu(e.clientX, e.clientY);
        }}
      >
        {app ? <AudioLines /> : <Cable />}
        <span className="truncate">{app ? app.name : summary}</span>
        {app && <small className="auto-tag">auto · C{app.cable_id + 1}</small>}
      </button>
    </>
  );
}

function CableControls({
  c,
  i,
  channels,
  renameNonce,
}: Props & { channels: Channel[]; renameNonce: number }) {
  const [renaming, setRenaming] = useState(false);
  const d = c.device;
  const active = assigned(c);
  const name = d.virtual_device_name || c.name;
  useEffect(() => {
    if (renameNonce > 0) setRenaming(true);
  }, [renameNonce]);
  const input = c.role === "Input";
  const direction = input ? "Playback In" : "Virtual Mic";
  const value =
    active && d.virtual_cable_id != null
      ? "Cable " +
        (d.virtual_cable_id + 1) +
        (d.virtual_device_name ? " (" + name + ")" : "")
      : "Off";
  const summary = direction + ": " + value;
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
  const menu = async (x: number, y: number) => {
    const slots = cableSlots(channels, c);
    const status = await cableStatus().catch(() => undefined);
    openMenu(x, y, [
      ...slots.map(({ index, label, taken, status: ownership }) => ({
        kind: "item" as const,
        label,
        hint:
          ownership +
          " · " +
          (!status?.[index]
            ? "Slot unknown"
            : status[index].enabled
              ? "Slot enabled"
              : "Slot disabled"),
        disabled: taken,
        action: () => choose(index),
      })),
      { kind: "divider" },
      ...(d.virtual_cable_id != null
        ? [
            {
              kind: "item" as const,
              label: active
                ? "Turn off " + direction
                : "Enable " +
                  direction +
                  " on Cable " +
                  (d.virtual_cable_id + 1),
              disabled: slots[d.virtual_cable_id]?.taken,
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
  };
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
      <DeviceSelect c={c} i={i} />
      <button
        type="button"
        className="cable-btn"
        aria-pressed={active}
        aria-haspopup="menu"
        aria-label={c.name + " " + summary}
        title={
          summary +
          (input
            ? " — replaces Windows input"
            : " — sends audio to a Windows microphone independently of playback")
        }
        onClick={(e) => {
          const rect = e.currentTarget.getBoundingClientRect();
          void menu(rect.left, rect.bottom);
        }}
        onContextMenu={(e) => {
          e.preventDefault();
          e.stopPropagation();
          void menu(e.clientX, e.clientY);
        }}
      >
        {input ? <Cable /> : <Mic />}
        <span className="truncate">{summary}</span>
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
      ...bindingMenuItems({ InsertWet: [c.id, s.slot_id] }),
    ],
  );
  const crashed = s.sandbox?.status === "crashed";
  const reloading = s.sandbox?.status === "reloading";
  const reason = s.sandbox?.status === "crashed" ? s.sandbox.reason : undefined;
  const editorAction = s.sandbox && s.editing ? "Close" : "Open";
  const reload = () => void act({ ReloadInsert: [i, j] });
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
            label: crashed ? "Reload" : reloading ? "Reloading…" : editorAction + " Editor",
            action: crashed ? reload : () => { if (!reloading) void edit(i, j); },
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
          ...bindingMenuItems({ InsertBypass: [c.id, s.slot_id] }),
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
      data-sandbox={s.sandbox?.status}
      data-bypassed={s.bypass}
      onContextMenu={insertMenu}
    >
      <div className="slot-head">
        <Handle drag={{ Slot: [i, j] }} label={"Move " + s.name}>
          <GripVertical />
        </Handle>
        {s.missing ? (
          <strong className="warn truncate" title={s.sandbox_error ?? s.name}>
            {s.sandbox_error ? "Load failed" : "Missing"}: {s.name}
          </strong>
        ) : (
          <button
            className="plugin-name truncate"
            disabled={crashed || reloading}
            title={reason ?? (editorAction + " " + s.name + " editor")}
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
      {s.has_sidechain && (
        <label className="sidechain">
          SC
          <select
            aria-label={s.name + " sidechain source"}
            value={s.sidechain_source ?? ""}
            onChange={(e) => void act({
              SetInsertSidechain: {
                channel_idx: i,
                slot_idx: j,
                source: e.target.value === "" ? null : Number(e.target.value),
              },
            })}
          >
            <option value="">None</option>
            {channels.filter((ch) => ch.id !== c.id).map((ch) => (
              <option key={ch.id} value={ch.id}>{ch.name}</option>
            ))}
          </select>
        </label>
      )}
      {crashed || reloading ? (
        <div className="sandbox-status" role="status" title={reason}>
          <strong>{crashed ? "Crashed" : "Reloading…"}</strong>
          {crashed && <button onClick={reload} aria-label={"Reload " + s.name}>Reload</button>}
        </div>
      ) : s.missing ? (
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
                ...bindingMenuItems({ InsertBypass: [c.id, s.slot_id] }),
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
              ...bindingMenuItems({ ChannelFxBypass: c.id }),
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
// Keep the model in linear gain. Fader thumb, ticks, and meter bars share the
// piecewise-linear scale in ./fader.ts so −∞..+16 dB align identically.
const position = (dB: number) => dbToPos(dB) + "%";

function DbReadout({
  gain,
  name,
  onCommit,
}: {
  gain: number;
  name: string;
  onCommit: (nextGain: number) => void;
}) {
  const [draft, setDraft] = useState<string | null>(null);
  const finishedRef = useRef(false);

  const commit = (raw: string) => {
    const parsed = parseDbInput(raw);
    if (parsed !== null) {
      onCommit(parsed);
    }
    setDraft(null);
  };

  return (
    <input
      type="text"
      className="db-input"
      inputMode="decimal"
      aria-label={name + " gain in dB"}
      title={`Click to edit gain (−∞ to +${MAX_GAIN_DB} dB). Enter to apply, Esc to cancel`}
      value={draft ?? db(gain)}
      onFocus={(e) => {
        finishedRef.current = false;
        setDraft(formatDbDraft(gain));
        const input = e.currentTarget;
        window.requestAnimationFrame(() => input.select());
      }}
      onChange={(e) => setDraft(e.target.value)}
      onKeyDown={(e) => {
        if (e.key === "Enter") {
          e.preventDefault();
          e.stopPropagation();
          finishedRef.current = true;
          commit(e.currentTarget.value);
          e.currentTarget.blur();
        } else if (e.key === "Escape") {
          e.preventDefault();
          e.stopPropagation();
          finishedRef.current = true;
          setDraft(null);
          e.currentTarget.blur();
        }
      }}
      onBlur={(e) => {
        if (finishedRef.current) {
          finishedRef.current = false;
          return;
        }
        commit(e.currentTarget.value);
      }}
    />
  );
}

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

function Fader({
  level,
  channelId,
  i,
  j = null,
  sendDest,
  name,
  solo,
  pan,
  showSolo,
}: {
  level: Level;
  channelId: number;
  i: number;
  j?: number | null;
  sendDest?: number;
  name: string;
  solo?: boolean;
  pan?: number;
  showSolo?: boolean;
}) {
  const { gain, mute } = level;
  const channel = j === null;
  // Drive vertical fader travel in normalized 0..100 position space so thumb
  // dragging matches the piecewise-linear tick and meter positions exactly.
  const pos = gainToPos(gain);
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
            ...bindingMenuItems({ ChannelFader: channelId }),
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
            ...bindingMenuItems({ SendLevel: [channelId, sendDest!] }),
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
      ...bindingMenuItems({ ChannelPan: channelId }),
    ],
  );
  const slider = (
    <input
      type="range"
      min={0}
      max={channel ? 100 : MAX_GAIN}
      step={channel ? 0.1 : 0.001}
      value={channel ? pos : gain}
      aria-orientation={channel ? "vertical" : "horizontal"}
      aria-label={name + " gain"}
      aria-valuetext={db(gain)}
      title="Double-click or Alt+Left-Click to reset to 0 dB"
      onChange={(e) => {
        const n = e.target.valueAsNumber;
        const next = channel ? posToGain(n) : n;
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
            channel
              ? { ChannelMute: channelId }
              : { SendMute: [channelId, sendDest!] },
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
        <span className="cap" style={{ bottom: pos + "%" }} />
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
        <DbReadout
          gain={gain}
          name={name}
          onCommit={(nextGain) => adjust(i, j, { gain: nextGain })}
        />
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
                  ...bindingMenuItems({ ChannelSolo: channelId }),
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
        {FADER_MARKS.map((mark) => (
          <span
            key={mark}
            style={{ bottom: position(mark) }}
            data-unity={mark === 0}
          >
            {mark === FLOOR_DB
              ? "−∞"
              : mark > 0
                ? "+" + mark
                : String(mark).replace("-", "−")}
          </span>
        ))}
      </div>
      <div
        key={String(online)}
        id={"meter-" + c.id}
        className="meter"
        role="img"
        aria-label={`Stereo peak, ${FLOOR_DB} to +${MAX_GAIN_DB} dB`}
      >
        <div className="clips">
          <i />
          <i />
        </div>
        <div className="bars">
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
        channelId={c.id}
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
  const [sourceError, setSourceError] = useState("");
  useEffect(() => {
    if (!sourceError) return;
    const timer = window.setTimeout(() => setSourceError(""), 9000);
    return () => window.clearTimeout(timer);
  }, [sourceError]);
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
      ...(c.app_source
        ? [
            {
              kind: "item" as const,
              label: "Clear App Source",
              action: () => {
                setSourceError("");
                void actWithError({ AppSource: [i, null] }).catch((err) =>
                  setSourceError(String(err)),
                );
              },
            },
          ]
        : c.device.virtual_cable_id != null && c.device.expose_as_virtual_device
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
      ...bindingMenuItems({ ChannelMute: c.id }),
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
              <SignalModeControl c={c} i={i} />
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
          </div>
          {c.role === "Input" ? (
            <InputSourcePicker
              c={c}
              i={i}
              channels={channels}
              renameNonce={cableRenameNonce}
              onError={setSourceError}
            />
          ) : (
            <CableControls
              c={c}
              i={i}
              channels={channels}
              renameNonce={cableRenameNonce}
            />
          )}
        </div>
      </header>
      <div className="routing">
        {sourceError && (
          <div className="source-error warn" role="alert" title={sourceError}>
            <span className="truncate flex-1">{sourceError}</span>
            <button
              type="button"
              className="source-error-close"
              aria-label="Dismiss error"
              onClick={() => setSourceError("")}
            >
              <X />
            </button>
          </div>
        )}
        {c.app_source && (
          <small className="source-note">
            Some apps may need a restart to switch device.
          </small>
        )}
        {c.role === "Output" && (
          <button
            type="button"
            className="follow-monitor-btn"
            aria-pressed={c.follow_monitor}
            aria-label={c.name + " follow monitor"}
            title="When enabled, this physical output is muted by the global Monitor toggle. Disable for independent headphone/speaker outputs."
            onClick={() =>
              void act({ OutputFollowMonitor: [i, !c.follow_monitor] })
            }
          >
            <Headphones />
            <span>{c.follow_monitor ? "Follow Monitor" : "Independent"}</span>
          </button>
        )}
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
              ...bindingMenuItems({ SendLevel: [c.id, s.destination] }),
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
              <Fader
                level={s}
                channelId={c.id}
                i={i}
                j={j}
                sendDest={s.destination}
                name={"send to " + target}
              />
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
