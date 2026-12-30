import { render } from "@testing-library/react";
import { Activity } from "react";
import { LessonVideo } from "@/features/learning/components/LessonVideo";
import { EnglishTexts } from "../../support/intl";

it("stops when the learner goes to another page, which only hides this one", () => {
  const pause = jest.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation();
  const page = (mode: "visible" | "hidden") => (
    <Activity mode={mode}>
      <LessonVideo videoKey="lesson.mp4" thumbnailKey="lesson.png" />
    </Activity>
  );
  const { rerender } = render(page("visible"), { wrapper: EnglishTexts });
  expect(pause).not.toHaveBeenCalled();

  rerender(page("hidden"));

  expect(pause).toHaveBeenCalledTimes(1);
});
