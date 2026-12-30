import type { Locale } from "@/i18n/pathname";

type Titles = { title: string; titleEn: string | null; titleVi: string | null };

/**
 * The title of an admin row, which carries both languages: the admin's language first, then the
 * other one.
 */
export function displayTitle({ title, titleEn, titleVi }: Titles, locale: Locale): string {
  const titles = locale === "en" ? [titleEn, titleVi] : [titleVi, titleEn];
  return titles.find(Boolean) ?? title;
}
