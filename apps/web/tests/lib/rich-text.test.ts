import { parseRichText } from "@/lib/rich-text";

const paragraph = (text: string) => ({
  type: "doc",
  content: [{ type: "paragraph", content: [{ type: "text", text }] }],
});

describe("parseRichText", () => {
  it("reads a document of the editor", () => {
    expect(parseRichText(JSON.stringify(paragraph("Hello")))).toEqual(paragraph("Hello"));
  });

  it.each([null, undefined, "", "  "])("has nothing to show for %p", (text) => {
    expect(parseRichText(text)).toBeNull();
  });

  it.each([
    "Khóa học cơ bản",
    "42",
    "null",
    '{"type":"paragraph"}',
    '{"type":"doc","content":[{"type":"unknown"}]}',
    '{"type":"doc","content":[]}',
  ])("shows other text as it is: %s", (text) => {
    expect(parseRichText(text)).toEqual(paragraph(text));
  });
});
