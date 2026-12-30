import { zodResolver } from "@hookform/resolvers/zod";
import { Plus } from "lucide-react";
import { useTranslations } from "next-intl";
import { useState } from "react";
import { type Resolver, useForm } from "react-hook-form";
import { toast } from "sonner";
import { BilingualNameFields } from "@/components/admin/BilingualNameFields";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";
import { Form } from "@/components/ui/form";
import { type NameSchemaType, nameSchema } from "@/features/courses";
import { useCreateLessonMutation } from "@/features/courses/hooks/use-admin-course-structure-mutations";

export function NewLessonModal({ courseId, chapterId }: { courseId: string; chapterId: string }) {
  const [isOpen, setIsOpen] = useState(false);
  const createLesson = useCreateLessonMutation(courseId, chapterId);
  const t = useTranslations("admin");
  const tToasts = useTranslations("toasts");
  const form = useForm<NameSchemaType>({
    resolver: zodResolver(nameSchema) as Resolver<NameSchemaType>,
    defaultValues: {
      nameEn: "",
      nameVi: "",
    },
  });

  function onSubmit(values: NameSchemaType) {
    createLesson.mutate(values, {
      onSuccess: () => {
        toast.success(tToasts("lessonCreated"));
        form.reset();
        setIsOpen(false);
      },
    });
  }

  function handleOpenChange(open: boolean) {
    setIsOpen(open);
  }

  return (
    <Dialog open={isOpen} onOpenChange={handleOpenChange}>
      <DialogTrigger asChild>
        <Button variant="outline" className="w-full justify-center gap-1">
          <Plus className="size-4" />
          {t("newLesson")}
        </Button>
      </DialogTrigger>
      <DialogContent className="sm:max-w-[425px]">
        <DialogHeader>
          <DialogTitle>{t("newLesson")}</DialogTitle>
          <DialogDescription>{t("newLessonDescription")}</DialogDescription>
        </DialogHeader>
        <Form {...form}>
          <form className="space-y-4" onSubmit={form.handleSubmit(onSubmit)}>
            <BilingualNameFields control={form.control} placeholder={t("lessonName")} />
            <DialogFooter>
              <Button disabled={createLesson.isPending} type="submit">
                {createLesson.isPending ? t("saving") : t("saveChange")}
              </Button>
            </DialogFooter>
          </form>
        </Form>
      </DialogContent>
    </Dialog>
  );
}
