import { useTranslations } from "next-intl";
import { type FormEvent, useState } from "react";
import { toast } from "sonner";
import { useRouter } from "@/i18n/navigation";
import { useSignInEmailMutation } from "./use-auth-command-mutations";

const EMPTY = { email: "", password: "" };

/** What the visitor typed to sign in, and what happens when they send it. */
export function useSignInForm() {
  const router = useRouter();
  const tErrors = useTranslations("errors");
  const tToasts = useTranslations("toasts");
  const [values, setValues] = useState(EMPTY);
  const signIn = useSignInEmailMutation();

  function submit(event: FormEvent) {
    event.preventDefault();
    if (!values.email || !values.password) {
      toast.error(tErrors("fillAllFields"));
      return;
    }
    signIn.mutate(values, {
      onSuccess: () => {
        toast.success(tToasts("signedIn"));
        router.replace("/");
      },
    });
  }

  return {
    values,
    isPending: signIn.isPending,
    change: (change: Partial<typeof EMPTY>) => setValues((old) => ({ ...old, ...change })),
    submit,
  };
}
