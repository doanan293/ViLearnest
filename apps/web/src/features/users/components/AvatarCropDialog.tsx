import { Loader2 } from "lucide-react";
import Image from "next/image";
import { useTranslations } from "next-intl";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import type { useAvatarEditor } from "../hooks/use-avatar-editor";

export function AvatarCropDialog({ editor }: { editor: ReturnType<typeof useAvatarEditor> }) {
  const t = useTranslations("profile.avatar");
  const tCommon = useTranslations("common");
  const { frameProps, imageRef, isUploading, offset, setZoom, source, zoom } = editor;
  const close = () => editor.show(null);

  return (
    <Dialog open={Boolean(source)} onOpenChange={(open) => !open && close()}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{t("editTitle")}</DialogTitle>
          <DialogDescription>{t("editDescription")}</DialogDescription>
        </DialogHeader>
        <div className="space-y-4">
          <div
            className="mx-auto size-64 cursor-grab touch-none overflow-hidden rounded-lg border bg-muted active:cursor-grabbing"
            {...frameProps}
          >
            {source && (
              <Image
                ref={imageRef}
                src={source.url}
                alt={t("previewAlt")}
                width={256}
                height={256}
                unoptimized
                className="size-full select-none object-cover"
                draggable={false}
                style={{ transform: `translate(${offset.x}px, ${offset.y}px) scale(${zoom})` }}
              />
            )}
          </div>
          <div className="space-y-2">
            <label htmlFor="avatar-zoom" className="text-muted-foreground text-sm">
              {t("zoom")}
            </label>
            <input
              id="avatar-zoom"
              type="range"
              min="1"
              max="3"
              step="0.05"
              value={zoom}
              onChange={(event) => setZoom(Number(event.target.value))}
              className="w-full accent-primary"
            />
          </div>
        </div>
        <DialogFooter>
          <Button type="button" variant="outline" onClick={close} disabled={isUploading}>
            {tCommon("cancel")}
          </Button>
          <Button type="button" onClick={() => void editor.apply()} disabled={isUploading}>
            {isUploading ? (
              <>
                <Loader2 className="size-4 animate-spin" />
                {t("uploading")}
              </>
            ) : (
              t("apply")
            )}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
