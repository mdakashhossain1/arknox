import { Tick02Icon } from "@hugeicons/core-free-icons";
import type { IconSvgElement } from "@hugeicons/react";
import { HugeiconsIcon } from "@hugeicons/react";
import { cn } from "@/lib/utils";

import { Separator } from "@/components/ui/separator";

interface Card {
  title: string;
  description: string;
  icon: IconSvgElement;
  href: string;
  cta: string;
  features?: string[];
}

interface Feature203Props {
  eyebrow?: string;
  heading?: string;
  description?: string;
  cards: Card[];
  className?: string;
}

const Feature203 = ({ eyebrow, heading, description, cards, className }: Feature203Props) => {
  return (
    <section className={cn("py-16 md:py-24", className)}>
      <div className="wrap">
        <div className="mx-auto mb-12 max-w-2xl text-center">
          {eyebrow && <p className="mb-3 text-sm font-semibold text-primary">{eyebrow}</p>}
          {heading && <h2 className="text-3xl font-semibold tracking-tight text-balance md:text-4xl">{heading}</h2>}
          {description && <p className={cn("text-muted-foreground md:text-lg", heading && "mt-4")}>{description}</p>}
        </div>
        <div className="mx-auto grid max-w-5xl gap-6 md:grid-cols-2">
          {cards.map((card) => (
            <a
              key={card.title}
              href={card.href}
              className="group flex flex-col gap-8 rounded-xl bg-surface p-8 transition-colors duration-200 hover:bg-tint md:p-9"
            >
              <div className="flex flex-col gap-6">
                <span className="flex size-10 items-center justify-center rounded-xl bg-primary">
                  <HugeiconsIcon icon={card.icon} className="size-5 text-primary-foreground" />
                </span>
                <div className="flex flex-col gap-2.5">
                  <h3 className="text-2xl font-semibold">{card.title}</h3>
                  <p className="text-sm text-muted-foreground">{card.description}</p>
                </div>
              </div>
              <ul className="flex flex-col gap-3.5">
                {(card.features ?? []).map((feature) => (
                  <li key={feature} className="flex flex-col gap-3.5">
                    <Separator />
                    <span className="flex items-center gap-2 text-sm text-muted-foreground">
                      <HugeiconsIcon icon={Tick02Icon} className="size-4 shrink-0 text-primary" />
                      {feature}
                    </span>
                  </li>
                ))}
              </ul>
              <span className="mt-auto text-sm font-semibold text-primary group-hover:underline">{card.cta}</span>
            </a>
          ))}
        </div>
      </div>
    </section>
  );
};

export { Feature203 };
