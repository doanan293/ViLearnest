import { render, screen } from "@testing-library/react";
import type { CourseDetail } from "@vilearnest/api-client";
import { CourseOffer, CourseOutline } from "@/features/courses";

jest.mock("next-intl", () => ({
  useTranslations: () => (key: string) => key,
  useLocale: () => "en",
}));
jest.mock("@/i18n/navigation", () => ({ Link: "a" }));

const course = {
  title: "AI",
  price: 1250,
  duration: 7,
  level: "Beginner",
  category: "Development",
  chapters: [
    {
      id: "c1",
      title: "Start",
      lessons: [
        { id: "l1", title: "Hello" },
        { id: "l2", title: "Setup" },
      ],
    },
    { id: "c2", title: "More", lessons: [{ id: "l3", title: "Deep" }] },
  ],
} as CourseDetail;

it("offers a course with its price in dollars and its number of lessons", () => {
  render(<CourseOffer course={course}>enroll here</CourseOffer>);

  expect(screen.getByText("$1,250.00")).toBeInTheDocument();
  expect(screen.getByText("3 lessons")).toBeInTheDocument();
  expect(screen.getByText("enroll here")).toBeInTheDocument();
});

it("shows only the lessons of the first chapter at first", () => {
  render(<CourseOutline course={course} />);

  expect(screen.getByText("More")).toBeInTheDocument();
  expect(screen.getByText("Hello")).toBeInTheDocument();
  expect(screen.queryByText("Deep")).not.toBeInTheDocument();
});

it("calls a course without a price free", () => {
  render(<CourseOffer course={{ ...course, price: 0 }}>enroll here</CourseOffer>);
  expect(screen.getByText("free")).toBeInTheDocument();
  expect(screen.queryByText("$0.00")).toBeNull();
  expect(screen.queryByText("moneyBackGuarantee")).toBeNull();
});
