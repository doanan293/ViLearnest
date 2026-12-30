import { z } from "zod";

/** What the API accepts, in characters. */
export const PASSWORD_LENGTH = { min: 8, max: 128 };
const CODE_LENGTH = 6;

const email = z.email({ message: "Enter a valid email address" });
const password = z
  .string()
  .min(PASSWORD_LENGTH.min, { message: "Password must be at least 8 characters" })
  .max(PASSWORD_LENGTH.max, { message: "Password must be at most 128 characters" });

/** The form that asks for a reset code. */
export const forgotPasswordRequestSchema = z.object({ email });

/** The form that sets a new password. */
export const resetPasswordSchema = z
  .object({
    email,
    otp: z.string().length(CODE_LENGTH, { message: "Enter the 6-digit code" }),
    password,
    confirmPassword: z.string(),
  })
  .refine((data) => data.password === data.confirmPassword, {
    message: "Passwords do not match",
    path: ["confirmPassword"],
  });

export type ForgotPasswordRequestSchemaType = z.infer<typeof forgotPasswordRequestSchema>;
export type ResetPasswordSchemaType = z.infer<typeof resetPasswordSchema>;
