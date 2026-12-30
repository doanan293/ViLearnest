import { ApiError } from "@vilearnest/api-client";
import { notFound } from "next/navigation";
import type { Locale } from "@/i18n/pathname";
import { publicApi } from "@/lib/api/public-server";
import { HttpStatus } from "@/lib/constants/http";

export async function getIndividualCourse(slug: string, locale: Locale) {
  try {
    return await publicApi.GET("/api/v1/courses/by-slug/{slug}", {
      params: { path: { slug }, query: { locale } },
    });
  } catch (error) {
    if (error instanceof ApiError && error.status === HttpStatus.NOT_FOUND) notFound();
    throw error;
  }
}
