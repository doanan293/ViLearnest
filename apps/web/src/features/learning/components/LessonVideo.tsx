import { BookIcon } from "lucide-react";
import { useTranslations } from "next-intl";
import { useLayoutEffect, useRef } from "react";
import { storageUrl } from "@/lib/storage-url";

/** The video of a lesson, or a note that there is none. */
export function LessonVideo({
  thumbnailKey,
  videoKey,
}: {
  thumbnailKey: string | null;
  videoKey: string | null;
}) {
  const t = useTranslations("dashboard");
  const player = useRef<HTMLVideoElement>(null);

  // Next.js hides the page that was left instead of removing it, and a hidden video plays on.
  useLayoutEffect(() => {
    const video = player.current;
    return () => video?.pause();
  }, []);

  if (!videoKey) {
    return (
      <div className="aspect-video bg-muted rounded-lg flex flex-col items-center justify-center">
        <BookIcon className="size-16 text-primary mb-4" />
        <p className="text-muted-foreground">{t("noVideo")}</p>
      </div>
    );
  }

  const url = storageUrl(videoKey);
  return (
    <div className="aspect-video bg-black rounded-lg relative overflow-hidden">
      <video
        // Another video needs a new player: it does not notice when its sources change.
        key={url}
        ref={player}
        className="w-full h-full object-cover"
        poster={storageUrl(thumbnailKey ?? "")}
        controls
      >
        <source src={url} type="video/mp4" />
        <source src={url} type="video/webm" />
        <source src={url} type="video/ogg" />
        <track kind="captions" label={t("noCaptions")} />
        {t("browserNoVideo")}
      </video>
    </div>
  );
}
