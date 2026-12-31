import { currentPage } from "@/lib/current-page";

const PUBLIC = ["/", "/courses", "/dashboard"];
const ADMIN = ["/admin", "/admin/courses", "/admin/users"];

it.each([
  ["/", PUBLIC, "/"],
  ["/courses", PUBLIC, "/courses"],
  ["/courses/rust", PUBLIC, "/courses"],
  ["/coursework", PUBLIC, undefined],
  ["/payment/success", PUBLIC, undefined],
  ["/admin", ADMIN, "/admin"],
  ["/admin/courses/1/edit", ADMIN, "/admin/courses"],
  [
    "/dashboard/settings/profile",
    ["/dashboard", "/dashboard/settings/profile"],
    "/dashboard/settings/profile",
  ],
])("%s belongs to a page of the menu", (pathname, pages, expected) => {
  expect(currentPage(pathname, pages)).toBe(expected);
});
