import { instant } from "@next/playwright";
import { expect, signIn, test } from "./fixtures";

// Inside `instant()` nothing that the server makes for this click arrives.

test("a click on the menu shows the courses page before the server answers", async ({ page }) => {
  await page.goto("/vi");
  await instant(page, async () => {
    await page.getByRole("link", { name: "Khóa học", exact: true }).first().click();
    await page.waitForURL("**/vi/courses");
    await expect(page.getByRole("heading", { level: 1, name: "Khám phá khóa học" })).toBeVisible();
  });
});

test("a learner's pages show their frame at once, then the content", async ({ page, lms }) => {
  await signIn(page.context(), lms.actors.learnerA);
  await page.goto("/vi/dashboard/settings/profile");
  const skeleton = page.locator("[data-slot=skeleton]:visible").first();
  const course = page.locator(`a[href="/vi/dashboard/${lms.ids.activeSlug}"]:visible`).first();
  await instant(page, async () => {
    await page.getByRole("link", { name: "Bảng điều khiển" }).first().click();
    await page.waitForURL("**/vi/dashboard");
    await expect(skeleton).toBeVisible();
    await expect(course).toHaveCount(0);
  });
  await expect(course).toBeVisible();
  await instant(page, async () => {
    await course.click();
    await page.waitForURL(`**/vi/dashboard/${lms.ids.activeSlug}`);
    await expect(skeleton).toBeVisible();
  });
  await expect(page.locator(`a[href*="${lms.ids.activeLesson}"]:visible`).first()).toBeVisible();
});
