"use client";
import { generateHTML } from "@tiptap/react";
import parse from "html-react-parser";
import { useEffect, useState } from "react";
import { parseRichText, RICH_TEXT_EXTENSIONS } from "@/lib/rich-text";

/** A stored description. There is none when it is empty in both languages. */
export function RenderDescription({ text }: { text: string | null }) {
  const [output, setOutput] = useState<string | null>(null);

  useEffect(() => {
    const json = parseRichText(text);
    setOutput(json && generateHTML(json, RICH_TEXT_EXTENSIONS));
  }, [text]);

  if (!text) {
    return null;
  }

  return (
    <div className="prose dark:prose-invert prose-li:marker:text-primary">
      {output ? parse(output) : null}
    </div>
  );
}
