"use client";
import { Loader2 } from "lucide-react";
import { useTranslations } from "next-intl";
import { useState } from "react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { InputOTP, InputOTPGroup, InputOTPSlot } from "@/components/ui/input-otp";
import { useRouter } from "@/i18n/navigation";
import { useSignInCodeMutation, useVerifyEmailMutation } from "../hooks/use-auth-command-mutations";

export function VerifyRequestForm() {
  const router = useRouter();
  const t = useTranslations("auth.verifyRequest");
  const tCommon = useTranslations("common");
  const tToasts = useTranslations("toasts");
  const [otp, setOtp] = useState("");
  const verifyEmail = useVerifyEmailMutation();
  const signInWithCode = useSignInCodeMutation();
  const emailPending = verifyEmail.isPending || signInWithCode.isPending;
  const isOtpCompleted = otp.length === 6;

  function verifyOtp() {
    // Read on click, so that the form is part of the page that was prepared ahead.
    const address = new URLSearchParams(window.location.search);
    const email = address.get("email") ?? "";
    if (address.get("type") === "signup") {
      verifyEmail.mutate(
        { email, code: otp },
        {
          onSuccess: () => {
            toast.success(tToasts("emailVerifiedSignIn"));
            router.push("/login");
          },
        },
      );
      return;
    }

    signInWithCode.mutate(
      { email, code: otp },
      {
        onSuccess: () => {
          toast.success(tToasts("emailVerified"));
          router.push("/");
        },
      },
    );
  }
  return (
    <Card className="w-full mx-auto">
      <CardHeader className="text-center">
        <CardTitle className="text-xl">{t("title")}</CardTitle>
        <CardDescription>{t("description")}</CardDescription>
      </CardHeader>
      <CardContent className="space-y-6">
        <div className="flex flex-col items-center space-y-2">
          <InputOTP value={otp} onChange={(value) => setOtp(value)} maxLength={6} className="gap-2">
            <InputOTPGroup>
              <InputOTPSlot index={0} />
              <InputOTPSlot index={1} />
              <InputOTPSlot index={2} />
            </InputOTPGroup>
            <InputOTPGroup>
              <InputOTPSlot index={3} />
              <InputOTPSlot index={4} />
              <InputOTPSlot index={5} />
            </InputOTPGroup>
          </InputOTP>
          <p className="text-sm text-muted-foreground">{t("hint")}</p>
        </div>

        <Button onClick={verifyOtp} disabled={emailPending || !isOtpCompleted} className="w-full">
          {emailPending ? (
            <>
              <Loader2 className="size-4 animate-spin" />
              <span>{tCommon("loading")}</span>
            </>
          ) : (
            t("submit")
          )}
        </Button>
      </CardContent>
    </Card>
  );
}
