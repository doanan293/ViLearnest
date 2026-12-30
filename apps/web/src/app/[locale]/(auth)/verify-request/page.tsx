import { ResetOnLeave } from "@/components/general/ResetOnLeave";
import { VerifyRequestForm } from "@/features/auth";

export default function VerifyRequestPage() {
  return (
    <ResetOnLeave>
      <VerifyRequestForm />
    </ResetOnLeave>
  );
}
