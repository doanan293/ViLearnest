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
import { useTranslations } from "next-intl";
import type { ReactElement } from "react";
import { Button } from "@/components/ui/button";
import { Toggle } from "@/components/ui/toggle";
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "@/components/ui/tooltip";
import { cn } from "@/lib/utils";

type Format = {
  /** A key of the "editor" texts. */
  label: string;
  level?: 1 | 2 | 3;
  icon: LucideIcon;
  isActive: (editor: Editor) => boolean;
  apply: (chain: ChainedCommands) => ChainedCommands;
};

const heading = (level: 1 | 2 | 3, icon: LucideIcon): Format => ({
  label: "heading",
  level,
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
    label: "bold",
    icon: Bold,
    isActive: (editor) => editor.isActive("bold"),
    apply: (chain) => chain.toggleBold(),
  },
  {
    label: "italic",
    icon: Italic,
    isActive: (editor) => editor.isActive("italic"),
    apply: (chain) => chain.toggleItalic(),
  },
  {
    label: "strike",
    icon: Strikethrough,
    isActive: (editor) => editor.isActive("strike"),
    apply: (chain) => chain.toggleStrike(),
  },
  heading(1, Heading1Icon),
  heading(2, Heading2Icon),
  heading(3, Heading3Icon),
  {
    label: "bulletList",
    icon: ListIcon,
    isActive: (editor) => editor.isActive("bulletList"),
    apply: (chain) => chain.toggleBulletList(),
  },
  {
    label: "orderedList",
    icon: ListOrdered,
    isActive: (editor) => editor.isActive("orderedList"),
    apply: (chain) => chain.toggleOrderedList(),
  },
];

const ALIGNMENTS = [
  align("left", "alignLeft", AlignLeft),
  align("center", "alignCenter", AlignCenter),
  align("right", "alignRight", AlignRight),
];

const HISTORY = [
  { icon: Undo, command: "undo" },
  { icon: Redo, command: "redo" },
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
  const t = useTranslations("editor");

  return (
    <div className="flex flex-wrap gap-1">
      {formats.map(({ apply, icon: Icon, isActive, label, level = 0 }) => (
        <WithTooltip key={`${label}${level}`} label={t(label, { level })}>
          <Toggle
            size="sm"
            aria-label={t(label, { level })}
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
  const t = useTranslations("editor");
  if (!editor) return null;

  return (
    <div className="border border-input border-t-0 border-x-0 rounded-t-lg p-2 bg-card flex flex-wrap gap-1 items-center">
      <TooltipProvider>
        <FormatGroup editor={editor} formats={TEXT_FORMATS} />
        <div className="w-px h-6 bg-border mx-2" />
        <FormatGroup editor={editor} formats={ALIGNMENTS} />
        <div className="w-px h-6 bg-border mx-2" />
        <div className="flex flex-wrap gap-1">
          {HISTORY.map(({ command, icon: Icon }) => (
            <WithTooltip key={command} label={t(command)}>
              <Button
                size="sm"
                variant="ghost"
                type="button"
                aria-label={t(command)}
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
