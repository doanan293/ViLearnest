import { Lock, Mail } from "lucide-react";
import { useTranslations } from "next-intl";
import { type Control, useForm } from "react-hook-form";
import { toast } from "sonner";
import {
  Form,
  FormControl,
  FormField,
  FormItem,
  FormLabel,
  FormMessage,
} from "@/components/ui/form";
import { InputOTP, InputOTPGroup, InputOTPSlot } from "@/components/ui/input-otp";
import { useFormResolver } from "@/hooks/use-form-resolver";
import { useRouter } from "@/i18n/navigation";
import { useResetPasswordMutation } from "../hooks/use-auth-command-mutations";
import { type ResetPasswordSchemaType, resetPasswordSchema } from "../lib/schemas";
import { IconInputField, PendingButton } from "./IconInputField";

function CodeField({ control }: { control: Control<ResetPasswordSchemaType> }) {
  const t = useTranslations("auth.forgotPassword");

  return (
    <FormField
      control={control}
      name="otp"
      render={({ field }) => (
        <FormItem>
          <FormLabel>{t("verificationCode")}</FormLabel>
          <FormControl>
            <InputOTP
              value={field.value}
              onChange={field.onChange}
              maxLength={6}
              containerClassName="w-full gap-2"
              className="w-full"
            >
              <InputOTPGroup className="flex-1">
                <InputOTPSlot index={0} className="h-11 flex-1" />
                <InputOTPSlot index={1} className="h-11 flex-1" />
                <InputOTPSlot index={2} className="h-11 flex-1" />
              </InputOTPGroup>
              <InputOTPGroup className="flex-1">
                <InputOTPSlot index={3} className="h-11 flex-1" />
                <InputOTPSlot index={4} className="h-11 flex-1" />
                <InputOTPSlot index={5} className="h-11 flex-1" />
              </InputOTPGroup>
            </InputOTP>
          </FormControl>
          <FormMessage />
        </FormItem>
      )}
    />
  );
}

interface ResetPasswordFormProps {
  email: string;
  signInPage: string;
}

/** Second step: the emailed code and the new password. */
export function ResetPasswordForm({ email, signInPage }: ResetPasswordFormProps) {
  const router = useRouter();
  const t = useTranslations("auth.forgotPassword");
  const tLogin = useTranslations("auth.login");
  const tToasts = useTranslations("toasts");
  const resetPassword = useResetPasswordMutation();
  const form = useForm<ResetPasswordSchemaType>({
    resolver: useFormResolver(resetPasswordSchema),
    defaultValues: { email, otp: "", password: "", confirmPassword: "" },
  });
  const shared = { control: form.control, disabled: resetPassword.isPending };

  function onSubmit({ otp, ...data }: ResetPasswordSchemaType) {
    resetPassword.mutate(
      { email: data.email, code: otp, password: data.password },
      {
        onSuccess: () => {
          toast.success(tToasts("passwordReset"));
          router.push(signInPage);
        },
      },
    );
  }

  return (
    <Form {...form}>
      <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-4">
        <IconInputField
          {...shared}
          name="email"
          label={tLogin("email")}
          icon={Mail}
          type="email"
          autoComplete="email"
        />
        <CodeField control={form.control} />
        <IconInputField
          {...shared}
          name="password"
          label={t("newPassword")}
          icon={Lock}
          type="password"
          autoComplete="new-password"
        />
        <IconInputField
          {...shared}
          name="confirmPassword"
          label={tLogin("confirmPassword")}
          icon={Lock}
          type="password"
          autoComplete="new-password"
        />
        <PendingButton isPending={resetPassword.isPending} label={t("submitReset")} />
      </form>
    </Form>
  );
}
