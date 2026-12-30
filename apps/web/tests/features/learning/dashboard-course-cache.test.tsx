import { readFileSync } from "node:fs";
import { join } from "node:path";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import type { ReactElement } from "react";
import { AvailableCoursesClientSection } from "@/features/learning/components/AvailableCoursesClientSection";
import { EnrolledCoursesClientSection } from "@/features/learning/components/EnrolledCoursesClientSection";
import {
  availableCoursesQueryOptions,
  enrolledCoursesQueryOptions,
} from "@/features/learning/hooks/use-dashboard-courses-query";
import { queryKeys } from "@/lib/query-keys";
import { queryStaleTimes } from "@/lib/query-stale-times";
import { createCourseSummary } from "../../support/courses";

jest.mock("next-intl", () => ({
  useLocale: () => "en",
  useTranslations: () => (key: string, values?: Record<string, number>) => {
    if (values) return `${key}:${Object.values(values).join("/")}`;
    return key;
  },
}));

jest.mock("next/image", () => ({
  __esModule: true,
  default: ({ alt }: { alt?: string }) => <span aria-label={alt} role="img" />,
}));

jest.mock("@/i18n/navigation", () => ({
  Link: ({ children, href, ...props }: { children: ReactElement | string; href: string }) => (
    <a href={href} {...props}>
      {children}
    </a>
  ),
}));

jest.mock("@/hooks/use-construct-url", () => ({
  useConstructUrl: (key: string) => `https://assets.test/${key}`,
}));

function createQueryClient() {
  return new QueryClient({
    defaultOptions: {
      queries: {
        retry: false,
        staleTime: Number.POSITIVE_INFINITY,
      },
    },
  });
}

function renderWithClient(ui: ReactElement, queryClient: QueryClient) {
  return render(<QueryClientProvider client={queryClient}>{ui}</QueryClientProvider>);
}

describe("dashboard course cache hooks", () => {
  it("defines enrolled and available dashboard query hooks", () => {
    const source = readFileSync(
      join(process.cwd(), "src", "features", "learning", "hooks", "use-dashboard-courses-query.ts"),
      "utf8",
    );

    expect(source).toContain("useEnrolledCoursesQuery");
    expect(source).toContain("queryKeys.dashboard.enrolledCourses(locale)");
    expect(source).toContain("useAvailableCoursesQuery");
    expect(source).toContain("queryKeys.dashboard.availableCourses(locale)");
  });

  it("assigns stale-time policies to dashboard course queries", () => {
    expect(enrolledCoursesQueryOptions("en").staleTime).toBe(queryStaleTimes.dashboard);
    expect(availableCoursesQueryOptions("en").staleTime).toBe(queryStaleTimes.catalog);
  });

  it("renders enrolled courses from hydrated cache without a loading-only state", () => {
    const queryClient = createQueryClient();
    queryClient.setQueryData(queryKeys.dashboard.enrolledCourses("en"), [
      {
        ...createCourseSummary({ title: "Hydrated Course" }),
        completedLessons: 1,
        totalLessons: 2,
      },
    ]);

    renderWithClient(<EnrolledCoursesClientSection />, queryClient);

    expect(screen.getByText("Hydrated Course")).toBeInTheDocument();
    expect(screen.getByText(/50%/)).toBeInTheDocument();
    expect(screen.queryByText("noCoursesPurchasedTitle")).not.toBeInTheDocument();
  });

  it("renders available courses from hydrated cache without a loading-only state", () => {
    const queryClient = createQueryClient();
    queryClient.setQueryData(queryKeys.dashboard.availableCourses("en"), [
      createCourseSummary({ title: "Available Hydrated Course" }),
    ]);

    renderWithClient(<AvailableCoursesClientSection />, queryClient);

    expect(screen.getByText("Available Hydrated Course")).toBeInTheDocument();
    expect(screen.queryByText("noCoursesAvailableTitle")).not.toBeInTheDocument();
  });
});
