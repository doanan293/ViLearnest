"use client";
import { SparkleIcon } from "lucide-react";
import { useTranslations } from "next-intl";
import { useState } from "react";
import type { UseFormReturn } from "react-hook-form";
import slugify from "slugify";
import { Button } from "@/components/ui/button";
import { FormControl, FormField, FormItem, FormLabel, FormMessage } from "@/components/ui/form";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";
import type { Locale } from "@/i18n/pathname";
import { type CourseSchemaType, slugSource } from "../lib/course-schemas";
import { RichTextEditor } from "./editor/Editor";
import { LocaleTabs, useShowErroredLocale } from "./LocaleTabs";

const SUFFIX = { en: "En", vi: "Vi" } as const;

// Title, slug, short and long description for a course, edited one language at a time.
export function CourseTextFields({ form }: { form: UseFormReturn<CourseSchemaType> }) {
  const t = useTranslations("admin");
  const [locale, setLocale] = useState<Locale>("en");
  const suffix = SUFFIX[locale];
  const [titleEn, titleVi] = form.watch(["titleEn", "titleVi"]);
  const { errors, submitCount } = form.formState;
  useShowErroredLocale(
    locale,
    setLocale,
    {
      en: Boolean(errors.titleEn || errors.smallDescriptionEn),
      vi: Boolean(errors.titleVi || errors.smallDescriptionVi),
    },
    submitCount,
  );

  return (
    <div className="space-y-6">
      <LocaleTabs
        value={locale}
        onChange={setLocale}
        hasContent={{ en: Boolean(titleEn?.trim()), vi: Boolean(titleVi?.trim()) }}
      />
      <FormField
        key={`title${suffix}`}
        control={form.control}
        name={`title${suffix}`}
        render={({ field }) => (
          <FormItem>
            <FormLabel>{t("title")}</FormLabel>
            <FormControl>
              <Input placeholder={t("courseTitle")} {...field} />
            </FormControl>
            <FormMessage />
          </FormItem>
        )}
      />
      <div className="flex gap-4 items-start">
        <FormField
          control={form.control}
          name="slug"
          render={({ field }) => (
            <FormItem className="w-full">
              <FormLabel>{t("slug")}</FormLabel>
              <FormControl>
                <Input placeholder={t("slug")} {...field} />
              </FormControl>
              <FormMessage />
            </FormItem>
          )}
        />
        <Button
          type="button"
          className="mt-5.5 w-fit"
          onClick={() => {
            const source = slugSource(form.getValues("titleEn"), form.getValues("titleVi"));
            form.setValue("slug", slugify(source, { lower: true, strict: true, locale: "vi" }), {
              shouldValidate: true,
            });
          }}
        >
          {t("generateSlug")} <SparkleIcon className="ml-1" size={16} />
        </Button>
      </div>
      <FormField
        key={`smallDescription${suffix}`}
        control={form.control}
        name={`smallDescription${suffix}`}
        render={({ field }) => (
          <FormItem className="w-full">
            <FormLabel>{t("smallDescription")}</FormLabel>
            <FormControl>
              <Textarea placeholder={t("smallDescription")} className="min-h-[120px]" {...field} />
            </FormControl>
            <FormMessage />
          </FormItem>
        )}
      />
      <FormField
        key={`description${suffix}`}
        control={form.control}
        name={`description${suffix}`}
        render={({ field }) => (
          <FormItem className="w-full">
            <FormLabel>{t("description")}</FormLabel>
            <FormControl>
              <RichTextEditor field={field} />
            </FormControl>
          </FormItem>
        )}
      />
    </div>
  );
}
