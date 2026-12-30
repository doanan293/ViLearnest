import createClient, {
  type FetchResponse,
  type MaybeOptionalInit,
  type Middleware,
} from "openapi-fetch";

import { ApiError } from "./errors";
import type { paths } from "./schema.gen";

const NO_CONTENT = 204;
/** What `fetch` throws without a connection, and what reading half an answer throws. */
const CONNECTION_ERRORS = ["TypeError", "SyntaxError"];

type Method = "get" | "post" | "put" | "delete";
type PathWith<M extends Method> = {
  [P in keyof paths]: paths[P] extends Record<M, object> ? P : never;
}[keyof paths];
type Operation<P extends keyof paths, M extends Method> = paths[P][M] & object;
type Answer<P extends keyof paths, M extends Method> = FetchResponse<
  Operation<P, M>,
  object,
  `${string}/${string}`
>;
type Data<P extends keyof paths, M extends Method> = Extract<
  Answer<P, M>,
  { error?: never }
>["data"];

type Init<I> = undefined extends I ? [init?: I] : [init: I];
/** `openapi-fetch` without the types that `Call` already checks. */
type Send = (method: Method, path: string, ...init: unknown[]) => Promise<{ data?: unknown }>;

/** Calls one method of the API: the address as in the API's document, then values and a body. */
type Call<M extends Method> = <P extends PathWith<M>>(
  path: P,
  ...init: Init<MaybeOptionalInit<paths[P], M>>
) => Promise<Data<P, M>>;

/** Every call resolves to the data, or throws an `ApiError`. An abort is thrown as it is. */
export interface ApiClient {
  readonly GET: Call<"get">;
  readonly POST: Call<"post">;
  readonly PUT: Call<"put">;
  readonly DELETE: Call<"delete">;
}

/** Where the API is and what each app adds to a request. */
export interface ApiClientOptions {
  /** Without a slash at the end. */
  readonly baseUrl: string;
  /** Instead of the global `fetch`. */
  readonly fetch?: (request: Request) => Promise<Response>;
  /** Asked before every call, for example for the cookies of the visitor. */
  readonly getHeaders?: () => HeadersInit | Promise<HeadersInit>;
  /** Whether the browser sends its cookies. */
  readonly credentials?: RequestCredentials;
}

/** Makes a client for the browser, the Next.js server or React Native. */
export function createApiClient(options: ApiClientOptions): ApiClient {
  const { getHeaders, ...rest } = options;
  const client = createClient<paths>(rest);
  client.use(checkAnswer);
  if (getHeaders) client.use(addHeaders(getHeaders));

  const send = client.request as Send;
  const call = <M extends Method>(method: M) => {
    const run = async (path: string, ...init: unknown[]) => {
      try {
        const { data } = await send(method, path, ...init);
        return data;
      } catch (error) {
        throw nameConnectionError(error);
      }
    };
    return run as Call<M>;
  };
  return { GET: call("get"), POST: call("post"), PUT: call("put"), DELETE: call("delete") };
}

const checkAnswer: Middleware = {
  async onResponse({ response }) {
    const isJson = response.headers.get("content-type")?.includes("application/json") ?? false;
    if (response.ok && (response.status === NO_CONTENT || isJson)) return;
    throw await ApiError.fromResponse(response);
  },
};

function addHeaders(getHeaders: () => HeadersInit | Promise<HeadersInit>): Middleware {
  return {
    async onRequest({ request }) {
      for (const [name, value] of new Headers(await getHeaders())) {
        request.headers.set(name, value);
      }
      return request;
    },
  };
}

/** Next.js controls rendering with errors of its own. Like an abort, they must pass unchanged. */
function nameConnectionError(error: unknown): unknown {
  const isConnectionError = error instanceof Error && CONNECTION_ERRORS.includes(error.name);
  return isConnectionError
    ? new ApiError(0, "NETWORK_ERROR", error.message, { cause: error })
    : error;
}
