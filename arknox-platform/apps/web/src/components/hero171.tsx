import { ArrowUpRight01Icon, CheckmarkBadge01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { cn } from "@/lib/utils";

import { Button } from "@/components/ui/button";
import { Pic } from "@/components/ui/pic";
import type { PhotoData } from "@/data/photos";

interface Stat {
  value: string;
  label: string;
}

interface Hero171Props {
  eyebrow: string;
  heading: string;
  description: string;
  cta: { text: string; url: string };
  secondary?: { text: string; url: string };
  seals: string[];
  proof: Stat;
  tiles: [Stat, Stat];
  photos: [PhotoData, PhotoData];
  photoAlts?: [string, string];
  className?: string;
}

const Hero171 = ({ eyebrow, heading, description, cta, secondary, seals, proof, tiles, photos, photoAlts = ["", ""], className }: Hero171Props) => {
  return (
    <section className={cn("bg-background py-12 md:py-20", className)}>
      <div className="wrap">
        <div className="flex flex-col items-center gap-16 lg:flex-row lg:items-center lg:gap-20">
          <div className="max-w-xl">
            <p className="text-sm font-semibold tracking-wide text-primary uppercase">{eyebrow}</p>
            <h1 className="mt-4 text-5xl font-medium text-balance text-foreground lg:text-6xl">{heading}</h1>
            <p className="mt-6 text-lg text-muted-foreground">{description}</p>
            <div className="mt-10 flex flex-wrap gap-4">
              <Button asChild className="group h-fit w-fit rounded-full px-7 py-5 text-base leading-none font-bold">
                <a href={cta.url}>
                  {cta.text}
                  <HugeiconsIcon icon={ArrowUpRight01Icon} className="ms-2 size-4 transition-transform group-hover:translate-x-0.5 group-hover:-translate-y-0.5 rtl:-scale-x-100" />
                </a>
              </Button>
              {secondary && (
                <Button asChild variant="secondary" className="h-fit w-fit rounded-full px-7 py-5 text-base leading-none font-bold">
                  <a href={secondary.url}>{secondary.text}</a>
                </Button>
              )}
            </div>
            <div className="mt-12 flex items-center gap-5 border-t border-border pt-8">
              <div className="flex -space-x-4 rtl:space-x-reverse">
                {seals.map((src) => (
                  <img key={src} src={src} alt="" width={56} height={56} loading="eager" className="size-14 rounded-full border-2 border-background bg-surface object-cover" />
                ))}
              </div>
              <div className="flex items-center gap-3">
                <div className="text-5xl font-medium text-foreground/70 tabular-nums">{proof.value}</div>
                <div className="max-w-32 text-base leading-tight text-muted-foreground">{proof.label}</div>
              </div>
            </div>
          </div>

          <div className="mx-auto w-full max-w-xl lg:max-w-none lg:flex-1">
            <div className="grid grid-cols-5 gap-3 md:gap-5">
              <div className="col-span-2 flex flex-col justify-between rounded-3xl bg-primary p-4 text-white md:p-6">
                <div className="text-4xl leading-none font-medium md:text-6xl">{tiles[0].value}</div>
                <p className="mt-6 text-xs md:text-base">{tiles[0].label}</p>
              </div>
              <div className="col-span-3 row-span-2 overflow-hidden rounded-3xl bg-surface">
                <Pic photo={photos[0]} alt={photoAlts[0]} priority className="size-full object-cover" />
              </div>
              <div className="col-span-2 overflow-hidden rounded-3xl bg-surface">
                <Pic photo={photos[1]} alt={photoAlts[1]} className="size-full object-cover" />
              </div>
              <div className="col-span-5 flex items-center gap-4 rounded-3xl bg-surface p-4 md:p-6">
                <span className="grid size-12 shrink-0 place-items-center rounded-full bg-background text-primary md:size-14">
                  <HugeiconsIcon icon={CheckmarkBadge01Icon} className="size-6 md:size-7" />
                </span>
                <div className="flex items-baseline gap-3">
                  <span className="text-3xl font-medium text-foreground md:text-5xl">{tiles[1].value}</span>
                  <span className="text-sm text-muted-foreground md:text-lg">{tiles[1].label}</span>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
};

export { Hero171 };
