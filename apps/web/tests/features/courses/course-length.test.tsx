import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { NextIntlClientProvider } from "next-intl";
import { PublicCourseCard } from "@/features/courses/components/PublicCourseCard";
import en from "@/messages/en.json";
import vi from "@/messages/vi.json";
import { createCourseSummary } from "../../support/courses";

jest.mock("@/lib/api/browser");
jest.mock("@/i18n/navigation", () => ({ Link: "a" }));

it.each([
  ["en", 1, "1 hour"],
  ["en", 30, "30 hours"],
  ["vi", 30, "30 giờ"],
] as const)("a course card in %s says how long %i hours are", (locale, duration, text) => {
  render(
    <QueryClientProvider client={new QueryClient()}>
      <NextIntlClientProvider locale={locale} messages={{ en, vi }[locale]} timeZone="UTC">
        <PublicCourseCard data={createCourseSummary({ duration })} />
      </NextIntlClientProvider>
    </QueryClientProvider>,
  );

  expect(screen.getByText(text)).toBeInTheDocument();
});
