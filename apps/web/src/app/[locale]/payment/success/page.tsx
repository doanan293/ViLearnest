import { Suspense } from "react";
import { PaymentConfirmation } from "@/features/enrollments";

export default function PaymentSuccessPage() {
  return (
    <Suspense>
      <PaymentConfirmation />
    </Suspense>
  );
}
