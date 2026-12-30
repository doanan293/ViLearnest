import { expect, signIn, test } from "./fixtures";

test("a learner edits their profile, and a wrong avatar file is refused", async ({ page, lms }) => {
  await signIn(page.context(), lms.actors.learnerA);
  await page.goto("/vi/dashboard/settings/profile");

  const avatar = page.getByLabel("Choose avatar image");
  await avatar.setInputFiles({
    name: "notes.txt",
    mimeType: "text/plain",
    buffer: Buffer.from("x"),
  });
  await expect(page.getByText("Please choose an image file")).toBeVisible();

  const name = page.getByLabel("Full name", { exact: true });
  await name.fill("Tên mới");
  await page.getByRole("button", { name: "Save changes" }).click();
  await expect(page.getByText("Profile saved")).toBeVisible();
  await page.reload();
  await expect(name).toHaveValue("Tên mới");
});
