import { ResetOnLeave } from "@/components/general/ResetOnLeave";
import { LoginForm } from "@/features/auth";

export default function LoginPage() {
  return (
    <ResetOnLeave>
      <LoginForm />
    </ResetOnLeave>
  );
}
