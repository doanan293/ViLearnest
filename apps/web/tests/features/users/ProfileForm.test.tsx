import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { UserProfile } from "@vilearnest/api-client";
import { ApiError } from "@vilearnest/api-client";
import type React from "react";
import { toast } from "sonner";
import { QueryProvider } from "@/components/providers/query-provider";
import { ProfileForm } from "@/features/users/components/ProfileForm";
import { queryKeys } from "@/lib/query-keys";
import en from "@/messages/en.json";
import { apiMock } from "../../support/api-mock";
import { EnglishTexts } from "../../support/intl";

jest.mock("sonner", () => ({
  toast: {
    error: jest.fn(),
    success: jest.fn(),
  },
}));

jest.mock("@/features/users/components/ProfileAvatarUploader", () => ({
  ProfileAvatarUploader: () => <div>Avatar uploader</div>,
}));

jest.mock("@/lib/api/browser");

const profile: UserProfile = {
  id: "user-1",
  name: "An Nguyen",
  email: "an@example.com",
  image: null,
  role: "user",
  createdAt: "2026-01-01T00:00:00.000Z",
  profile: {
    dateOfBirth: "1995-04-12T00:00:00.000Z",
    gender: "Male",
    phoneNumber: null,
    phoneVerified: false,
    country: null,
    province: null,
    district: null,
    ward: null,
    addressLine: null,
    bio: null,
    facebookUrl: null,
    linkedinUrl: null,
    githubUrl: null,
    websiteUrl: null,
    occupation: null,
    organization: null,
    education: null,
  },
};

function renderWithClient(ui: React.ReactElement) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  render(<QueryClientProvider client={queryClient}>{ui}</QueryClientProvider>, {
    wrapper: EnglishTexts,
  });
  return queryClient;
}

describe("ProfileForm", () => {
  afterEach(() => {
    jest.clearAllMocks();
  });

  it("uses shadcn controls for date of birth and gender", async () => {
    const user = userEvent.setup();

    renderWithClient(<ProfileForm profile={profile} />);

    expect(screen.queryByDisplayValue("1995-04-12")).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: /date of birth/i })).toHaveTextContent(
      "April 12, 1995",
    );

    const gender = screen.getByRole("combobox", { name: /gender/i });
    expect(gender).toHaveTextContent("Male");

    await user.click(gender);

    expect(await screen.findByRole("option", { name: "Male" })).toBeInTheDocument();
    expect(screen.getByRole("option", { name: "Female" })).toBeInTheDocument();
    expect(screen.queryByRole("option", { name: /other/i })).not.toBeInTheDocument();
  });

  it.each(["Full name", "Email", "Bio", "Occupation"])(
    "ties the label %s to its field",
    (label) => {
      renderWithClient(<ProfileForm profile={profile} />);

      expect(screen.getByLabelText(label)).toHaveRole("textbox");
    },
  );

  it("submits selected gender and date as profile schema values", async () => {
    const user = userEvent.setup();
    apiMock.PUT.mockResolvedValue(profile);

    renderWithClient(<ProfileForm profile={profile} />);

    await user.click(screen.getByRole("button", { name: /date of birth/i }));
    await user.click(await screen.findByRole("button", { name: /April 15/i }));
    await user.click(screen.getByRole("combobox", { name: /gender/i }));
    await user.click(await screen.findByRole("option", { name: "Female" }));
    await user.click(screen.getByRole("button", { name: "Save changes" }));

    await waitFor(() =>
      expect(apiMock.PUT).toHaveBeenCalledWith("/api/v1/profile/me", {
        body: expect.objectContaining({
          dateOfBirth: "1995-04-15",
          gender: "Female",
        }),
      }),
    );
  });

  it("saves somebody else's profile as an admin and shows it everywhere", async () => {
    const user = userEvent.setup();
    const saved = { ...profile, name: "An Saved" };
    apiMock.PUT.mockResolvedValue(saved);
    const queryClient = renderWithClient(<ProfileForm profile={profile} userId="user-1" />);

    await user.click(screen.getByRole("button", { name: "Save changes" }));

    await waitFor(() =>
      expect(queryClient.getQueryData(queryKeys.profile.adminUser("user-1"))).toEqual(saved),
    );
    expect(apiMock.PUT).toHaveBeenCalledWith("/api/v1/admin/users/{user_id}/profile", {
      params: { path: { user_id: "user-1" } },
      body: expect.objectContaining({ name: "An Nguyen" }),
    });
  });

  it("asks to sign in again when the session ended, and keeps what was typed", async () => {
    const user = userEvent.setup();
    apiMock.PUT.mockRejectedValue(new ApiError(401, "SESSION_REQUIRED", "Sign in first"));
    render(
      <EnglishTexts>
        <QueryProvider>
          <ProfileForm profile={profile} />
        </QueryProvider>
      </EnglishTexts>,
    );

    const name = screen.getByDisplayValue("An Nguyen");
    await user.clear(name);
    await user.type(name, "A new name");
    await user.click(screen.getByRole("button", { name: "Save changes" }));

    await waitFor(() => expect(toast.error).toHaveBeenCalledWith(en.errors.codes.SESSION_REQUIRED));
    expect(name).toHaveValue("A new name");
    expect(toast.success).not.toHaveBeenCalled();
  });
});

describe("birthday and gender", () => {
  const sentBody = () => apiMock.PUT.mock.calls[0]?.[1]?.body;

  beforeEach(() => {
    jest.clearAllMocks();
    apiMock.PUT.mockResolvedValue(profile);
  });

  it("can be removed again", async () => {
    const user = userEvent.setup();
    renderWithClient(<ProfileForm profile={profile} />);

    await user.click(screen.getByRole("button", { name: /date of birth/i }));
    await user.click(await screen.findByRole("button", { name: "Remove date" }));
    await user.click(screen.getByRole("combobox", { name: /gender/i }));
    await user.click(await screen.findByRole("option", { name: "Not specified" }));
    await user.click(screen.getByRole("button", { name: "Save changes" }));

    await waitFor(() => expect(apiMock.PUT).toHaveBeenCalled());
    expect(sentBody()).toMatchObject({ dateOfBirth: null, gender: null });
  });

  it("offers every year since 1900", async () => {
    const user = userEvent.setup();
    renderWithClient(<ProfileForm profile={profile} />);

    await user.click(screen.getByRole("button", { name: /date of birth/i }));
    const year = await screen.findByRole("combobox", { name: /year/i });

    expect(year).toHaveValue("1995");
    expect(year.querySelector("option")).toHaveValue("1900");
  });

  it("keeps a gender that the form does not offer", async () => {
    const user = userEvent.setup();
    const details = { ...(profile.profile as NonNullable<UserProfile["profile"]>) };
    renderWithClient(
      <ProfileForm profile={{ ...profile, profile: { ...details, gender: "Other" } }} />,
    );

    expect(screen.getByRole("combobox", { name: /gender/i })).toHaveTextContent("Other");
    await user.click(screen.getByRole("button", { name: "Save changes" }));

    await waitFor(() => expect(apiMock.PUT).toHaveBeenCalled());
    expect(sentBody()).toMatchObject({ gender: "Other" });
  });
});
