import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ApiError } from "@vilearnest/api-client";
import type { ReactNode } from "react";
import { ForgotPasswordForm } from "@/features/auth/components/ForgotPasswordForm";
import { LoginForm } from "@/features/auth/components/LoginForm";
import { VerifyRequestForm } from "@/features/auth/components/VerifyRequestForm";
import { apiMock } from "../../support/api-mock";
import { EnglishTexts } from "../../support/intl";

const mockPush = jest.fn();
const mockReplace = jest.fn();

jest.mock("@/i18n/navigation", () => ({
  Link: ({ children, href }: { children: ReactNode; href: string }) => (
    <a href={href}>{children}</a>
  ),
  useRouter: () => ({ push: mockPush, replace: mockReplace }),
}));
jest.mock("@/lib/api/browser");
jest.mock("sonner", () => ({ toast: { error: jest.fn(), success: jest.fn() } }));

const email = "an@example.com";
const next = "/courses/ai-fast";
const query = `next=${encodeURIComponent(next)}`;

function show(page: ReactNode, address: string) {
  window.history.replaceState(null, "", address);
  render(
    <QueryClientProvider client={new QueryClient()}>
      <EnglishTexts>{page}</EnglishTexts>
    </QueryClientProvider>,
  );
  return userEvent.setup();
}

async function signIn(user: ReturnType<typeof userEvent.setup>) {
  await user.type(screen.getByLabelText("Email"), email);
  await user.type(screen.getByLabelText("Password"), "password123");
  await user.click(screen.getByRole("button", { name: "Sign In" }));
}

describe("coming back after signing in", () => {
  beforeEach(() => {
    jest.resetAllMocks();
  });

  it("works with a password", async () => {
    const user = show(<LoginForm />, `/en/login?${query}`);
    await signIn(user);
    await waitFor(() => expect(mockReplace).toHaveBeenCalledWith(next));
  });

  it("works with an account that has to confirm its address first", async () => {
    apiMock.POST.mockRejectedValue(new ApiError(403, "EMAIL_NOT_VERIFIED", "Verify first"));
    const user = show(<LoginForm />, `/en/login?${query}`);
    await signIn(user);
    const page = { pathname: "/verify-request", query: { email, type: "signup", next } };
    await waitFor(() => expect(mockPush).toHaveBeenCalledWith(page));
  });

  it("works with an emailed code", async () => {
    const user = show(<VerifyRequestForm />, `/en/verify-request?email=${email}&${query}`);
    await user.type(screen.getByRole("textbox"), "123456");
    await user.click(screen.getByRole("button", { name: "Verify Email" }));
    await waitFor(() => expect(mockPush).toHaveBeenCalledWith(next));
  });

  it("works with Google", async () => {
    apiMock.POST.mockReturnValue(new Promise(() => undefined));
    const user = show(<LoginForm />, `/en/login?${query}`);
    await user.click(screen.getByRole("button", { name: /google/i }));
    expect(apiMock.POST).toHaveBeenCalledWith("/api/v1/auth/sign-in/social", {
      body: {
        provider: "google",
        returnTo: `http://localhost/en${next}`,
        errorReturnTo: `http://localhost/en/login?${query}`,
      },
    });
  });

  it("is not forgotten on the other tab or with a forgotten password", async () => {
    const user = show(<LoginForm />, `/en/login?${query}`);
    expect(screen.getByRole("link", { name: /forgot/i })).toHaveAttribute(
      "href",
      `/forgot-password?${query}`,
    );
    await user.click(screen.getByRole("tab", { name: "Sign Up" }));
    expect(mockReplace).toHaveBeenCalledWith(`/login?tab=signup&${query}`);
  });

  it("is not forgotten on the way back from a forgotten password", async () => {
    show(<ForgotPasswordForm />, `/en/forgot-password?${query}`);
    expect(await screen.findByRole("link")).toHaveAttribute("href", `/login?${query}`);
  });
});
