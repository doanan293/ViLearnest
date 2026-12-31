"use client";

import type { UserProfile } from "@vilearnest/api-client";
import { useTranslations } from "next-intl";
import type { ReactNode } from "react";
import { useForm } from "react-hook-form";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useFormResolver } from "@/hooks/use-form-resolver";
import { useIsHydrated } from "@/hooks/use-is-hydrated";
import { useUpdateProfileMutation } from "../hooks/use-update-profile-mutation";
import { toFormValues } from "../lib/profile-form-values";
import {
  type ProfileSchemaInput,
  type ProfileSchemaType,
  profileSchema,
} from "../lib/profile-schema";
import { ProfileAvatarUploader } from "./ProfileAvatarUploader";
import { DateOfBirthField, Field, GenderField, LongTextField, TextField } from "./ProfileFields";

const SECTIONS = {
  contact: ["phoneNumber", "country", "province", "district", "ward", "addressLine"],
  social: ["facebookUrl", "linkedinUrl", "githubUrl", "websiteUrl"],
  work: ["occupation", "organization", "education"],
} as const;

function Section({ children, title }: { children: ReactNode; title: string }) {
  return (
    <section className="space-y-4">
      <h2 className="text-lg font-semibold">{title}</h2>
      {children}
    </section>
  );
}

interface ProfileFormProps {
  profile: UserProfile;
  /** Set when an admin edits somebody else's profile. */
  userId?: string;
}

export function ProfileForm({ profile, userId }: ProfileFormProps) {
  const isHydrated = useIsHydrated();
  const t = useTranslations("profile");
  const updateProfile = useUpdateProfileMutation(userId);
  const { control, handleSubmit, setValue, watch } = useForm<
    ProfileSchemaInput,
    unknown,
    ProfileSchemaType
  >({
    resolver: useFormResolver(profileSchema),
    defaultValues: toFormValues(profile),
  });

  function onSubmit(values: ProfileSchemaType) {
    updateProfile.mutate(values, { onSuccess: () => toast.success(t("saved")) });
  }

  return (
    <form onSubmit={handleSubmit(onSubmit)} className="space-y-8">
      <Section title={t("sections.basic")}>
        <ProfileAvatarUploader
          value={watch("image") ?? null}
          name={watch("name")}
          email={profile.email}
          userId={userId}
          onChange={(value) => setValue("image", value, { shouldDirty: true })}
        />
        <div className="grid gap-4 md:grid-cols-2">
          <TextField control={control} name="name" />
          <Field id="email" label={t("fields.email")}>
            <Input id="email" value={profile.email} readOnly aria-readonly="true" />
          </Field>
          <DateOfBirthField control={control} />
          <GenderField control={control} />
        </div>
        <LongTextField control={control} name="bio" rows={4} />
      </Section>
      {(["contact", "social", "work"] as const).map((section) => (
        <Section key={section} title={t(`sections.${section}`)}>
          <div className="grid gap-4 md:grid-cols-2">
            {SECTIONS[section].map((name) => (
              <TextField key={name} control={control} name={name} />
            ))}
          </div>
        </Section>
      ))}
      <Button type="submit" disabled={updateProfile.isPending || !isHydrated}>
        {updateProfile.isPending ? t("saving") : t("save")}
      </Button>
    </form>
  );
}
