"use client";
import {
  IconChartBar,
  IconDashboard,
  IconFolder,
  IconListDetails,
  IconUsers,
} from "@tabler/icons-react";
import { useTranslations } from "next-intl";
import { AppSidebar } from "@/components/sidebar/app-sidebar";
import { NavUser } from "@/features/auth";

export function AdminSidebar() {
  const t = useTranslations("navigation");
  const items = [
    { title: t("dashboard"), url: "/admin", icon: IconDashboard },
    { title: t("courses"), url: "/admin/courses", icon: IconListDetails },
    { title: t("analytics"), url: "#", icon: IconChartBar },
    { title: t("projects"), url: "#", icon: IconFolder },
    { title: t("team"), url: "/admin/users", icon: IconUsers },
  ];

  return (
    <AppSidebar
      variant="inset"
      items={items}
      quickCreateUrl="/admin/courses/create"
      user={<NavUser />}
    />
  );
}
