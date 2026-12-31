"use client";
import { useTranslations } from "next-intl";
import { useEffect, useState } from "react";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { useRouter } from "@/i18n/navigation";
import { errorCodeMessage } from "@/lib/api/error-message";
import { loginPage } from "@/lib/return-path";
import { useReturnPath } from "../hooks/use-return-path";
import { useSignInForm } from "../hooks/use-sign-in-form";
import { useSignUpForm } from "../hooks/use-sign-up-form";
import { SignInForm } from "./SignInForm";
import { SignUpForm } from "./SignUpForm";
import { SocialSignIn } from "./SocialSignIn";

type Tab = "signin" | "signup";

/**
 * The open tab and why a social sign-in failed. The address holds both, and is read after the
 * first paint, so that the form is part of the page that was prepared ahead.
 */
function useLoginAddress() {
  const router = useRouter();
  const returnPath = useReturnPath();
  const [tab, setTab] = useState<Tab>("signin");
  const [socialError, setSocialError] = useState<string | null>(null);

  useEffect(() => {
    const address = new URLSearchParams(window.location.search);
    if (address.get("tab") === "signup") setTab("signup");
    setSocialError(address.get("error"));
  }, []);

  function openTab(value: string) {
    setTab(value as Tab);
    router.replace(loginPage(returnPath, value === "signup" ? value : undefined));
  }

  return { tab, openTab, socialError };
}

export function LoginForm() {
  const t = useTranslations("auth.login");
  const tErrors = useTranslations("errors");
  const { tab, openTab, socialError } = useLoginAddress();
  // Kept here, so that what somebody typed survives a look at the other tab.
  const signInForm = useSignInForm();
  const signUpForm = useSignUpForm();

  return (
    <Card className="w-full max-w-md mx-auto shadow-xl border-border bg-card/60 backdrop-blur-md">
      <CardHeader className="space-y-1 text-center">
        <CardTitle className="text-2xl font-bold tracking-tight">{t("title")}</CardTitle>
        <CardDescription>{t("description")}</CardDescription>
        {socialError && (
          <p role="alert" className="text-sm text-destructive">
            {errorCodeMessage(socialError, tErrors)}
          </p>
        )}
      </CardHeader>
      <CardContent className="space-y-4">
        <Tabs value={tab} onValueChange={openTab} className="w-full">
          <TabsList className="grid w-full grid-cols-2 mb-4">
            <TabsTrigger value="signin">{t("signIn")}</TabsTrigger>
            <TabsTrigger value="signup">{t("signUp")}</TabsTrigger>
          </TabsList>
          <TabsContent value="signin">
            <SignInForm form={signInForm} />
          </TabsContent>
          <TabsContent value="signup">
            <SignUpForm form={signUpForm} />
          </TabsContent>
        </Tabs>
        <SocialSignIn />
      </CardContent>
    </Card>
  );
}
