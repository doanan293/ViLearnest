import { UserRound } from "lucide-react";
import { useTranslations } from "next-intl";
import { Link } from "@/i18n/navigation";

export function SettingsSidebar() {
  const t = useTranslations("profile");

  return (
    <nav aria-label={t("settingsNavigation")} className="w-full shrink-0 md:w-56">
      <Link
        href="/dashboard/settings/profile"
        className="flex items-center gap-2 rounded-md bg-accent px-3 py-2 text-sm font-medium text-accent-foreground"
      >
        <UserRound className="size-4" />
        {t("title")}
      </Link>
    </nav>
  );
}
