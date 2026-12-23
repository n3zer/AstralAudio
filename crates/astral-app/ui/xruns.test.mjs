import { test } from "node:test";
import assert from "node:assert/strict";
import { xrunSummary } from "./xruns.ts";

const slot = (xrun_count, active_flags = 1) => ({ xrun_count, active_flags });

test("total and active cable labels track deltas and reset cleanly", () => {
  const first = xrunSummary([slot(9), slot(4, 2), slot(5, 3)]);
  assert.equal(first.delta, 0);
  assert.equal(first.cables, "C1 0 · C2 0 · C3 0");
  assert.equal(first.rawCables, "C1 9 · C2 4 · C3 5");
  const next = xrunSummary([slot(10, 0), slot(6, 2), slot(8, 3)], first);
  assert.equal(next.delta, 6);
  assert.equal(next.cables, "C2 2 · C3 3");
  assert.equal(next.rawCables, "C2 6 · C3 8");
  const reset = xrunSummary(next.slots);
  assert.equal(reset.delta, 0);
  assert.equal(reset.cables, "C2 0 · C3 0");
  assert.equal(reset.rawCables, "C2 6 · C3 8");
  const after = xrunSummary([slot(11, 1), slot(6, 2), slot(10, 3)], reset);
  assert.equal(after.delta, 3);
  assert.equal(after.cables, "C1 1 · C2 0 · C3 2");
  assert.equal(after.rawCables, "C1 11 · C2 6 · C3 10");
});

test("counter restart preserves earlier increments", () => {
  const before = xrunSummary([slot(12)], xrunSummary([slot(10)]));
  const restarted = xrunSummary([slot(1)], before);
  assert.equal(restarted.delta, 3);
  assert.equal(restarted.cables, "C1 3");
  const after = xrunSummary([slot(13)], restarted);
  assert.equal(after.delta, 15);
  assert.equal(after.cables, "C1 15");
});
