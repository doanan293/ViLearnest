import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { renderHook, waitFor } from "@testing-library/react";
import { ApiError } from "@vilearnest/api-client";
import type { ReactNode } from "react";
import {
  useRequestPasswordResetMutation,
  useResetPasswordMutation,
  useSignInCodeMutation,
  useSignInEmailMutation,
  useSignUpEmailMutation,
  useSocialSignInMutation,
  useVerifyEmailMutation,
} from "@/features/auth/hooks/use-auth-command-mutations";
import { useSession } from "@/features/auth/hooks/use-session";
import { useSignOut } from "@/features/auth/hooks/use-sign-out";
import { queryKeys } from "@/lib/query-keys";
import { apiMock } from "../../support/api-mock";

const mockPush = jest.fn();

jest.mock("@/lib/api/browser");
jest.mock("next-intl", () => ({ useTranslations: () => (key: string) => key }));
jest.mock("@/i18n/navigation", () => ({ useRouter: () => ({ push: mockPush }) }));

function setup<T>(hook: () => T) {
  const queryClient = new QueryClient();
  const wrapper = ({ children }: { children: ReactNode }) => (
    <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
  );
  return { queryClient, ...renderHook(hook, { wrapper }) };
}

const email = "an@example.com";
const password = "password123";
const code = "123456";

describe("signing in", () => {
  beforeEach(() => {
    jest.resetAllMocks();
  });

  it("signs in with a password and asks again who is signed in", async () => {
    const { result, queryClient } = setup(useSignInEmailMutation);
    queryClient.setQueryData(queryKeys.session(), null);

    await result.current.mutateAsync({ email, password });

    expect(apiMock.POST).toHaveBeenCalledWith("/api/v1/auth/sign-in/password", {
      body: { email, password },
    });
    expect(queryClient.getQueryState(queryKeys.session())?.isInvalidated).toBe(true);
  });

  it("signs up a new address and sends the code that confirms it", async () => {
    apiMock.POST.mockResolvedValueOnce({ exists: false });
    const { result } = setup(useSignUpEmailMutation);

    await expect(
      result.current.mutateAsync({ email: " AN@example.com", name: "An", password }),
    ).resolves.toEqual({ email, isNew: true });

    expect(apiMock.POST.mock.calls).toEqual([
      ["/api/v1/auth/email-exists", { body: { email } }],
      ["/api/v1/auth/sign-up", { body: { email, name: "An", password } }],
      ["/api/v1/auth/codes", { body: { email, purpose: "verify-email" } }],
    ]);
  });

  it("does not sign up an address that has an account", async () => {
    apiMock.POST.mockResolvedValueOnce({ exists: true });
    const { result } = setup(useSignUpEmailMutation);

    await expect(
      result.current.mutateAsync({ email, name: "An", password }),
    ).resolves.toMatchObject({ isNew: false });
    expect(apiMock.POST).toHaveBeenCalledTimes(1);
  });

  it("sends the other commands", async () => {
    const pages = { returnTo: "https://a.test/vi", errorReturnTo: "https://a.test/vi/login" };
    const { result } = setup(() => ({
      social: useSocialSignInMutation(),
      requestReset: useRequestPasswordResetMutation(),
      reset: useResetPasswordMutation(),
      verify: useVerifyEmailMutation(),
      withCode: useSignInCodeMutation(),
    }));

    await result.current.social.mutateAsync({ provider: "google", ...pages });
    await result.current.requestReset.mutateAsync({ email: "AN@example.com" });
    await result.current.reset.mutateAsync({ email: "AN@example.com", code, password });
    await result.current.verify.mutateAsync({ email, code });
    await result.current.withCode.mutateAsync({ email, code });

    expect(apiMock.POST.mock.calls).toEqual([
      ["/api/v1/auth/sign-in/social", { body: { provider: "google", ...pages } }],
      ["/api/v1/auth/codes", { body: { email, purpose: "reset-password" } }],
      ["/api/v1/auth/reset-password", { body: { email, code, password } }],
      ["/api/v1/auth/verify-email", { body: { email, code } }],
      ["/api/v1/auth/sign-in/code", { body: { email, code } }],
    ]);
  });
});

describe("the session", () => {
  beforeEach(() => {
    jest.resetAllMocks();
  });

  it("is null for a signed-out visitor", async () => {
    apiMock.GET.mockRejectedValue(new ApiError(401, "SESSION_REQUIRED", "Sign in first"));
    const { result } = setup(useSession);

    await waitFor(() => expect(result.current.isSuccess).toBe(true));
    expect(result.current.data).toBeNull();
  });

  it("is forgotten at sign-out, with everything loaded for that person", async () => {
    const { result, queryClient } = setup(useSignOut);
    queryClient.setQueryData(queryKeys.session(), { user: { name: "An" } });
    queryClient.setQueryData(queryKeys.profile.me(), { name: "An" });

    result.current();

    await waitFor(() => expect(mockPush).toHaveBeenCalledWith("/"));
    expect(apiMock.POST).toHaveBeenCalledWith("/api/v1/auth/sign-out");
    expect(queryClient.getQueryData(queryKeys.session())).toBeNull();
    expect(queryClient.getQueryData(queryKeys.profile.me())).toBeUndefined();
  });
});
