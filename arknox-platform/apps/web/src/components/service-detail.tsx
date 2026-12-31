import { Tick02Icon } from "@hugeicons/core-free-icons";
import type { IconSvgElement } from "@hugeicons/react";
import { HugeiconsIcon } from "@hugeicons/react";
import { cn } from "@/lib/utils";

import { Badge } from "@/components/ui/badge";
import { Pic } from "@/components/ui/pic";
import type { PhotoData } from "@/data/photos";

interface Tech {
  name: string;
  svg?: string;
}

interface ServiceDetailProps {
  id: string;
  icon: IconSvgElement;
  title: string;
  summary: string;
  platforms: string[];
  platformsLabel: string;
  usesTitle: string;
  uses: string[];
  stackTitle: string;
  stack: Tech[];
  photo: PhotoData;
  alt: string;
  reverse?: boolean;
}

const ServiceDetail = ({ id, icon, title, summary, platforms, platformsLabel, usesTitle, uses, stackTitle, stack, photo, alt, reverse }: ServiceDetailProps) => (
  <section id={id} aria-labelledby={`${id}-title`} className="grid scroll-mt-28 items-center gap-10 lg:grid-cols-2 lg:gap-14">
    <div className={cn(reverse && "lg:order-2")}>
      <Pic photo={photo} alt={alt} sizes="(min-width: 1024px) 480px, 100vw" className="aspect-4/3 w-full rounded-2xl border border-border object-cover" />
    </div>
    <div>
      <span className="flex size-12 items-center justify-center rounded-xl bg-primary text-primary-foreground">
        <HugeiconsIcon icon={icon} className="size-6" />
      </span>
      <h2 id={`${id}-title`} className="mt-4 text-3xl font-semibold tracking-tight">{title}</h2>
      <p className="mt-3 text-lg text-muted-foreground">{summary}</p>
      <ul className="mt-5 flex flex-wrap gap-2" aria-label={platformsLabel}>
        {platforms.map((item) => (
          <li key={item}>
            <Badge variant="outline"><bdi>{item}</bdi></Badge>
          </li>
        ))}
      </ul>
      <h3 className="mt-8 text-sm font-semibold text-muted-foreground">{usesTitle}</h3>
      <ul className="mt-3 grid gap-x-6 gap-y-2.5 sm:grid-cols-2">
        {uses.map((use) => (
          <li key={use} className="flex items-center gap-2 border-t border-border pt-2.5 text-sm font-medium">
            <HugeiconsIcon icon={Tick02Icon} className="size-4 shrink-0 text-primary" />
            {use}
          </li>
        ))}
      </ul>
      <h3 className="mt-8 mb-3 text-sm font-semibold text-muted-foreground">{stackTitle}</h3>
      <ul className="flex flex-wrap items-center gap-2 text-sm">
        {stack.map((item) => (
          <li key={item.name} className="flex items-center gap-2 rounded-full border border-border bg-card px-3 py-1.5 text-muted-foreground transition-colors duration-200 hover:border-primary hover:text-foreground">
            {item.svg && <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" className="size-4" dangerouslySetInnerHTML={{ __html: item.svg }} />}
            <bdi>{item.name}</bdi>
          </li>
        ))}
      </ul>
    </div>
  </section>
);

export { ServiceDetail };
