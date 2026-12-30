const MEGABYTE = 1024 * 1024;

/** What the API accepts. It checks again. */
export const UPLOAD_LIMITS = {
  image: {
    maxBytes: 5 * MEGABYTE,
    types: ["image/png", "image/jpeg", "image/webp", "image/gif", "image/avif"],
  },
  video: {
    maxBytes: 5000 * MEGABYTE,
    types: ["video/mp4", "video/webm", "video/ogg", "video/quicktime"],
  },
} as const;
