"use client";
import { type Icon, IconHelp, IconSearch, IconSettings } from "@tabler/icons-react";
import { useTranslations } from "next-intl";
import type { ComponentProps, ReactNode } from "react";
import { Logo } from "@/components/Logo";
import { NavMain } from "@/components/sidebar/nav-main";
import { NavSecondary } from "@/components/sidebar/nav-secondary";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@/components/ui/sidebar";
import { Link } from "@/i18n/navigation";

interface AppSidebarProps extends ComponentProps<typeof Sidebar> {
  items: { title: string; url: string; icon: Icon }[];
  quickCreateUrl?: string;
  /** Who is signed in, at the bottom. */
  user: ReactNode;
}

export function AppSidebar({ items, quickCreateUrl, user, ...props }: AppSidebarProps) {
  const t = useTranslations("navigation");
  const tCommon = useTranslations("common");
  const secondaryItems = [
    { title: t("settings"), url: "#", icon: IconSettings },
    { title: t("getHelp"), url: "#", icon: IconHelp },
    { title: t("search"), url: "#", icon: IconSearch },
  ];

  return (
    <Sidebar collapsible="offcanvas" {...props}>
      <SidebarHeader>
        <SidebarMenu>
          <SidebarMenuItem>
            <SidebarMenuButton asChild className="data-[slot=sidebar-menu-button]:!p-1.5">
              <Link href="/">
                <Logo className="size-5 text-sidebar-foreground" />
                <span className="text-base font-semibold">{tCommon("appName")}</span>
              </Link>
            </SidebarMenuButton>
          </SidebarMenuItem>
        </SidebarMenu>
      </SidebarHeader>
      <SidebarContent>
        <NavMain items={items} quickCreateUrl={quickCreateUrl} />
        <NavSecondary items={secondaryItems} className="mt-auto" />
      </SidebarContent>
      <SidebarFooter>{user}</SidebarFooter>
    </Sidebar>
  );
}
