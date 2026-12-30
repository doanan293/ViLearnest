import { browserApi } from "@/lib/api/browser";

/**
 * The browser's API client after `jest.mock("@/lib/api/browser")`. Its real types depend on the
 * path, which a mock cannot follow.
 */
export const apiMock = browserApi as unknown as Record<
  "GET" | "POST" | "PUT" | "DELETE",
  jest.Mock
>;
