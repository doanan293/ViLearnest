"use client";
import { useMutation } from "@tanstack/react-query";
import { ApiError, type UploadBody } from "@vilearnest/api-client";
import { browserApi } from "@/lib/api/browser";
import { HttpStatus } from "@/lib/constants/http";
import { UPLOAD_LIMITS } from "@/lib/upload-limits";

type FileUploadInput = {
  file: File;
  purpose: UploadBody["purpose"];
  /** Whose avatar it is, when an admin uploads it for somebody else. */
  userId?: string;
  onProgress?: (progress: number) => void;
};

function checkSize(file: File) {
  const { maxBytes } = file.type.startsWith("video/") ? UPLOAD_LIMITS.video : UPLOAD_LIMITS.image;
  if (file.size > maxBytes) {
    throw new ApiError(HttpStatus.BAD_REQUEST, "FILE_TOO_LARGE", `At most ${maxBytes} bytes`);
  }
}

/** `fetch` cannot report the progress of an upload. */
function sendFile(file: File, uploadUrl: string, onProgress?: (progress: number) => void) {
  return new Promise<void>((resolve, reject) => {
    const xhr = new XMLHttpRequest();
    const fail = () =>
      reject(new ApiError(xhr.status, "STORAGE_UNAVAILABLE", "The file was not stored"));

    xhr.upload.onprogress = (event) => {
      if (event.lengthComputable) onProgress?.(Math.round((event.loaded / event.total) * 100));
    };
    xhr.onload = () => (xhr.status >= 200 && xhr.status < 300 ? resolve() : fail());
    xhr.onerror = fail;

    xhr.open("PUT", uploadUrl);
    xhr.setRequestHeader("Content-Type", file.type);
    xhr.send(file);
  });
}

/** Stores a file and gives back its key. */
export function useFileUploadMutation() {
  return useMutation({
    mutationFn: async ({ file, onProgress, ...target }: FileUploadInput) => {
      checkSize(file);
      const { uploadUrl, key } = await browserApi.POST("/api/v1/storage/uploads", {
        body: { ...target, filename: file.name, contentType: file.type, size: file.size },
      });
      await sendFile(file, uploadUrl, onProgress);
      return { key };
    },
  });
}

/** Deletes a stored file. */
export function useDeleteFileMutation() {
  return useMutation({
    mutationFn: (key: string) => browserApi.DELETE("/api/v1/storage/files", { body: { key } }),
  });
}
