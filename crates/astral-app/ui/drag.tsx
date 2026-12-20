import {
  DndContext,
  DragOverlay,
  useDraggable,
  useDroppable,
  closestCenter,
  pointerWithin,
  type CollisionDetection,
} from "@dnd-kit/core";
import { useState, type ReactNode } from "react";
import { act, type Drag } from "./model";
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
export function Drags({ children }: { children: ReactNode }) {
  const [label, set] = useState("");
  return (
    <DndContext
      collisionDetection={collision}
      onDragStart={(e) => set(e.active.data.current?.label)}
      onDragCancel={() => set("")}
      onDragEnd={({ active, over }) => {
        set("");
        if (!over?.data.current) return;
        const { i, j } = over.data.current;
        void act({ Drop: [active.data.current?.drag, i, j] });
      }}
    >
      {children}
      <DragOverlay dropAnimation={null}>
        {label && <span className="ghost">{label}</span>}
      </DragOverlay>
    </DndContext>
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
