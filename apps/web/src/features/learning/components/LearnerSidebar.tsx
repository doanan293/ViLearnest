"use client";
import { IconDashboard } from "@tabler/icons-react";
import { useTranslations } from "next-intl";
import { AppSidebar } from "@/components/sidebar/app-sidebar";
import { NavUser } from "@/features/auth";

export function LearnerSidebar() {
  const t = useTranslations("navigation");
  const items = [{ title: t("dashboard"), url: "/dashboard", icon: IconDashboard }];

  return <AppSidebar variant="inset" items={items} user={<NavUser />} />;
}
