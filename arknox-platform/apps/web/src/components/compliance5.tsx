import { ArrowUpRight01Icon } from "@hugeicons/core-free-icons";
import type { IconSvgElement } from "@hugeicons/react";
import { HugeiconsIcon } from "@hugeicons/react";
import { cn } from "@/lib/utils";

import { Button } from "@/components/ui/button";

interface Proof {
  title: string;
  detail: string;
  meta?: string;
  icon: IconSvgElement;
  href: string;
}

interface Compliance5Props {
  heading: string;
  description: string;
  proofs: Proof[];
  cta: { text: string; url: string };
  className?: string;
}

const Compliance5 = ({ heading, description, proofs, cta, className }: Compliance5Props) => {
  return (
    <section className={cn("py-16 md:py-24", className)}>
      <div className="wrap">
        <div className="flex flex-col gap-12">
          <div className="space-y-4 text-center">
            <h2 className="text-3xl font-semibold tracking-tight text-balance md:text-4xl">{heading}</h2>
            <p className="mx-auto max-w-2xl text-lg text-muted-foreground">{description}</p>
          </div>
          <ul className="mx-auto grid w-full max-w-5xl gap-4 sm:grid-cols-2 lg:grid-cols-[repeat(auto-fit,minmax(14rem,1fr))]">
            {proofs.map((proof) => (
              <li key={proof.title}>
                <a
                  href={proof.href}
                  className="group flex h-full flex-col items-center gap-3 rounded-xl border border-border bg-card p-8 text-center transition-colors duration-200 hover:border-primary"
                >
                  <span className="flex size-14 items-center justify-center rounded-full bg-tint text-primary">
                    <HugeiconsIcon icon={proof.icon} className="size-7" />
                  </span>
                  <h3 className="text-lg font-semibold">{proof.title}</h3>
                  <p className="text-sm text-muted-foreground">{proof.detail}</p>
                  {proof.meta && <p className="mt-auto text-xs font-medium text-muted-foreground tabular-nums">{proof.meta}</p>}
                </a>
              </li>
            ))}
          </ul>
          <div className="flex justify-center">
            <Button size="lg" asChild>
              <a href={cta.url}>
                {cta.text} <HugeiconsIcon icon={ArrowUpRight01Icon} className="rtl:-scale-x-100" />
              </a>
            </Button>
          </div>
        </div>
      </div>
    </section>
  );
};

export { Compliance5 };
