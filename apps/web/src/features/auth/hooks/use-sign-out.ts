import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useTranslations } from "next-intl";
import { toast } from "sonner";
import { useRouter } from "@/i18n/navigation";
import { browserApi } from "@/lib/api/browser";
import { queryKeys } from "@/lib/query-keys";

/** Signs out, forgets everything that was loaded for this person, and goes to the home page. */
export function useSignOut() {
  const router = useRouter();
  const queryClient = useQueryClient();
  const t = useTranslations("toasts");
  const signOut = useMutation({
    mutationFn: () => browserApi.POST("/api/v1/auth/sign-out"),
    onSuccess: () => {
      const session = queryKeys.session();
      queryClient.setQueryData(session, null);
      queryClient.removeQueries({ predicate: ({ queryKey }) => queryKey[0] !== session[0] });
      router.push("/");
      toast.success(t("signedOut"));
    },
  });
  return () => signOut.mutate();
}
