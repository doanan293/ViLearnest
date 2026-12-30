import { Trash2 } from "lucide-react";
import { useTranslations } from "next-intl";
import { useState } from "react";
import { toast } from "sonner";
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";
import { useDeleteChapterMutation } from "../hooks/use-admin-course-structure-mutations";

export function DeleteChapter({
  chapterId,
  courseId,
  title,
}: {
  chapterId: string;
  courseId: string;
  title: string;
}) {
  const [open, setOpen] = useState(false);
  const deleteChapter = useDeleteChapterMutation(courseId);
  const t = useTranslations("admin");
  const tCommon = useTranslations("common");
  const tToasts = useTranslations("toasts");

  function onSubmit() {
    deleteChapter.mutate(chapterId, {
      onSuccess: () => {
        toast.success(tToasts("chapterDeleted"));
        setOpen(false);
      },
    });
  }
  return (
    <AlertDialog open={open} onOpenChange={setOpen}>
      <AlertDialogTrigger asChild>
        <Button variant="ghost" aria-label={t("deleteChapterNamed", { title })}>
          <Trash2 className="size-4" />
        </Button>
      </AlertDialogTrigger>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t("areYouSure")}</AlertDialogTitle>
          <AlertDialogDescription>{t("deleteChapterDescription")}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>{tCommon("cancel")}</AlertDialogCancel>
          <Button onClick={onSubmit} disabled={deleteChapter.isPending}>
            {deleteChapter.isPending ? t("deleting") : t("delete")}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
