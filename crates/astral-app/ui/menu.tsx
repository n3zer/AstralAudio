import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  useSyncExternalStore,
  type MouseEvent,
} from "react";
import { createPortal } from "react-dom";
import {
  getBinding,
  removeBinding,
  startBindingLearn,
  triggerLabel,
  type BindingTarget,
} from "./model";

export type ColorSwatch = {
  label: string;
  value: string | null;
};

export type MenuItem =
  | {
      kind: "item";
      label: string;
      hint?: string;
      disabled?: boolean;
      action: () => void;
    }
  | { kind: "divider" }
  | { kind: "submenu"; label: string; items: MenuItem[] }
  | {
      kind: "swatches";
      label: string;
      selected: string | null;
      swatches: readonly ColorSwatch[];
      onSelect: (value: string | null) => void;
    };

type MenuState = {
  x: number;
  y: number;
  items: MenuItem[];
} | null;

let current: MenuState = null;
const listeners = new Set<() => void>();
let lastAltReset = 0;

function emit(next: MenuState) {
  current = next;
  listeners.forEach((f) => f());
}

function subscribe(f: () => void) {
  listeners.add(f);
  return () => {
    listeners.delete(f);
  };
}

/**
 * True inside real editable text fields where native browser copy/paste
 * context menus should remain available.
 */
export function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof Element)) return false;
  if (
    target.closest('textarea, [contenteditable="true"], [contenteditable=""]')
  ) {
    return true;
  }
  const input = target.closest("input");
  if (!input) return false;
  const type = (input.type || "text").toLowerCase();
  return (
    type === "text" ||
    type === "search" ||
    type === "url" ||
    type === "email" ||
    type === "password" ||
    type === "tel" ||
    type === "number"
  );
}

export function openMenu(x: number, y: number, items: MenuItem[]) {
  emit({ x, y, items });
}

export function closeMenu() {
  if (current !== null) emit(null);
}

export function hasOpenMenu(): boolean {
  return current !== null;
}

/**
 * Shared right-click items for learning or clearing a global hotkey / MIDI binding.
 */
export function bindingMenuItems(target: BindingTarget): MenuItem[] {
  const existing = getBinding(target);
  const label = existing ? triggerLabel(existing.trigger) : undefined;
  return [
    { kind: "divider" },
    {
      kind: "item",
      label: "Learn Hotkey / MIDI...",
      hint: label,
      action: () => void startBindingLearn(target),
    },
    ...(existing
      ? [
          {
            kind: "item" as const,
            label: "Clear Binding",
            hint: label,
            action: () => void removeBinding(target),
          },
        ]
      : []),
  ];
}

/**
 * Shared capture-phase Alt+Left-Click reset, double-click reset, and plain
 * Right-Click custom context menu handlers for mixer control wrappers.
 */
export function controlMenuProps(
  reset: () => void,
  buildItems: () => MenuItem[],
) {
  const onAltLeftDown = (e: {
    altKey: boolean;
    button: number;
    target: EventTarget | null;
    preventDefault: () => void;
    stopPropagation: () => void;
  }) => {
    if (!e.altKey || e.button !== 0) return;
    if (e.target instanceof Element && e.target.closest("button")) return;
    e.preventDefault();
    e.stopPropagation();
    const now = Date.now();
    // Deduplicate pointerdown + mousedown from a single Alt+LMB press.
    if (now - lastAltReset < 120) return;
    lastAltReset = now;
    closeMenu();
    reset();
  };

  return {
    onPointerDownCapture: onAltLeftDown,
    onMouseDownCapture: onAltLeftDown,
    onDoubleClick: (e: MouseEvent) => {
      if (e.target instanceof Element && e.target.closest("button")) return;
      reset();
    },
    onContextMenu: (e: MouseEvent) => {
      e.preventDefault();
      e.stopPropagation();
      openMenu(e.clientX, e.clientY, buildItems());
    },
  };
}

