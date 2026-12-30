/**
 * @jest-environment node
 */

import { renderToString } from "react-dom/server";
import { RenderDescription } from "@/features/courses/components/RenderDescription";

describe("RenderDescription", () => {
  it("renders TipTap JSON during server rendering without browser globals", () => {
    expect(() =>
      renderToString(
        <RenderDescription
          json={{
            type: "doc",
            content: [
              {
                type: "paragraph",
                content: [{ type: "text", text: "Server-safe description" }],
              },
            ],
          }}
        />,
      ),
    ).not.toThrow();
  });

  it("renders nothing when the description is missing in both languages", () => {
    expect(renderToString(<RenderDescription json={null} />)).toBe("");
  });
});
