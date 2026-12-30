import { ApiError } from "@vilearnest/api-client";
import { useTranslations } from "next-intl";
import { type PointerEvent, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { useFileUploadMutation } from "@/hooks/use-file-upload-mutations";
import { cropAvatarImage } from "../lib/avatar-crop";

const AVATAR_SIZE = 320;
const CENTER = { x: 0, y: 0 };

type Source = { url: string; sourceName: string };
type Point = { x: number; y: number };

interface AvatarEditorOptions {
  /** Set when an admin edits somebody else's profile. */
  userId: string | undefined;
  onChange: (key: string) => void;
}

/** Where the picture lies in its frame while somebody drags it. */
function useDrag() {
  const [offset, setOffset] = useState<Point>(CENTER);
  const [start, setStart] = useState<Point | null>(null);
  const endDrag = () => setStart(null);

  return {
    offset,
    center: () => setOffset(CENTER),
    frameProps: {
      onPointerDown: (event: PointerEvent<HTMLDivElement>) => {
        event.currentTarget.setPointerCapture(event.pointerId);
        setStart({ x: event.clientX - offset.x, y: event.clientY - offset.y });
      },
      onPointerMove: (event: PointerEvent<HTMLDivElement>) => {
        if (start) setOffset({ x: event.clientX - start.x, y: event.clientY - start.y });
      },
      onPointerUp: endDrag,
      onPointerCancel: endDrag,
      onPointerLeave: endDrag,
    },
  };
}

/** Positions, crops and uploads a new avatar. */
export function useAvatarEditor({ onChange, userId }: AvatarEditorOptions) {
  const t = useTranslations("profile.avatar");
  const imageRef = useRef<HTMLImageElement>(null);
  const [source, setSource] = useState<Source | null>(null);
  const [zoom, setZoom] = useState(1);
  const [isUploading, setIsUploading] = useState(false);
  const { center, frameProps, offset } = useDrag();
  const { mutateAsync: uploadFile } = useFileUploadMutation();

  // A picture from this computer stays in memory until it is released.
  useEffect(() => {
    return () => {
      if (source?.url.startsWith("blob:")) URL.revokeObjectURL(source.url);
    };
  }, [source]);

  function show(next: Source | null) {
    setSource(next);
    setZoom(1);
    center();
  }

  async function uploadCropped(image: HTMLImageElement, sourceName: string) {
    const file = await cropAvatarImage(image, {
      outputSize: AVATAR_SIZE,
      zoom,
      offsetX: offset.x,
      offsetY: offset.y,
      sourceName,
    });
    const target = userId ? { userId } : {};
    const { key } = await uploadFile({ file, purpose: "avatar", ...target });
    return key;
  }

  async function apply() {
    if (!source || !imageRef.current) return;

    setIsUploading(true);
    try {
      onChange(await uploadCropped(imageRef.current, source.sourceName));
      show(null);
      toast.success(t("uploaded"));
    } catch (error) {
      // A failed upload has already been reported; a picture that cannot be read has not.
      if (!(error instanceof ApiError)) toast.error(t("failed"));
    } finally {
      setIsUploading(false);
    }
  }

  return { apply, frameProps, imageRef, isUploading, offset, setZoom, show, source, zoom };
}
