import type { Problem } from "./schema.gen";

/** Every code that the API can answer, and two for when the API did not answer. */
export type ApiErrorCode = Problem["code"] | "NETWORK_ERROR" | "UNKNOWN_ERROR";

/** A call that did not work. Tell users about it by its `code`: `detail` is English. */
export class ApiError extends Error {
  override readonly name = "ApiError";

  constructor(
    /** The HTTP status, or 0 when there was no answer. */
    readonly status: number,
    readonly code: ApiErrorCode,
    readonly detail: string,
    options?: ErrorOptions,
  ) {
    super(`${code}: ${detail}`, options);
  }

  /** Reads an error answer. One that is not from the API, like the page of a proxy, is unknown. */
  static async fromResponse(response: Response): Promise<ApiError> {
    const body: unknown = await response.json().catch(() => null);
    return isProblem(body)
      ? new ApiError(response.status, body.code, body.detail)
      : new ApiError(response.status, "UNKNOWN_ERROR", `Unexpected answer ${response.status}`);
  }
}

function isProblem(body: unknown): body is Problem {
  return (
    typeof body === "object" &&
    body !== null &&
    "code" in body &&
    typeof body.code === "string" &&
    "detail" in body &&
    typeof body.detail === "string"
  );
}
