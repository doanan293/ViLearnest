import { cache } from "react";
import type { Locale } from "@/i18n/pathname";
import { loadForPage } from "@/lib/api/server";

/** Several parts of one page ask for these, so one request answers them all. */
export const getEnrolledCourses = cache((locale: Locale) =>
  loadForPage((api) => api.GET("/api/v1/enrollments", { params: { query: { locale } } })),
);
