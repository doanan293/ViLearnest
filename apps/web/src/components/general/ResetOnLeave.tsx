"use client";
import { Fragment, type ReactNode, useLayoutEffect, useState } from "react";

/**
 * Forgets what was typed inside once the visitor leaves the page. Next.js only hides a page that
 * was left, so without this a form comes back with its old values, passwords included.
 */
export function ResetOnLeave({ children }: { children: ReactNode }) {
  const [visit, setVisit] = useState(0);

  // React cleans effects up when it hides a page.
  useLayoutEffect(() => () => setVisit((count) => count + 1), []);

  return <Fragment key={visit}>{children}</Fragment>;
}
