"use client";
import { Loader2, Lock } from "lucide-react";
import { useTranslations } from "next-intl";
import { type FormEvent, useEffect, useState } from "react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { InputOTP, InputOTPGroup, InputOTPSlot } from "@/components/ui/input-otp";
import { useRouter } from "@/i18n/navigation";
import { useSignInCodeMutation, useVerifyEmailMutation } from "../hooks/use-auth-command-mutations";
import { useReturnPath } from "../hooks/use-return-path";
import { AuthField } from "./AuthField";
import { ResendCode } from "./ResendCode";

const CODE_LENGTH = 6;

/** The address of the page holds who confirms what. It is read after the first paint. */
function useVerifyRequest() {
  const [request, setRequest] = useState({ email: "", isSignUp: false });

  useEffect(() => {
    const address = new URLSearchParams(window.location.search);
    setRequest({
      email: address.get("email") ?? "",
      isSignUp: address.get("type") === "signup",
    });
  }, []);

  return request;
}

export function VerifyRequestForm() {
  const router = useRouter();
  const t = useTranslations("auth.verifyRequest");
  const tToasts = useTranslations("toasts");
  const [otp, setOtp] = useState("");
  const [password, setPassword] = useState("");
  const returnPath = useReturnPath();
  const { email, isSignUp } = useVerifyRequest();
  const verifyEmail = useVerifyEmailMutation();
  const signInWithCode = useSignInCodeMutation();
  const isPending = verifyEmail.isPending || signInWithCode.isPending;
  const isComplete = otp.length === CODE_LENGTH && (!isSignUp || password !== "");

  function submit(event: FormEvent) {
    event.preventDefault();
    const onSuccess = () => {
      toast.success(tToasts("emailVerified"));
      router.push(returnPath);
    };
    if (isSignUp) verifyEmail.mutate({ email, code: otp, password }, { onSuccess });
    else signInWithCode.mutate({ email, code: otp }, { onSuccess });
  }

  return (
    <Card className="w-full mx-auto">
      <CardHeader className="text-center">
        <CardTitle className="text-xl">{t("title")}</CardTitle>
        <CardDescription>{t("description")}</CardDescription>
      </CardHeader>
      <CardContent>
        <form onSubmit={submit} className="space-y-6">
          <div className="flex flex-col items-center space-y-2">
            <InputOTP value={otp} onChange={setOtp} maxLength={CODE_LENGTH} className="gap-2">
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
          {isSignUp && (
            <AuthField
              id="verify-password"
              label={t("password")}
              icon={Lock}
              type="password"
              autoComplete="current-password"
              value={password}
              onValueChange={setPassword}
              disabled={isPending}
            />
          )}
          <VerifyButton isPending={isPending} isComplete={isComplete} />
          {email && <ResendCode email={email} isSignUp={isSignUp} />}
        </form>
      </CardContent>
    </Card>
  );
}

function VerifyButton({ isPending, isComplete }: { isPending: boolean; isComplete: boolean }) {
  const t = useTranslations("auth.verifyRequest");
  const tCommon = useTranslations("common");

  return (
    <Button type="submit" disabled={isPending || !isComplete} className="w-full">
      {isPending ? (
        <>
          <Loader2 className="size-4 animate-spin" />
          <span>{tCommon("loading")}</span>
        </>
      ) : (
        t("submit")
      )}
    </Button>
  );
}
