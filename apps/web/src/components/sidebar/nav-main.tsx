"use client";
import { type Icon, IconCirclePlusFilled } from "@tabler/icons-react";
import { useTranslations } from "next-intl";
import { Suspense } from "react";
import {
  SidebarGroup,
  SidebarGroupContent,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@/components/ui/sidebar";
import { Link, usePathname } from "@/i18n/navigation";
import { stripLocaleFromPathname } from "@/i18n/pathname";
import { cn } from "@/lib/utils";

interface NavMainProps {
  items: { title: string; url: string; icon?: Icon }[];
  /** Where the button above the links leads. Without it there is no button. */
  quickCreateUrl?: string | undefined;
}

export function NavMain({ items, quickCreateUrl }: NavMainProps) {
  const t = useTranslations("navigation");

  return (
    <SidebarGroup>
      <SidebarGroupContent className="flex flex-col gap-2">
        {quickCreateUrl && (
          <SidebarMenu>
            <SidebarMenuItem className="flex items-center gap-2">
              <SidebarMenuButton
                asChild
                tooltip={t("quickCreate")}
                className="bg-primary text-primary-foreground hover:bg-primary/90 hover:text-primary-foreground active:bg-primary/90 active:text-primary-foreground min-w-8 duration-200 ease-linear"
              >
                <Link href={quickCreateUrl}>
                  <IconCirclePlusFilled />
                  <span>{t("quickCreate")}</span>
                </Link>
              </SidebarMenuButton>
            </SidebarMenuItem>
          </SidebarMenu>
        )}
        <Suspense fallback={<NavLinks items={items} />}>
          <CurrentNavLinks items={items} />
        </Suspense>
      </SidebarGroupContent>
    </SidebarGroup>
  );
}

function CurrentNavLinks({ items }: Pick<NavMainProps, "items">) {
  return <NavLinks items={items} current={stripLocaleFromPathname(usePathname())} />;
}

function NavLinks({ current, items }: Pick<NavMainProps, "items"> & { current?: string }) {
  return (
    <SidebarMenu>
      {items.map((item) => (
        <SidebarMenuItem key={item.title}>
          <SidebarMenuButton tooltip={item.title} asChild>
            <Link
              href={item.url}
              className={cn(current === item.url && "bg-accent text-accent-foreground")}
            >
              {item.icon && <item.icon className={cn(current === item.url && "text-primary")} />}
              <span>{item.title}</span>
            </Link>
          </SidebarMenuButton>
        </SidebarMenuItem>
      ))}
    </SidebarMenu>
  );
}
