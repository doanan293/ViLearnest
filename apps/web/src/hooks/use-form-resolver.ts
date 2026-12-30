import { zodResolver } from "@hookform/resolvers/zod";
import { useTranslations } from "next-intl";
import { useMemo } from "react";
import type { FieldError, FieldErrors, FieldValues, Resolver } from "react-hook-form";
import type { z } from "zod";

/**
 * Checks a form with a schema. The messages of the schema are keys of the "validation" texts,
 * with a limit after a colon when the text names one: "tooLong:100".
 */
export function useFormResolver<Input extends FieldValues, Output>(
  schema: z.ZodType<Output, Input>,
): Resolver<Input, unknown, Output> {
  const t = useTranslations("validation");

  return useMemo(() => {
    const check = zodResolver(schema);
    const translate = (message = "") => {
      const [key = "", limit = ""] = message.split(":");
      return t.has(key) ? t(key, { limit }) : t("invalid");
    };

    return async (values, context, options) => {
      const result = await check(values, context, options);
      const errors = Object.entries(result.errors as Record<string, FieldError>);
      if (errors.length === 0) return result;
      const translated = errors.map(([field, error]) => [
        field,
        { ...error, message: translate(error.message) },
      ]);
      return { values: {}, errors: Object.fromEntries(translated) as FieldErrors<Input> };
    };
  }, [schema, t]);
}
