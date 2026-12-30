import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useSearchParams } from "next/navigation";
import type React from "react";
import { PaymentConfirmation } from "@/features/enrollments/components/PaymentConfirmation";
import { queryKeys } from "@/lib/query-keys";
import { apiMock } from "../../support/api-mock";

const refresh = jest.fn();

jest.mock("next/navigation", () => ({
  useSearchParams: jest.fn(),
}));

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
  useConfetti: () => ({ triggerConfetti: jest.fn() }),
}));

jest.mock("@/lib/api/browser");

const mockUseSearchParams = useSearchParams as jest.Mock;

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
    mockUseSearchParams.mockReturnValue(new URLSearchParams("session_id=cs_123"));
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
    mockUseSearchParams.mockReturnValue(new URLSearchParams("session_id=cs_123"));
    apiMock.POST.mockRejectedValueOnce(new Error("network"));
    apiMock.POST.mockResolvedValueOnce(undefined);
    const user = userEvent.setup();

    renderWithClient(<PaymentConfirmation />);

    const retry = await screen.findByRole("button", { name: /retry/i });
    await user.click(retry);

    await waitFor(() => expect(apiMock.POST).toHaveBeenCalledTimes(2));
    expect(refresh).not.toHaveBeenCalled();
  });
});
