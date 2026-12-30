import { loadForPage } from "@/lib/api/server";

export function getProfile() {
  return loadForPage((api) => api.GET("/api/v1/profile/me"));
}
