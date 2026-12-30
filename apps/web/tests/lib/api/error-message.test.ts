import { readFileSync } from "node:fs";
import { join } from "node:path";
import { ApiError } from "@vilearnest/api-client";
import { errorCodeMessage, errorMessage, type Translator } from "@/lib/api/error-message";
import en from "@/messages/en.json";
import vi from "@/messages/vi.json";

const document = JSON.parse(readFileSync(join(process.cwd(), "../backend/openapi.json"), "utf8"));
const codes: string[] = document.components.schemas.Problem.properties.code.enum;

function translator(messages: typeof en): Translator {
  const find = (key: string) =>
    key
      .split(".")
      .reduce<unknown>(
        (value, part) => (value as Record<string, unknown>)?.[part],
        messages.errors,
      );
  return Object.assign((key: string) => String(find(key)), {
    has: (key: string) => find(key) !== undefined,
  });
}

describe.each([
  ["en", en],
  ["vi", vi],
])("error messages in %s", (_locale, messages) => {
  const t = translator(messages);

  it.each([...codes, "NETWORK_ERROR"])("has a text for %s", (code) => {
    const text = errorMessage(new ApiError(400, code as ApiError["code"], "detail"), t);

    expect(text).toBe((messages.errors.codes as Record<string, string>)[code]);
    expect(text).toBeTruthy();
  });

  it("has no text for codes that do not exist", () => {
    expect(Object.keys(messages.errors.codes).sort()).toEqual([...codes, "NETWORK_ERROR"].sort());
  });

  it("falls back to a general text and never shows technical details", () => {
    expect(errorMessage(new Error("connect ECONNREFUSED"), t)).toBe(messages.errors.unexpected);
    expect(errorMessage(new ApiError(502, "UNKNOWN_ERROR", "bad"), t)).toBe(
      messages.errors.unexpected,
    );
    expect(errorCodeMessage("A_NEWER_CODE", t)).toBe(messages.errors.unexpected);
  });
});
