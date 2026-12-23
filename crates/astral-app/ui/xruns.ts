import type { CableStatus } from "./model";

export function xrunSummary(
  slots: CableStatus[],
  previous?: { slots: CableStatus[]; delta: number; cableDeltas: number[] },
) {
  let delta = previous?.delta ?? 0;
  const cableDeltas: number[] = [];
  const active: string[] = [];
  const rawActive: string[] = [];
  slots.forEach(({ active_flags, xrun_count }, i) => {
    const start = previous?.slots[i]?.xrun_count ?? xrun_count;
    // A restarted driver can replace the mapping with fresh counters.
    const step = xrun_count < start ? xrun_count : xrun_count - start;
    const cableDelta = (previous?.cableDeltas[i] ?? 0) + step;
    delta += step;
    cableDeltas.push(cableDelta);
    if (active_flags) {
      active.push(`C${i + 1} ${cableDelta}`);
      rawActive.push(`C${i + 1} ${xrun_count}`);
    }
  });
  return {
    slots,
    delta,
    cableDeltas,
    cables: active.join(" · "),
    rawCables: rawActive.join(" · "),
  };
}
