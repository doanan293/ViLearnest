import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { Activity } from "react";
import { ResetOnLeave } from "@/components/general/ResetOnLeave";

function Page({ isShown }: { isShown: boolean }) {
  return (
    <Activity mode={isShown ? "visible" : "hidden"}>
      <input aria-label="kept" />
      <ResetOnLeave>
        <input aria-label="forgotten" />
      </ResetOnLeave>
    </Activity>
  );
}

it("empties a form when the page is hidden, while the page itself is kept", async () => {
  const user = userEvent.setup();
  const { rerender } = render(<Page isShown />);
  await user.type(screen.getByLabelText("kept"), "text");
  await user.type(screen.getByLabelText("forgotten"), "password");

  rerender(<Page isShown={false} />);
  expect(screen.getByLabelText("forgotten")).toHaveValue("");

  rerender(<Page isShown />);
  expect(screen.getByLabelText("kept")).toHaveValue("text");
  expect(screen.getByLabelText("forgotten")).toHaveValue("");
});
