import { invoke } from "@tauri-apps/api/core";
import { gainToPos } from "./fader";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useSyncExternalStore } from "react";

export interface CableStatus {
  enabled: boolean;
  active_flags: number;
  heartbeat: number;
  xrun_count: number;
}
export const cableStatus = () => invoke<CableStatus[]>("cable_status");

export interface Device {
  virtual_cable_id: number | null;
  expose_as_virtual_device: boolean;
  virtual_device_name: string | null;
  follow_monitor?: boolean;
}
export interface Level {
  gain: number;
  mute: boolean;
}
export type SignalMode = "Stereo" | "Left" | "Right" | "Mono";
export type BindingTarget =
  | { ChannelMute: number }
  | { ChannelSolo: number }
  | { ChannelFxBypass: number }
  | { ChannelFader: number }
  | { ChannelPan: number }
  | { SendMute: [number, number] }
  | { SendLevel: [number, number] }
  | { InsertBypass: [number, number] }
  | { InsertWet: [number, number] }
  | "ToggleMonitor"
  | "ToggleSafetyLimiter"
  | { LoadScene: string };
export type MidiKind = "Note" | "Cc";
export type BindingTrigger =
  | { Hotkey: { modifiers: number; vk_code: number; label: string } }
  | {
      Midi: {
        device: string | null;
        channel: number;
        kind: MidiKind;
        number: number;
        label: string;
      };
    };
export type BuiltInCue = "mute_on" | "mute_off" | "toggle";
export type BindingCue = { BuiltIn: BuiltInCue } | { Custom: string };
export interface Binding {
  target: BindingTarget;
  trigger: BindingTrigger;
  cue?: BindingCue | null;
}
export interface BindingsState {
  midi_input: string | null;
  bindings: Binding[];
  learning: BindingTarget | null;
}
export interface InputDeviceInfo {
  id: string;
  name: string;
  is_default: boolean;
  sample_rate: number | null;
  channels: number | null;
}
export type OutputDeviceInfo = InputDeviceInfo;
export interface AppAudioSession {
  pid: number;
  name: string;
  exe_path: string | null;
  persisted_endpoint_id: string | null;
}
export interface AppBinding {
  pid: number;
  name: string;
  exe_path: string | null;
  cable_id: number;
}
export interface AppSelection {
  pid: number;
  name: string;
  exe_path: string | null;
}
export const listAppAudioSessions = () =>
  invoke<AppAudioSession[]>("list_app_audio_sessions");
