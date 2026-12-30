import { readFileSync } from "node:fs";
import { join } from "node:path";

const root = process.cwd();

describe("auth command mutation boundaries", () => {
  it("keeps auth commands behind mutation hooks", () => {
    const loginSource = readFileSync(
      join(root, "src/app/[locale]/(auth)/login/_components/LoginForm.tsx"),
      "utf8",
    );
    const forgotSource = readFileSync(
      join(root, "src/app/[locale]/(auth)/forgot-password/page.tsx"),
      "utf8",
    );
    const verifySource = readFileSync(
      join(root, "src/app/[locale]/(auth)/verify-request/page.tsx"),
      "utf8",
    );

    expect(loginSource).toContain("useSignInEmailMutation");
    expect(loginSource).toContain("useSignUpEmailMutation");
    expect(loginSource).not.toContain("useTransition");
    expect(loginSource).not.toContain("browserApi");
    expect(forgotSource).toContain("useRequestPasswordResetMutation");
    expect(forgotSource).toContain("useResetPasswordMutation");
    expect(forgotSource).not.toContain("useTransition");
    expect(verifySource).toContain("useVerifyEmailMutation");
    expect(verifySource).toContain("useSignInCodeMutation");
    expect(verifySource).not.toContain("useTransition");
  });
});
