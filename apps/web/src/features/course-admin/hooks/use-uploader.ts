import { useTranslations } from "next-intl";
import { useEffect, useState } from "react";
import { toast } from "sonner";
import { useDeleteFileMutation, useFileUploadMutation } from "@/hooks/use-file-upload-mutations";
import { storageUrl } from "@/lib/storage-url";

type UploaderState =
  | { status: "empty" | "failed" }
  | { status: "uploading"; file: File; progress: number }
  | { status: "uploaded" | "deleting"; key: string; previewUrl: string };

interface UploaderOptions {
  value: string | undefined;
  /** The file that the saved course or lesson uses. It stays until another one is saved. */
  savedKey: string | undefined;
  onChange: (key: string) => void;
  /** Hears when a file starts to be sent or deleted, and when that ends. */
  onBusyChange?: ((isBusy: boolean) => void) | undefined;
}

/** One file of a form: sends it to the storage at once and removes it again. */
export function useUploader({ onBusyChange, onChange, savedKey, value }: UploaderOptions) {
  const t = useTranslations("toasts");
  const storedUrl = storageUrl(value ?? "");
  const { mutateAsync: uploadFile } = useFileUploadMutation();
  const { mutateAsync: deleteFile } = useDeleteFileMutation();
  const [state, setState] = useState<UploaderState>(
    value ? { status: "uploaded", key: value, previewUrl: storedUrl } : { status: "empty" },
  );

  // A preview of a file from this computer stays in memory until it is released.
  const previewUrl = "previewUrl" in state ? state.previewUrl : undefined;
  useEffect(() => {
    return () => {
      if (previewUrl?.startsWith("blob:")) URL.revokeObjectURL(previewUrl);
    };
  }, [previewUrl]);

  async function upload(file: File) {
    setState({ status: "uploading", file, progress: 0 });
    onBusyChange?.(true);
    try {
      const { key } = await uploadFile({
        file,
        purpose: "course-media",
        onProgress: (progress) => setState({ status: "uploading", file, progress }),
      });
      setState({ status: "uploaded", key, previewUrl: URL.createObjectURL(file) });
      onChange(key);
      toast.success(t("fileUploaded"));
    } catch {
      setState({ status: "failed" });
    } finally {
      onBusyChange?.(false);
    }
  }

  async function remove() {
    if (state.status !== "uploaded") return;
    if (state.key === savedKey) {
      setState({ status: "empty" });
      onChange("");
      return;
    }
    setState({ ...state, status: "deleting" });
    onBusyChange?.(true);
    try {
      await deleteFile(state.key);
      setState({ status: "empty" });
      onChange("");
      toast.success(t("fileRemoved"));
    } catch {
      setState(state);
    } finally {
      onBusyChange?.(false);
    }
  }

  return { state, upload, remove };
}
