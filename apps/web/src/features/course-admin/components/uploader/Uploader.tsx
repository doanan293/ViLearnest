"use client";
import { useTranslations } from "next-intl";
import { type FileRejection, useDropzone } from "react-dropzone";
import { toast } from "sonner";
import { Card, CardContent } from "@/components/ui/card";
import { errorCodeMessage } from "@/lib/api/error-message";
import { UPLOAD_LIMITS } from "@/lib/upload-limits";
import { cn } from "@/lib/utils";
import { useUploader } from "../../hooks/use-uploader";
import {
  RenderEmptyState,
  RenderErrorState,
  RenderUploadedState,
  RenderUploadingState,
} from "./UploadStates";

type UploaderProps = Pick<Parameters<typeof useUploader>[0], "onBusyChange" | "onChange"> & {
  value?: string | undefined;
  savedKey?: string | undefined;
  fileTypeAccepted: "image" | "video";
};

export function Uploader({
  fileTypeAccepted,
  onBusyChange,
  onChange,
  savedKey,
  value,
}: UploaderProps) {
  const tErrors = useTranslations("errors");
  const { remove, state, upload } = useUploader({ onBusyChange, onChange, savedKey, value });
  const limits = UPLOAD_LIMITS[fileTypeAccepted];

  function onDropRejected(rejections: FileRejection[]) {
    const reasons = rejections.map((rejection) => rejection.errors[0]?.code);
    if (reasons.includes("file-too-large")) {
      toast.error(errorCodeMessage("FILE_TOO_LARGE", tErrors));
    }
    if (reasons.includes("file-invalid-type")) {
      toast.error(errorCodeMessage("FILE_TYPE_NOT_ALLOWED", tErrors));
    }
    if (reasons.includes("too-many-files")) toast.error(tErrors("tooManyFiles"));
  }

  const { getInputProps, getRootProps, isDragActive } = useDropzone({
    onDropAccepted: ([file]) => {
      if (file) void upload(file);
    },
    onDropRejected,
    accept: Object.fromEntries(limits.types.map((type) => [type, []])),
    maxFiles: 1,
    multiple: false,
    maxSize: limits.maxBytes,
    disabled: state.status !== "empty" && state.status !== "failed",
  });

  return (
    <Card
      {...getRootProps()}
      className={cn(
        "relative border-2 border-dashed transition-colors duration-200 ease-in-out w-full h-64",
        isDragActive
          ? "border-primary bg-primary/10 border-solid"
          : "border-border hover:border-primary",
      )}
    >
      <CardContent className="flex items-center justify-center h-full w-full p-4">
        <input {...getInputProps()} />
        {state.status === "empty" && <RenderEmptyState isDragActive={false} />}
        {state.status === "failed" && <RenderErrorState />}
        {state.status === "uploading" && (
          <RenderUploadingState file={state.file} progress={state.progress} />
        )}
        {(state.status === "uploaded" || state.status === "deleting") && (
          <RenderUploadedState
            handleRemoveFile={() => void remove()}
            previewUrl={state.previewUrl}
            isDeleting={state.status === "deleting"}
            fileType={fileTypeAccepted}
          />
        )}
      </CardContent>
    </Card>
  );
}
