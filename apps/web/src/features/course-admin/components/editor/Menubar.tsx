import type { ChainedCommands, Editor } from "@tiptap/react";
import {
  AlignCenter,
  AlignLeft,
  AlignRight,
  Bold,
  Heading1Icon,
  Heading2Icon,
  Heading3Icon,
  Italic,
  ListIcon,
  ListOrdered,
  type LucideIcon,
  Redo,
  Strikethrough,
  Undo,
} from "lucide-react";
import type { ReactElement } from "react";
import { Button } from "@/components/ui/button";
import { Toggle } from "@/components/ui/toggle";
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "@/components/ui/tooltip";
import { cn } from "@/lib/utils";

type Format = {
  label: string;
  icon: LucideIcon;
  isActive: (editor: Editor) => boolean;
  apply: (chain: ChainedCommands) => ChainedCommands;
};

const heading = (level: 1 | 2 | 3, icon: LucideIcon): Format => ({
  label: `Heading ${level}`,
  icon,
  isActive: (editor) => editor.isActive("heading", { level }),
  apply: (chain) => chain.toggleHeading({ level }),
});

const align = (side: "left" | "center" | "right", label: string, icon: LucideIcon): Format => ({
  label,
  icon,
  isActive: (editor) => editor.isActive({ textAlign: side }),
  apply: (chain) => chain.setTextAlign(side),
});

const TEXT_FORMATS: Format[] = [
  {
    label: "Bold",
    icon: Bold,
    isActive: (editor) => editor.isActive("bold"),
    apply: (chain) => chain.toggleBold(),
  },
  {
    label: "Italic",
    icon: Italic,
    isActive: (editor) => editor.isActive("italic"),
    apply: (chain) => chain.toggleItalic(),
  },
  {
    label: "Strike",
    icon: Strikethrough,
    isActive: (editor) => editor.isActive("strike"),
    apply: (chain) => chain.toggleStrike(),
  },
  heading(1, Heading1Icon),
  heading(2, Heading2Icon),
  heading(3, Heading3Icon),
  {
    label: "Bullet List",
    icon: ListIcon,
    isActive: (editor) => editor.isActive("bulletList"),
    apply: (chain) => chain.toggleBulletList(),
  },
  {
    label: "Ordered List",
    icon: ListOrdered,
    isActive: (editor) => editor.isActive("orderedList"),
    apply: (chain) => chain.toggleOrderedList(),
  },
];

const ALIGNMENTS = [
  align("left", "Align Left", AlignLeft),
  align("center", "Align Center", AlignCenter),
  align("right", "Align Right", AlignRight),
];

const HISTORY = [
  { label: "Undo", icon: Undo, command: "undo" },
  { label: "Redo", icon: Redo, command: "redo" },
] as const;

function WithTooltip({ children, label }: { children: ReactElement; label: string }) {
  return (
    <Tooltip>
      <TooltipTrigger asChild>{children}</TooltipTrigger>
      <TooltipContent>{label}</TooltipContent>
    </Tooltip>
  );
}

function FormatGroup({ editor, formats }: { editor: Editor; formats: Format[] }) {
  return (
    <div className="flex flex-wrap gap-1">
      {formats.map(({ apply, icon: Icon, isActive, label }) => (
        <WithTooltip key={label} label={label}>
          <Toggle
            size="sm"
            pressed={isActive(editor)}
            onPressedChange={() => apply(editor.chain().focus()).run()}
            className={cn(isActive(editor) && "bg-muted text-muted-foreground")}
          >
            <Icon />
          </Toggle>
        </WithTooltip>
      ))}
    </div>
  );
}

export function Menubar({ editor }: { editor: Editor | null }) {
  if (!editor) return null;

  return (
    <div className="border border-input border-t-0 border-x-0 rounded-t-lg p-2 bg-card flex flex-wrap gap-1 items-center">
      <TooltipProvider>
        <FormatGroup editor={editor} formats={TEXT_FORMATS} />
        <div className="w-px h-6 bg-border mx-2" />
        <FormatGroup editor={editor} formats={ALIGNMENTS} />
        <div className="w-px h-6 bg-border mx-2" />
        <div className="flex flex-wrap gap-1">
          {HISTORY.map(({ command, icon: Icon, label }) => (
            <WithTooltip key={command} label={label}>
              <Button
                size="sm"
                variant="ghost"
                type="button"
                onClick={() => editor.chain().focus()[command]().run()}
                disabled={!editor.can()[command]()}
              >
                <Icon />
              </Button>
            </WithTooltip>
          ))}
        </div>
      </TooltipProvider>
    </div>
  );
}
