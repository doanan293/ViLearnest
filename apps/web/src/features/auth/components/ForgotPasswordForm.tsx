"use client";

import { Mail } from "lucide-react";
import { useTranslations } from "next-intl";
import { useState } from "react";
import { useForm } from "react-hook-form";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Form } from "@/components/ui/form";
import { useFormResolver } from "@/hooks/use-form-resolver";
import { Link } from "@/i18n/navigation";
import { loginPage } from "@/lib/return-path";
import { useRequestPasswordResetMutation } from "../hooks/use-auth-command-mutations";
import { useReturnPath } from "../hooks/use-return-path";
import { type ForgotPasswordRequestSchemaType, forgotPasswordRequestSchema } from "../lib/schemas";
import { IconInputField, PendingButton } from "./IconInputField";
import { ResetPasswordForm } from "./ResetPasswordForm";

/** First step: where to send the code. */
function RequestCodeForm({ onSent }: { onSent: (email: string) => void }) {
  const t = useTranslations("auth.forgotPassword");
  const tLogin = useTranslations("auth.login");
  const tToasts = useTranslations("toasts");
  const requestReset = useRequestPasswordResetMutation();
  const form = useForm<ForgotPasswordRequestSchemaType>({
    resolver: useFormResolver(forgotPasswordRequestSchema),
    defaultValues: { email: "" },
  });

  function onSubmit({ email }: ForgotPasswordRequestSchemaType) {
    requestReset.mutate(
      { email },
      {
        onSuccess: (sent) => {
          toast.success(tToasts("resetCodeSent"));
          onSent(sent.email);
        },
      },
    );
  }

  return (
    <Form {...form}>
      <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-4">
        <IconInputField
          control={form.control}
          name="email"
          label={tLogin("email")}
          icon={Mail}
          type="email"
          autoComplete="email"
          autoCapitalize="none"
          disabled={requestReset.isPending}
        />
        <PendingButton isPending={requestReset.isPending} label={t("submitRequest")} />
      </form>
    </Form>
  );
}

export function ForgotPasswordForm() {
  const t = useTranslations("auth.forgotPassword");
  const [email, setEmail] = useState<string>();
  const signInPage = loginPage(useReturnPath());

  return (
    <Card className="w-full max-w-md mx-auto shadow-xl border-border bg-card/60 backdrop-blur-md">
      <CardHeader className="space-y-1 text-center">
        <CardTitle className="text-2xl font-bold tracking-tight">{t("title")}</CardTitle>
        <CardDescription>{email ? t("resetDescription") : t("requestDescription")}</CardDescription>
      </CardHeader>
      <CardContent className="space-y-4">
        {email ? (
          <ResetPasswordForm email={email} signInPage={signInPage} />
        ) : (
          <RequestCodeForm onSent={setEmail} />
        )}
        <Button variant="link" className="w-full" asChild>
          <Link href={signInPage}>{t("backToSignIn")}</Link>
        </Button>
      </CardContent>
    </Card>
  );
}
