"use client";

import { Camera, Loader2, Trash2 } from "lucide-react";
import { useTranslations } from "next-intl";
import { type ChangeEvent, useRef } from "react";
import { toast } from "sonner";
import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar";
import { Button } from "@/components/ui/button";
import { avatarSourceUrl, avatarUrl } from "@/lib/avatar-url";
import { isStorageUrl } from "@/lib/storage-url";
import { UPLOAD_LIMITS } from "@/lib/upload-limits";
import { useAvatarEditor } from "../hooks/use-avatar-editor";
import { AvatarCropDialog } from "./AvatarCropDialog";

interface ProfileAvatarUploaderProps {
  value: string | null;
  name: string;
  email: string;
  /** Set when an admin edits somebody else's profile. */
  userId?: string | undefined;
  onChange: (value: string | null) => void;
}

export function ProfileAvatarUploader({
  email,
  name,
  onChange,
  userId,
  value,
}: ProfileAvatarUploaderProps) {
  const t = useTranslations("profile.avatar");
  const inputRef = useRef<HTMLInputElement>(null);
  const editor = useAvatarEditor({ onChange, userId });
  const { isUploading } = editor;
  const imageUrl = avatarUrl(value);
  // The browser may only crop pictures of our own storage, not those of Google or GitHub.
  const editableUrl = imageUrl && isStorageUrl(new URL(imageUrl)) ? imageUrl : undefined;

  function chooseFile(event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0];
    if (!file) return;
    if (!file.type.startsWith("image/")) {
      toast.error(t("notAnImage"));
    } else if (file.size > UPLOAD_LIMITS.image.maxBytes) {
      toast.error(t("tooLarge"));
    } else {
      editor.show({ url: URL.createObjectURL(file), sourceName: file.name });
    }
    // Otherwise choosing the same file again would do nothing.
    event.target.value = "";
  }

  function editCurrentAvatar() {
    if (!editableUrl || isUploading) return;
    editor.show({ url: avatarSourceUrl(editableUrl), sourceName: "current-avatar.jpg" });
  }

  return (
    <div className="flex items-center gap-4">
      <button
        type="button"
        aria-label={t("label")}
        aria-disabled={!editableUrl || isUploading}
        className={`rounded-lg bg-transparent p-0 text-left ${editableUrl ? "cursor-pointer" : "cursor-default"}`}
        onDoubleClick={editCurrentAvatar}
        title={editableUrl ? t("editCurrent") : undefined}
      >
        <Avatar className="size-20 rounded-lg">
          <AvatarImage src={imageUrl} alt={name} />
          <AvatarFallback className="rounded-lg">
            {(name || email).charAt(0).toUpperCase()}
          </AvatarFallback>
        </Avatar>
      </button>
      <input
        ref={inputRef}
        type="file"
        accept={UPLOAD_LIMITS.image.types.join()}
        aria-label={t("choose")}
        className="hidden"
        onChange={chooseFile}
      />
      <div className="flex gap-2">
        <Button
          type="button"
          variant="outline"
          onClick={() => inputRef.current?.click()}
          disabled={isUploading}
        >
          {isUploading ? (
            <Loader2 className="size-4 animate-spin" />
          ) : (
            <Camera className="size-4" />
          )}
          {t("upload")}
        </Button>
        <Button
          type="button"
          variant="ghost"
          onClick={() => onChange(null)}
          disabled={isUploading || !value}
          aria-label={t("remove")}
        >
          <Trash2 className="size-4" />
        </Button>
      </div>
      <AvatarCropDialog editor={editor} />
    </div>
  );
}
