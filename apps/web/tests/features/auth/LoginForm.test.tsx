import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useSearchParams } from "next/navigation";
import type React from "react";
import { Suspense } from "react";
import { toast } from "sonner";
import { LoginForm } from "@/features/auth/components/LoginForm";
import { apiMock } from "../../support/api-mock";

const mockPush = jest.fn();
const mockRefresh = jest.fn();
const mockReplace = jest.fn();

jest.mock("next-intl", () => ({
  useTranslations: () => Object.assign((key: string) => key, { has: () => true }),
  useLocale: () => "vi",
}));

jest.mock("next/navigation", () => ({
  useSearchParams: jest.fn(),
}));

jest.mock("@/i18n/navigation", () => ({
  Link: ({ children, href }: { children: React.ReactNode; href: string }) => (
    <a href={href}>{children}</a>
  ),
  useRouter: () => ({ push: mockPush, refresh: mockRefresh, replace: mockReplace }),
}));

jest.mock("@/lib/api/browser");
jest.mock("sonner", () => ({ toast: { error: jest.fn(), success: jest.fn() } }));

const mockUseSearchParams = useSearchParams as jest.Mock;

function renderLoginForm() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });

  render(
    <QueryClientProvider client={queryClient}>
      <Suspense>
        <LoginForm />
      </Suspense>
    </QueryClientProvider>,
  );
}

describe("LoginForm", () => {
  beforeEach(() => {
    jest.clearAllMocks();
  });

  it("defaults to signin tab when no query parameter is provided", () => {
    mockUseSearchParams.mockReturnValue(new URLSearchParams());

    renderLoginForm();

    const signInTrigger = screen.getByRole("tab", { name: "signIn" });
    const signUpTrigger = screen.getByRole("tab", { name: "signUp" });

    expect(signInTrigger).toHaveAttribute("data-state", "active");
    expect(signUpTrigger).toHaveAttribute("data-state", "inactive");
  });

  it("defaults to signup tab when tab=signup query parameter is provided", () => {
    mockUseSearchParams.mockReturnValue(new URLSearchParams("tab=signup"));

    renderLoginForm();

    const signInTrigger = screen.getByRole("tab", { name: "signIn" });
    const signUpTrigger = screen.getByRole("tab", { name: "signUp" });

    expect(signInTrigger).toHaveAttribute("data-state", "inactive");
    expect(signUpTrigger).toHaveAttribute("data-state", "active");
  });

  it("updates URL with router.replace when tab switches", async () => {
    mockUseSearchParams.mockReturnValue(new URLSearchParams());
    const user = userEvent.setup();

    renderLoginForm();

    const signUpTrigger = screen.getByRole("tab", { name: "signUp" });
    await user.click(signUpTrigger);

    expect(mockReplace).toHaveBeenCalledWith("/login?tab=signup");

    const signInTrigger = screen.getByRole("tab", { name: "signIn" });
    await user.click(signInTrigger);

    expect(mockReplace).toHaveBeenCalledWith("/login");
  });

  it("keeps what was typed when the visitor looks at the other tab", async () => {
    mockUseSearchParams.mockReturnValue(new URLSearchParams());
    const user = userEvent.setup();
    renderLoginForm();

    await user.type(screen.getByLabelText("email"), "an@example.com");
    await user.click(screen.getByRole("tab", { name: "signUp" }));
    await user.click(screen.getByRole("tab", { name: "signIn" }));

    expect(screen.getByLabelText("email")).toHaveValue("an@example.com");
  });

  it("replaces the route after successful email sign in without refreshing", async () => {
    mockUseSearchParams.mockReturnValue(new URLSearchParams());
    apiMock.POST.mockResolvedValue(undefined);
    const user = userEvent.setup();

    renderLoginForm();

    await user.type(screen.getByLabelText("email"), "an@example.com");
    await user.type(screen.getByLabelText("password"), "password123");
    await user.click(screen.getByRole("button", { name: "signIn" }));

    await waitFor(() => expect(mockReplace).toHaveBeenCalledWith("/"));
    expect(apiMock.POST).toHaveBeenCalledWith("/api/v1/auth/sign-in/password", {
      body: { email: "an@example.com", password: "password123" },
    });
    expect(mockPush).not.toHaveBeenCalledWith("/");
    expect(mockRefresh).not.toHaveBeenCalled();
  });

  it("shows why signing in with Google or GitHub failed", () => {
    mockUseSearchParams.mockReturnValue(new URLSearchParams("error=SOCIAL_SIGN_IN_FAILED"));

    renderLoginForm();

    expect(screen.getByRole("alert")).toHaveTextContent("codes.SOCIAL_SIGN_IN_FAILED");
  });

  it("keeps a visitor on the form when the address already has an account", async () => {
    mockUseSearchParams.mockReturnValue(new URLSearchParams("tab=signup"));
    apiMock.POST.mockResolvedValue({ exists: true });
    const user = userEvent.setup();
    renderLoginForm();

    await user.type(screen.getByLabelText("fullName"), "An");
    await user.type(screen.getByLabelText("email"), "an@example.com");
    await user.type(screen.getByLabelText("password"), "password123");
    await user.type(screen.getByLabelText("confirmPassword"), "password123");
    await user.click(screen.getByRole("button", { name: "createAccount" }));

    await waitFor(() => expect(toast.error).toHaveBeenCalledWith("emailAlreadyExists"));
    expect(mockPush).not.toHaveBeenCalled();
  });
});
