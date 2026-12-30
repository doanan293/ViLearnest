"use client";
import { ArrowLeft, CheckIcon } from "lucide-react";
import { useTranslations } from "next-intl";
import { useEffect, useRef } from "react";
import { Button, buttonVariants } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { useConfetti } from "@/hooks/use-confetti";
import { Link } from "@/i18n/navigation";
import { useConfirmCheckoutMutation } from "../hooks/use-enrollment-mutations";

export function PaymentConfirmation() {
  const { triggerConfetti } = useConfetti();
  const t = useTranslations("payment");
  const confirmCheckout = useConfirmCheckoutMutation();
  const confirmationStarted = useRef(false);

  useEffect(() => {
    triggerConfetti();
  }, [triggerConfetti]);

  useEffect(() => {
    const sessionId = new URLSearchParams(window.location.search).get("session_id");
    if (!sessionId || confirmationStarted.current) {
      return;
    }

    confirmationStarted.current = true;
    confirmCheckout.mutate(sessionId);
  }, [confirmCheckout]);

  let action = (
    <Link href="/dashboard" className={buttonVariants({ className: "w-full mt-5" })}>
      <ArrowLeft className="size-4" />
      {t("backToDashboard")}
    </Link>
  );
  if (confirmCheckout.isError) {
    action = (
      <Button
        className="w-full mt-5"
        onClick={() => confirmCheckout.mutate(confirmCheckout.variables)}
      >
        {t("retry")}
      </Button>
    );
  } else if (confirmCheckout.isPending) {
    action = (
      <Button className="w-full mt-5" disabled>
        {t("backToDashboard")}
      </Button>
    );
  }

  return (
    <div className="w-full min-h-screen flex flex-1 justify-center items-center">
      <Card className="w-[350px]">
        <CardContent>
          <div className="w-full flex justify-center">
            <CheckIcon className="size-12 p-2 bg-green-500/30 text-green-500 rounded-full" />
          </div>
          <div className="mt-3 text-center sm:mt-5 w-full">
            <h2 className="text-xl font-semibold">{t("successTitle")}</h2>
            <p className="text-sm mt-2 text-muted-foreground tracking-tight text-balance">
              {t("successDescription")}
            </p>
            {action}
          </div>
        </CardContent>
      </Card>
    </div>
  );
}
