import { QueryClient } from "@tanstack/react-query";
import { getTranslations } from "next-intl/server";
import { AdminUsersClientSection, adminUsersQueryOptions } from "@/features/users";
import { adminGetUsers } from "@/features/users/server";
import { hydrateQueryClient, prefetch, QueryHydrationBoundary } from "@/lib/query-hydration";

export default async function AdminUsersPage() {
  const t = await getTranslations("users");
  const queryClient = await hydrateQueryClient(new QueryClient(), [
    prefetch(adminUsersQueryOptions(adminGetUsers)),
  ]);

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">{t("title")}</h1>
        <p className="text-muted-foreground text-sm">{t("description")}</p>
      </div>
      <QueryHydrationBoundary queryClient={queryClient}>
        <AdminUsersClientSection />
      </QueryHydrationBoundary>
    </div>
  );
}
