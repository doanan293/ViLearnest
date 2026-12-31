import { Lock, Mail } from "lucide-react";
import { useTranslations } from "next-intl";
import { Link } from "@/i18n/navigation";
import { forgotPasswordPage } from "@/lib/return-path";
import type { useSignInForm } from "../hooks/use-sign-in-form";
import { AuthField } from "./AuthField";
import { SubmitButton } from "./SubmitButton";

export function SignInForm({ form }: { form: ReturnType<typeof useSignInForm> }) {
  const t = useTranslations("auth.login");
  const { change, isPending, returnPath, submit, values } = form;

  return (
    <form onSubmit={submit} className="space-y-4">
      <AuthField
        id="signin-email"
        label={t("email")}
        icon={Mail}
        placeholder="name@example.com"
        type="email"
        autoCapitalize="none"
        autoComplete="email"
        autoCorrect="off"
        value={values.email}
        onValueChange={(email) => change({ email })}
        disabled={isPending}
      />
      <AuthField
        id="signin-password"
        label={t("password")}
        icon={Lock}
        hint={
          <Link
            href={forgotPasswordPage(returnPath)}
            className="text-sm text-primary hover:underline"
          >
            {t("forgotPassword")}
          </Link>
        }
        type="password"
        value={values.password}
        onValueChange={(password) => change({ password })}
        disabled={isPending}
      />
      <SubmitButton isPending={isPending} label={t("signIn")} pendingLabel={t("signingIn")} />
    </form>
  );
}
