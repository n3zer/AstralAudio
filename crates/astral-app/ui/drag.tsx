import {
  DndContext,
  DragOverlay,
  useDraggable,
  useDroppable,
  closestCenter,
  pointerWithin,
  type CollisionDetection,
  type Over,
} from "@dnd-kit/core";
import {
  createContext,
  useContext,
  useEffect,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { act, type Drag } from "./model";

type DropSide = "before" | "after";
type Indicator = { index: number; side: DropSide } | null;
const DropContext = createContext<Indicator>(null);

const collision: CollisionDetection = (args) => {
  const drag: Drag = args.active.data.current?.drag;
  const fx = "Plugin" in drag || "Slot" in drag;
  const droppableContainers = args.droppableContainers.filter(
    (c) => c.data.current?.fx === fx,
  );
  return (args.pointerCoordinates ? pointerWithin : closestCenter)({
    ...args,
    droppableContainers,
  });
};

function computeSide(
  drag: Drag,
  over: Over | null,
  pointerX: number | null,
): Indicator {
  if (!("Channel" in drag) || !over?.data.current) return null;
  const target: number = over.data.current.i;
  if (pointerX !== null) {
    const mid = over.rect.left + over.rect.width / 2;
    return { index: target, side: pointerX >= mid ? "after" : "before" };
  }
  return { index: target, side: drag.Channel < target ? "after" : "before" };
}

export function Drags({ children }: { children: ReactNode }) {
  const [label, set] = useState("");
  const [indicator, setIndicator] = useState<Indicator>(null);
  const pointerX = useRef<number | null>(null);
  const tracking = useRef(false);

  useEffect(() => {
    const onMove = (e: PointerEvent) => {
      if (tracking.current) pointerX.current = e.clientX;
    };
    window.addEventListener("pointermove", onMove, { passive: true });
    return () => window.removeEventListener("pointermove", onMove);
  }, []);

  function reset() {
    tracking.current = false;
    pointerX.current = null;
    set("");
    setIndicator(null);
  }

  return (
    <DropContext.Provider value={indicator}>
      <DndContext
        collisionDetection={collision}
        onDragStart={(e) => {
          set(e.active.data.current?.label);
          const drag = e.active.data.current?.drag as Drag | undefined;
          const isPointer =
            e.activatorEvent instanceof PointerEvent &&
            Number.isFinite(e.activatorEvent.clientX);
          tracking.current = !!drag && "Channel" in drag && isPointer;
          pointerX.current =
            tracking.current && e.activatorEvent instanceof PointerEvent
              ? e.activatorEvent.clientX
              : null;
          setIndicator(null);
        }}
        onDragMove={({ active, over }) => {
          const drag = active.data.current?.drag as Drag | undefined;
          if (!drag) return;
          const next = computeSide(drag, over, pointerX.current);
          setIndicator((prev) =>
            prev?.index === next?.index && prev?.side === next?.side
              ? prev
              : next,
          );
        }}
        onDragOver={({ active, over }) => {
          const drag = active.data.current?.drag as Drag | undefined;
          if (!drag) return;
          setIndicator(computeSide(drag, over, pointerX.current));
        }}
        onDragCancel={reset}
        onDragEnd={({ active, over }) => {
          const lastPointerX = pointerX.current;
          reset();
          if (!over?.data.current) return;
          const drag = active.data.current?.drag as Drag | undefined;
          if (!drag) return;
          const { i, j } = over.data.current;
          if ("Channel" in drag) {
            const next = computeSide(drag, over, lastPointerX);
            const after = next?.side === "after" ? 1 : 0;
            void act({ Drop: [drag, i, after] });
            return;
          }
          void act({ Drop: [drag, i, j] });
        }}
      >
        {children}
        <DragOverlay dropAnimation={null}>
          {label && <span className="ghost">{label}</span>}
        </DragOverlay>
      </DndContext>
    </DropContext.Provider>
  );
}
export function Handle({
  drag,
  label,
  children,
}: {
  drag: Drag;
  label: string;
  children: ReactNode;
}) {
  const d = useDraggable({ id: JSON.stringify(drag), data: { drag, label } });
  return (
    <button
      ref={d.setNodeRef}
      className="handle"
      title={label}
      aria-label={label}
      {...d.attributes}
      {...d.listeners}
    >
      {children}
    </button>
  );
}
export function useTarget(i: number, j?: number) {
  const d = useDroppable({
    id: i + "-" + j,
    data: { i, j: j ?? 0, fx: j !== undefined },
  });
  return { ref: d.setNodeRef, "data-over": d.isOver || undefined };
}
export function useDropSide(i: number): DropSide | undefined {
  const indicator = useContext(DropContext);
  return indicator?.index === i ? indicator.side : undefined;
}
