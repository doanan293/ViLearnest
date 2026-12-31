import type { DraggableSyntheticListeners } from "@dnd-kit/core";
import { useSortable } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import type { ReactNode } from "react";

interface SortableItemProps {
  id: string;
  /** Receives the listeners for the handle, which needs `touch-none` for dragging by finger. */
  children: (listeners: DraggableSyntheticListeners) => ReactNode;
  data: { type: "chapter" | "lesson"; chapterId?: string };
}

export function SortableItem({ children, data, id }: SortableItemProps) {
  const { attributes, isDragging, listeners, setNodeRef, transform, transition } = useSortable({
    id,
    data,
  });

  return (
    <div
      ref={setNodeRef}
      style={{ transform: CSS.Transform.toString(transform), transition }}
      {...attributes}
      className={isDragging ? "z-10" : undefined}
    >
      {children(listeners)}
    </div>
  );
}
