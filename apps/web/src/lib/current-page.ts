/**
 * Which of the pages in a menu somebody is on: the closest one above the address. `/courses/rust`
 * belongs to `/courses`. The home page is above everything, so it only counts for itself.
 */
export function currentPage(pathname: string, pages: string[]): string | undefined {
  return pages
    .filter((page) => pathname === page || (page !== "/" && pathname.startsWith(`${page}/`)))
    .sort((a, b) => b.length - a.length)[0];
}
