"use client";

import { useTranslations } from "next-intl";
import { useAdminProfileQuery } from "../hooks/use-profile-query";
import { ProfileForm } from "./ProfileForm";

export function AdminProfileSettingsClient({ userId }: { userId: string }) {
  const t = useTranslations("users");
  const { data: profile } = useAdminProfileQuery(userId);

  if (!profile) {
    return null;
  }

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">{t("editTitle")}</h1>
        <p className="text-muted-foreground text-sm">
          {t("editing", { name: profile.name, email: profile.email })}
        </p>
      </div>
      <ProfileForm profile={profile} userId={userId} />
    </div>
  );
}
