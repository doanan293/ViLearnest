"use client";

import { useQueryErrorResetBoundary } from "@tanstack/react-query";
import { ApiError } from "@vilearnest/api-client";
import { AlertTriangle, RotateCcw } from "lucide-react";
import { useTranslations } from "next-intl";
import { Button } from "@/components/ui/button";
import { Link } from "@/i18n/navigation";
import { errorMessage } from "@/lib/api/error-message";
import { HttpStatus } from "@/lib/constants/http";

type RouteErrorStateProps = {
  error: Error & { digest?: string };
  retry: () => void;
};

export function RouteErrorState({ error, retry }: RouteErrorStateProps) {
  const t = useTranslations("errors");
  const tLogin = useTranslations("auth.login");
  const { reset } = useQueryErrorResetBoundary();
  const isSignedOut = error instanceof ApiError && error.status === HttpStatus.UNAUTHORIZED;

  function tryAgain() {
    // A query that failed is only asked again after this.
    reset();
    retry();
  }

  return (
    <div className="mx-auto flex min-h-[320px] max-w-xl flex-col items-center justify-center px-6 text-center">
      <div className="mb-4 flex size-12 items-center justify-center rounded-md bg-destructive/10 text-destructive">
        <AlertTriangle className="size-6" />
      </div>
      <h1 className="text-xl font-semibold tracking-normal">{t("routeErrorTitle")}</h1>
      <p className="mt-2 text-sm text-muted-foreground">{errorMessage(error, t)}</p>
      {isSignedOut ? (
        <Button className="mt-6" asChild>
          <Link href="/login">{tLogin("signIn")}</Link>
        </Button>
      ) : (
        <Button className="mt-6" onClick={tryAgain}>
          <RotateCcw className="size-4" />
          {t("tryAgain")}
        </Button>
      )}
    </div>
  );
}
