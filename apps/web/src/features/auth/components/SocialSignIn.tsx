import { IconBrandGoogle } from "@tabler/icons-react";
import { Loader2 } from "lucide-react";
import { useLocale, useTranslations } from "next-intl";
import { Button } from "@/components/ui/button";
import { GithubIcon } from "@/components/ui/github-icon";
import type { Locale } from "@/i18n/pathname";
import { useSocialSignInMutation } from "../hooks/use-auth-command-mutations";
import { useReturnPath } from "../hooks/use-return-path";
import { getReturnPages } from "../lib/auth-callback";

const PROVIDERS = [
  { provider: "google", Icon: IconBrandGoogle },
  { provider: "github", Icon: GithubIcon },
] as const;

export function SocialSignIn() {
  const t = useTranslations("auth.login");
  const locale = useLocale() as Locale;
  const returnPath = useReturnPath();
  const socialSignIn = useSocialSignInMutation();

  const waitingFor = socialSignIn.isPending ? socialSignIn.variables.provider : null;

  function signInWith(provider: "google" | "github") {
    socialSignIn.mutate(
      { provider, ...getReturnPages(window.location.origin, locale, returnPath) },
      { onSuccess: ({ url }) => window.location.assign(url) },
    );
  }

  return (
    <>
      <div className="relative my-4">
        <div className="absolute inset-0 flex items-center">
          <span className="w-full border-t border-border" />
        </div>
        <div className="relative flex justify-center text-xs uppercase">
          <span className="bg-card px-2 text-muted-foreground">{t("orContinueWith")}</span>
        </div>
      </div>

      <div className="space-y-2">
        {PROVIDERS.map(({ Icon, provider }) => (
          <Button
            key={provider}
            variant="outline"
            type="button"
            className="w-full"
            onClick={() => signInWith(provider)}
            disabled={socialSignIn.isPending}
          >
            {waitingFor === provider ? (
              <Loader2 className="mr-2 h-4 w-4 animate-spin" />
            ) : (
              <Icon className="mr-2 h-4 w-4" />
            )}
            {t(provider)}
          </Button>
        ))}
      </div>
    </>
  );
}
