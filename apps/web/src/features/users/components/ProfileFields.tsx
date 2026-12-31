"use client";

import { CalendarIcon } from "lucide-react";
import { useFormatter, useLocale, useTranslations } from "next-intl";
import { type ComponentProps, type ReactNode, useState } from "react";
import { vi } from "react-day-picker/locale";
import { type Control, useController } from "react-hook-form";
import { Button } from "@/components/ui/button";
import { Calendar } from "@/components/ui/calendar";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";
import { cn } from "@/lib/utils";
import { formatDay, parseDay } from "../lib/profile-form-values";
import {
  type ProfileSchemaInput,
  type ProfileSchemaType,
  profileGenderOptions,
} from "../lib/profile-schema";

const FIRST_BIRTH_MONTH = new Date(1900, 0);
/** A choice needs a value, and an empty one is reserved for "nothing chosen yet". */
const NOT_SPECIFIED = "not-specified";

type ProfileControl = Control<ProfileSchemaInput, unknown, ProfileSchemaType>;

interface FieldProps {
  /** The id of the field that the label belongs to. */
  id: string;
  label: string;
  error?: string | undefined;
  children: ReactNode;
}

export function Field({ children, error, id, label }: FieldProps) {
  return (
    <div className="space-y-2">
      <Label htmlFor={id}>{label}</Label>
      {children}
      {error && <p className="text-sm text-destructive">{error}</p>}
    </div>
  );
}

interface TextFieldProps {
  control: ProfileControl;
  name: Exclude<keyof ProfileSchemaInput, "dateOfBirth" | "gender" | "image">;
}

/** A text of the profile. Its label is the message with the same name. */
export function TextField({ control, name }: TextFieldProps) {
  const t = useTranslations("profile.fields");
  const { field, fieldState } = useController({ control, name });

  return (
    <Field id={name} label={t(name)} error={fieldState.error?.message}>
      <Input id={name} {...field} value={field.value ?? ""} />
    </Field>
  );
}

export function LongTextField({
  control,
  name,
  ...props
}: TextFieldProps & Pick<ComponentProps<typeof Textarea>, "rows">) {
  const t = useTranslations("profile.fields");
  const { field, fieldState } = useController({ control, name });

  return (
    <Field id={name} label={t(name)} error={fieldState.error?.message}>
      <Textarea id={name} {...props} {...field} value={field.value ?? ""} />
    </Field>
  );
}

export function DateOfBirthField({ control }: { control: ProfileControl }) {
  const t = useTranslations("profile");
  const format = useFormatter();
  const locale = useLocale();
  const [open, setOpen] = useState(false);
  const { field, fieldState } = useController({ control, name: "dateOfBirth" });
  const selected = parseDay(field.value);
  const label = t("fields.dateOfBirth");

  function choose(date: Date | undefined) {
    field.onChange(date ? formatDay(date) : null);
    field.onBlur();
    setOpen(false);
  }

  return (
    <Field id={field.name} label={label} error={fieldState.error?.message}>
      <Popover open={open} onOpenChange={setOpen}>
        <PopoverTrigger asChild>
          <Button
            id={field.name}
            type="button"
            variant="outline"
            aria-label={label}
            className={cn(
              "w-full justify-start text-left font-normal",
              !selected && "text-muted-foreground",
            )}
          >
            <CalendarIcon className="size-4" />
            {field.value && selected
              ? format.dateTime(new Date(field.value), { dateStyle: "long", timeZone: "UTC" })
              : t("pickDate")}
          </Button>
        </PopoverTrigger>
        <PopoverContent className="w-auto p-0" align="start">
          <Calendar
            mode="single"
            captionLayout="dropdown"
            startMonth={FIRST_BIRTH_MONTH}
            endMonth={new Date()}
            selected={selected}
            {...(selected ? { defaultMonth: selected } : {})}
            {...(locale === "vi" ? { locale: vi } : {})}
            disabled={(date) => date > new Date()}
            onSelect={(date) => date && choose(date)}
          />
          {selected && (
            <div className="border-t p-2">
              <Button
                type="button"
                variant="ghost"
                className="w-full"
                onClick={() => choose(undefined)}
              >
                {t("removeDate")}
              </Button>
            </div>
          )}
        </PopoverContent>
      </Popover>
    </Field>
  );
}

export function GenderField({ control }: { control: ProfileControl }) {
  const t = useTranslations("profile");
  const { field, fieldState } = useController({ control, name: "gender" });
  const label = t("fields.gender");
  const known = profileGenderOptions.find((option) => option === field.value);
  const stored = known ? null : field.value;

  return (
    <Field id={field.name} label={label} error={fieldState.error?.message}>
      <Select
        value={field.value ?? ""}
        onValueChange={(value) => field.onChange(value === NOT_SPECIFIED ? null : value)}
      >
        <SelectTrigger id={field.name} aria-label={label} className="w-full">
          <SelectValue placeholder={t("selectGender")} />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value={NOT_SPECIFIED}>{t("notSpecified")}</SelectItem>
          {profileGenderOptions.map((gender) => (
            <SelectItem key={gender} value={gender}>
              {t(`genders.${gender}`)}
            </SelectItem>
          ))}
          {stored && <SelectItem value={stored}>{stored}</SelectItem>}
        </SelectContent>
      </Select>
    </Field>
  );
}
