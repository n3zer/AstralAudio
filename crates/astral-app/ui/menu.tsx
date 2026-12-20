import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  useSyncExternalStore,
  type MouseEvent,
} from "react";
import { createPortal } from "react-dom";

export type MenuItem =
  | { kind: "item"; label: string; hint?: string; action: () => void }
  | { kind: "divider" };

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

export function openMenu(x: number, y: number, items: MenuItem[]) {
  emit({ x, y, items });
}

export function closeMenu() {
  if (current !== null) emit(null);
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
  const [pos, setPos] = useState<{ left: number; top: number }>({
    left: 0,
    top: 0,
  });

  useLayoutEffect(() => {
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
    ref.current.querySelector<HTMLButtonElement>("button")?.focus();
  }, [menu]);

  useEffect(() => {
    if (!menu) return;
    const onPointerDown = (e: PointerEvent) => {
      if (ref.current && e.target instanceof Node && ref.current.contains(e.target)) {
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
        ref.current.querySelectorAll<HTMLButtonElement>("button"),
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
      {menu.items.map((item, idx) =>
        item.kind === "divider" ? (
          <div key={"d-" + idx} className="ctx-divider" role="separator" />
        ) : (
          <button
            key={item.label}
            type="button"
            role="menuitem"
            onClick={() => {
              closeMenu();
              item.action();
            }}
          >
            <span>{item.label}</span>
            {item.hint && <kbd>{item.hint}</kbd>}
          </button>
        ),
      )}
    </div>,
    document.body,
  );
}
