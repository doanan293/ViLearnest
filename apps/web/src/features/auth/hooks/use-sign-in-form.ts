import { ApiError } from "@vilearnest/api-client";
import { useTranslations } from "next-intl";
import { type FormEvent, useState } from "react";
import { toast } from "sonner";
import { useRouter } from "@/i18n/navigation";
import { verifyEmailPage } from "../lib/verify-email-page";
import { useSignInEmailMutation } from "./use-auth-command-mutations";
import { useReturnPath } from "./use-return-path";

const EMPTY = { email: "", password: "" };

/** What the visitor typed to sign in, and what happens when they send it. */
export function useSignInForm() {
  const router = useRouter();
  const returnPath = useReturnPath();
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
        router.replace(returnPath);
      },
      onError: (error) => {
        // Their first code is lost or too old. That page can send another one.
        if (error instanceof ApiError && error.code === "EMAIL_NOT_VERIFIED") {
          router.push(verifyEmailPage(values.email, returnPath));
        }
      },
    });
  }

  return {
    values,
    isPending: signIn.isPending,
    change: (change: Partial<typeof EMPTY>) => setValues((old) => ({ ...old, ...change })),
    submit,
    returnPath,
  };
}
