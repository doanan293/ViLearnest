import { render, screen } from "@testing-library/react";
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

it("stops the video that was replaced, and then the new one", () => {
  const stopped: string[] = [];
  jest.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(function pause(
    this: HTMLMediaElement,
  ) {
    stopped.push(this.querySelector("source")?.getAttribute("src")?.split("/").pop() ?? "");
  });
  const page = (videoKey: string) => <LessonVideo videoKey={videoKey} thumbnailKey={null} />;
  const { rerender, unmount } = render(page("old.mp4"), { wrapper: EnglishTexts });
  rerender(page("old.mp4"));
  expect(stopped).toEqual([]);

  rerender(page("new.mp4"));
  expect(stopped).toEqual(["old.mp4"]);
  unmount();
  expect(stopped).toEqual(["old.mp4", "new.mp4"]);
});

it("asks the storage for no picture when there is none", () => {
  const { container } = render(<LessonVideo videoKey="a.mp4" thumbnailKey={null} />, {
    wrapper: EnglishTexts,
  });
  expect(container.querySelector("video")).not.toHaveAttribute("poster");
  expect(screen.queryByRole("img")).not.toBeInTheDocument();
});
