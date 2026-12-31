import { Loader2 } from "lucide-react";
import { useTranslations } from "next-intl";
import Cropper from "react-easy-crop";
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

const MAX_ZOOM = 3;

export function AvatarCropDialog({ editor }: { editor: ReturnType<typeof useAvatarEditor> }) {
  const t = useTranslations("profile.avatar");
  const tCommon = useTranslations("common");
  const { canApply, crop, imageRef, isUploading, setZoom, source, zoom } = editor;
  const close = () => editor.show(null);

  return (
    <Dialog open={Boolean(source)} onOpenChange={(open) => !open && close()}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{t("editTitle")}</DialogTitle>
          <DialogDescription>{t("editDescription")}</DialogDescription>
        </DialogHeader>
        <div className="space-y-4">
          <div className="relative mx-auto size-64 overflow-hidden rounded-lg border bg-muted">
            {source && (
              <Cropper
                image={source.url}
                aspect={1}
                objectFit="cover"
                crop={crop}
                zoom={zoom}
                maxZoom={MAX_ZOOM}
                showGrid={false}
                onCropChange={editor.setCrop}
                onZoomChange={setZoom}
                onCropAreaChange={(_percent, pixels) => editor.setArea(pixels)}
                setImageRef={(ref) => {
                  imageRef.current = ref.current;
                }}
                mediaProps={{ alt: t("previewAlt") }}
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
              max={MAX_ZOOM}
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
          <Button type="button" onClick={() => void editor.apply()} disabled={!canApply}>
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
