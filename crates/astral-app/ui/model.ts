import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useSyncExternalStore } from "react";

export interface Device {
  expose_as_virtual_device: boolean;
  virtual_device_name: string | null;
}
export interface Level {
  gain: number;
  mute: boolean;
}
export type SignalMode = "Stereo" | "Left" | "Right" | "Mono";
export interface InputDeviceInfo {
  id: string;
  name: string;
  is_default: boolean;
  sample_rate: number | null;
  channels: number | null;
}
export type OutputDeviceInfo = InputDeviceInfo;
export interface Channel extends Level {
  id: number;
  role: "Input" | "Group" | "Output";
  name: string;
  solo: boolean;
  pan: number;
  signal_mode: SignalMode;
  pinned_right: boolean;
  input_device: string | null;
  input_missing: boolean;
  output_device: string | null;
  output_missing: boolean;
  device: Device;
  slots: {
    name: string;
    format: string;
    wet: number;
    bypass: boolean;
    missing: boolean;
    editing: boolean;
  }[];
  sends: (Level & { destination: number; tap: "Pre" | "Post" })[];
}
export interface LatencyInfo {
  sample_rate: number;
  buffer_size: number;
  buffer_latency_ms: number;
  pdc_latency_samples: number;
  pdc_latency_ms: number;
  total_latency_ms: number;
}
export interface Snapshot {
  channels: Channel[];
  plugins: { name: string; format: string; vendor: string }[];
  paths: string[];
  defaults: string[];
  rate: number | null;
  latency: LatencyInfo | null;
  start_with_windows: boolean;
  safety_limiter: boolean;
}
export type Drag =
  | { Channel: number }
  | { Send: number }
  | { Plugin: number }
  | { Slot: [number, number] };
type Action =
  | "Monitor"
  | "AddBus"
  | "AddOutput"
  | { DeleteBus: number }
  | { Drop: [Drag, number, number] }
  | { Tap: [number, number] }
  | { Disconnect: [number, number] }
  | { Remove: [number, number] }
  | { Rename: [number, string] }
  | { Pin: [number, boolean] }
  | { Device: [number, Device] }
  | { Scan: string[] }
  | { SafetyLimiter: boolean }
  | { Save: [string, number | null] }
  | { File: [string, number | null] }
  | { Locate: [number, number, string] };
