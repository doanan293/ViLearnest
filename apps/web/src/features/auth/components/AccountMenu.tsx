"use client";
import { useTranslations } from "next-intl";
import { buttonVariants } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { Link } from "@/i18n/navigation";
import { avatarUrl } from "@/lib/avatar-url";
import { useSession } from "../hooks/use-session";
import { UserDropdown } from "./UserDropdown";

/** The visitor's menu, or the links to sign in and sign up. */
export function AccountMenu() {
  const { data: session, isPending } = useSession();
  const t = useTranslations("auth.login");

  // Keeps the place, so that the buttons beside it do not jump.
  if (isPending) return <Skeleton className="h-9 w-16 rounded-full" />;

  if (session) {
    const { email, image, name } = session.user;
    return (
      <UserDropdown
        email={email}
        image={avatarUrl(image)}
        name={name || email.replace(/@.*$/, "")}
      />
    );
  }

  return (
    <>
      <Link href="/login" className={buttonVariants({ variant: "secondary" })}>
        {t("signIn")}
      </Link>
      <Link href="/login?tab=signup" className={buttonVariants({ className: "max-sm:hidden" })}>
        {t("signUp")}
      </Link>
    </>
  );
}
