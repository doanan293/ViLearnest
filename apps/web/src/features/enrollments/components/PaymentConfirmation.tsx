"use client";
import { ArrowLeft, CheckIcon, Loader2, XIcon } from "lucide-react";
import { useTranslations } from "next-intl";
import { useEffect, useRef, useState } from "react";
import { Button, buttonVariants } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { useConfetti } from "@/hooks/use-confetti";
import { Link } from "@/i18n/navigation";
import { useConfirmCheckoutMutation } from "../hooks/use-enrollment-mutations";

/** Asks the API once about the payment that the address of the page names. */
function usePaymentConfirmation() {
  const { triggerConfetti } = useConfetti();
  const { isError, isSuccess, mutate, variables } = useConfirmCheckoutMutation();
  const isStarted = useRef(false);
  const [isMissing, setIsMissing] = useState(false);

  useEffect(() => {
    if (isStarted.current) return;
    isStarted.current = true;
    const sessionId = new URLSearchParams(window.location.search).get("session_id");
    if (sessionId) mutate(sessionId);
    else setIsMissing(true);
  }, [mutate]);

  // The function is a new one on every render; only the result may start it.
  const celebrate = useRef(triggerConfetti);
  useEffect(() => {
    if (isSuccess) celebrate.current();
  }, [isSuccess]);

  let status: "confirming" | "success" | "failed" = "confirming";
  if (isSuccess) status = "success";
  else if (isError || isMissing) status = "failed";
  return { status, retry: isError ? () => mutate(variables) : undefined };
}

const ICONS = {
  confirming: (
    <Loader2 className="size-12 p-2 bg-muted text-muted-foreground rounded-full animate-spin" />
  ),
  success: <CheckIcon className="size-12 p-2 bg-green-500/30 text-green-500 rounded-full" />,
  failed: <XIcon className="size-12 p-2 bg-red-500/30 text-red-500 rounded-full" />,
};

export function PaymentConfirmation() {
  const t = useTranslations("payment");
  const { retry, status } = usePaymentConfirmation();

  return (
    <div className="w-full min-h-screen flex flex-1 justify-center items-center">
      <Card className="w-[350px]">
        <CardContent>
          <div className="w-full flex justify-center">{ICONS[status]}</div>
          <div className="mt-3 text-center sm:mt-5 w-full" aria-live="polite">
            <h2 className="text-xl font-semibold">{t(`${status}Title`)}</h2>
            <p className="text-sm mt-2 text-muted-foreground tracking-tight text-balance">
              {t(`${status}Description`)}
            </p>
            {retry && (
              <Button className="w-full mt-5" onClick={retry}>
                {t("retry")}
              </Button>
            )}
            {status !== "confirming" && (
              <Link
                href="/dashboard"
                className={buttonVariants({
                  variant: retry ? "outline" : "default",
                  className: retry ? "w-full mt-2" : "w-full mt-5",
                })}
              >
                <ArrowLeft className="size-4" />
                {t("backToDashboard")}
              </Link>
            )}
          </div>
        </CardContent>
      </Card>
    </div>
  );
}
