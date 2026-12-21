import { test } from "node:test";
import assert from "node:assert/strict";
import { astralCable, cableSlots } from "./routing.ts";

test("Windows playback names preserve both driver naming conventions", () => {
  assert.equal(astralCable("Speakers (Astral Virtual Output 2)"), "2");
  assert.equal(astralCable("AstralAudio Virtual Cable 8"), "8");
  assert.equal(astralCable("Astral Virtual Mic 1"), "1");
  assert.equal(astralCable("Astral Virtual Output 12"), undefined);
  assert.equal(
    astralCable("Speakers (High Definition Audio Device)"),
    undefined,
  );
});

function channel(id, role, enabled, alias) {
  return {
    id,
    role,
    name: "Bus " + id,
    device: {
      virtual_cable_id: 3,
      expose_as_virtual_device: enabled,
      virtual_device_name: alias,
    },
  };
}

test("capture ownership spans buses but leaves playback independent", () => {
  const output = channel(1, "Output", false, "Saved");
  const group = channel(2, "Group", true, "Test Mic");
  const input = channel(3, "Input", true, "Music");
  const channels = [output, group, input];
  const slots = cableSlots(channels, output);
  assert.equal(slots.length, 8);
  assert.equal(slots[3].taken, true);
  assert.equal(slots[3].label, "Cable 4 — Test Mic");
  assert.equal(slots[3].status, "In use by Bus 2");
  assert.equal(cableSlots(channels, group)[3].status, "Active here");
  assert.equal(cableSlots(channels, input)[3].label, "Cable 4 — Music");
  group.device.expose_as_virtual_device = false;
  const saved = cableSlots(channels, output)[3];
  assert.equal(saved.taken, false);
  assert.equal(saved.label, "Cable 4 — Saved");
  assert.equal(saved.status, "Available");
});
