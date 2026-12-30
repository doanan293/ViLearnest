import { z } from "zod";

/** What the API accepts, in characters. */
export const PASSWORD_LENGTH = { min: 8, max: 128 };
const CODE_LENGTH = 6;

const email = z.email({ message: "email" });
const password = z
  .string()
  .min(PASSWORD_LENGTH.min, { message: `tooShort:${PASSWORD_LENGTH.min}` })
  .max(PASSWORD_LENGTH.max, { message: `tooLong:${PASSWORD_LENGTH.max}` });

/** The form that asks for a reset code. */
export const forgotPasswordRequestSchema = z.object({ email });

/** The form that sets a new password. */
export const resetPasswordSchema = z
  .object({
    email,
    otp: z.string().length(CODE_LENGTH, { message: `code:${CODE_LENGTH}` }),
    password,
    confirmPassword: z.string(),
  })
  .refine((data) => data.password === data.confirmPassword, {
    message: "passwordsDoNotMatch",
    path: ["confirmPassword"],
  });

export type ForgotPasswordRequestSchemaType = z.infer<typeof forgotPasswordRequestSchema>;
export type ResetPasswordSchemaType = z.infer<typeof resetPasswordSchema>;
