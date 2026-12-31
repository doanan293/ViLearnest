import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactNode } from "react";
import { Navbar } from "@/components/navigation/Navbar";
import { EnglishTexts } from "../../support/intl";

jest.mock("@/i18n/navigation", () => ({
  Link: ({ children, href, ...props }: { children: ReactNode; href: string }) => (
    <a href={href} {...props}>
      {children}
    </a>
  ),
  usePathname: () => "/vi/courses/rust",
  useRouter: () => ({ replace: jest.fn() }),
}));

/** Tailwind hides these below the width of a tablet. jsdom knows no style sheet. */
const isHiddenOnPhones = (element: HTMLElement) => element.closest(".hidden") !== null;

it("offers a phone the pages, the language and the account", async () => {
  render(<Navbar account={<a href="/login">Sign in</a>} />, { wrapper: EnglishTexts });

  expect(isHiddenOnPhones(screen.getByRole("link", { name: "Sign in" }))).toBe(false);
  expect(isHiddenOnPhones(screen.getByRole("button", { name: "Change language" }))).toBe(false);
  const menu = screen.getByRole("button", { name: "Open menu" });
  expect(isHiddenOnPhones(menu)).toBe(false);

  await userEvent.click(menu);

  const pages = screen.getAllByRole("menuitem").map((item) => item.getAttribute("href"));
  expect(pages).toEqual(["/", "/courses", "/dashboard"]);
});

it("shows which page is open", () => {
  render(<Navbar account={null} />, { wrapper: EnglishTexts });

  expect(screen.getByRole("link", { name: "Courses" })).toHaveAttribute("aria-current", "page");
  expect(screen.getByRole("link", { name: "Home" })).not.toHaveAttribute("aria-current");
});