export function ContextMenu() {
  const menu = useSyncExternalStore(subscribe, () => current);
  const ref = useRef<HTMLDivElement>(null);
  const subRef = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState<{ left: number; top: number }>({
    left: 0,
    top: 0,
  });
  const [openSub, setOpenSub] = useState<{
    idx: number;
    anchor: DOMRect;
    items: MenuItem[];
  } | null>(null);
  const [subPos, setSubPos] = useState<{ left: number; top: number }>({
    left: 0,
    top: 0,
  });

  // Suppress stray native WebView2 context menus everywhere outside real text inputs.
  useEffect(() => {
    const onGlobalContextMenu = (e: globalThis.MouseEvent) => {
      if (e.defaultPrevented || isEditableTarget(e.target)) return;
      e.preventDefault();
    };
    window.addEventListener("contextmenu", onGlobalContextMenu);
    return () => window.removeEventListener("contextmenu", onGlobalContextMenu);
  }, []);

  useLayoutEffect(() => {
    setOpenSub(null);
    if (!menu || !ref.current) return;
    const rect = ref.current.getBoundingClientRect();
    const pad = 4;
    const left = Math.max(
      pad,
      Math.min(menu.x, window.innerWidth - rect.width - pad),
    );
    const top = Math.max(
      pad,
      Math.min(menu.y, window.innerHeight - rect.height - pad),
    );
    setPos({ left, top });
    const first =
      ref.current.querySelector<HTMLButtonElement>(
        'button[role="menuitem"]:not(:disabled)',
      ) ?? ref.current.querySelector<HTMLButtonElement>("button");
    first?.focus();
  }, [menu]);

  useLayoutEffect(() => {
    if (!openSub || !subRef.current) return;
    const rect = subRef.current.getBoundingClientRect();
    const pad = 4;
    const rightSpace = window.innerWidth - openSub.anchor.right - pad;
    const left =
      rightSpace >= rect.width
        ? openSub.anchor.right - 1
        : Math.max(pad, openSub.anchor.left - rect.width + 1);
    const top = Math.max(
      pad,
      Math.min(openSub.anchor.top - 4, window.innerHeight - rect.height - pad),
    );
    setSubPos({ left, top });
  }, [openSub]);

  useEffect(() => {
    if (!menu) return;
    const onPointerDown = (e: PointerEvent) => {
      if (
        (ref.current &&
          e.target instanceof Node &&
          ref.current.contains(e.target)) ||
        (subRef.current &&
          e.target instanceof Node &&
          subRef.current.contains(e.target))
      ) {
        return;
      }
      closeMenu();
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        closeMenu();
        return;
      }
      if (!ref.current) return;
      const buttons = Array.from(
        ref.current.querySelectorAll<HTMLButtonElement>("button:not(:disabled)"),
      );
      if (!buttons.length) return;
      const idx = buttons.indexOf(document.activeElement as HTMLButtonElement);
      if (e.key === "ArrowDown") {
        e.preventDefault();
        buttons[(idx + 1) % buttons.length].focus();
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        buttons[(idx - 1 + buttons.length) % buttons.length].focus();
      } else if (e.key === "Home") {
        e.preventDefault();
        buttons[0].focus();
      } else if (e.key === "End") {
        e.preventDefault();
        buttons[buttons.length - 1].focus();
      }
    };
    const onClose = () => closeMenu();
    window.addEventListener("pointerdown", onPointerDown, true);
    window.addEventListener("keydown", onKeyDown, true);
    window.addEventListener("scroll", onClose, true);
    window.addEventListener("blur", onClose);
    window.addEventListener("resize", onClose);
    return () => {
      window.removeEventListener("pointerdown", onPointerDown, true);
      window.removeEventListener("keydown", onKeyDown, true);
      window.removeEventListener("scroll", onClose, true);
      window.removeEventListener("blur", onClose);
      window.removeEventListener("resize", onClose);
    };
  }, [menu]);

  if (!menu) return null;
  return createPortal(
    <div
      ref={ref}
      className="ctx-menu"
      role="menu"
      style={{ left: pos.left, top: pos.top }}
      onContextMenu={(e) => e.preventDefault()}
    >
      {menu.items.map((item, idx) => {
        if (item.kind === "divider") {
          return <div key={"d-" + idx} className="ctx-divider" role="separator" />;
        }
        if (item.kind === "swatches") {
          return (
            <div key={"s-" + idx} className="ctx-swatches" role="group" aria-label={item.label}>
              <span className="ctx-swatches-label">{item.label}</span>
              <div className="ctx-swatch-row">
                {item.swatches.map((swatch) => {
                  const selected =
                    swatch.value === null
                      ? item.selected === null
                      : item.selected?.toUpperCase() ===
                        swatch.value.toUpperCase();
                  return (
                    <button
                      key={swatch.label}
                      type="button"
                      role="menuitemradio"
                      aria-checked={selected}
                      aria-label={swatch.label}
                      title={swatch.label}
                      className="ctx-swatch"
                      data-selected={selected || undefined}
                      data-none={swatch.value === null || undefined}
                      style={
                        swatch.value ? { background: swatch.value } : undefined
                      }
                      onClick={() => {
                        closeMenu();
                        item.onSelect(swatch.value);
                      }}
                    />
                  );
                })}
              </div>
            </div>
          );
        }
        if (item.kind === "submenu") {
          return (
            <button
              key={item.label}
              type="button"
              role="menuitem"
              aria-haspopup="menu"
              aria-expanded={openSub?.idx === idx}
              onMouseEnter={(e) =>
                setOpenSub({
                  idx,
                  anchor: e.currentTarget.getBoundingClientRect(),
                  items: item.items,
                })
              }
              onClick={(e) =>
                setOpenSub({
                  idx,
                  anchor: e.currentTarget.getBoundingClientRect(),
                  items: item.items,
                })
              }
              onKeyDown={(e) => {
                if (e.key === "ArrowRight") {
                  e.preventDefault();
                  setOpenSub({
                    idx,
                    anchor: e.currentTarget.getBoundingClientRect(),
                    items: item.items,
                  });
                }
              }}
            >
              <span>{item.label}</span>
              <kbd>›</kbd>
            </button>
          );
        }
        return (
          <button
            key={item.label}
            type="button"
            role="menuitem"
            disabled={item.disabled}
            title={item.hint ? item.label + " · " + item.hint : undefined}
            onMouseEnter={() => setOpenSub(null)}
            onClick={() => {
              closeMenu();
              item.action();
            }}
          >
            <span className="truncate">{item.label}</span>
            {item.hint && <kbd>{item.hint}</kbd>}
          </button>
        );
      })}
      {openSub && (
        <div
          ref={subRef}
          className="ctx-menu ctx-submenu"
          role="menu"
          style={{ left: subPos.left, top: subPos.top }}
          onContextMenu={(e) => e.preventDefault()}
        >
          {openSub.items.map((sub, subIdx) =>
            sub.kind === "item" ? (
              <button
                key={sub.label + "-" + subIdx}
                disabled={sub.disabled}
                type="button"
                role="menuitem"
                onClick={() => {
                  closeMenu();
                  sub.action();
                }}
              >
                <span className="truncate">{sub.label}</span>
                {sub.hint && <kbd>{sub.hint}</kbd>}
              </button>
            ) : null,
          )}
        </div>
      )}
    </div>,
    document.body,
  );
}
