import { ApiError } from "@vilearnest/api-client";
import { useTranslations } from "next-intl";
import { useEffect, useRef, useState } from "react";
import type { Area, Point } from "react-easy-crop";
import { toast } from "sonner";
import { useFileUploadMutation } from "@/hooks/use-file-upload-mutations";
import { cropAvatarImage } from "../lib/avatar-crop";

const CENTER: Point = { x: 0, y: 0 };

type Source = { url: string; sourceName: string };

interface AvatarEditorOptions {
  /** Set when an admin edits somebody else's profile. */
  userId: string | undefined;
  onChange: (key: string) => void;
}

/** Positions, crops and uploads a new avatar. */
export function useAvatarEditor({ onChange, userId }: AvatarEditorOptions) {
  const t = useTranslations("profile.avatar");
  const imageRef = useRef<HTMLImageElement | null>(null);
  const [source, setSource] = useState<Source | null>(null);
  const [crop, setCrop] = useState(CENTER);
  const [zoom, setZoom] = useState(1);
  // Unknown until the picture has loaded.
  const [area, setArea] = useState<Area | null>(null);
  const [isUploading, setIsUploading] = useState(false);
  const { mutateAsync: uploadFile } = useFileUploadMutation();

  // A picture from this computer stays in memory until it is released.
  useEffect(() => {
    return () => {
      if (source?.url.startsWith("blob:")) URL.revokeObjectURL(source.url);
    };
  }, [source]);

  function show(next: Source | null) {
    setSource(next);
    setCrop(CENTER);
    setZoom(1);
    setArea(null);
  }

  async function uploadCropped(image: HTMLImageElement, visible: Area, sourceName: string) {
    const file = await cropAvatarImage(image, visible, sourceName);
    const target = userId ? { userId } : {};
    const { key } = await uploadFile({ file, purpose: "avatar", ...target });
    return key;
  }

  async function apply() {
    if (!source || !area || !imageRef.current) return;

    setIsUploading(true);
    try {
      onChange(await uploadCropped(imageRef.current, area, source.sourceName));
      show(null);
      toast.success(t("uploaded"));
    } catch (error) {
      // A failed upload has already been reported; a picture that cannot be read has not.
      if (!(error instanceof ApiError)) toast.error(t("failed"));
    } finally {
      setIsUploading(false);
    }
  }

  return {
    apply,
    canApply: Boolean(area) && !isUploading,
    crop,
    imageRef,
    isUploading,
    setArea,
    setCrop,
    setZoom,
    show,
    source,
    zoom,
  };
}
