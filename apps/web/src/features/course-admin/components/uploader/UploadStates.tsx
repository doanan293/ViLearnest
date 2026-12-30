import { CloudUploadIcon, ImageIcon, Loader2, XIcon } from "lucide-react";
import Image from "next/image";
import { useTranslations } from "next-intl";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

export function RenderEmptyState({ isDragActive }: { isDragActive: boolean }) {
  const t = useTranslations("uploader");

  return (
    <div className="text-center">
      <div className="flex items-center mx-auto justify-center size-12 rounded-full bg-muted mb-4">
        <CloudUploadIcon
          className={cn("size-6 text-muted-foreground", isDragActive && "text-primary")}
        />
      </div>
      <p className="text-base font-semibold text-foreground">
        {t.rich("drop", {
          link: (chunks) => <span className="text-primary font-bold cursor-pointer">{chunks}</span>,
        })}
      </p>
      <Button type="button" className="mt-4">
        {t("select")}
      </Button>
    </div>
  );
}

export function RenderErrorState() {
  const t = useTranslations("uploader");

  return (
    <div className="text-center">
      <div className="flex items-center mx-auto justify-center size-12 rounded-full bg-destructive/30 mb-4">
        <ImageIcon className={cn("size-6 text-destructive")} />
      </div>
      <p className="text-base font-semibold">{t("failed")}</p>
      <p className="text-xs mt-1 text-muted-foreground">{t("failedDescription")}</p>
      <Button className="mt-4" type="button">
        {t("retry")}
      </Button>
    </div>
  );
}

export function RenderUploadedState({
  previewUrl,
  isDeleting,
  handleRemoveFile,
  fileType,
}: {
  previewUrl: string;
  isDeleting: boolean;
  handleRemoveFile: () => void;
  fileType: "image" | "video";
}) {
  const t = useTranslations("uploader");

  return (
    <div className="relative group w-full h-full flex items-center justify-center">
      {fileType === "video" ? (
        <video src={previewUrl} controls className="rounded-md w-full h-full">
          <track kind="captions" label={t("noCaptions")} />
        </video>
      ) : (
        <Image src={previewUrl} alt={t("uploadedAlt")} fill className="object-contain p-2" />
      )}
      <Button
        variant="destructive"
        size="icon"
        className={cn("absolute top-4 right-4")}
        onClick={handleRemoveFile}
        disabled={isDeleting}
        aria-label={t("remove")}
      >
        {isDeleting ? <Loader2 className="size-4 animate-spin" /> : <XIcon className="size-4" />}
      </Button>
    </div>
  );
}

export function RenderUploadingState({ progress, file }: { progress: number; file: File }) {
  const t = useTranslations("uploader");

  return (
    <div className="text-center flex justify-center items-center flex-col ">
      <p>{progress}</p>
      <p className="mt-2 text-sm font-medium text-foreground">{t("uploading")}</p>
      <p className="mt-1 text-xs text-muted-foreground truncate max-w-xs">{file.name}</p>
    </div>
  );
}
