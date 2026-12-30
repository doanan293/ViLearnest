/** @jest-environment node */
import { GET } from "@/app/api/avatar-source/route";

const FILE = "https://files.test/bucket/avatars/me";

function stored(contentType: string) {
  return jest
    .spyOn(globalThis, "fetch")
    .mockResolvedValue(new Response("bytes", { headers: { "content-type": contentType } }));
}

const ask = (url: string) =>
  GET(new Request(`http://web.test/api/avatar-source?url=${encodeURIComponent(url)}`));

describe("the picture that the browser may crop", () => {
  afterEach(() => {
    jest.restoreAllMocks();
  });

  it.each(["image/png", "image/jpeg; charset=binary"])("passes on %s", async (contentType) => {
    stored(contentType);
    const answer = await ask(FILE);

    expect(answer.status).toBe(200);
    expect(answer.headers.get("x-content-type-options")).toBe("nosniff");
  });

  it.each(["image/svg+xml", "IMAGE/SVG+XML; charset=utf-8", "text/html", ""])(
    "refuses a stored file of type '%s'",
    async (contentType) => {
      stored(contentType);
      expect((await ask(FILE)).status).toBe(502);
    },
  );

  it("does not ask other addresses", async () => {
    const fetched = stored("image/png");
    expect((await ask("http://169.254.169.254/latest")).status).toBe(400);
    expect(fetched).not.toHaveBeenCalled();
  });
});
