import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ApiError } from "@vilearnest/api-client";
import { toast } from "sonner";
import { EnrollmentButton } from "@/features/enrollments/components/EnrollmentButton";
import { queryKeys } from "@/lib/query-keys";
import { apiMock } from "../../support/api-mock";

jest.mock("next-intl", () => ({
  useLocale: () => "en",
  useTranslations: () => (key: string) => key,
}));

const mockPush = jest.fn();

jest.mock("@/i18n/navigation", () => ({
  useRouter: () => ({ push: mockPush }),
}));

jest.mock("sonner", () => ({
  toast: {
    error: jest.fn(),
    success: jest.fn(),
  },
}));

jest.mock("@/lib/api/browser");

function renderWithClient() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  const invalidateSpy = jest.spyOn(queryClient, "invalidateQueries");
  render(
    <QueryClientProvider client={queryClient}>
      <EnrollmentButton courseId="course-1" />
    </QueryClientProvider>,
  );
  return { invalidateSpy, queryClient };
}

describe("EnrollmentButton", () => {
  afterEach(() => {
    jest.clearAllMocks();
  });

  it("enrolls and invalidates enrollment/dashboard queries", async () => {
    apiMock.POST.mockResolvedValue({ status: "active" });
    const user = userEvent.setup();
    const { invalidateSpy, queryClient } = renderWithClient();

    await user.click(screen.getByRole("button", { name: "enrollNow" }));

    await waitFor(() =>
      expect(apiMock.POST).toHaveBeenCalledWith("/api/v1/enrollments", {
        body: { courseId: "course-1", locale: "en" },
      }),
    );
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: queryKeys.courses.enrollmentStatus("course-1"),
    });
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: queryKeys.dashboard.enrolledCourses(),
    });
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: queryKeys.dashboard.availableCourses(),
    });
    expect(queryClient.getQueryData(queryKeys.courses.enrollmentStatus("course-1"))).toBe(true);
    expect(toast.success).toHaveBeenCalledWith("enrolled");
  });

  it("remembers the course when the visitor has to sign in first", async () => {
    window.history.replaceState(null, "", "/en/courses/ai-fast");
    apiMock.POST.mockRejectedValue(new ApiError(401, "SESSION_REQUIRED", "Sign in first"));
    renderWithClient();

    await userEvent.click(screen.getByRole("button", { name: "enrollNow" }));

    await waitFor(() => expect(mockPush).toHaveBeenCalledWith("/login?next=%2Fcourses%2Fai-fast"));
  });
});
