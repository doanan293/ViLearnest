import { useTranslations } from "next-intl";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { useSendCodeMutation } from "../hooks/use-auth-command-mutations";

/** Sends another code to `email`. */
export function ResendCode({ email, isSignUp }: { email: string; isSignUp: boolean }) {
  const t = useTranslations("auth.verifyRequest");
  const tToasts = useTranslations("toasts");
  const sendCode = useSendCodeMutation();

  function send() {
    sendCode.mutate(
      { email, purpose: isSignUp ? "verify-email" : "sign-in" },
      { onSuccess: () => toast.success(tToasts("codeSent")) },
    );
  }

  return (
    <Button
      type="button"
      variant="link"
      className="w-full"
      onClick={send}
      disabled={sendCode.isPending}
    >
      {t("resend")}
    </Button>
  );
}
