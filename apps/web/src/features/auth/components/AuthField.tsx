import type { LucideIcon } from "lucide-react";
import type { ComponentProps, ReactNode } from "react";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useEarlyValue } from "@/hooks/use-early-value";

interface AuthFieldProps extends Omit<ComponentProps<typeof Input>, "onChange" | "value"> {
  id: string;
  label: string;
  icon: LucideIcon;
  /** Shown at the end of the label's line. */
  hint?: ReactNode;
  value: string;
  onValueChange: (value: string) => void;
}

export function AuthField({
  icon: Icon,
  hint,
  id,
  label,
  onValueChange,
  ...input
}: AuthFieldProps) {
  const ref = useEarlyValue(input.value, onValueChange);
  const labelElement = <Label htmlFor={id}>{label}</Label>;

  return (
    <div className="space-y-2">
      {hint ? (
        <div className="flex items-center justify-between gap-3">
          {labelElement}
          {hint}
        </div>
      ) : (
        labelElement
      )}
      <div className="relative">
        <Icon className="absolute left-3 top-3 h-4 w-4 text-muted-foreground" />
        <Input
          id={id}
          ref={ref}
          className="pl-10"
          onChange={(event) => onValueChange(event.target.value)}
          required
          {...input}
        />
      </div>
    </div>
  );
}
