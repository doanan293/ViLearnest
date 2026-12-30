"use client";

import { Skeleton } from "@/components/ui/skeleton";
import { useProfileQuery } from "../hooks/use-profile-query";
import { ProfileForm } from "./ProfileForm";
import { SettingsSidebar } from "./SettingsSidebar";

export function ProfileSettingsClient() {
  const { data: profile } = useProfileQuery();

  return (
    <div className="flex flex-col gap-6 md:flex-row">
      <SettingsSidebar />
      <main className="min-w-0 flex-1 space-y-6">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Profile</h1>
          <p className="text-muted-foreground text-sm">Manage your personal information.</p>
        </div>
        {profile ? <ProfileForm profile={profile} /> : <ProfileSkeleton />}
      </main>
    </div>
  );
}

function ProfileSkeleton() {
  return (
    <div className="space-y-6">
      <div className="space-y-4">
        <Skeleton className="h-6 w-40" />
        <Skeleton className="h-20 w-20 rounded-lg" />
        <div className="grid gap-4 md:grid-cols-2">
          <Skeleton className="h-10 w-full" />
          <Skeleton className="h-10 w-full" />
          <Skeleton className="h-10 w-full" />
          <Skeleton className="h-10 w-full" />
        </div>
      </div>
      <Skeleton className="h-28 w-full" />
    </div>
  );
}
