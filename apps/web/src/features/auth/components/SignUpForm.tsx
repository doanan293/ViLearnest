import { Lock, Mail, User } from "lucide-react";
import { useTranslations } from "next-intl";
import type { useSignUpForm } from "../hooks/use-sign-up-form";
import { AuthField } from "./AuthField";
import { SubmitButton } from "./SubmitButton";

export function SignUpForm({ form }: { form: ReturnType<typeof useSignUpForm> }) {
  const t = useTranslations("auth.login");
  const { change, isPending, submit, values } = form;

  return (
    <form onSubmit={submit} className="space-y-4">
      <AuthField
        id="signup-name"
        label={t("fullName")}
        icon={User}
        placeholder={t("fullNamePlaceholder")}
        type="text"
        value={values.name}
        onValueChange={(name) => change({ name })}
        disabled={isPending}
      />
      <AuthField
        id="signup-email"
        label={t("email")}
        icon={Mail}
        placeholder="name@example.com"
        type="email"
        autoCapitalize="none"
        autoComplete="email"
        value={values.email}
        onValueChange={(email) => change({ email })}
        disabled={isPending}
      />
      <AuthField
        id="signup-password"
        label={t("password")}
        icon={Lock}
        type="password"
        placeholder="••••••••"
        value={values.password}
        onValueChange={(password) => change({ password })}
        disabled={isPending}
      />
      <AuthField
        id="signup-confirm-password"
        label={t("confirmPassword")}
        icon={Lock}
        type="password"
        placeholder="••••••••"
        value={values.confirmPassword}
        onValueChange={(confirmPassword) => change({ confirmPassword })}
        disabled={isPending}
      />
      <SubmitButton
        isPending={isPending}
        label={t("createAccount")}
        pendingLabel={t("registering")}
      />
    </form>
  );
}