let state: { data?: Snapshot; error: string; message: string } = {
  error: "",
  message: "Drop a trusted session on the workspace or a chain on a strip",
};
const listeners = new Set<() => void>();
function update(patch: Partial<typeof state>) {
  state = { ...state, ...patch };
  listeners.forEach((f) => f());
}
function subscribe(f: () => void) {
  listeners.add(f);
  return () => {
    listeners.delete(f);
  };
}
export function useMixer() {
  return useSyncExternalStore(subscribe, () => state);
}
export function fail(e: unknown) {
  update({ error: String(e) });
}
let version = 0;
async function hydrate() {
  const n = ++version;
  const data = await invoke<Snapshot>("get_state_snapshot");
  if (n === version) update({ data });
}
export async function act(action: Action, message = "") {
  update({ error: "", message: "" });
  try {
    await invoke("change", { action });
    update({ message });
  } catch (e) {
    fail(e);
  }
  await hydrate().catch(fail);
}
export async function edit(i: number, j: number) {
  try {
    await invoke("edit", { i, j });
    await hydrate();
  } catch (e) {
    fail(e);
  }
}
export function choose(kind: string) {
  return invoke<string | null>("choose", { kind });
}
export function getAutostart() {
  return invoke<boolean>("get_autostart");
}
export function listInputDevices() {
  return invoke<InputDeviceInfo[]>("list_input_devices");
}
export async function setChannelInput(i: number, deviceId: string | null) {
  try {
    await invoke("set_channel_input", { i, deviceId });
  } catch (e) {
    fail(e);
  }
  await hydrate().catch(fail);
}
export function listOutputDevices() {
  return invoke<OutputDeviceInfo[]>("list_output_devices");
}
export async function setChannelOutput(i: number, deviceId: string | null) {
  try {
    await invoke("set_channel_output", { i, deviceId });
  } catch (e) {
    fail(e);
  }
  await hydrate().catch(fail);
}
export async function setAutostart(enabled: boolean) {
  await invoke("set_autostart", { enabled });
  await hydrate().catch(fail);
}
export async function file(
  kind: "load" | "save" | "plugin",
  i: number | null = null,
  j = 0,
) {
  try {
    const path = await choose(kind);
    if (!path) return;
    if (kind === "plugin" && i !== null) return act({ Locate: [i, j, path] });
    if (kind === "save") return act({ Save: [path, i] }, "Saved " + path);
    return act({ File: [path, i] }, "Loaded " + path);
  } catch (e) {
    fail(e);
  }
}
// Keep high-frequency edits local while sending only scalar controls over IPC.
function control(
  i: number,
  channel: Channel,
  action:
    | { Fader: [number, number | null, number, boolean] }
    | { Solo: [number, boolean] }
    | { Pan: [number, number] }
    | { Mix: [number, number, number, boolean] },
) {
  const data = state.data!;
  update({ data: { ...data, channels: data.channels.with(i, channel) } });
  invoke("change", { action }).catch((e) => {
    fail(e);
    void hydrate().catch(fail);
  });
}
export function adjust(i: number, j: number | null, patch: Partial<Level>) {
  const c = state.data!.channels[i];
  const level = { ...(j === null ? c : c.sends[j]), ...patch };
  const channel =
    j === null
      ? { ...c, ...patch }
      : { ...c, sends: c.sends.with(j, { ...c.sends[j], ...patch }) };
  control(i, channel, { Fader: [i, j, level.gain, level.mute] });
}
export function setSolo(i: number, solo: boolean) {
  const c = state.data!.channels[i];
  control(i, { ...c, solo }, { Solo: [i, solo] });
}
export function setPan(i: number, pan: number) {
  const clamped = Math.max(-1, Math.min(1, pan));
  const c = state.data!.channels[i];
  control(i, { ...c, pan: clamped }, { Pan: [i, clamped] });
}
export function setMode(i: number, mode: SignalMode) {
  const data = state.data!;
  const channel = { ...data.channels[i], signal_mode: mode };
  update({ data: { ...data, channels: data.channels.with(i, channel) } });
  invoke("set_channel_mode", { i, mode }).catch((e) => {
    fail(e);
    void hydrate().catch(fail);
  });
}
export function mix(
  i: number,
  j: number,
  patch: { wet?: number; bypass?: boolean },
) {
  const c = state.data!.channels[i];
  const slot = { ...c.slots[j], ...patch };
  control(
    i,
    { ...c, slots: c.slots.with(j, slot) },
    { Mix: [i, j, slot.wet, slot.bypass] },
  );
}
export async function connect() {
  await listen<string | null>("changed", ({ payload }) => {
    update({ error: payload ?? "" });
    void hydrate().catch(fail);
  });
  await listen<LatencyInfo | null>("latency", ({ payload }) => {
    if (!state.data) return;
    update({ data: { ...state.data, latency: payload } });
  });
  await listen<[number, [number, number]][]>("peaks", ({ payload }) => {
    for (const [id, pair] of payload) {
      const meter = document.getElementById("meter-" + id);
      if (!meter) continue;
      pair.forEach((v, k) =>
        meter.style.setProperty(
          "--p" + k,
          String(Math.max(0, Math.min(1, 1 + Math.log10(v || 1e-6) / 3))),
        ),
      );
    }
  });
  let hovered: Element | null = null;
  await getCurrentWindow().onDragDropEvent(({ payload: p }) => {
    hovered?.removeAttribute("data-file");
    if (p.type === "leave") return;
    const hit = document.elementFromPoint(
      p.position.x / devicePixelRatio,
      p.position.y / devicePixelRatio,
    );
    hovered = hit?.closest("[data-strip],main") ?? null;
    if (!hovered) return;
    if (p.type !== "drop") {
      hovered.setAttribute("data-file", "");
      return;
    }
    const index = hovered.getAttribute("data-strip");
    if (p.paths.length !== 1) return fail("Drop one preset at a time");
    void act(
      { File: [p.paths[0], index === null ? null : Number(index)] },
      "Loaded " + p.paths[0],
    );
  });
  await hydrate();
}
