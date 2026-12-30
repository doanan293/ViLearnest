import { expect, signIn, test } from "./fixtures";

test("a learner edits their profile, and a wrong avatar file is refused", async ({ page, lms }) => {
  await signIn(page.context(), lms.actors.learnerA);
  await page.goto("/vi/dashboard/settings/profile");

  const avatar = page.getByLabel("Chọn ảnh đại diện");
  await avatar.setInputFiles({
    name: "notes.txt",
    mimeType: "text/plain",
    buffer: Buffer.from("x"),
  });
  await expect(page.getByText("Hãy chọn một tệp ảnh")).toBeVisible();

  const name = page.getByLabel("Họ và tên", { exact: true });
  await name.fill("Tên mới");
  await page.getByRole("button", { name: "Lưu thay đổi" }).click();
  await expect(page.getByText("Đã lưu hồ sơ")).toBeVisible();
  await page.reload();
  await expect(name).toHaveValue("Tên mới");
});
