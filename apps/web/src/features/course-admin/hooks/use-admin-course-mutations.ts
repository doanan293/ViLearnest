import { type QueryClient, useMutation, useQueryClient } from "@tanstack/react-query";
import type { AdminCourse, CourseBody } from "@vilearnest/api-client";
import { browserApi } from "@/lib/api/browser";
import { queryKeys } from "@/lib/query-keys";
import { deleteReplacedFiles } from "../lib/delete-replaced-files";
import { getCourseSlug, refreshPublicCourses } from "../lib/refresh-public-course";

function invalidate(queryClient: QueryClient, keys: (readonly string[])[]) {
  return Promise.all(keys.map((queryKey) => queryClient.invalidateQueries({ queryKey })));
}

/** After a course was created: every list and count that contains it. */
export async function invalidateAdminCourseCreate(queryClient: QueryClient) {
  await invalidate(queryClient, [
    queryKeys.admin.courses.list(),
    queryKeys.admin.courses.recent(),
    queryKeys.admin.dashboard.stats(),
    queryKeys.courses.publicList(),
  ]);
}

/** After a course was edited: shows the saved course and refreshes the lists. */
export async function updateAdminCourseEdit(queryClient: QueryClient, course: AdminCourse) {
  queryClient.setQueryData(queryKeys.admin.courses.detail(course.id), course);
  await invalidate(queryClient, [
    queryKeys.admin.courses.list(),
    queryKeys.admin.courses.recent(),
    queryKeys.courses.publicList(),
    queryKeys.courses.publicDetail(course.slug),
  ]);
}

/** After a course was deleted: forgets it and refreshes lists and counts. */
export async function invalidateAdminCourseDelete(queryClient: QueryClient, courseId: string) {
  queryClient.removeQueries({ queryKey: queryKeys.admin.courses.detail(courseId) });
  queryClient.removeQueries({ queryKey: queryKeys.admin.courseStructure(courseId) });
  await invalidateAdminCourseCreate(queryClient);
}

/** Creates a course. */
export function useCreateAdminCourseMutation() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (body: CourseBody) => browserApi.POST("/api/v1/admin/courses", { body }),
    onSuccess: async (_course, { slug }) => {
      await invalidateAdminCourseCreate(queryClient);
      await refreshPublicCourses(slug);
    },
  });
}

/** Saves the details of a course. */
export function useEditAdminCourseMutation(courseId: string) {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (body: CourseBody) =>
      browserApi.PUT("/api/v1/admin/courses/{course_id}", {
        params: { path: { course_id: courseId } },
        body,
      }),
    onMutate: () => getCourseSlug(queryClient, courseId),
    onSuccess: async (course, _body, oldSlug) => {
      const detailKey = queryKeys.admin.courses.detail(courseId);
      const before = queryClient.getQueryData<AdminCourse>(detailKey);
      await updateAdminCourseEdit(queryClient, course);
      await refreshPublicCourses(oldSlug, course.slug);
      await deleteReplacedFiles([before?.fileKey], [course.fileKey]);
    },
  });
}

/** Deletes a course that nobody is enrolled in. */
export function useDeleteAdminCourseMutation(courseId: string) {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: () =>
      browserApi.DELETE("/api/v1/admin/courses/{course_id}", {
        params: { path: { course_id: courseId } },
      }),
    onMutate: () => getCourseSlug(queryClient, courseId),
    onSuccess: async (_result, _input, slug) => {
      await invalidateAdminCourseDelete(queryClient, courseId);
      await refreshPublicCourses(slug);
    },
  });
}
