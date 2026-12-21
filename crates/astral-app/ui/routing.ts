import type { Channel } from "./model";

// Windows may wrap the driver's friendly name in a device description.
export function astralCable(name: string) {
  return /\bAstral(?:Audio)? Virtual (?:Output|Mic|Cable) ([1-8])\b/i.exec(
    name,
  )?.[1];
}

export function assigned(channel: Channel) {
  const d = channel.device;
  return d.expose_as_virtual_device && d.virtual_cable_id != null;
}

export function cableSlots(channels: Channel[], current: Channel) {
  const input = current.role === "Input";
  return Array.from({ length: 8 }, (_, index) => {
    // Playback readers and mic writers claim separate sides of the same slot.
    const matches = channels.filter(
      (ch) =>
        (ch.role === "Input") === input && ch.device.virtual_cable_id === index,
    );
    const owner = matches.find(assigned);
    const saved =
      owner ?? matches.find((ch) => ch.id === current.id) ?? matches[0];
    const alias = saved?.device.virtual_device_name;
    const taken = !!owner && owner.id !== current.id;
    return {
      index,
      label: `Cable ${index + 1}` + (alias ? " — " + alias : ""),
      taken,
      status: taken
        ? "In use by " + owner.name
        : owner
          ? "Active here"
          : "Available",
    };
  });
}
