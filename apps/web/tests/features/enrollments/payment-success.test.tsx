import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type React from "react";
import { StrictMode } from "react";
import { PaymentConfirmation } from "@/features/enrollments/components/PaymentConfirmation";
import { queryKeys } from "@/lib/query-keys";
import { apiMock } from "../../support/api-mock";

const refresh = jest.fn();
const mockConfetti = jest.fn();

jest.mock("next-intl", () => ({
  useLocale: () => "en",
  useTranslations: () => (key: string) => key,
}));

jest.mock("@/i18n/navigation", () => ({
  Link: ({
    children,
    href,
    className,
  }: {
    children: React.ReactNode;
    href: string;
    className?: string;
  }) => (
    <a href={href} className={className}>
      {children}
    </a>
  ),
  useRouter: () => ({ refresh }),
}));

jest.mock("@/hooks/use-confetti", () => ({
  useConfetti: () => ({ triggerConfetti: mockConfetti }),
}));

jest.mock("@/lib/api/browser");

function renderWithClient(ui: React.ReactElement) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  const invalidateSpy = jest.spyOn(queryClient, "invalidateQueries");
  render(<QueryClientProvider client={queryClient}>{ui}</QueryClientProvider>);
  return { invalidateSpy };
}

describe("PaymentConfirmation", () => {
  afterEach(() => {
    jest.clearAllMocks();
  });

  it("confirms checkout and invalidates dashboard enrollment data without refreshing", async () => {
    window.history.replaceState(null, "", "/?session_id=cs_123");
    apiMock.POST.mockResolvedValue(undefined);

    const { invalidateSpy } = renderWithClient(<PaymentConfirmation />);

    await waitFor(() =>
      expect(apiMock.POST).toHaveBeenCalledWith("/api/v1/enrollments/confirm", {
        body: { sessionId: "cs_123" },
      }),
    );
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: queryKeys.dashboard.enrolledCourses(),
    });
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: queryKeys.dashboard.availableCourses(),
    });
    expect(refresh).not.toHaveBeenCalled();
    expect(await screen.findByRole("link", { name: /backToDashboard/i })).toHaveAttribute(
      "href",
      "/dashboard",
    );
  });

  it("shows retry when confirmation fails", async () => {
    window.history.replaceState(null, "", "/?session_id=cs_123");
    apiMock.POST.mockRejectedValueOnce(new Error("network"));
    apiMock.POST.mockResolvedValueOnce(undefined);
    const user = userEvent.setup();

    renderWithClient(<PaymentConfirmation />);

    const retry = await screen.findByRole("button", { name: /retry/i });
    expect(screen.getByRole("heading")).toHaveTextContent("failedTitle");
    expect(mockConfetti).not.toHaveBeenCalled();
    await user.click(retry);

    expect(await screen.findByText("successTitle")).toBeInTheDocument();
    expect(apiMock.POST).toHaveBeenCalledTimes(2);
    expect(mockConfetti).toHaveBeenCalledTimes(1);
    expect(refresh).not.toHaveBeenCalled();
  });

  it("does not speak of success before the API has answered", async () => {
    window.history.replaceState(null, "", "/?session_id=cs_123");
    apiMock.POST.mockReturnValue(new Promise(() => undefined));

    renderWithClient(<PaymentConfirmation />);

    await waitFor(() => expect(apiMock.POST).toHaveBeenCalled());
    expect(screen.getByRole("heading")).toHaveTextContent("confirmingTitle");
    expect(mockConfetti).not.toHaveBeenCalled();
  });

  it("does not speak of success without a payment", async () => {
    window.history.replaceState(null, "", "/");

    renderWithClient(<PaymentConfirmation />);

    expect(await screen.findByText("failedTitle")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /retry/i })).toBeNull();
    expect(screen.getByRole("link", { name: /backToDashboard/i })).toBeInTheDocument();
    expect(apiMock.POST).not.toHaveBeenCalled();
  });

  it("shows the result in strict mode, which runs effects twice", async () => {
    window.history.replaceState(null, "", "/?session_id=cs_123");
    apiMock.POST.mockResolvedValue(undefined);

    renderWithClient(
      <StrictMode>
        <PaymentConfirmation />
      </StrictMode>,
    );

    expect(await screen.findByText("successTitle")).toBeInTheDocument();
    expect(apiMock.POST).toHaveBeenCalledTimes(1);
  });
});
