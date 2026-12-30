import { displayTitle } from "@/lib/localized-text";

describe("displayTitle", () => {
  const both = { title: "Chapter 1", titleEn: "Chapter 1", titleVi: "Chương 1" };

  it("shows the title in the admin's language", () => {
    expect(displayTitle(both, "vi")).toBe("Chương 1");
  });

  it("falls back to the other language, then to the title from the API", () => {
    expect(displayTitle({ ...both, titleVi: "" }, "vi")).toBe("Chapter 1");
    expect(displayTitle({ title: "Old", titleEn: null, titleVi: null }, "vi")).toBe("Old");
  });
});
