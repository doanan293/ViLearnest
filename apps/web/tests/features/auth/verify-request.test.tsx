import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ApiError } from "@vilearnest/api-client";
import type { ReactNode } from "react";
import { toast } from "sonner";
import { LoginForm } from "@/features/auth/components/LoginForm";
import { VerifyRequestForm } from "@/features/auth/components/VerifyRequestForm";
import { apiMock } from "../../support/api-mock";
import { EnglishTexts } from "../../support/intl";

const mockPush = jest.fn();

jest.mock("@/i18n/navigation", () => ({
  Link: ({ children, href }: { children: ReactNode; href: string }) => (
    <a href={href}>{children}</a>
  ),
  useRouter: () => ({ push: mockPush, replace: jest.fn() }),
}));
jest.mock("@/lib/api/browser");
jest.mock("sonner", () => ({ toast: { error: jest.fn(), success: jest.fn() } }));

const email = "an@example.com";
const password = "password123";
const verifyPage = { pathname: "/verify-request", query: { email, type: "signup" } };

function show(page: ReactNode, address: string) {
  window.history.replaceState(null, "", address);
  render(
    <QueryClientProvider client={new QueryClient()}>
      <EnglishTexts>{page}</EnglishTexts>
    </QueryClientProvider>,
  );
  return userEvent.setup();
}

describe("a code that did not arrive", () => {
  beforeEach(() => {
    jest.resetAllMocks();
  });

  it.each([
    ["signup", "verify-email"],
    ["", "sign-in"],
  ])("is sent again on request (type %p)", async (type, purpose) => {
    const user = show(<VerifyRequestForm />, `/?email=${email}&type=${type}`);

    await user.click(await screen.findByRole("button", { name: "Send a new code" }));

    expect(apiMock.POST).toHaveBeenCalledWith("/api/v1/auth/codes", { body: { email, purpose } });
    await waitFor(() => expect(toast.success).toHaveBeenCalled());
  });

  it("does not stop a new account, which can ask for another one", async () => {
    apiMock.POST.mockImplementation(async (path: string) => {
      if (path.endsWith("/codes")) throw new ApiError(503, "EMAIL_NOT_SENT", "No mail");
      return { exists: false };
    });
    const user = show(<LoginForm />, "/?tab=signup");

    await user.type(screen.getByLabelText("Full Name"), "An");
    await user.type(screen.getByLabelText("Email"), email);
    await user.type(screen.getByLabelText("Password"), password);
    await user.type(screen.getByLabelText("Confirm Password"), password);
    await user.click(screen.getByRole("button", { name: "Create Account" }));

    await waitFor(() => expect(mockPush).toHaveBeenCalledWith(verifyPage));
    expect(toast.error).toHaveBeenCalledWith("We could not send the email. Try again in a moment.");
    expect(toast.success).not.toHaveBeenCalled();
  });

  it("can be asked for by somebody who comes back later to sign in", async () => {
    apiMock.POST.mockRejectedValue(new ApiError(403, "EMAIL_NOT_VERIFIED", "Verify first"));
    const user = show(<LoginForm />, "/");

    await user.type(screen.getByLabelText("Email"), email);
    await user.type(screen.getByLabelText("Password"), password);
    await user.click(screen.getByRole("button", { name: "Sign In" }));

    await waitFor(() => expect(mockPush).toHaveBeenCalledWith(verifyPage));
  });
});

describe("signing in with Google or GitHub", () => {
  it("shows the wait only on the button that was pressed", async () => {
    jest.resetAllMocks();
    apiMock.POST.mockReturnValue(new Promise(() => undefined));
    const user = show(<LoginForm />, "/en/login");
    const google = screen.getByRole("button", { name: /google/i });
    const github = screen.getByRole("button", { name: /github/i });

    await user.click(google);

    await waitFor(() => expect(google.querySelector(".animate-spin")).not.toBeNull());
    expect(github.querySelector(".animate-spin")).toBeNull();
    expect(github).toBeDisabled();
  });
});

describe("confirming a new account", () => {
  it("does not send the spent code again when only signing in failed", async () => {
    jest.resetAllMocks();
    let isOnline = false;
    apiMock.POST.mockImplementation(async (path: string) => {
      if (path.endsWith("/sign-in/password") && !isOnline) throw new Error("offline");
    });
    const user = show(<VerifyRequestForm />, `/?email=${email}&type=signup`);
    await user.type(await screen.findByLabelText("The password you signed up with"), password);
    await user.type(screen.getByRole("textbox"), "123456");

    await user.click(screen.getByRole("button", { name: "Verify Email" }));
    await waitFor(() => expect(apiMock.POST).toHaveBeenCalledTimes(2));
    isOnline = true;
    await user.click(await screen.findByRole("button", { name: "Verify Email" }));

    await waitFor(() => expect(mockPush).toHaveBeenCalledWith("/"));
    expect(apiMock.POST.mock.calls.map(([path]) => path)).toEqual([
      "/api/v1/auth/verify-email",
      "/api/v1/auth/sign-in/password",
      "/api/v1/auth/sign-in/password",
    ]);
  });
});
