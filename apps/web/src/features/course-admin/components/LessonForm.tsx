"use client";
import { useQuery } from "@tanstack/react-query";
import type { AdminLesson } from "@vilearnest/api-client";
import { ArrowLeft } from "lucide-react";
import { useTranslations } from "next-intl";
import { useState } from "react";
import { type Resolver, useForm } from "react-hook-form";
import { toast } from "sonner";
import { Button, buttonVariants } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import {
  Form,
  FormControl,
  FormField,
  FormItem,
  FormLabel,
  FormMessage,
} from "@/components/ui/form";
import { Input } from "@/components/ui/input";
import { useFormResolver } from "@/hooks/use-form-resolver";
import { useIsHydrated } from "@/hooks/use-is-hydrated";
import { Link } from "@/i18n/navigation";
import type { Locale } from "@/i18n/pathname";
import { adminLessonQueryOptions } from "../hooks/use-admin-course-queries";
import { useUpdateLessonMutation } from "../hooks/use-admin-course-structure-mutations";
import { useBusyFiles } from "../hooks/use-busy-files";
import { type LessonSchemaType, lessonSchema } from "../lib/course-schemas";
import { RichTextEditor } from "./editor/Editor";
import { LocaleTabs, useShowErroredLocale } from "./LocaleTabs";
import { Uploader } from "./uploader/Uploader";

interface iAppProps {
  data: AdminLesson;
  courseId: string;
}

function SaveButton({
  isPending,
  isWaitingForFile,
}: {
  isPending: boolean;
  isWaitingForFile: boolean;
}) {
  const t = useTranslations("admin");
  const isHydrated = useIsHydrated();
  const label = isPending ? t("saving") : t("saveLesson");

  return (
    <Button disabled={isPending || isWaitingForFile || !isHydrated} type="submit">
      {isWaitingForFile ? t("waitingForFile") : label}
    </Button>
  );
}

export function LessonForm({ data, courseId }: iAppProps) {
  const { data: lesson = data } = useQuery(adminLessonQueryOptions(data.id));
  const updateLesson = useUpdateLessonMutation(courseId, lesson.id);
  const t = useTranslations("admin");
  const tToasts = useTranslations("toasts");

  const { isBusy, onBusyChange } = useBusyFiles();
  const [locale, setLocale] = useState<Locale>("en");
  const suffix = locale === "en" ? "En" : "Vi";

  const form = useForm<LessonSchemaType>({
    resolver: useFormResolver(lessonSchema) as Resolver<LessonSchemaType>,
    defaultValues: {
      nameEn: lesson.titleEn ?? "",
      nameVi: lesson.titleVi ?? "",
      descriptionEn: lesson.descriptionEn ?? "",
      descriptionVi: lesson.descriptionVi ?? "",
      videoKey: lesson.videoKey ?? "",
      thumbnailKey: lesson.thumbnailKey ?? "",
    },
  });
  const [nameEn, nameVi] = form.watch(["nameEn", "nameVi"]);
  const { errors, submitCount } = form.formState;
  useShowErroredLocale(
    locale,
    setLocale,
    { en: Boolean(errors.nameEn), vi: Boolean(errors.nameVi) },
    submitCount,
  );

  function onSubmit(values: LessonSchemaType) {
    updateLesson.mutate(values, { onSuccess: () => toast.success(tToasts("lessonUpdated")) });
  }

  return (
    <div>
      <Link
        className={buttonVariants({ variant: "outline", className: "mb-6" })}
        href={`/admin/courses/${courseId}/edit`}
      >
        <ArrowLeft className="size-4" />
        <span>{t("goBack")}</span>
      </Link>
      <Card>
        <CardHeader>
          <CardTitle>{t("lessonConfiguration")}</CardTitle>
          <CardDescription>{t("lessonConfigurationDescription")}</CardDescription>
        </CardHeader>
        <CardContent>
          <Form {...form}>
            <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-6">
              <LocaleTabs
                value={locale}
                onChange={setLocale}
                hasContent={{ en: Boolean(nameEn?.trim()), vi: Boolean(nameVi?.trim()) }}
              />
              <FormField
                key={`name${suffix}`}
                control={form.control}
                name={`name${suffix}`}
                render={({ field }) => (
                  <FormItem>
                    <FormLabel>{t("lessonNameLabel")}</FormLabel>
                    <FormControl>
                      <Input placeholder={t("lessonNamePlaceholder")} {...field} />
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
                  <FormItem>
                    <FormLabel>{t("description")}</FormLabel>
                    <FormControl>
                      <RichTextEditor field={{ ...field, value: field.value || "" }} />
                    </FormControl>
                    <FormMessage />
                  </FormItem>
                )}
              />
              <FormField
                control={form.control}
                name="thumbnailKey"
                render={({ field }) => (
                  <FormItem>
                    <FormLabel>{t("thumbnailImage")}</FormLabel>
                    <FormControl>
                      <Uploader
                        fileTypeAccepted="image"
                        onBusyChange={onBusyChange}
                        onChange={field.onChange}
                        value={field.value}
                        savedKey={lesson.thumbnailKey ?? undefined}
                      />
                    </FormControl>
                    <FormMessage />
                  </FormItem>
                )}
              />
              <FormField
                control={form.control}
                name="videoKey"
                render={({ field }) => (
                  <FormItem>
                    <FormLabel>{t("videoFile")}</FormLabel>
                    <FormControl>
                      <Uploader
                        onChange={field.onChange}
                        value={field.value}
                        savedKey={lesson.videoKey ?? undefined}
                        fileTypeAccepted="video"
                        onBusyChange={onBusyChange}
                      />
                    </FormControl>
                    <FormMessage />
                  </FormItem>
                )}
              />
              <SaveButton isPending={updateLesson.isPending} isWaitingForFile={isBusy} />
            </form>
          </Form>
        </CardContent>
      </Card>
    </div>
  );
}