export interface Channel extends Level {
  id: number;
  role: "Input" | "Group" | "Output";
  name: string;
  solo: boolean;
  fx_bypass: boolean;
  pan: number;
  signal_mode: SignalMode;
  pinned_right: boolean;
  input_device: string | null;
  input_missing: boolean;
  output_device: string | null;
  output_missing: boolean;
  follow_monitor: boolean;
  color: string | null;
  device: Device;
  app_source: AppBinding | null;
  slots: {
    slot_id: number;
    name: string;
    format: string;
    wet: number;
    bypass: boolean;
    missing: boolean;
    has_sidechain: boolean;
    sidechain_source: number | null;
    sandboxed: boolean;
    sandbox_error: string | null;
    sandbox: { status: "ok" | "reloading" } | { status: "crashed"; reason: string } | null;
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
export type AudioBackend = "wasapi" | "asio";
export interface Snapshot {
  channels: Channel[];
  plugins: { name: string; format: string; vendor: string }[];
  paths: string[];
  defaults: string[];
  rate: number | null;
  engine_running: boolean;
  engine_error: string | null;
  monitor_enabled: boolean;
  sandbox_vst3: boolean;
  start_engine_on_launch: boolean;
  audio_backend: AudioBackend;
  asio_device: string | null;
  asio_supported: boolean;
  cues_enabled: boolean;
  cue_volume_db: number;
  latency: LatencyInfo | null;
  start_with_windows: boolean;
  safety_limiter: boolean;
  active_scene: string | null;
  active_scene_path: string | null;
  copied_insert: string | null;
}
export type Drag =
  | { Channel: number }
  | { Send: number }
  | { Chain: number }
  | { Plugin: number }
  | { Slot: [number, number] };
type Action =
  | "Monitor"
  | { Engine: boolean }
  | { AudioBackend: { backend: AudioBackend; asio_device: string | null } }
  | { CueSettings: { enabled: boolean; volume_db: number } }
  | { SandboxVst3: boolean }
  | { StartEngineOnLaunch: boolean }
  | "AddInput"
  | "AddBus"
  | "AddOutput"
  | { DeleteBus: number }
  | { Drop: [Drag, number, number] }
  | { Tap: [number, number] }
  | { Disconnect: [number, number] }
  | { Remove: [number, number] }
  | { SetInsertSidechain: { channel_idx: number; slot_idx: number; source: number | null } }
  | { ReloadInsert: [number, number] }
  | { Rename: [number, string] }
  | { Pin: [number, boolean] }
  | { Device: [number, Device] }
  | { AppSource: [number, AppSelection | null] }
  | { InputDevice: [number, string | null] }
  | { OutputFollowMonitor: [number, boolean] }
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
export async function actWithError(action: Action) {
  try {
    await invoke("change", { action });
  } finally {
    await hydrate().catch(() => {});
  }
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
export function listAsioDrivers() {
  return invoke<string[]>("list_asio_drivers");
}
export function openAsioDownloadPage() {
  return invoke<void>("open_asio_download_page");
}
export async function duplicateFxChain(srcIdx: number, dstIdx: number) {
  if (srcIdx === dstIdx) return;
  update({ error: "", message: "" });
  try {
    await invoke("duplicate_fx_chain", { srcIdx, dstIdx });
    update({ message: "Duplicated FX chain" });
  } catch (e) {
    fail(e);
  }
  await hydrate().catch(fail);
}
export async function duplicateInsert(
  srcCh: number,
  srcInsert: number,
  dstCh: number,
  dstInsert: number | null = null,
) {
  update({ error: "", message: "" });
  try {
    await invoke("duplicate_insert", { srcCh, srcInsert, dstCh, dstInsert });
    update({ message: "Duplicated plugin" });
  } catch (e) {
    fail(e);
  }
  await hydrate().catch(fail);
}
export async function copyInsert(srcCh: number, srcInsert: number) {
  try {
    await invoke("copy_insert", { srcCh, srcInsert });
  } catch (e) {
    fail(e);
  }
  await hydrate().catch(fail);
}
export async function pasteInsert(
  dstCh: number,
  dstInsert: number | null = null,
) {
  update({ error: "", message: "" });
  try {
    await invoke("paste_insert", { dstCh, dstInsert });
    update({ message: "Pasted plugin" });
  } catch (e) {
    fail(e);
  }
  await hydrate().catch(fail);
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
export function setChannelColor(i: number, color: string | null) {
  const data = state.data!;
  const channel = { ...data.channels[i], color };
  update({ data: { ...data, channels: data.channels.with(i, channel) } });
  invoke("set_channel_color", { i, color }).catch((e) => {
    fail(e);
    void hydrate().catch(fail);
  });
}
export async function setAutostart(enabled: boolean) {
  await invoke("set_autostart", { enabled });
  await hydrate().catch(fail);
}
export function listScenes() {
  return invoke<string[]>("list_scenes");
}
export async function saveScene(name: string) {
  await invoke("save_scene", { name });
  await hydrate().catch(fail);
}
export async function createEmptyScene(name: string) {
  await invoke("create_empty_scene", { name });
  await hydrate().catch(fail);
}
export async function loadScene(name: string) {
  await invoke("load_scene", { name });
  await hydrate().catch(fail);
}
export async function deleteScene(name: string) {
  await invoke("delete_scene", { name });
  await hydrate().catch(fail);
}
export async function saveCurrentScene(): Promise<void> {
  // Clear prior message so consecutive saves of the same path re-trigger the toast.
  update({ error: "", message: "" });
  try {
    const savedPath = await invoke<string | null>("save_current_scene");
    if (!savedPath) {
      await file("save");
      return;
    }
    update({ error: "", message: "Saved " + savedPath });
    await hydrate().catch(fail);
  } catch (e) {
    fail(e);
  }
}
export async function revealScenesInExplorer(name?: string): Promise<void> {
  try {
    await invoke("reveal_scenes_in_explorer", { name: name ?? null });
  } catch (e) {
    fail(e);
  }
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
export function setFxBypass(i: number, bypassed: boolean) {
  const data = state.data!;
  const channel = { ...data.channels[i], fx_bypass: bypassed };
  update({ data: { ...data, channels: data.channels.with(i, channel) } });
  invoke("set_channel_fx_bypass", { i, bypassed }).catch((e) => {
    fail(e);
    void hydrate().catch(fail);
  });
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
let bindingsState: BindingsState = {
  midi_input: null,
  bindings: [],
  learning: null,
};
const bindingListeners = new Set<() => void>();
function setBindingsState(next: BindingsState) {
  bindingsState = next;
  bindingListeners.forEach((f) => f());
}
function subscribeBindings(f: () => void) {
  bindingListeners.add(f);
  return () => {
    bindingListeners.delete(f);
  };
}
export function useBindings() {
  return useSyncExternalStore(subscribeBindings, () => bindingsState);
}
export function bindingTargetKey(target: BindingTarget): string {
  return typeof target === "string" ? target : JSON.stringify(target);
}
export function getBinding(target: BindingTarget): Binding | undefined {
  const key = bindingTargetKey(target);
  return bindingsState.bindings.find((b) => bindingTargetKey(b.target) === key);
}
export function triggerLabel(trigger: BindingTrigger): string {
  return "Hotkey" in trigger ? trigger.Hotkey.label : trigger.Midi.label;
}
export function formatBindingTarget(
  target: BindingTarget,
  channels: Channel[],
): string {
  if (target === "ToggleMonitor") return "Monitor Toggle";
  if (target === "ToggleSafetyLimiter") return "Safety Limiter";
  if ("LoadScene" in target) return "Scene: " + target.LoadScene;
  const ch = (id: number) => channels.find((c) => c.id === id);
  const chName = (id: number) => ch(id)?.name ?? "Missing ch #" + id;
  if ("ChannelMute" in target) return chName(target.ChannelMute) + " Mute";
  if ("ChannelSolo" in target) return chName(target.ChannelSolo) + " Solo";
  if ("ChannelFxBypass" in target) {
    return chName(target.ChannelFxBypass) + " FX Bypass";
  }
  if ("ChannelFader" in target) return chName(target.ChannelFader) + " Fader";
  if ("ChannelPan" in target) return chName(target.ChannelPan) + " Pan";
  if ("SendMute" in target) {
    const [id, dest] = target.SendMute;
    return chName(id) + " → " + chName(dest) + " Send Mute";
  }
  if ("SendLevel" in target) {
    const [id, dest] = target.SendLevel;
    return chName(id) + " → " + chName(dest) + " Send Level";
  }
  if ("InsertBypass" in target) {
    const [id, slotId] = target.InsertBypass;
    const fx =
      ch(id)?.slots.find((s) => s.slot_id === slotId)?.name ??
      "Missing FX #" + slotId;
    return chName(id) + " · " + fx + " Bypass";
  }
  const [id, slotId] = target.InsertWet;
  const fx =
    ch(id)?.slots.find((s) => s.slot_id === slotId)?.name ??
    "Missing FX #" + slotId;
  return chName(id) + " · " + fx + " Wet";
}
const VK_MAP: Record<string, [number, string]> = {
  Space: [0x20, "Space"],
  Enter: [0x0d, "Enter"],
  Tab: [0x09, "Tab"],
  Backspace: [0x08, "Backspace"],
  Delete: [0x2e, "Del"],
  Insert: [0x2d, "Ins"],
  Home: [0x24, "Home"],
  End: [0x23, "End"],
  PageUp: [0x21, "PgUp"],
  PageDown: [0x22, "PgDn"],
  ArrowLeft: [0x25, "Left"],
  ArrowUp: [0x26, "Up"],
  ArrowRight: [0x27, "Right"],
  ArrowDown: [0x28, "Down"],
  Minus: [0xbd, "-"],
  Equal: [0xbb, "="],
  BracketLeft: [0xdb, "["],
  BracketRight: [0xdd, "]"],
  Backslash: [0xdc, "\\"],
  Semicolon: [0xba, ";"],
  Quote: [0xde, "'"],
  Comma: [0xbc, ","],
  Period: [0xbe, "."],
  Slash: [0xbf, "/"],
  Backquote: [0xc0, "`"],
  NumpadMultiply: [0x6a, "Num*"],
  NumpadAdd: [0x6b, "Num+"],
  NumpadSubtract: [0x6d, "Num-"],
  NumpadDecimal: [0x6e, "Num."],
  NumpadDivide: [0x6f, "Num/"],
  AudioVolumeMute: [0xad, "VolMute"],
  AudioVolumeDown: [0xae, "VolDown"],
  AudioVolumeUp: [0xaf, "VolUp"],
  MediaTrackNext: [0xb0, "Next"],
  MediaTrackPrevious: [0xb1, "Prev"],
  MediaStop: [0xb2, "Stop"],
  MediaPlayPause: [0xb3, "Play/Pause"],
};
export function keyEventToHotkey(e: KeyboardEvent): BindingTrigger | null {
  if (
    e.key === "Control" ||
    e.key === "Shift" ||
    e.key === "Alt" ||
    e.key === "Meta"
  ) {
    return null;
  }
  let vk: number | null = null;
  let keyLabel = "";
  if (/^Key([A-Z])$/.test(e.code)) {
    const ch = e.code.slice(3);
    vk = ch.charCodeAt(0);
    keyLabel = ch;
  } else if (/^Digit([0-9])$/.test(e.code)) {
    const ch = e.code.slice(5);
    vk = ch.charCodeAt(0);
    keyLabel = ch;
  } else if (/^F([1-9]|1[0-9]|2[0-4])$/.test(e.code)) {
    const n = Number(e.code.slice(1));
    vk = 0x6f + n;
    keyLabel = e.code;
  } else if (/^Numpad([0-9])$/.test(e.code)) {
    const n = Number(e.code.slice(6));
    vk = 0x60 + n;
    keyLabel = "Num" + n;
  } else if (e.code in VK_MAP) {
    [vk, keyLabel] = VK_MAP[e.code];
  }
  if (vk === null) return null;
  let modifiers = 0;
  const parts: string[] = [];
  if (e.ctrlKey) {
    modifiers |= 0x0002;
    parts.push("Ctrl");
  }
  if (e.altKey) {
    modifiers |= 0x0001;
    parts.push("Alt");
  }
  if (e.shiftKey) {
    modifiers |= 0x0004;
    parts.push("Shift");
  }
  if (e.metaKey) {
    modifiers |= 0x0008;
    parts.push("Win");
  }
  parts.push(keyLabel);
  return { Hotkey: { modifiers, vk_code: vk, label: parts.join("+") } };
}
export function listBindings() {
  return invoke<BindingsState>("list_bindings").then((next) => {
    setBindingsState(next);
    return next;
  });
}
export function setBinding(target: BindingTarget, trigger: BindingTrigger) {
  return invoke<void>("set_binding", { target, trigger });
}
export function setBindingCue(target: BindingTarget, cue: BindingCue | null) {
  return invoke<void>("set_binding_cue", { target, cue });
}
export function previewCue(cue: BindingCue) {
  return invoke<void>("preview_cue", { cue });
}
export function removeBinding(target: BindingTarget) {
  return invoke<void>("remove_binding", { target }).catch(fail);
}
export function clearAllBindings() {
  return invoke<void>("clear_all_bindings").catch(fail);
}
export function listMidiInputs() {
  return invoke<string[]>("list_midi_inputs");
}
export function setMidiInput(name: string | null) {
  return invoke<void>("set_midi_input", { name }).catch(fail);
}
export function startBindingLearn(target: BindingTarget) {
  return invoke<void>("start_binding_learn", { target }).catch(fail);
}
export function cancelBindingLearn() {
  return invoke<void>("cancel_binding_learn").catch(fail);
}
export async function connect() {
  await listen<string | null>("changed", ({ payload }) => {
    update({ error: payload ?? "" });
    void hydrate().catch(fail);
  });
  await listen<BindingsState>("bindings-changed", ({ payload }) => {
    setBindingsState(payload);
  });
  await listen<LatencyInfo | null>("latency", ({ payload }) => {
    if (!state.data) return;
    update({ data: { ...state.data, latency: payload } });
  });
  await listen<[number, [number, number]][]>("peaks", ({ payload }) => {
    for (const [id, pair] of payload) {
      const meter = document.getElementById("meter-" + id);
      if (!meter) continue;
      pair.forEach((v, k) => {
        meter.style.setProperty("--p" + k, String(gainToPos(v) / 100));
        meter.style.setProperty("--c" + k, v >= 1 ? "1" : "0");
      });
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
  void listBindings().catch(() => {});
}
