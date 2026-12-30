"use client";
import { useTranslations } from "next-intl";
import { useCallback, useEffect, useState } from "react";
import { type FileRejection, useDropzone } from "react-dropzone";
import { toast } from "sonner";
import { v4 as uuidv4 } from "uuid";
import { useConstructUrl } from "@/hooks/use-construct-url";
import { errorCodeMessage } from "@/lib/api/error-message";
import { cn } from "@/lib/utils";
import { Card, CardContent } from "../ui/card";
import {
  RenderEmptyState,
  RenderErrorState,
  RenderUploadedState,
  RenderUploadingState,
} from "./RenderState";
import { UPLOAD_LIMITS } from "./upload-limits";
import { useDeleteFileMutation, useFileUploadMutation } from "./use-file-upload-mutations";

interface UploaderState {
  id: string | null;
  file: File | null;
  uploading: boolean;
  progess: number;
  key?: string | undefined;
  isDeleting: boolean;
  error: boolean;
  objectUrl?: string | undefined;
  fileType: "image" | "video";
}

interface iAppProps {
  value?: string | undefined;
  onChange?: (value: string) => void;
  fileTypeAccepted: "image" | "video";
}

export function Uploader({ onChange, value, fileTypeAccepted }: iAppProps) {
  const t = useTranslations("toasts");
  const tErrors = useTranslations("errors");
  const fileUrl = useConstructUrl(value || "");
  const { mutateAsync: uploadFileMutation } = useFileUploadMutation();
  const { mutateAsync: deleteFileMutation } = useDeleteFileMutation();
  const [fileState, setFileState] = useState<UploaderState>({
    error: false,
    file: null,
    id: null,
    uploading: false,
    progess: 0,
    isDeleting: false,
    fileType: fileTypeAccepted,
    key: value,
    objectUrl: value ? fileUrl : undefined,
  });

  const uploadFile = useCallback(
    async (file: File) => {
      setFileState((prev) => ({ ...prev, uploading: true, progess: 0 }));
      try {
        const { key } = await uploadFileMutation({
          file,
          purpose: "course-media",
          onProgress: (progress) => {
            setFileState((prev) => ({
              ...prev,
              progess: progress,
            }));
          },
        });

        setFileState((prev) => ({
          ...prev,
          uploading: false,
          progess: 100,
          key: key,
        }));

        onChange?.(key);

        toast.success(t("fileUploaded"));
      } catch {
        setFileState((prev) => ({
          ...prev,
          progess: 0,
          error: true,
          uploading: false,
        }));
      }
    },
    [onChange, t, uploadFileMutation],
  );

  const onDrop = useCallback(
    (acceptedFiles: File[]) => {
      const file = acceptedFiles[0];
      if (file) {
        if (fileState.objectUrl && !fileState.objectUrl.startsWith("http")) {
          URL.revokeObjectURL(fileState.objectUrl);
        }
        setFileState({
          file: file,
          uploading: false,
          progess: 0,
          objectUrl: URL.createObjectURL(file),
          error: false,
          id: uuidv4(),
          isDeleting: false,
          fileType: fileTypeAccepted,
        });

        uploadFile(file);
      }
    },
    [fileState.objectUrl, uploadFile, fileTypeAccepted],
  );

  async function handleRemoveFile() {
    if (fileState.isDeleting || !fileState.objectUrl || !fileState.key) return;
    try {
      setFileState((prev) => ({
        ...prev,
        isDeleting: true,
      }));

      await deleteFileMutation(fileState.key);

      if (fileState.objectUrl && !fileState.objectUrl.startsWith("http")) {
        URL.revokeObjectURL(fileState.objectUrl);
      }

      onChange?.("");

      setFileState(() => ({
        file: null,
        uploading: false,
        progess: 0,
        objectUrl: undefined,
        error: false,
        fileType: fileTypeAccepted,
        id: null,
        isDeleting: false,
      }));
      toast.success(t("fileRemoved"));
    } catch {
      setFileState((prev) => ({
        ...prev,
        isDeleting: false,
        error: true,
      }));
    }
  }

  function rejectedFiles(rejections: FileRejection[]) {
    const reasons = rejections.map((rejection) => rejection.errors[0]?.code);
    if (reasons.includes("file-too-large"))
      toast.error(errorCodeMessage("FILE_TOO_LARGE", tErrors));
    if (reasons.includes("file-invalid-type")) {
      toast.error(errorCodeMessage("FILE_TYPE_NOT_ALLOWED", tErrors));
    }
    if (reasons.includes("too-many-files")) toast.error(tErrors("tooManyFiles"));
  }

  function renderContent() {
    if (fileState.uploading) {
      return <RenderUploadingState file={fileState.file as File} progress={fileState.progess} />;
    }

    if (fileState.error) {
      return <RenderErrorState />;
    }

    if (fileState.objectUrl) {
      return (
        <RenderUploadedState
          handleRemoveFile={handleRemoveFile}
          previewUrl={fileState.objectUrl}
          isDeleting={fileState.isDeleting}
          fileType={fileState.fileType}
        />
      );
    }

    return <RenderEmptyState isDragActive={false} />;
  }

  useEffect(() => {
    return () => {
      if (fileState.objectUrl && !fileState.objectUrl.startsWith("http")) {
        URL.revokeObjectURL(fileState.objectUrl);
      }
    };
  }, [fileState.objectUrl]);

  const limits = UPLOAD_LIMITS[fileTypeAccepted];
  const { getRootProps, getInputProps, isDragActive } = useDropzone({
    onDrop,
    accept: Object.fromEntries(limits.types.map((type) => [type, []])),
    maxFiles: 1,
    multiple: false,
    maxSize: limits.maxBytes,
    onDropRejected: rejectedFiles,
    disabled: fileState.uploading || !!fileState.objectUrl,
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
        {renderContent()}
      </CardContent>
    </Card>
  );
}
