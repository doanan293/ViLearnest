import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, render, screen } from "@testing-library/react";
import type { UserProfile } from "@vilearnest/api-client";
import { AdminProfileSettingsClient } from "@/features/users/components/AdminProfileSettingsClient";
import { ProfileSettingsClient } from "@/features/users/components/ProfileSettingsClient";
import { queryKeys } from "@/lib/query-keys";
import { apiMock } from "../../support/api-mock";
import { EnglishTexts } from "../../support/intl";

jest.mock("@/lib/api/browser");
jest.mock("@/features/users/components/ProfileForm", () => ({
  ProfileForm: ({ profile }: { profile: UserProfile }) => <span>{profile.email}</span>,
}));
jest.mock("@/features/users/components/SettingsSidebar", () => ({ SettingsSidebar: () => null }));

const profile: UserProfile = {
  id: "user-1",
  name: "An Nguyen",
  email: "an@example.com",
  image: null,
  role: "user",
  createdAt: "2026-01-01T00:00:00.000Z",
  profile: null,
};

describe("profile settings", () => {
  it("loads the visitor's own profile in the browser", async () => {
    apiMock.GET.mockResolvedValue(profile);

    render(
      <QueryClientProvider client={new QueryClient()}>
        <ProfileSettingsClient />
      </QueryClientProvider>,
      { wrapper: EnglishTexts },
    );

    expect(await screen.findByText("an@example.com")).toBeInTheDocument();
    expect(apiMock.GET).toHaveBeenCalledWith("/api/v1/profile/me");
  });

  it("shows an admin the saved name in the heading", async () => {
    const queryClient = new QueryClient();
    apiMock.GET.mockResolvedValue(profile);
    render(
      <QueryClientProvider client={queryClient}>
        <AdminProfileSettingsClient userId="user-1" />
      </QueryClientProvider>,
      { wrapper: EnglishTexts },
    );
    expect(await screen.findByText("Editing An Nguyen (an@example.com)")).toBeInTheDocument();

    act(() => {
      queryClient.setQueryData(queryKeys.profile.adminUser("user-1"), { ...profile, name: "An" });
    });

    expect(await screen.findByText("Editing An (an@example.com)")).toBeInTheDocument();
  });
});
