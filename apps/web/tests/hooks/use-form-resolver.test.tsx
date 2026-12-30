import { renderHook } from "@testing-library/react";
import { NextIntlClientProvider } from "next-intl";
import type { ReactNode } from "react";
import { z } from "zod";
import { forgotPasswordRequestSchema, resetPasswordSchema } from "@/features/auth/lib/schemas";
import { courseSchema, lessonSchema } from "@/features/course-admin/lib/course-schemas";
import { profileSchema } from "@/features/users/lib/profile-schema";
import { useFormResolver } from "@/hooks/use-form-resolver";
import en from "@/messages/en.json";
import vi from "@/messages/vi.json";

const wrapper = ({ children }: { children: ReactNode }) => (
  <NextIntlClientProvider locale="vi" messages={vi}>
    {children}
  </NextIntlClientProvider>
);

const options = { fields: {}, shouldUseNativeValidation: false };

it("shows the message of a field in the language of the page, with its limit", async () => {
  const { result } = renderHook(() => useFormResolver(profileSchema), { wrapper });

  const { errors } = await result.current({ name: "", bio: "a".repeat(501) }, undefined, options);

  expect(errors.name?.message).toBe("Không được để trống");
  expect(errors.bio?.message).toBe("Tối đa 500 ký tự");
});

it("has a text for a message that the schema did not choose", async () => {
  const { result } = renderHook(() => useFormResolver(z.object({ age: z.number() })), { wrapper });

  const { errors } = await result.current({ age: "x" } as never, undefined, options);

  expect(errors.age?.message).toBe("Hãy kiểm tra lại giá trị này");
});

it("passes the checked values on", async () => {
  const { result } = renderHook(() => useFormResolver(forgotPasswordRequestSchema), { wrapper });

  await expect(
    result.current({ email: "an@example.com" }, undefined, options),
  ).resolves.toMatchObject({ values: { email: "an@example.com" }, errors: {} });
});

const long = "a".repeat(5000);
const wrong = {
  email: "x",
  otp: "1",
  password: "1",
  confirmPassword: "2",
  name: long,
  titleEn: "a",
  titleVi: long,
  nameEn: long,
  smallDescriptionEn: long,
  fileKey: "",
  slug: "a",
  price: 0,
  duration: 999,
  dateOfBirth: "2999-01-01",
  phoneNumber: "x",
  websiteUrl: "http://",
};

it.each(Object.entries({ resetPasswordSchema, courseSchema, lessonSchema, profileSchema }))(
  "%s only uses messages that exist",
  (_name, schema) => {
    const messages = schema.safeParse(wrong).error?.issues.map(({ message }) => message) ?? [];
    const chosen = messages.filter((message) => /^\w+(:\d+)?$/.test(message));

    expect(chosen.length).toBeGreaterThan(0);
    for (const message of chosen) {
      expect(Object.keys(en.validation)).toContain(message.split(":")[0]);
    }
  },
);
