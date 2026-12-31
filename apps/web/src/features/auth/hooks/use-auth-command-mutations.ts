import { useMutation, useQueryClient } from "@tanstack/react-query";
import type {
  CodeBody,
  PasswordSignInBody,
  ResetPasswordBody,
  SendCodeBody,
  SignUpBody,
  SocialSignInBody,
  VerifyEmailBody,
} from "@vilearnest/api-client";
import { useRef } from "react";
import { browserApi } from "@/lib/api/browser";

function normalizeEmail(email: string) {
  return email.trim().toLowerCase();
}

/** A new session changes what almost every query answers. */
function useRefreshAfterSignIn() {
  const queryClient = useQueryClient();
  return () => {
    void queryClient.invalidateQueries();
  };
}

/** Starts signing in with Google or GitHub. The answer holds the address to go to. */
export function useSocialSignInMutation() {
  return useMutation({
    mutationFn: (body: SocialSignInBody) =>
      browserApi.POST("/api/v1/auth/sign-in/social", { body }),
  });
}

/** Signs in with an email address and a password. */
export function useSignInEmailMutation() {
  return useMutation({
    mutationFn: (body: PasswordSignInBody) =>
      browserApi.POST("/api/v1/auth/sign-in/password", { body }),
    onSuccess: useRefreshAfterSignIn(),
  });
}

/**
 * Creates an account and sends the code that confirms its email address. The account stays when the
 * code cannot be sent, so that is not an error: the next page can send another one.
 */
export function useSignUpEmailMutation() {
  return useMutation({
    mutationFn: async ({ name, password, ...input }: SignUpBody) => {
      const email = normalizeEmail(input.email);
      const { exists } = await browserApi.POST("/api/v1/auth/email-exists", { body: { email } });
      if (exists) return { email, isNew: false, isCodeSent: false };

      await browserApi.POST("/api/v1/auth/sign-up", { body: { email, name, password } });
      try {
        await browserApi.POST("/api/v1/auth/codes", { body: { email, purpose: "verify-email" } });
        return { email, isNew: true, isCodeSent: true };
      } catch {
        return { email, isNew: true, isCodeSent: false };
      }
    },
  });
}

/** Sends a new code to somebody who waits for one. */
export function useSendCodeMutation() {
  return useMutation({
    mutationFn: (body: SendCodeBody) => browserApi.POST("/api/v1/auth/codes", { body }),
  });
}

/** Sends a code for choosing a new password. */
export function useRequestPasswordResetMutation() {
  return useMutation({
    mutationFn: async (input: { email: string }) => {
      const email = normalizeEmail(input.email);
      await browserApi.POST("/api/v1/auth/codes", { body: { email, purpose: "reset-password" } });
      return { email };
    },
  });
}

/** Replaces the password with the help of an emailed code. */
export function useResetPasswordMutation() {
  return useMutation({
    mutationFn: ({ email, ...body }: ResetPasswordBody) =>
      browserApi.POST("/api/v1/auth/reset-password", {
        body: { ...body, email: normalizeEmail(email) },
      }),
  });
}

/**
 * Confirms the email address of a new account with an emailed code, and signs in. A code works
 * once, so another try after a failed sign-in only signs in.
 */
export function useVerifyEmailMutation() {
  const confirmedEmail = useRef<string>(undefined);

  return useMutation({
    mutationFn: async (body: VerifyEmailBody) => {
      const { email, password } = body;
      if (confirmedEmail.current !== email) {
        await browserApi.POST("/api/v1/auth/verify-email", { body });
        confirmedEmail.current = email;
      }
      await browserApi.POST("/api/v1/auth/sign-in/password", { body: { email, password } });
    },
    onSuccess: useRefreshAfterSignIn(),
  });
}

/** Signs in with an emailed code. */
export function useSignInCodeMutation() {
  return useMutation({
    mutationFn: (body: CodeBody) => browserApi.POST("/api/v1/auth/sign-in/code", { body }),
    onSuccess: useRefreshAfterSignIn(),
  });
}
