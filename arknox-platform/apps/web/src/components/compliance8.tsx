import type { IconSvgElement } from "@hugeicons/react";
import { ArrowUpRight01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";

import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";

interface Certification {
  name: string;
  caption?: string;
  logo?: string;
  icon: IconSvgElement;
  href: string;
}

interface Compliance8Props {
  eyebrow?: string;
  heading: string;
  description: string;
  items: Certification[];
  cta: { text: string; url: string };
  className?: string;
}

const Compliance8 = ({ eyebrow, heading, description, items, cta, className }: Compliance8Props) => {
  return (
    <section className={cn("py-16 md:py-24", className)}>
      <div className="wrap">
        <div className="mx-auto max-w-3xl text-center">
          {eyebrow && <p className="text-xs text-muted-foreground uppercase">{eyebrow}</p>}
          <h2 className="my-3 text-3xl font-semibold tracking-tight text-balance md:text-4xl">{heading}</h2>
          <p className="text-muted-foreground">{description}</p>
        </div>
        <ul className="mx-auto mt-10 grid max-w-4xl grid-cols-1 place-items-stretch gap-4 sm:grid-cols-3">
          {items.map((item) => (
            <li key={item.name}>
              <a
                href={item.href}
                className="flex h-full flex-col items-center justify-center gap-3 rounded-xl border border-border bg-card p-6 text-center transition-colors duration-200 hover:border-primary"
              >
                <span className="flex h-20 items-center justify-center">
                  {item.logo ? (
                    <img src={item.logo} alt={item.name} width="160" height="80" loading="lazy" className="max-h-20 w-auto object-contain" />
                  ) : (
                    <span className="flex items-center gap-3 text-primary">
                      <HugeiconsIcon icon={item.icon} className="size-12" />
                      <span className="font-display text-xl text-foreground">{item.name}</span>
                    </span>
                  )}
                </span>
                {item.caption && <span className="text-xs tracking-wide text-muted-foreground">{item.caption}</span>}
              </a>
            </li>
          ))}
        </ul>
        <Button variant="link" className="mx-auto mt-10 flex" asChild>
          <a href={cta.url}>
            {cta.text}
            <HugeiconsIcon icon={ArrowUpRight01Icon} className="size-4 rtl:-scale-x-100" />
          </a>
        </Button>
      </div>
    </section>
  );
};

export { Compliance8 };
