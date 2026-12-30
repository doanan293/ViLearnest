"use client";

import { useAdminProfileQuery } from "../hooks/use-profile-query";
import { ProfileForm } from "./ProfileForm";

export function AdminProfileSettingsClient({ userId }: { userId: string }) {
  const { data: profile } = useAdminProfileQuery(userId);

  if (!profile) {
    return null;
  }

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">Edit user profile</h1>
        <p className="text-muted-foreground text-sm">
          Editing {profile.name} ({profile.email})
        </p>
      </div>
      <ProfileForm profile={profile} userId={userId} />
    </div>
  );
}
