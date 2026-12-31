import type { Page } from "@playwright/test";
import { callApi, expect, signIn, test } from "./fixtures";

const SLOW_SCRIPT_MS = 1500;

async function fillSignIn(page: Page, address: string, password: string) {
  // The page that was just left is still there, hidden.
  const email = page.getByLabel("Email", { exact: true });
  await email.filter({ visible: true }).fill(address);
  await page.getByLabel("Mật khẩu", { exact: true }).filter({ visible: true }).fill(password);
  await page.getByRole("button", { name: "Đăng nhập", exact: true }).click();
}

test("email login keeps the learner session after reloading the dashboard", async ({
  page,
  lms,
}) => {
  const { email, password, id } = lms.actors.learnerA;
  await page.goto("/vi/login");
  await fillSignIn(page, email, "wrong-password");
  await expect(page.getByText("Email hoặc mật khẩu không đúng.")).toBeVisible();

  await fillSignIn(page, email, password);
  await expect(page).toHaveURL(/\/vi$/);
  await page.goto("/vi/dashboard");
  await page.reload();
  await expect(page).toHaveURL(/\/vi\/dashboard/);
  const session = await callApi(page, "/api/v1/auth/session");
  expect(session.body.user.id).toBe(id);
});

test("signing in works for somebody who is faster than the page", async ({ page, lms }) => {
  const { email, password } = lms.actors.learnerA;
  await page.route("**/_next/static/**/*.js", async (route) => {
    await new Promise((resolve) => setTimeout(resolve, SLOW_SCRIPT_MS));
    await route.continue();
  });
  await page.goto("/vi/login?next=%2Fcourses", { waitUntil: "commit" });
  await fillSignIn(page, email, password);
  await expect(page).toHaveURL(/\/vi\/courses$/);
});

test("a new learner signs up, enters the emailed code and signs in", async ({
  page,
  lms,
  readCode,
}) => {
  const email = `test-${lms.scope}-new@example.com`;
  const password = "Brand-New-123!";
  await page.goto("/vi/login?tab=signup");
  await page.getByLabel("Họ và tên").fill("Người học mới");
  await page.getByLabel("Email", { exact: true }).fill(email);
  await page.getByLabel("Mật khẩu", { exact: true }).fill(password);
  await page.getByLabel("Xác nhận mật khẩu").fill(password);
  await page.getByRole("button", { name: "Tạo tài khoản" }).click();

  await expect(page).toHaveURL(/\/vi\/verify-request/);
  await page
    .getByRole("textbox")
    .first()
    .fill(await readCode(email, "verify-email"));
  const confirm = page.getByRole("button", { name: "Xác minh email" });
  await page.getByLabel("Mật khẩu bạn vừa đăng ký").fill("somebody-else");
  await confirm.click();
  await expect(page.getByText("Email hoặc mật khẩu không đúng")).toBeVisible();
  await page.getByLabel("Mật khẩu bạn vừa đăng ký").fill(password);
  await confirm.click();
  await expect(page).toHaveURL(/\/vi$/);
  await page.goto("/vi/dashboard");
  await expect(page).toHaveURL(/\/vi\/dashboard/);
});

test("a learner who forgot their password chooses a new one", async ({ page, lms, readCode }) => {
  const { email } = lms.actors.learnerA;
  const password = "Changed-Pass-123!";
  await page.goto("/vi/forgot-password");
  await page.getByLabel("Email", { exact: true }).fill(email);
  await page.getByRole("button", { name: "Gửi mã đặt lại" }).click();

  const codeInput = page.getByLabel("Mã xác minh");
  await expect(codeInput).toBeVisible();
  await codeInput.fill(await readCode(email, "reset-password"));
  await page.getByLabel("Mật khẩu mới").fill(password);
  await page.getByLabel("Xác nhận mật khẩu").fill(password);
  await page.getByRole("button", { name: "Đặt lại mật khẩu" }).click();

  await expect(page).toHaveURL(/\/vi\/login/);
  await fillSignIn(page, email, password);
  await expect(page).toHaveURL(/\/vi$/);
});

test("a phone shows the way to sign in and the menu, without scrolling sideways", async ({
  page,
}) => {
  await page.setViewportSize({ width: 360, height: 740 });
  await page.goto("/vi");
  await expect(page.getByRole("link", { name: "Đăng nhập" })).toBeInViewport({ ratio: 1 });
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow).toBe(0);

  await page.getByRole("button", { name: "Mở menu" }).click();
  await page.getByRole("menuitem", { name: "Khóa học" }).click();
  await expect(page).toHaveURL(/\/vi\/courses$/);
});

test("the admin area is closed to visitors and learners", async ({ page, lms }) => {
  await page.goto("/vi/admin");
  await expect(page).toHaveURL(/\/vi\/login/);

  await signIn(page.context(), lms.actors.learnerA);
  await page.goto("/vi/admin");
  await expect(page).toHaveURL(/\/vi\/not-admin/);
});

test("what a person saw and typed is gone after they sign out", async ({ page, lms }) => {
  const { email, password } = lms.actors.learnerA;
  await page.goto("/vi/login");
  await fillSignIn(page, email, password);
  await expect(page).toHaveURL(/\/vi$/);
  await expect(page.locator("input[type=password]")).toHaveValue("");

  await page.getByRole("link", { name: "Bảng điều khiển" }).click();
  await expect(page.getByText("Bruno Active Course Fixture (vi)").first()).toBeVisible();
  await page.getByRole("button", { name: email }).click();
  await page.getByRole("menuitem", { name: "Đăng xuất" }).click();
  await expect(page.getByRole("link", { name: "Đăng nhập" })).toBeVisible();
  expect(await page.content()).not.toContain(email);

  await page.goBack();
  await expect(page).toHaveURL(/\/vi\/login/);
  await expect(page.getByText(email)).toHaveCount(0);
});
