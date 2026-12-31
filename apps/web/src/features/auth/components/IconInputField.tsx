import { Loader2, type LucideIcon } from "lucide-react";
import type { ComponentProps } from "react";
import type { Control, ControllerRenderProps, FieldPath, FieldValues } from "react-hook-form";
import { Button } from "@/components/ui/button";
import { FormControl, FormField, FormItem, FormLabel, FormMessage } from "@/components/ui/form";
import { Input } from "@/components/ui/input";
import { useEarlyValue } from "@/hooks/use-early-value";
import { useIsHydrated } from "@/hooks/use-is-hydrated";

interface IconInputFieldProps<T extends FieldValues>
  extends Omit<ComponentProps<typeof Input>, "name"> {
  control: Control<T>;
  name: FieldPath<T>;
  label: string;
  icon: LucideIcon;
}

interface EarlyInputProps<T extends FieldValues, N extends FieldPath<T>>
  extends Omit<ComponentProps<typeof Input>, "name"> {
  field: ControllerRenderProps<T, N>;
}

function EarlyInput<T extends FieldValues, N extends FieldPath<T>>({
  field,
  ...input
}: EarlyInputProps<T, N>) {
  const ref = useEarlyValue(field.value, field.onChange);

  return (
    <Input
      className="pl-10"
      {...input}
      {...field}
      ref={(node) => {
        ref.current = node;
        field.ref(node);
      }}
    />
  );
}

export function IconInputField<T extends FieldValues>({
  control,
  icon: Icon,
  label,
  name,
  ...input
}: IconInputFieldProps<T>) {
  return (
    <FormField
      control={control}
      name={name}
      render={({ field }) => (
        <FormItem>
          <FormLabel>{label}</FormLabel>
          <div className="relative">
            <Icon className="absolute left-3 top-3 h-4 w-4 text-muted-foreground" />
            <FormControl>
              <EarlyInput {...input} field={field} />
            </FormControl>
          </div>
          <FormMessage />
        </FormItem>
      )}
    />
  );
}

export function PendingButton({ isPending, label }: { isPending: boolean; label: string }) {
  const isHydrated = useIsHydrated();

  return (
    <Button type="submit" className="w-full" disabled={isPending || !isHydrated}>
      {isPending && <Loader2 className="mr-2 h-4 w-4 animate-spin" />}
      {label}
    </Button>
  );
}
