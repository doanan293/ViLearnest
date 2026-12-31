import { type Icon, IconBook, IconCategory, IconChartBar, IconClock } from "@tabler/icons-react";
import type { CourseDetail } from "@vilearnest/api-client";
import { CheckIcon } from "lucide-react";
import { useTranslations } from "next-intl";
import type { ReactNode } from "react";
import { Card, CardContent } from "@/components/ui/card";
import { categoryLabel, levelLabel } from "@/lib/course-labels";
import { countLessons } from "../lib/count-lessons";

const INCLUDED = ["fullLifetimeAccess", "accessMobileDesktop", "certificate"] as const;
const price = new Intl.NumberFormat("en-US", { style: "currency", currency: "USD" });

function Fact({ icon: Icon, label, value }: { icon: Icon; label: string; value: ReactNode }) {
  return (
    <div className="flex items-center gap-3">
      <div className="flex size-8 items-center justify-center rounded-full bg-primary/10 text-primary">
        <Icon className="size-4" />
      </div>
      <div>
        <p>{label}</p>
        <p className="text-sm text-muted-foreground">{value}</p>
      </div>
    </div>
  );
}

/** Price and contents of a course. `children` is the button to enroll. */
export function CourseOffer({ children, course }: { children: ReactNode; course: CourseDetail }) {
  const t = useTranslations("courses");
  const isFree = course.price === 0;

  return (
    <Card className="py-0">
      <CardContent className="p-6">
        <div className="flex items-center justify-between mb-6">
          <span className="text-lg font-medium">{t("price")}</span>
          <span className="text-2xl font-bold text-primary">
            {isFree ? t("free") : price.format(course.price)}
          </span>
        </div>
        <div className="mb-6 space-y-3 rounded-lg bg-muted p-4">
          <h4 className="font-medium">{t("whatYouWillGet")}</h4>
          <div className="flex flex-col gap-3">
            <Fact
              icon={IconClock}
              label={t("courseDuration")}
              value={t("hours", { count: course.duration })}
            />
            <Fact
              icon={IconChartBar}
              label={t("difficultyLevel")}
              value={levelLabel(t, course.level)}
            />
            <Fact
              icon={IconCategory}
              label={t("category")}
              value={categoryLabel(t, course.category)}
            />
            <Fact
              icon={IconBook}
              label={t("totalLessons")}
              value={`${countLessons(course)} ${t("lessons")}`}
            />
          </div>
        </div>
        <div className="mb-6 space-y-3">
          <h4>{t("courseIncludes")}</h4>
          <ul className="space-y-2">
            {INCLUDED.map((key) => (
              <li key={key} className="flex items-center gap-2 text-sm">
                <div className="rounded-full p-1 bg-green-500/10 text-green-500">
                  <CheckIcon className="size-3" />
                </div>
                <span>{t(key)}</span>
              </li>
            ))}
          </ul>
        </div>
        {children}
        {!isFree && (
          <p className="mt-3 text-center text-xs text-muted-foreground">
            {t("moneyBackGuarantee")}
          </p>
        )}
      </CardContent>
    </Card>
  );
}
