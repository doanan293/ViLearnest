import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ApiError } from "@vilearnest/api-client";
import { RouteErrorState } from "@/components/routes/RouteErrorState";

jest.mock("@/i18n/navigation", () => ({
  Link: ({ children, href }: { children: string; href: string }) => <a href={href}>{children}</a>,
}));

jest.mock("next-intl", () => ({
  useLocale: () => "en",
  useTranslations: () => Object.assign((key: string) => key, { has: () => true }),
}));

describe("RouteErrorState", () => {
  it("renders a retry action that calls retry", async () => {
    const retry = jest.fn();

    render(<RouteErrorState error={new Error("Broken route")} retry={retry} />);

    expect(screen.getByText("routeErrorTitle")).toBeInTheDocument();
    expect(screen.getByText("unexpected")).toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: "tryAgain" }));

    expect(retry).toHaveBeenCalledTimes(1);
  });

  it("sends a visitor whose session ended to the sign-in page", () => {
    const error = new ApiError(401, "SESSION_REQUIRED", "Sign in first");

    render(<RouteErrorState error={error} retry={jest.fn()} />);

    expect(screen.getByText("codes.SESSION_REQUIRED")).toBeInTheDocument();
    expect(screen.getByRole("link", { name: "signIn" })).toHaveAttribute("href", "/login");
  });
});
