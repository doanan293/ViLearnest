"use client";
import { SelectValue } from "@radix-ui/react-select";
import { Loader2, PlusIcon } from "lucide-react";
import { useTranslations } from "next-intl";
import { type Control, type DefaultValues, type Resolver, useForm } from "react-hook-form";
import { Button } from "@/components/ui/button";
import {
  Form,
  FormControl,
  FormField,
  FormItem,
  FormLabel,
  FormMessage,
} from "@/components/ui/form";
import { Input } from "@/components/ui/input";
import { Select, SelectContent, SelectItem, SelectTrigger } from "@/components/ui/select";
import { useFormResolver } from "@/hooks/use-form-resolver";
import { useIsHydrated } from "@/hooks/use-is-hydrated";
import { categoryLabel, levelLabel } from "@/lib/course-labels";
import { useBusyFiles } from "../hooks/use-busy-files";
import {
  type CourseSchemaType,
  courseCategories,
  courseLevels,
  courseSchema,
  courseStatus,
} from "../lib/course-schemas";
import { CourseTextFields } from "./CourseTextFields";
import { Uploader } from "./uploader/Uploader";

interface FieldProps {
  control: Control<CourseSchemaType>;
  label: string;
  placeholder: string;
}

interface ChoiceFieldProps extends FieldProps {
  name: "category" | "level" | "status";
  options: readonly string[];
  labelOf: (option: string) => string;
}

function ChoiceField({ control, label, labelOf, name, options, placeholder }: ChoiceFieldProps) {
  return (
    <FormField
      control={control}
      name={name}
      render={({ field }) => (
        <FormItem className="w-full">
          <FormLabel>{label}</FormLabel>
          <Select onValueChange={field.onChange} defaultValue={field.value}>
            <FormControl>
              <SelectTrigger className="w-full">
                <SelectValue placeholder={placeholder} />
              </SelectTrigger>
            </FormControl>
            <SelectContent>
              {options.map((option) => (
                <SelectItem key={option} value={option}>
                  {labelOf(option)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          <FormMessage />
        </FormItem>
      )}
    />
  );
}

function NumberField({
  control,
  label,
  name,
  placeholder,
}: FieldProps & { name: "duration" | "price" }) {
  return (
    <FormField
      control={control}
      name={name}
      render={({ field }) => (
        <FormItem className="w-full">
          <FormLabel>{label}</FormLabel>
          <FormControl>
            <Input placeholder={placeholder} type="number" {...field} value={field.value ?? ""} />
          </FormControl>
          <FormMessage />
        </FormItem>
      )}
    />
  );
}

interface CourseFormProps {
  defaultValues: DefaultValues<CourseSchemaType>;
  isPending: boolean;
  label: string;
  pendingLabel: string;
  /** `reset` empties the form again. */
  onSubmit: (values: CourseSchemaType, reset: () => void) => void;
}

/** Every detail of a course, for creating and for editing. */
export function CourseForm({
  defaultValues,
  isPending,
  label,
  onSubmit,
  pendingLabel,
}: CourseFormProps) {
  const isHydrated = useIsHydrated();
  const t = useTranslations("admin");
  const tCourses = useTranslations("courses");
  const form = useForm<CourseSchemaType>({
    resolver: useFormResolver(courseSchema) as Resolver<CourseSchemaType>,
    defaultValues,
  });
  const { control } = form;
  const { isBusy, onBusyChange } = useBusyFiles();

  return (
    <Form {...form}>
      <form
        className="space-y-6"
        onSubmit={form.handleSubmit((values) => onSubmit(values, () => form.reset()))}
      >
        <CourseTextFields form={form} />
        <FormField
          control={control}
          name="fileKey"
          render={({ field }) => (
            <FormItem className="w-full">
              <FormLabel>{t("thumbnailImage")}</FormLabel>
              <FormControl>
                <Uploader
                  fileTypeAccepted="image"
                  onBusyChange={onBusyChange}
                  onChange={field.onChange}
                  value={field.value}
                  savedKey={defaultValues.fileKey}
                />
              </FormControl>
              <FormMessage />
            </FormItem>
          )}
        />
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          <ChoiceField
            control={control}
            name="category"
            label={t("category")}
            placeholder={t("selectCategory")}
            options={courseCategories}
            labelOf={(category) => categoryLabel(tCourses, category)}
          />
          <ChoiceField
            control={control}
            name="level"
            label={t("level")}
            placeholder={t("selectLevel")}
            options={courseLevels}
            labelOf={(level) => levelLabel(tCourses, level)}
          />
          <NumberField
            control={control}
            name="duration"
            label={t("durationHours")}
            placeholder={t("duration")}
          />
          <NumberField
            control={control}
            name="price"
            label={t("priceUsd")}
            placeholder={t("priceUsd")}
          />
        </div>
        <ChoiceField
          control={control}
          name="status"
          label={t("status")}
          placeholder={t("selectStatus")}
          options={courseStatus}
          labelOf={(status) => t(`statuses.${status}`)}
        />
        <Button type="submit" disabled={isPending || isBusy || !isHydrated}>
          {isPending || isBusy ? (
            <>
              {isBusy ? t("waitingForFile") : pendingLabel}
              <Loader2 className="animate-spin ml-1" />
            </>
          ) : (
            <>
              {label} <PlusIcon className="ml-1" size={16} />
            </>
          )}
        </Button>
      </form>
    </Form>
  );
}
