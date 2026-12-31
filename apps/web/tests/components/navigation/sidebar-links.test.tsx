import { render, screen } from "@testing-library/react";
import type { ReactNode } from "react";
import { EmptyState } from "@/components/general/EmptyState";
import { SidebarProvider } from "@/components/ui/sidebar";
import { AdminSidebar } from "@/features/dashboard/components/AdminSidebar";
import { LearnerSidebar } from "@/features/learning";
import { EnglishTexts } from "../../support/intl";

jest.mock("@/features/auth", () => ({ NavUser: () => null }));
jest.mock("@/hooks/use-mobile", () => ({ useIsMobile: () => false }));
jest.mock("@/lib/api/browser");
jest.mock("@/i18n/navigation", () => ({
  Link: ({ children, href }: { children: ReactNode; href: string }) => (
    <a href={`/vi${href}`}>{children}</a>
  ),
  usePathname: () => "/dashboard",
}));

it.each([
  ["learners", <LearnerSidebar key="l" />],
  ["admins", <AdminSidebar key="a" />],
])("gives %s only links that lead somewhere", (_name, sidebar) => {
  render(
    <EnglishTexts>
      <SidebarProvider>{sidebar}</SidebarProvider>
    </EnglishTexts>,
  );

  for (const link of screen.getAllByRole("link")) {
    expect(link.getAttribute("href")).toMatch(/^\/vi\//);
  }
  expect(screen.getByRole("link", { name: "Settings" })).toHaveAttribute(
    "href",
    "/vi/dashboard/settings/profile",
  );
});

it("keeps the language on the button of an empty list", () => {
  render(<EmptyState title="Nothing" description="Yet" buttonText="Browse" href="/courses" />);
  expect(screen.getByRole("link", { name: "Browse" })).toHaveAttribute("href", "/vi/courses");
});
