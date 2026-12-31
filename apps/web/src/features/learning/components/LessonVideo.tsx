import { BookIcon } from "lucide-react";
import { useTranslations } from "next-intl";
import { storageUrl } from "@/lib/storage-url";

/**
 * Next.js hides the page that was left instead of removing it, and a hidden video plays on. React
 * calls this for every player, and the function that it returns when the player is hidden, replaced
 * or removed.
 */
function pauseWhenLeft(player: HTMLVideoElement) {
  return () => player.pause();
}

/** The video of a lesson, or a note that there is none. */
export function LessonVideo({
  thumbnailKey,
  videoKey,
}: {
  thumbnailKey: string | null;
  videoKey: string | null;
}) {
  const t = useTranslations("dashboard");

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
        ref={pauseWhenLeft}
        className="w-full h-full object-cover"
        poster={thumbnailKey ? storageUrl(thumbnailKey) : undefined}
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
