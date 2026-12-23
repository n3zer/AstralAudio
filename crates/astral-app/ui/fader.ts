export const FLOOR_DB = -60;
export const MAX_GAIN_DB = 16;
export const MAX_GAIN = 10 ** (MAX_GAIN_DB / 20);

export const dbToGain = (dB: number) => 10 ** (dB / 20);

// Piecewise-linear breakpoints: [dB, percent from bottom (0..100)].
// Shared by the fader thumb, tick marks, stereo meter bars, and peak feed so
// every vertical element shares one exact coordinate space. The -24..-48 dB
// span matches -12..0 and -24..-12 instead of taking a third of the travel.
export const FADER_STOPS: readonly (readonly [number, number])[] = [
  [FLOOR_DB, 0],
  [-48, 20],
  [-24, 38],
  [-12, 56],
  [0, 74],
  [6, 86],
  [MAX_GAIN_DB, 100],
];

export const FADER_MARKS: readonly number[] = [
  MAX_GAIN_DB,
  6,
  0,
  -12,
  -24,
  -48,
  FLOOR_DB,
];

export function dbToPos(dB: number): number {
  if (!Number.isFinite(dB)) return dB > 0 ? 100 : 0;
  if (dB <= FLOOR_DB) return 0;
  if (dB >= MAX_GAIN_DB) return 100;
  for (let i = 1; i < FADER_STOPS.length; i++) {
    const [d0, p0] = FADER_STOPS[i - 1];
    const [d1, p1] = FADER_STOPS[i];
    if (dB <= d1) {
      return p0 + ((dB - d0) / (d1 - d0)) * (p1 - p0);
    }
  }
  return 100;
}

export function posToDb(pos: number): number {
  if (!Number.isFinite(pos) || pos <= 0) return FLOOR_DB;
  if (pos >= 100) return MAX_GAIN_DB;
  for (let i = 1; i < FADER_STOPS.length; i++) {
    const [d0, p0] = FADER_STOPS[i - 1];
    const [d1, p1] = FADER_STOPS[i];
    if (pos <= p1) {
      return d0 + ((pos - p0) / (p1 - p0)) * (d1 - d0);
    }
  }
  return MAX_GAIN_DB;
}

export function gainToPos(gain: number): number {
  if (!Number.isFinite(gain) || gain <= 0) return 0;
  return dbToPos(20 * Math.log10(gain));
}

export function posToGain(pos: number): number {
  if (!Number.isFinite(pos) || pos <= 0) return 0;
  if (pos >= 100) return MAX_GAIN;
  return dbToGain(posToDb(pos));
}

export function formatDb(gain: number): string {
  if (gain <= 0) return "−∞ dB";
  const value = 20 * Math.log10(gain);
  const rounded = Math.abs(value) < 0.05 ? 0 : value;
  return rounded.toFixed(1).replace("-", "−") + " dB";
}

export function formatDbDraft(gain: number): string {
  if (gain <= 0) return "-inf";
  const value = 20 * Math.log10(gain);
  const rounded = Math.abs(value) < 0.05 ? 0 : value;
  return rounded.toFixed(1);
}

/**
 * Parse a user-typed dB string into linear gain clamped to `[0, MAX_GAIN]`.
 * Accepts optional `dB` suffix, `.` or `,` decimal separators, Unicode minus,
 * and `-inf`/`inf`/`∞`. Returns `null` for invalid input.
 */
export function parseDbInput(raw: string): number | null {
  const cleaned = raw
    .trim()
    .replace(/\u2212/g, "-")
    .replace(/\s*db$/i, "")
    .trim();
  if (!cleaned) return null;
  const lower = cleaned.toLowerCase();
  if (lower === "-inf" || lower === "-infinity" || lower === "-∞") return 0;
  if (
    lower === "inf" ||
    lower === "+inf" ||
    lower === "infinity" ||
    lower === "+infinity" ||
    lower === "∞" ||
    lower === "+∞"
  ) {
    return MAX_GAIN;
  }
  const normalized = cleaned.replace(/,/g, ".");
  if (!/^[+-]?(?:\d+\.?\d*|\.\d+)$/.test(normalized)) return null;
  const value = Number(normalized);
  if (!Number.isFinite(value)) return null;
  if (value < FLOOR_DB) return 0;
  if (value >= MAX_GAIN_DB) return MAX_GAIN;
  return dbToGain(value);
}
