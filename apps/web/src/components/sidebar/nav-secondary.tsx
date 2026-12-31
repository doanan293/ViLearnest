"use client";

import type { Icon } from "@tabler/icons-react";
import { type ComponentPropsWithoutRef, Suspense } from "react";

import {
  SidebarGroup,
  SidebarGroupContent,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@/components/ui/sidebar";
import { Link, usePathname } from "@/i18n/navigation";
import { stripLocaleFromPathname } from "@/i18n/pathname";
import { currentPage } from "@/lib/current-page";

type Items = { title: string; url: string; icon: Icon }[];

interface NavSecondaryProps extends ComponentPropsWithoutRef<typeof SidebarGroup> {
  items: Items;
  /** All pages of the sidebar, so that only the closest one counts as the current one. */
  pages: string[];
}

function CurrentLinks({ items, pages }: Pick<NavSecondaryProps, "items" | "pages">) {
  const pathname = stripLocaleFromPathname(usePathname());
  return <Links items={items} current={currentPage(pathname, pages)} />;
}

function Links({ current, items }: { items: Items; current?: string | undefined }) {
  return (
    <SidebarMenu>
      {items.map((item) => (
        <SidebarMenuItem key={item.title}>
          <SidebarMenuButton isActive={current === item.url} asChild>
            <Link href={item.url} aria-current={current === item.url ? "page" : undefined}>
              <item.icon />
              <span>{item.title}</span>
            </Link>
          </SidebarMenuButton>
        </SidebarMenuItem>
      ))}
    </SidebarMenu>
  );
}

export function NavSecondary({ items, pages, ...props }: NavSecondaryProps) {
  return (
    <SidebarGroup {...props}>
      <SidebarGroupContent>
        <Suspense fallback={<Links items={items} />}>
          <CurrentLinks items={items} pages={pages} />
        </Suspense>
      </SidebarGroupContent>
    </SidebarGroup>
  );
}
