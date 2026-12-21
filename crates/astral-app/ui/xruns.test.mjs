import { test } from "node:test";
import assert from "node:assert/strict";
import { xrunSummary } from "./xruns.ts";

const slot = (xrun_count, active_flags = 1) => ({ xrun_count, active_flags });

test("total retains inactive cable deltas while labels show active raw counts", () => {
  const first = xrunSummary([slot(9), slot(4, 2), slot(5, 3)]);
  assert.equal(first.delta, 0);
  const next = xrunSummary([slot(10, 0), slot(6, 2), slot(8, 3)], first);
  assert.equal(next.delta, 6);
  assert.equal(next.cables, "C2 6 · C3 8");
  const reset = xrunSummary(next.slots);
  assert.equal(reset.delta, 0);
  assert.equal(reset.cables, next.cables);
  assert.equal(xrunSummary([slot(11)], reset).delta, 1);
});

test("counter restart preserves earlier increments", () => {
  const before = xrunSummary([slot(12)], xrunSummary([slot(10)]));
  const restarted = xrunSummary([slot(1)], before);
  assert.equal(restarted.delta, 3);
  assert.equal(xrunSummary([slot(13)], restarted).delta, 15);
});
