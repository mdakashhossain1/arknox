import { ArrowUpRight01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { cn } from "@/lib/utils";

import { Button } from "@/components/ui/button";
import { Pic } from "@/components/ui/pic";
import type { PhotoData } from "@/data/photos";

interface Hero157Props {
  eyebrow: string;
  heading: string;
  description: string;
  cta: { text: string; url: string };
  secondary?: { text: string; url: string };
  photo: PhotoData;
  photoAlt?: string;
  className?: string;
}

const Hero157 = ({ eyebrow, heading, description, cta, secondary, photo, photoAlt = "", className }: Hero157Props) => {
  return (
    <section
      className={cn(
        "dark relative h-[calc(100svh-7rem)] max-h-[820px] min-h-[34rem] w-full overflow-hidden bg-black py-12 after:absolute after:top-0 after:left-0 after:block after:h-full after:w-full after:bg-black/65 after:content-[''] md:py-20",
        className,
      )}
    >
      <Pic photo={photo} alt={photoAlt} priority className="absolute inset-0 size-full object-cover" />
      <div className="wrap relative z-20 mx-auto h-full w-full max-w-[85rem]">
        <div className="flex h-full w-full flex-col justify-end gap-12">
          <div className="flex max-w-[61.375rem] flex-col gap-1">
            <p className="text-sm leading-none text-muted-foreground uppercase">{eyebrow}</p>
            <h1 className="text-3xl leading-snug! text-foreground md:text-4xl lg:text-6xl">{heading}</h1>
          </div>
          <div className="flex w-full flex-col justify-between gap-5 sm:flex-row sm:items-center">
            <p className="max-w-[20.25rem] border-s border-muted-foreground ps-6 text-base text-muted-foreground">{description}</p>
            <div className="flex shrink-0 flex-wrap gap-3">
              <Button
                asChild
                variant="outline"
                className="group flex h-fit w-fit items-center gap-3 rounded-full border border-muted-foreground/40 bg-transparent px-6 py-4 text-sm text-foreground uppercase hover:bg-transparent"
              >
                <a href={cta.url}>
                  <span className="group-hover:underline">{cta.text}</span>
                  <HugeiconsIcon icon={ArrowUpRight01Icon} className="size-4 transition-transform group-hover:translate-x-1 group-hover:-translate-y-1 rtl:-scale-x-100" />
                </a>
              </Button>
              {secondary && (
                <Button
                  asChild
                  variant="outline"
                  className="h-fit w-fit rounded-full border border-muted-foreground/40 bg-transparent px-6 py-4 text-sm text-foreground uppercase hover:bg-transparent hover:underline"
                >
                  <a href={secondary.url}>{secondary.text}</a>
                </Button>
              )}
            </div>
          </div>
        </div>
      </div>
    </section>
  );
};

export { Hero157 };
