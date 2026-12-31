"use client";
import { EditorContent, useEditor } from "@tiptap/react";
import { parseRichText, RICH_TEXT_EXTENSIONS } from "@/lib/rich-text";
import { Menubar } from "./Menubar";

export function RichTextEditor({
  field,
}: {
  field: { value: string; onChange: (value: string) => void };
}) {
  const editor = useEditor({
    extensions: RICH_TEXT_EXTENSIONS,
    immediatelyRender: false,

    editorProps: {
      attributes: {
        class:
          "min-h-[300px] p-4 focus:outline-none prose prose-sm sm:prose lg:prose-lg xl:prose-xl dark:prose-invert !w-full !max-w-none",
      },
    },

    // An empty editor saves "" so the page falls back to the other language.
    onUpdate: ({ editor }) => {
      field.onChange(editor.isEmpty ? "" : JSON.stringify(editor.getJSON()));
    },

    content: parseRichText(field.value) ?? "",
  });

  return (
    <div className="w-full border border-input rounded-lg overflow-hidden dark:bg-input/30">
      <Menubar editor={editor} />
      <EditorContent editor={editor} />
    </div>
  );
}
