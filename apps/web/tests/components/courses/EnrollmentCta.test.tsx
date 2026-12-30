import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ApiError } from "@vilearnest/api-client";
import { EnrollmentCta } from "@/app/[locale]/(public)/courses/[slug]/_components/EnrollmentCta";
import { apiMock } from "../../support/api-mock";

jest.mock("next-intl", () => ({
  useLocale: () => "en",
  useTranslations: () => (key: string) => key,
}));

const mockPush = jest.fn();

jest.mock("@/i18n/navigation", () => ({
  useRouter: () => ({ push: mockPush }),
  Link: ({
    children,
    className,
    href,
  }: {
    children: React.ReactNode;
    className?: string;
    href: string;
  }) => (
    <a className={className} href={href}>
      {children}
    </a>
  ),
}));

jest.mock("@/lib/api/browser");

function renderWithClient() {
  const queryClient = new QueryClient({
    defaultOptions: {
      queries: { retry: false },
      mutations: { retry: false },
    },
  });

  render(
    <QueryClientProvider client={queryClient}>
      <EnrollmentCta courseId="course-1" />
    </QueryClientProvider>,
  );

  return queryClient;
}

describe("EnrollmentCta", () => {
  afterEach(() => {
    jest.clearAllMocks();
  });

  it("renders the dashboard link when the user is enrolled", async () => {
    apiMock.GET.mockResolvedValue({ enrolled: true });

    renderWithClient();

    const link = await screen.findByRole("link", { name: "watchCourse" });
    expect(link).toHaveAttribute("href", "/dashboard");
  });

  it("renders the enrollment button when the user is not enrolled", async () => {
    apiMock.GET.mockResolvedValue({ enrolled: false });

    renderWithClient();

    expect(await screen.findByRole("button", { name: "enrollNow" })).toBeInTheDocument();
  });

  it("shows the enroll button right away for signed-out visitors", async () => {
    apiMock.GET.mockRejectedValue(new ApiError(401, "SESSION_REQUIRED", "Sign in first"));
    apiMock.POST.mockRejectedValue(new ApiError(401, "SESSION_REQUIRED", "Sign in first"));
    const user = userEvent.setup();

    renderWithClient();

    await user.click(await screen.findByRole("button", { name: "enrollNow" }));

    expect(apiMock.GET).toHaveBeenCalledTimes(1);
    await waitFor(() => expect(mockPush).toHaveBeenCalledWith("/login"));
  });

  it("allows retrying when enrollment status fails", async () => {
    apiMock.GET.mockRejectedValueOnce(new Error("network")).mockResolvedValueOnce({
      enrolled: true,
    });
    const user = userEvent.setup();

    renderWithClient();

    const retry = await screen.findByRole("button", { name: "enrollNow" });
    await user.click(retry);

    await waitFor(() => expect(apiMock.GET).toHaveBeenCalledTimes(2));
    expect(await screen.findByRole("link", { name: "watchCourse" })).toBeInTheDocument();
  });
});
