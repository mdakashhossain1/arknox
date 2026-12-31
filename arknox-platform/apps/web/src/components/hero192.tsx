import { ArrowRight01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { cn } from "@/lib/utils";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Pic } from "@/components/ui/pic";
import type { PhotoData } from "@/data/photos";

interface Button {
  text: string;
  url: string;
  icon?: React.ReactNode;
}
interface Buttons {
  primary?: Button;
  secondary?: Button;
}
interface Badge {
  text: string;
  announcement?: string;
  url?: string;
}

interface Hero192Props {
  badge?: Badge;
  heading: string;
  description: string;
  buttons?: Buttons;
  photo: PhotoData;
  photoAlt: string;
  byline?: string;
  className?: string;
}

const Hero192 = ({ badge, heading, description, buttons, photo, photoAlt, byline, className }: Hero192Props) => {

  return (
    <section className={cn("py-12 md:py-16 lg:py-32", className)}>
      <div className="wrap mx-auto">
        <div className="mx-auto mb-12 flex max-w-5xl flex-col items-center gap-6">
          {badge && (
            <a
              href={badge.url ?? "#"}
              className="flex max-w-full min-w-0 items-center gap-2 rounded-full bg-surface py-1 pe-4 ps-1"
            >
              <Badge variant="outline" className="shrink-0 bg-background">
                {badge.text}
              </Badge>
              {badge.announcement && (
                <div className="flex min-w-0 flex-1 items-center gap-1">
                  <p className="min-w-0 truncate text-xs font-semibold md:overflow-visible md:text-sm md:text-clip md:whitespace-normal">
                    {badge.announcement}
                  </p>
                  <HugeiconsIcon icon={ArrowRight01Icon} className="rtl:-scale-x-100 size-4 shrink-0" />
                </div>
              )}
            </a>
          )}
          <h1 className="mx-auto max-w-xl text-center text-4xl font-semibold tracking-tight text-pretty md:text-5xl lg:max-w-3xl lg:text-6xl">
            {heading}
          </h1>
          <p className="mx-auto max-w-5xl text-center text-lg text-balance text-muted-foreground md:text-xl">
            {description}
          </p>
          <div className="flex w-full flex-col gap-2 sm:flex-row sm:justify-center">
            {buttons?.primary && (
              <Button size="lg" asChild className="w-full sm:w-auto">
                <a href={buttons.primary.url}>
                  {buttons.primary.text}
                  <HugeiconsIcon icon={ArrowRight01Icon} className="rtl:-scale-x-100 size-4" />
                </a>
              </Button>
            )}
            {buttons?.secondary && (
              <Button
                size="lg"
                variant="outline"
                asChild
                className="w-full sm:w-auto"
              >
                <a href={buttons.secondary.url}>{buttons.secondary.text}</a>
              </Button>
            )}
          </div>
          {byline && <p className="text-sm text-muted-foreground">{byline}</p>}
        </div>
        <Pic photo={photo} alt={photoAlt} priority sizes="(min-width: 1024px) 1024px, 100vw" className="mx-auto aspect-3/4 w-full max-w-5xl rounded-lg border border-border object-cover md:aspect-video" />
      </div>
    </section>
  );
};

export { Hero192 };
