import { type CSSProperties, type WheelEvent } from "react";
import { act, adjust, setSolo, type Channel } from "./model";
import { bindingMenuItems, openMenu } from "./menu";
import { FLOOR_DB, MAX_GAIN, dbToGain as gainDb } from "./fader";

function shortDb(gain: number): string {
  if (gain <= 0) return "−∞";
  const db = 20 * Math.log10(gain);
  const rounded = Math.abs(db) < 0.05 ? 0 : db;
  const text = rounded.toFixed(1).replace("-", "−");
  return rounded > 0 ? "+" + text : text;
}

function roleBadge(role: Channel["role"]): string {
  return role === "Input" ? "IN" : role === "Group" ? "BUS" : "OUT";
}

/**
 * Returns true if adding a send `srcId -> dstId` would create a feedback loop
 * by reaching `srcId` from `dstId` along existing send edges.
 */
function wouldCreateCycle(
  channels: Channel[],
  srcId: number,
  dstId: number,
): boolean {
  if (srcId === dstId) return true;
  const byId = new Map(channels.map((ch) => [ch.id, ch]));
  const visited = new Set<number>();
  const stack = [dstId];
  while (stack.length > 0) {
    const cur = stack.pop()!;
    if (cur === srcId) return true;
    if (visited.has(cur)) continue;
    visited.add(cur);
    const ch = byId.get(cur);
    if (!ch) continue;
    for (const send of ch.sends) {
      if (!visited.has(send.destination)) {
        stack.push(send.destination);
      }
    }
  }
  return false;
}

function trimGain(gain: number, deltaY: number): number {
  const stepDb = deltaY < 0 ? 0.5 : -0.5;
  const currentDb = gain > 0 ? 20 * Math.log10(gain) : FLOOR_DB;
  const nextDb = currentDb + stepDb;
  if (nextDb < FLOOR_DB) return 0;
  return Math.min(MAX_GAIN, Math.max(0, gainDb(nextDb)));
}

