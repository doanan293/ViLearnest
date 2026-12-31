/** @jest-environment node */
import { renderToStaticMarkup } from "react-dom/server";
import { PendingButton } from "@/features/auth/components/IconInputField";
import { SubmitButton } from "@/features/auth/components/SubmitButton";

it.each([
  <SubmitButton key="sign-in" isPending={false} label="Send" pendingLabel="Sending" />,
  <PendingButton key="password" isPending={false} label="Send" />,
])("a form cannot be sent before the page answers", (button) => {
  expect(renderToStaticMarkup(button)).toMatch(/<button[^>]* disabled=""/);
});
