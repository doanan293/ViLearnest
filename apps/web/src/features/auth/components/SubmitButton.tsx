import { Loader2 } from "lucide-react";
import { Button } from "@/components/ui/button";

interface SubmitButtonProps {
  isPending: boolean;
  label: string;
  pendingLabel: string;
}

export function SubmitButton({ isPending, label, pendingLabel }: SubmitButtonProps) {
  return (
    <Button className="w-full mt-2" type="submit" disabled={isPending}>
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
