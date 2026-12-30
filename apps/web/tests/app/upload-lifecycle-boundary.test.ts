import { readFileSync } from "node:fs";
import { join } from "node:path";

const root = process.cwd();

describe("upload lifecycle boundary", () => {
  it("keeps direct storage API calls inside shared mutation hooks", () => {
    const hookSource = readFileSync(
      join(root, "src/components/file-uploader/use-file-upload-mutations.ts"),
      "utf8",
    );
    const uploaderSource = readFileSync(
      join(root, "src/components/file-uploader/Uploader.tsx"),
      "utf8",
    );
    const avatarSource = readFileSync(
      join(root, "src/features/users/components/ProfileAvatarUploader.tsx"),
      "utf8",
    );

    expect(hookSource).toContain("/api/v1/storage/uploads");
    expect(hookSource).toContain("/api/v1/storage/files");
    expect(uploaderSource).toContain("useFileUploadMutation");
    expect(uploaderSource).toContain("useDeleteFileMutation");
    expect(uploaderSource).not.toContain("browserApi");
    expect(avatarSource).toContain("useFileUploadMutation");
    expect(avatarSource).not.toContain("browserApi");
  });
});
