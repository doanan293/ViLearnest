import { ResetOnLeave } from "@/components/general/ResetOnLeave";
import { ForgotPasswordForm } from "@/features/auth";

export default function ForgotPasswordPage() {
  return (
    <ResetOnLeave>
      <ForgotPasswordForm />
    </ResetOnLeave>
  );
}
