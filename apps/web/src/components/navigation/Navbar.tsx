"use client";
import { useTranslations } from "next-intl";
import type { ReactNode } from "react";
import { LanguageSwitcher } from "@/components/general/LanguageSwitcher";
import { Logo } from "@/components/Logo";
import { ThemeToggle } from "@/components/ui/theme-toggle";
import { Link } from "@/i18n/navigation";

/** `account` is what a visitor can do with their account. */
export function Navbar({ account }: { account: ReactNode }) {
  const t = useTranslations("navigation");
  const navigationItems = [
    { name: t("home"), href: "/" },
    { name: t("courses"), href: "/courses" },
    { name: t("dashboard"), href: "/dashboard" },
  ];

  return (
    <header className="sticky top-0 z-50 w-full border-b bg-background/95 backdrop-blur-[backdrop-filter]:bg-background/60">
      <div className="container flex min-h-16 items-center mx-auto px-4 md:px-6 lg:px-8">
        <Link href="/" className="flex items-center space-x-2 mr-4">
          <Logo className="size-9 text-foreground" />
          <span className="font-bold">ViLearnest</span>
        </Link>
        <nav className="hidden md:flex md:flex-1 md:items-center md:justify-between">
          <div className="flex items-center space-x-2">
            {navigationItems.map((item) => (
              <Link
                key={item.name}
                href={item.href}
                className="text-sm font-medium transition-colors hover:text-primary"
              >
                {item.name}
              </Link>
            ))}
          </div>
          <div className="flex min-w-48 items-center justify-end space-x-4">
            <LanguageSwitcher />
            <ThemeToggle />
            {account}
          </div>
        </nav>
      </div>
    </header>
  );
}
