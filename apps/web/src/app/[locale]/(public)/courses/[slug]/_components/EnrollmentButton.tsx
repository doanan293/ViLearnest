"use client";
import { ApiError } from "@vilearnest/api-client";
import { Loader2 } from "lucide-react";
import { useTranslations } from "next-intl";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { useEnrollCourseMutation } from "@/features/courses/hooks/use-enrollment-mutations";
import { useRouter } from "@/i18n/navigation";
import { HttpStatus } from "@/lib/constants/http";

export function EnrollmentButton({ courseId }: { courseId: string }) {
  const enrollMutation = useEnrollCourseMutation();
  const router = useRouter();
  const tCommon = useTranslations("common");
  const tCourses = useTranslations("courses");
  const tToasts = useTranslations("toasts");

  function onSubmit() {
    enrollMutation.mutate(courseId, {
      onSuccess: (enrollment) => {
        if (enrollment.status === "pending") window.location.assign(enrollment.checkoutUrl);
        else toast.success(tToasts("enrolled"));
      },
      onError: (error) => {
        const isSignedOut = error instanceof ApiError && error.status === HttpStatus.UNAUTHORIZED;
        if (isSignedOut) router.push("/login");
      },
    });
  }

  return (
    <Button onClick={onSubmit} disabled={enrollMutation.isPending} className="w-full">
      {enrollMutation.isPending ? (
        <>
          <Loader2 className="size-4 animate-spin" />
          {tCommon("loading")}
        </>
      ) : (
        tCourses("enrollNow")
      )}
    </Button>
  );
}
