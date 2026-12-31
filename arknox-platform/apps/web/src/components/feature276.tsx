import type { ReactNode } from "react";
import type { IconSvgElement } from "@hugeicons/react";
import { HugeiconsIcon } from "@hugeicons/react";
import { cn } from "@/lib/utils";

interface Feature {
  title: string;
  description: string;
  icon: IconSvgElement;
  href?: string;
  cta?: string;
}

interface Feature276Props {
  heading: string;
  description?: string;
  label?: string;
  features: Feature[];
  className?: string;
}

const Tile = ({ href, className, children }: { href?: string; className: string; children: ReactNode }) =>
  href ? (
    <a href={href} className={className}>
      {children}
    </a>
  ) : (
    <div className={className}>{children}</div>
  );

const Feature276 = ({ heading, description, label, features, className }: Feature276Props) => {
  return (
    <section className={cn("overflow-hidden py-16 md:py-24", className)}>
      <div className="wrap">
        <div className="flex flex-col items-center justify-center">
          {label && <p className="rounded-full bg-surface px-4 py-1 text-xs font-semibold text-muted-foreground">{label}</p>}
          <h2 className="mx-auto max-w-3xl py-2 text-center text-3xl font-semibold tracking-tight text-balance md:py-6 md:text-5xl">{heading}</h2>
          {description && <p className="mx-auto max-w-xl text-center text-muted-foreground lg:text-lg">{description}</p>}
          <div className="mt-10 flex w-full flex-wrap justify-center gap-2">
            {features.map((item) => (
              <Tile
                key={item.title}
                href={item.href}
                className="flex w-full flex-col items-center justify-center gap-4 rounded-2xl bg-surface p-6 md:w-[calc(50%-0.25rem)] lg:w-[calc(33.333%-0.34rem)] text-center ring-1 ring-transparent transition-[background-color,box-shadow] duration-200 hover:bg-card hover:ring-border"
              >
                <HugeiconsIcon icon={item.icon} className="mt-3 size-8 text-primary" />
                <h3 className="text-xl font-medium tracking-tight">{item.title}</h3>
                {item.description && <p className="text-sm text-muted-foreground">{item.description}</p>}
              {item.href && item.cta && <span className="mt-auto text-sm font-semibold text-primary">{item.cta}</span>}
              </Tile>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
};

export { Feature276 };
