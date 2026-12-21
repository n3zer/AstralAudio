import {
  DndContext,
  DragOverlay,
  PointerSensor,
  closestCenter,
  pointerWithin,
  useDraggable,
  useDroppable,
  useSensor,
  useSensors,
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
import { act, duplicateFxChain, duplicateInsert, type Drag } from "./model";

type DropSide = "before" | "after";
type Indicator = { index: number; side: DropSide } | null;
const DropContext = createContext<Indicator>(null);
const ChainDragContext = createContext<number | null>(null);
const SlotCopyContext = createContext<boolean>(false);

const collision: CollisionDetection = (args) => {
  const drag: Drag = args.active.data.current?.drag;
  const fx = "Plugin" in drag || "Slot" in drag;
  const droppableContainers = args.droppableContainers.filter((c) => {
    if (c.data.current?.fx !== fx) return false;
    // Prevent dropping an FX chain onto its own source strip.
    if ("Chain" in drag && c.data.current?.i === drag.Chain) return false;
    return true;
  });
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
  const [chainSrc, setChainSrc] = useState<number | null>(null);
  const [copyMode, setCopyMode] = useState(false);
  const pointerX = useRef<number | null>(null);
  const tracking = useRef(false);
  const slotDrag = useRef(false);
  const copyModeRef = useRef(false);
  // Require a small drag distance so clicks on draggable buttons (e.g. Save FX Chain)
  // still trigger their normal onClick handler reliably.
  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 5 } }),
  );

  useEffect(() => {
    const syncCopy = (next: boolean) => {
      if (copyModeRef.current === next) return;
      copyModeRef.current = next;
      setCopyMode(next);
    };
    const onMove = (e: PointerEvent) => {
      if (tracking.current) pointerX.current = e.clientX;
      if (slotDrag.current) syncCopy(e.ctrlKey || e.altKey);
    };
    const onKey = (e: KeyboardEvent) => {
      if (!slotDrag.current) return;
      if (e.key === "Control" || e.key === "Alt") {
        syncCopy(e.ctrlKey || e.altKey);
      }
    };
    window.addEventListener("pointermove", onMove, { passive: true });
    window.addEventListener("keydown", onKey);
    window.addEventListener("keyup", onKey);
    return () => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("keyup", onKey);
    };
  }, []);

  function reset() {
    tracking.current = false;
    slotDrag.current = false;
    copyModeRef.current = false;
    pointerX.current = null;
    set("");
    setIndicator(null);
    setChainSrc(null);
    setCopyMode(false);
  }

  return (
    <SlotCopyContext.Provider value={copyMode}>
      <ChainDragContext.Provider value={chainSrc}>
        <DropContext.Provider value={indicator}>
          <DndContext
            sensors={sensors}
            collisionDetection={collision}
            onDragStart={(e) => {
              set(e.active.data.current?.ghost ?? e.active.data.current?.label);
              const drag = e.active.data.current?.drag as Drag | undefined;
              const isPointer =
                e.activatorEvent instanceof PointerEvent &&
                Number.isFinite(e.activatorEvent.clientX);
              tracking.current = !!drag && "Channel" in drag && isPointer;
              slotDrag.current = !!drag && "Slot" in drag;
              const initialCopy =
                slotDrag.current &&
                e.activatorEvent instanceof PointerEvent &&
                (e.activatorEvent.ctrlKey || e.activatorEvent.altKey);
              copyModeRef.current = initialCopy;
              setCopyMode(initialCopy);
              pointerX.current =
                tracking.current && e.activatorEvent instanceof PointerEvent
                  ? e.activatorEvent.clientX
                  : null;
              setIndicator(null);
              setChainSrc(drag && "Chain" in drag ? drag.Chain : null);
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
              const shouldCopy = copyModeRef.current;
              reset();
              if (!over?.data.current) return;
              const drag = active.data.current?.drag as Drag | undefined;
              if (!drag) return;
              const { i, j } = over.data.current;
              if ("Chain" in drag) {
                if (i !== drag.Chain) void duplicateFxChain(drag.Chain, i);
                return;
              }
              if ("Slot" in drag && shouldCopy) {
                void duplicateInsert(drag.Slot[0], drag.Slot[1], i, j);
                return;
              }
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
              {label && (
                <span className="ghost" data-copy={copyMode || undefined}>
                  {copyMode ? "Copy: " + label : label}
                </span>
              )}
            </DragOverlay>
          </DndContext>
        </DropContext.Provider>
      </ChainDragContext.Provider>
    </SlotCopyContext.Provider>
  );
}
export function Handle({
  drag,
  label,
  ghost,
  className = "handle",
  disabled = false,
  onClick,
  children,
}: {
  drag: Drag;
  label: string;
  ghost?: string;
  className?: string;
  disabled?: boolean;
  onClick?: () => void;
  children: ReactNode;
}) {
  const d = useDraggable({
    id: JSON.stringify(drag),
    data: { drag, label, ghost },
    disabled,
  });
  return (
    <button
      ref={d.setNodeRef}
      type="button"
      className={className}
      title={label}
      aria-label={label}
      onClick={onClick}
      {...d.attributes}
      {...d.listeners}
    >
      {children}
    </button>
  );
}
export function useTarget(i: number, j?: number) {
  const chainSrc = useContext(ChainDragContext);
  const copyMode = useContext(SlotCopyContext);
  const d = useDroppable({
    id: i + "-" + j,
    data: { i, j: j ?? 0, fx: j !== undefined },
  });
  const isChainDrag = j === undefined && chainSrc !== null;
  const isChainOver = isChainDrag && chainSrc !== i && d.isOver;
  const isCopyOver = j !== undefined && copyMode && d.isOver;
  return {
    ref: d.setNodeRef,
    "data-over": (!isChainDrag && d.isOver) || undefined,
    "data-chain-over": isChainOver || undefined,
    "data-copy": isCopyOver || undefined,
  };
}
export function useDropSide(i: number): DropSide | undefined {
  const indicator = useContext(DropContext);
  return indicator?.index === i ? indicator.side : undefined;
}
