import TextAlign from "@tiptap/extension-text-align";
import { getSchema, type JSONContent } from "@tiptap/react";
import StarterKit from "@tiptap/starter-kit";

/** What the editor can write, and what pages can therefore show. */
export const RICH_TEXT_EXTENSIONS = [
  StarterKit,
  TextAlign.configure({ types: ["heading", "paragraph"] }),
];

function readDocument(text: string): JSONContent | null {
  try {
    const json: JSONContent = JSON.parse(text);
    const node = getSchema(RICH_TEXT_EXTENSIONS).nodeFromJSON(json);
    node.check();
    return node.type.name === "doc" ? json : null;
  } catch {
    return null;
  }
}

/**
 * Reads a stored description. Text that did not come from the editor becomes one paragraph, so
 * that a page can always show it and an admin can always correct it.
 */
export function parseRichText(text: string | null | undefined): JSONContent | null {
  if (!text?.trim()) return null;
  return (
    readDocument(text) ?? {
      type: "doc",
      content: [{ type: "paragraph", content: [{ type: "text", text }] }],
    }
  );
}