export function RoutingMatrix({ channels }: { channels: Channel[] }) {
  const sources = channels
    .map((c, i) => ({ c, i }))
    .filter(({ c }) => c.role === "Input" || c.role === "Group");
  const destinations = channels
    .map((c, i) => ({ c, i }))
    .filter(({ c }) => c.role === "Group" || c.role === "Output");

  if (!sources.length) {
    return (
      <div className="matrix-empty" role="status">
        Add an Input or Bus to route sends.
      </div>
    );
  }

  return (
    <div
      className="matrix-scroll"
      role="region"
      aria-label="Routing matrix"
    >
      <table className="matrix-table">
        <thead>
          <tr>
            <th className="matrix-corner" scope="col">
              <span>SRC \ DST</span>
            </th>
            {destinations.map(({ c: dst }) => {
              const style = dst.color
                ? ({ "--channel-accent": dst.color } as CSSProperties)
                : undefined;
              return (
                <th
                  key={dst.id}
                  scope="col"
                  className="matrix-col-head"
                  data-accent={dst.color ? "true" : undefined}
                  style={style}
                  title={dst.name}
                >
                  <span className="matrix-badge">{roleBadge(dst.role)}</span>
                  <span className="matrix-name truncate">{dst.name}</span>
                </th>
              );
            })}
          </tr>
        </thead>
        <tbody>
          {sources.map(({ c: src, i: srcIdx }) => {
            const rowStyle = src.color
              ? ({ "--channel-accent": src.color } as CSSProperties)
              : undefined;
            return (
              <tr key={src.id}>
                <th
                  scope="row"
                  className="matrix-row-head"
                  data-accent={src.color ? "true" : undefined}
                  style={rowStyle}
                >
                  <div className="matrix-row-inner">
                    <span className="matrix-badge">{roleBadge(src.role)}</span>
                    <span className="matrix-name truncate" title={src.name}>
                      {src.name}
                    </span>
                    <span className="matrix-row-actions">
                      <button
                        type="button"
                        className="mute"
                        aria-label={"Mute " + src.name}
                        aria-pressed={src.mute}
                        title={
                          src.mute ? "Unmute " + src.name : "Mute " + src.name
                        }
                        onClick={() =>
                          adjust(srcIdx, null, { mute: !src.mute })
                        }
                      >
                        M
                      </button>
                      <button
                        type="button"
                        className="solo"
                        aria-label={"Solo " + src.name}
                        aria-pressed={src.solo}
                        title={
                          src.solo ? "Unsolo " + src.name : "Solo " + src.name
                        }
                        onClick={() => setSolo(srcIdx, !src.solo)}
                      >
                        S
                      </button>
                    </span>
                  </div>
                </th>
                {destinations.map(({ c: dst, i: dstIdx }) => {
                  const sendIdx = src.sends.findIndex(
                    (s) => s.destination === dst.id,
                  );
                  const send = sendIdx >= 0 ? src.sends[sendIdx] : null;
                  const self = src.id === dst.id;
                  const blocked =
                    !send && wouldCreateCycle(channels, src.id, dst.id);

                  if (blocked) {
                    const reason = self
                      ? "Self routing disabled"
                      : "Would create feedback loop";
                    return (
                      <td key={dst.id} className="matrix-cell-wrap">
                        <button
                          type="button"
                          className="matrix-cell matrix-blocked"
                          disabled
                          aria-label={src.name + " to " + dst.name + ": " + reason}
                          title={reason}
                        />
                      </td>
                    );
                  }

                  if (!send) {
                    return (
                      <td key={dst.id} className="matrix-cell-wrap">
                        <button
                          type="button"
                          className="matrix-cell"
                          aria-label={"Route " + src.name + " to " + dst.name}
                          title={
                            "Click to send " + src.name + " -> " + dst.name + " (0.0 dB Post)"
                          }
                          onClick={() =>
                            void act({ Drop: [{ Send: srcIdx }, dstIdx, 0] })
                          }
                        />
                      </td>
                    );
                  }

                  const onWheel = (e: WheelEvent<HTMLButtonElement>) => {
                    if (e.deltaY === 0) return;
                    e.preventDefault();
                    adjust(srcIdx, sendIdx, {
                      gain: trimGain(send.gain, e.deltaY),
                    });
                  };

                  return (
                    <td key={dst.id} className="matrix-cell-wrap">
                      <button
                        type="button"
                        className="matrix-cell matrix-active"
                        data-muted={send.mute || undefined}
                        aria-label={
                          src.name +
                          " to " +
                          dst.name +
                          " " +
                          shortDb(send.gain) +
                          " dB " +
                          send.tap +
                          (send.mute ? " muted" : "")
                        }
                        title={
                          src.name +
                          " -> " +
                          dst.name +
                          " · " +
                          shortDb(send.gain) +
                          " dB · " +
                          send.tap +
                          (send.mute ? " (Muted)" : "") +
                          "\nClick to remove · Alt+Click reset 0 dB · Wheel to trim · Right-click options"
                        }
                        onClick={(e) => {
                          if (e.altKey) {
                            adjust(srcIdx, sendIdx, { gain: 1 });
                            return;
                          }
                          void act({ Disconnect: [srcIdx, sendIdx] });
                        }}
                        onWheel={onWheel}
                        onContextMenu={(e) => {
                          e.preventDefault();
                          e.stopPropagation();
                          openMenu(e.clientX, e.clientY, [
                            {
                              kind: "item",
                              label: "Reset to 0.0 dB",
                              hint: "Alt+Click",
                              action: () =>
                                adjust(srcIdx, sendIdx, { gain: 1 }),
                            },
                            {
                              kind: "item",
                              label: "Set -6.0 dB",
                              action: () =>
                                adjust(srcIdx, sendIdx, { gain: gainDb(-6) }),
                            },
                            {
                              kind: "item",
                              label: "Set -12.0 dB",
                              action: () =>
                                adjust(srcIdx, sendIdx, { gain: gainDb(-12) }),
                            },
                            { kind: "divider" },
                            {
                              kind: "item",
                              label: "Toggle Pre / Post",
                              action: () => void act({ Tap: [srcIdx, sendIdx] }),
                            },
                            {
                              kind: "item",
                              label: "Toggle Mute",
                              action: () =>
                                adjust(srcIdx, sendIdx, { mute: !send.mute }),
                            },
                            ...bindingMenuItems({
                              SendLevel: [src.id, send.destination],
                            }),
                            { kind: "divider" },
                            {
                              kind: "item",
                              label: "Remove Send",
                              action: () =>
                                void act({ Disconnect: [srcIdx, sendIdx] }),
                            },
                          ]);
                        }}
                      >
                        <span className="matrix-db">{shortDb(send.gain)}</span>
                        <span className="matrix-meta">
                          <span>{send.tap === "Pre" ? "PRE" : "POST"}</span>
                          {send.mute && <span className="matrix-muted">M</span>}
                        </span>
                      </button>
                    </td>
                  );
                })}
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
