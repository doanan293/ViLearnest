import type { Page } from "@playwright/test";
import { expect, signIn, test } from "./fixtures";

// The list of courses is prepared ahead, so `caching.e2e.ts` checks it after a change by an admin.
/** The pages whose HTML lacks the text that only the server could have put there. */
async function findPagesWithoutData(page: Page, pages: Record<string, string>) {
  await page.goto("/vi/login");
  const checked = await page.evaluate(
    (expected) =>
      Promise.all(
        expected.map(async ([path, text]) => {
          const response = await fetch(`/vi${path}`);
          return { path, hasData: (await response.text()).includes(text) };
        }),
      ),
    Object.entries(pages),
  );
  return checked.filter(({ hasData }) => !hasData).map(({ path }) => path);
}

test("public pages arrive with their data", async ({ page, lms: { ids } }) => {
  const pages = {
    "/": "Khóa học toàn diện",
    "/login": "name@example.com",
    "/verify-request": "Xác minh email",
    "/payment/success": "Đang xác nhận thanh toán</h2>",
    [`/courses/${ids.publishedSlug}`]: "Bruno Published Fixture (vi)",
  };

  expect(await findPagesWithoutData(page, pages)).toEqual([]);
});

test("a learner's pages arrive with their data", async ({ page, lms: { actors, ids } }) => {
  await signIn(page.context(), actors.learnerA);
  const pages = {
    "/dashboard": "Bruno Active Course Fixture (vi)",
    [`/dashboard/${ids.activeSlug}/${ids.activeLesson}`]: "Lesson active (vi)",
    "/dashboard/settings/profile": actors.learnerA.email,
  };

  expect(await findPagesWithoutData(page, pages)).toEqual([]);
});

test("the pages of an admin arrive with their data", async ({ page, lms: { actors, ids } }) => {
  await signIn(page.context(), actors.admin);
  const pages = {
    "/admin": "Fixture (vi)",
    "/admin/courses": "Bruno Draft Fixture (vi)",
    [`/admin/courses/${ids.publishedCourse}/edit`]: "Lesson A (vi)",
    [`/admin/courses/${ids.publishedCourse}/${ids.chapterA}/${ids.lessonA}`]: "Lesson A (vi)",
    "/admin/users": actors.learnerB.email,
    [`/admin/users/${actors.learnerB.id}/profile`]: actors.learnerB.email,
  };

  expect(await findPagesWithoutData(page, pages)).toEqual([]);
});
