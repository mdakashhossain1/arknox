import { ArrowUpRight01Icon, BankIcon, File01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";

import type { PhotoData } from "@/data/photos";
import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import { Pic } from "@/components/ui/pic";

interface Card {
  title: string;
  description: string;
  href: string;
}

interface Cta26Props {
  heading: string;
  description: string;
  photo: PhotoData;
  photoAlt?: string;
  primary: { text: string; url: string };
  secondary?: { text: string; url: string };
  cards: [Card, Card];
  className?: string;
}

const icons = [BankIcon, File01Icon];

const Cta26 = ({ heading, description, photo, photoAlt = "", primary, secondary, cards, className }: Cta26Props) => {
  return (
    <section className={cn("py-12 md:py-16 lg:py-24", className)}>
      <div className="wrap">
        <div className="relative h-96 overflow-hidden rounded-lg border border-border">
          <Pic photo={photo} alt={photoAlt} className="size-full object-cover" />
          <div className="absolute inset-0 bg-radial from-background to-background/50 lg:to-transparent" />
          <div className="absolute inset-0 flex flex-col items-center justify-center gap-8 p-6">
            <div className="flex flex-col items-center gap-3 text-center">
              <h2 className="max-w-3xl text-3xl font-semibold tracking-tight text-balance md:text-5xl">{heading}</h2>
              <p className="max-w-3xl text-lg text-muted-foreground lg:text-xl">{description}</p>
            </div>
            <div className="flex flex-col justify-center gap-2 sm:flex-row sm:gap-3">
              <Button size="lg" asChild>
                <a href={primary.url}>
                  {primary.text}
                  <HugeiconsIcon icon={ArrowUpRight01Icon} className="size-4 rtl:-scale-x-100" />
                </a>
              </Button>
              {secondary && (
                <Button size="lg" variant="secondary" asChild>
                  <a href={secondary.url}>{secondary.text}</a>
                </Button>
              )}
            </div>
          </div>
        </div>
        <div className="mt-4 grid grid-cols-1 gap-4 md:grid-cols-2">
          {cards.map((card, index) => (
            <a
              key={card.href + card.title}
              href={card.href}
              className="flex flex-col items-start gap-8 rounded-xl border border-border bg-surface px-10 py-8 transition-transform hover:-translate-y-0.5"
            >
              <span className="grid size-12 place-items-center rounded-lg border border-border text-primary">
                <HugeiconsIcon icon={icons[index]} className="size-5" />
              </span>
              <div className="flex flex-col gap-1">
                <h3 className="text-2xl font-medium tracking-tight md:text-3xl">{card.title}</h3>
                <p className="text-muted-foreground">{card.description}</p>
              </div>
            </a>
          ))}
        </div>
      </div>
    </section>
  );
};

export { Cta26 };
