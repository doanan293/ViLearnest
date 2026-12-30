import { useMutation } from "@tanstack/react-query";
import { useLocale } from "next-intl";
import { browserApi } from "@/lib/api/browser";
import { loadPage } from "@/lib/load-page";

/**
 * Signs out and loads the home page anew. The pages that this person visited stay in the tab, only
 * hidden, and must not come back for the next person.
 */
export function useSignOut() {
  const locale = useLocale();
  const signOut = useMutation({
    mutationFn: () => browserApi.POST("/api/v1/auth/sign-out"),
    onSuccess: () => loadPage(`/${locale}`),
  });
  return () => signOut.mutate();
}
