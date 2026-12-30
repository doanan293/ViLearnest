import type { DraggableSyntheticListeners } from "@dnd-kit/core";
import { useSortable } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import type { ReactNode } from "react";
import { cn } from "@/lib/utils";

interface SortableItemProps {
  id: string;
  /** Receives the listeners for the handle that starts the dragging. */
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
      className={cn("touch-none", isDragging ? "z-10" : "")}
    >
      {children(listeners)}
    </div>
  );
}
