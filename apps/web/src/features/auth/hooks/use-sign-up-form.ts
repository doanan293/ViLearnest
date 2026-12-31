import { useTranslations } from "next-intl";
import { type FormEvent, useState } from "react";
import { toast } from "sonner";
import { useRouter } from "@/i18n/navigation";
import { PASSWORD_LENGTH } from "../lib/schemas";
import { verifyEmailPage } from "../lib/verify-email-page";
import { useSignUpEmailMutation } from "./use-auth-command-mutations";
import { useReturnPath } from "./use-return-path";

const EMPTY = { name: "", email: "", password: "", confirmPassword: "" };

function findProblem({ confirmPassword, ...values }: typeof EMPTY) {
  if (!values.name || !values.email || !values.password || !confirmPassword) return "fillAllFields";
  if (values.password !== confirmPassword) return "passwordsDoNotMatch";
  return values.password.length < PASSWORD_LENGTH.min ? "passwordTooShort" : undefined;
}

/** What the visitor typed to create an account, and what happens when they send it. */
export function useSignUpForm() {
  const router = useRouter();
  const returnPath = useReturnPath();
  const tErrors = useTranslations("errors");
  const tToasts = useTranslations("toasts");
  const [values, setValues] = useState(EMPTY);
  const signUp = useSignUpEmailMutation();

  function submit(event: FormEvent) {
    event.preventDefault();
    const problem = findProblem(values);
    if (problem) {
      toast.error(tErrors(problem));
      return;
    }

    const { email, name, password } = values;
    signUp.mutate(
      { email, password, name },
      {
        onSuccess: (account) => {
          if (!account.isNew) {
            toast.error(tErrors("emailAlreadyExists"));
            return;
          }
          if (account.isCodeSent) toast.success(tToasts("accountCreated"));
          else toast.error(tErrors("codes.EMAIL_NOT_SENT"));
          router.push(verifyEmailPage(account.email, returnPath));
        },
      },
    );
  }

  return {
    values,
    isPending: signUp.isPending,
    change: (change: Partial<typeof EMPTY>) => setValues((old) => ({ ...old, ...change })),
    submit,
  };
}
