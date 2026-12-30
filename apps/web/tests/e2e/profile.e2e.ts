import { expect, signIn, test } from "./fixtures";

test("a learner edits their profile, and a wrong avatar file is refused", async ({ page, lms }) => {
  await signIn(page.context(), lms.actors.learnerA);
  await page.goto("/vi/dashboard/settings/profile");

  // The button does nothing until the page is ready, so press it like a person would: again.
  await expect(async () => {
    const chooser = page.waitForEvent("filechooser", { timeout: 1000 });
    await page.getByRole("button", { name: "Tải lên" }).click();
    await (await chooser).setFiles({
      name: "notes.txt",
      mimeType: "text/plain",
      buffer: Buffer.from("x"),
    });
  }).toPass();
  await expect(page.getByText("Hãy chọn một tệp ảnh")).toBeVisible();

  const name = page.getByLabel("Họ và tên", { exact: true });
  await name.fill("Tên mới");
  await page.getByRole("button", { name: "Lưu thay đổi" }).click();
  await expect(page.getByText("Đã lưu hồ sơ")).toBeVisible();
  await page.reload();
  await expect(name).toHaveValue("Tên mới");
});
