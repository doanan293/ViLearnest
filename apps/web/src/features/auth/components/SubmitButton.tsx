import { Loader2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useIsHydrated } from "@/hooks/use-is-hydrated";

interface SubmitButtonProps {
  isPending: boolean;
  label: string;
  pendingLabel: string;
}

export function SubmitButton({ isPending, label, pendingLabel }: SubmitButtonProps) {
  const isHydrated = useIsHydrated();

  return (
    <Button className="w-full mt-2" type="submit" disabled={isPending || !isHydrated}>
      {isPending ? (
        <>
          <Loader2 className="mr-2 h-4 w-4 animate-spin" />
          {pendingLabel}
        </>
      ) : (
        label
      )}
    </Button>
  );
}
