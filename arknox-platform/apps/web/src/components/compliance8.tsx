import { ArrowUpRight01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";

import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import { Seal } from "@/components/seal";

interface Certification {
  name: string;
  caption?: string;
  seal: { main: string; sub: string };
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
        <ul className="mx-auto mt-12 flex max-w-4xl flex-wrap items-start justify-center gap-x-14 gap-y-10">
          {items.map((item) => (
            <li key={item.name}>
              <a href={item.href} className="group flex w-44 flex-col items-center gap-4 text-center">
                <Seal main={item.seal.main} sub={item.seal.sub} className="size-32 transition-transform duration-300 group-hover:scale-105" />
                <span className="flex flex-col gap-1">
                  <span className="font-medium">{item.name}</span>
                  {item.caption && <span className="text-xs tracking-wide text-muted-foreground">{item.caption}</span>}
                </span>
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
