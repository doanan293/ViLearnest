"use client";
import { useTranslations } from "next-intl";
import { type ReactNode, Suspense } from "react";
import { LanguageSwitcher } from "@/components/general/LanguageSwitcher";
import { Logo } from "@/components/Logo";
import { ThemeToggle } from "@/components/ui/theme-toggle";
import { Link, usePathname } from "@/i18n/navigation";
import { stripLocaleFromPathname } from "@/i18n/pathname";
import { currentPage } from "@/lib/current-page";
import { cn } from "@/lib/utils";
import { PagesMenu } from "./PagesMenu";

type Page = { name: string; href: string };

function CurrentPageLinks({ pages }: { pages: Page[] }) {
  const pathname = stripLocaleFromPathname(usePathname());
  return (
    <PageLinks
      pages={pages}
      current={currentPage(
        pathname,
        pages.map(({ href }) => href),
      )}
    />
  );
}

function PageLinks({ current, pages }: { pages: Page[]; current?: string | undefined }) {
  return pages.map(({ href, name }) => (
    <Link
      key={href}
      href={href}
      aria-current={href === current ? "page" : undefined}
      className={cn(
        "relative inline-flex h-9 items-center rounded-md px-3 text-sm font-medium transition-colors hover:bg-accent hover:text-foreground",
        href === current
          ? "text-foreground after:absolute after:inset-x-3 after:bottom-0.5 after:h-0.5 after:rounded-full after:bg-primary"
          : "text-muted-foreground",
      )}
    >
      {name}
    </Link>
  ));
}

/** `account` is what a visitor can do with their account. */
export function Navbar({ account }: { account: ReactNode }) {
  const t = useTranslations("navigation");
  const navigationItems = [
    { name: t("home"), href: "/" },
    { name: t("courses"), href: "/courses" },
    { name: t("dashboard"), href: "/dashboard" },
  ];

  return (
    <header className="sticky top-0 z-50 w-full border-b bg-background/95 backdrop-blur supports-[backdrop-filter]:bg-background/80">
      <div className="container flex min-h-16 items-center mx-auto px-4 md:px-6 lg:px-8">
        <PagesMenu pages={navigationItems} />
        <Link href="/" className="flex items-center space-x-2 mr-4">
          <Logo className="size-9 text-foreground" />
          <span className="hidden font-bold sm:inline">ViLearnest</span>
        </Link>
        <nav className="hidden items-center gap-1 md:flex">
          <Suspense fallback={<PageLinks pages={navigationItems} />}>
            <CurrentPageLinks pages={navigationItems} />
          </Suspense>
        </nav>
        <div className="ml-auto flex items-center justify-end space-x-2 md:min-w-48 md:space-x-4">
          <LanguageSwitcher />
          <ThemeToggle />
          {account}
        </div>
      </div>
    </header>
  );
}
