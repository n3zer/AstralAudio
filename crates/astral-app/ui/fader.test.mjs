import { test } from "node:test";
import assert from "node:assert/strict";
import {
  FLOOR_DB,
  MAX_GAIN,
  MAX_GAIN_DB,
  dbToGain,
  dbToPos,
  formatDb,
  gainToPos,
  parseDbInput,
  posToDb,
  posToGain,
} from "./fader.ts";

test("scale breakpoints tighten -24..-48 and round-trip cleanly", () => {
  assert.equal(dbToPos(FLOOR_DB), 0);
  assert.equal(dbToPos(-48), 20);
  assert.equal(dbToPos(-24), 38);
  assert.equal(dbToPos(-12), 56);
  assert.equal(dbToPos(0), 74);
  assert.equal(dbToPos(6), 86);
  assert.equal(dbToPos(MAX_GAIN_DB), 100);

  // -24 to -48 matches -12 to 0 and -24 to -12 (18% each).
  assert.equal(dbToPos(-24) - dbToPos(-48), 18);
  assert.equal(dbToPos(-12) - dbToPos(-24), 18);
  assert.equal(dbToPos(0) - dbToPos(-12), 18);

  for (const dB of [-60, -54, -48, -36, -24, -18, -12, -6, 0, 3, 6, 11, 16]) {
    assert.ok(Math.abs(posToDb(dbToPos(dB)) - dB) < 1e-9);
  }
  assert.equal(posToGain(0), 0);
  assert.equal(posToGain(100), MAX_GAIN);
  assert.ok(Math.abs(gainToPos(1) - 74) < 1e-9);
  assert.ok(Math.abs(gainToPos(MAX_GAIN) - 100) < 1e-9);
  assert.equal(gainToPos(0), 0);
});

test("formatDb and parseDbInput handle suffixes, locales, infinities, and clamps", () => {
  assert.equal(formatDb(0), "−∞ dB");
  assert.equal(formatDb(1), "0.0 dB");
  assert.equal(formatDb(MAX_GAIN), "16.0 dB");
  assert.equal(formatDb(dbToGain(-12)), "−12.0 dB");

  assert.equal(parseDbInput("-inf"), 0);
  assert.equal(parseDbInput("−∞ dB"), 0);
  assert.equal(parseDbInput("-75"), 0);
  assert.equal(parseDbInput("inf"), MAX_GAIN);
  assert.equal(parseDbInput("+24 dB"), MAX_GAIN);
  assert.equal(parseDbInput("16"), MAX_GAIN);
  assert.equal(parseDbInput("0"), 1);
  assert.ok(Math.abs(parseDbInput("3,5 dB") - dbToGain(3.5)) < 1e-9);
  assert.ok(Math.abs(parseDbInput("−12.5DB") - dbToGain(-12.5)) < 1e-9);
  assert.equal(parseDbInput(""), null);
  assert.equal(parseDbInput("abc"), null);
  assert.equal(parseDbInput("1.2.3"), null);
});
