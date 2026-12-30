import type { Page } from "@playwright/test";
import { expect, signIn, test } from "./fixtures";
import { startUnstableWeb, UNSTABLE_WEB_URL } from "./unstable-web";

const notFound = (page: Page) => page.getByRole("heading", { name: "404", exact: true });

async function save(page: Page) {
  await page.getByRole("button", { name: "Cập nhật khóa học" }).click();
  await expect(page.getByText("Đã cập nhật khóa học")).toBeVisible();
}

test("visitors see an admin's change at the next load", async ({ browser, page, lms }) => {
  const { publishedCourse, publishedSlug } = lms.ids;
  const visitor = await (await browser.newContext()).newPage();
  const coursePath = `http://localhost:3002/vi/courses/${publishedSlug}`;
  const title = `Khóa học ${lms.scope}`;
  await visitor.goto(coursePath);
  await expect(visitor.getByRole("heading", { level: 1 })).toHaveText(
    "Bruno Published Fixture (vi)",
  );

  await signIn(page.context(), lms.actors.admin);
  await page.goto(`/vi/admin/courses/${publishedCourse}/edit`);
  await page.getByRole("tab", { name: "VI" }).click();
  await page.getByLabel("Tiêu đề", { exact: true }).fill(title);
  // The course of the fixture has a category that the form does not offer.
  await page.getByLabel("Danh mục").click();
  await page.getByRole("option").first().click();
  await page.getByLabel("Giá ($)").fill("73");
  await save(page);

  await visitor.reload();
  await expect(visitor.getByRole("heading", { level: 1 })).toHaveText(title);
  await expect(visitor.getByText("$73.00")).toBeVisible();
  await visitor.goto("http://localhost:3002/vi/courses");
  await expect(visitor.getByText(title)).toBeVisible();

  await page.goto(`/vi/admin/courses/${publishedCourse}/edit`);
  await page.getByLabel("Trạng thái").click();
  await page.getByRole("option", { name: "Bản nháp" }).click();
  await save(page);

  await visitor.reload();
  await expect(visitor.getByText(title)).toHaveCount(0);
  await visitor.goto(coursePath);
  await expect(notFound(visitor)).toBeVisible();
  await visitor.context().close();
});

test("two learners each see their own state on one course page", async ({ browser, lms }) => {
  const { actors, ids } = lms;
  const visit = async (actor: typeof actors.learnerA) => {
    const context = await browser.newContext({ baseURL: "http://localhost:3002" });
    await signIn(context, actor);
    const page = await context.newPage();
    await page.goto(`/vi/courses/${ids.unenrolledSlug}`);
    return page;
  };
  const first = await visit(actors.learnerA);
  const second = await visit(actors.learnerB);

  for (const [page, own, other] of [
    [first, actors.learnerA, actors.learnerB],
    [second, actors.learnerB, actors.learnerA],
  ] as const) {
    await page.getByRole("button", { name: "Ảnh hồ sơ" }).click();
    await expect(page.getByText(own.email)).toBeVisible();
    await expect(page.getByText(other.email)).toHaveCount(0);
    await page.keyboard.press("Escape");
  }

  await first.goto(`/vi/courses/${ids.activeSlug}`);
  await expect(first.getByRole("link", { name: "Xem khóa học" })).toBeVisible();
  await second.goto(`/vi/courses/${ids.unenrolledSlug}`);
  await expect(second.getByRole("button", { name: "Ghi danh ngay!" })).toBeVisible();
  await first.context().close();
  await second.context().close();
});

test("a course page outlives a failure of the API", async ({ page, lms: { ids } }) => {
  const heading = page.getByRole("heading", { level: 1 });
  const web = await startUnstableWeb();
  try {
    await page.goto(`${UNSTABLE_WEB_URL}/vi/courses/${ids.publishedSlug}`);
    await expect(heading).toHaveText("Bruno Published Fixture (vi)");

    web.setApiDown(true);
    await page.reload();
    await expect(heading).toHaveText(/Bruno Published Fixture \(vi\)|Đã xảy ra lỗi/);
    await page.goto(`${UNSTABLE_WEB_URL}/vi/courses/${ids.activeSlug}`);
    await expect(heading).toHaveText("Đã xảy ra lỗi");

    // The failure itself was not kept.
    web.setApiDown(false);
    await page.reload();
    await expect(heading).toHaveText("Bruno Active Course Fixture (vi)");
  } finally {
    await web.stop();
  }
});
