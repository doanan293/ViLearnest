import { Plus } from "lucide-react";
import { useTranslations } from "next-intl";
import { useState } from "react";
import { type Resolver, useForm } from "react-hook-form";
import { toast } from "sonner";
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
import { useFormResolver } from "@/hooks/use-form-resolver";
import { useCreateChapterMutation } from "../hooks/use-admin-course-structure-mutations";
import { type NameSchemaType, nameSchema } from "../lib/course-schemas";
import { BilingualNameFields } from "./BilingualNameFields";

export function NewChapterModal({ courseId }: { courseId: string }) {
  const [isOpen, setIsOpen] = useState(false);
  const createChapter = useCreateChapterMutation(courseId);
  const t = useTranslations("admin");
  const tToasts = useTranslations("toasts");

  const form = useForm<NameSchemaType>({
    resolver: useFormResolver(nameSchema) as Resolver<NameSchemaType>,
    defaultValues: {
      nameEn: "",
      nameVi: "",
    },
  });

  function onSubmit(values: NameSchemaType) {
    createChapter.mutate(values, {
      onSuccess: () => {
        toast.success(tToasts("chapterCreated"));
        form.reset();
        setIsOpen(false);
      },
    });
  }

  function handleOpenChange(open: boolean) {
    if (!open) {
      form.reset();
    }
    setIsOpen(open);
  }

  return (
    <Dialog open={isOpen} onOpenChange={handleOpenChange}>
      <DialogTrigger asChild>
        <Button variant="outline" size="sm" className="gap-2">
          <Plus className="size-4" />
          {t("newChapter")}
        </Button>
      </DialogTrigger>
      <DialogContent className="sm:max-w-[425px]">
        <DialogHeader>
          <DialogTitle>{t("newChapter")}</DialogTitle>
          <DialogDescription>{t("newChapterDescription")}</DialogDescription>
        </DialogHeader>
        <Form {...form}>
          <form className="space-y-4" onSubmit={form.handleSubmit(onSubmit)}>
            <BilingualNameFields control={form.control} placeholder={t("chapterName")} />
            <DialogFooter>
              <Button disabled={createChapter.isPending} type="submit">
                {createChapter.isPending ? t("saving") : t("saveChapter")}
              </Button>
            </DialogFooter>
          </form>
        </Form>
      </DialogContent>
    </Dialog>
  );
}
