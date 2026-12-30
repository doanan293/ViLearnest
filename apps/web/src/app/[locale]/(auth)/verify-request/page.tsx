import { Suspense } from "react";
import { VerifyRequestForm } from "@/features/auth";

export default function VerifyRequestPage() {
  return (
    <Suspense>
      <VerifyRequestForm />
    </Suspense>
  );
}
