import { ArrowRight01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import type { IconSvgElement } from "@hugeicons/react";
import { cn } from "@/lib/utils";

interface OnePlatformProps {
  heading: string;
  description: string;
  primaryLabel: string;
  primaryHref: string;
  secondaryLabel: string;
  secondaryHref: string;
  tags: [string, string];
  youLabel: string;
  countLabel: string;
  countNote: string;
  services: { name: string; icon: IconSvgElement }[];
  className?: string;
}

const CursorMark = ({ name, cursor, tag }: { name: string; cursor: string; tag: string }) => (
  <div className="flex items-start">
    <svg viewBox="0 0 20 22" className={cn("size-5 drop-shadow-sm", cursor)}>
      <path d="M2 1.5 18 9.6l-7.2 1.8L7.6 19.5Z" fill="currentColor" stroke="white" strokeWidth="1.5" strokeLinejoin="round" />
    </svg>
    <span className={cn("mt-4 -ms-1 rounded-full px-2.5 py-1 text-xs font-semibold whitespace-nowrap md:text-sm", tag)}>{name}</span>
  </div>
);

const OnePlatform = ({ heading, description, primaryLabel, primaryHref, secondaryLabel, secondaryHref, tags, youLabel, countLabel, countNote, services, className }: OnePlatformProps) => {
  const data = services.map((item) => ({
    name: item.name,
    shapes: item.icon.map(([tag, attrs]) => [tag, Object.fromEntries(Object.entries(attrs).filter(([key]) => key !== "key"))]),
  }));
  return (
    <section data-onepf className={cn("relative min-h-[1180px] overflow-hidden bg-background pt-20 text-foreground md:pt-36", className)}>
      <canvas data-op-canvas aria-hidden="true" className="absolute inset-0 size-full touch-pan-y" />
      <script type="application/json" data-op-data dangerouslySetInnerHTML={{ __html: JSON.stringify(data).replaceAll("<", "\\u003c") }} />
      <svg data-op-ink aria-hidden="true" className="pointer-events-none absolute inset-0 z-10 overflow-visible">
        <g data-op-burst />
      </svg>

      <div data-op-content className="pointer-events-none relative z-10">
        <div className="wrap">
          <div className="mx-auto flex max-w-4xl flex-col items-center gap-8 text-center">
            <h2 data-op-head className="op-rise text-5xl leading-[1.05] font-semibold tracking-tighter text-balance text-foreground md:text-7xl lg:text-8xl">
              {heading}
            </h2>
            <p className="op-rise op-rise-1 max-w-2xl text-lg text-muted-foreground md:text-xl">{description}</p>
            <div className="op-rise op-rise-2 pointer-events-auto flex flex-wrap justify-center gap-3">
              <span data-op-cta className="inline-flex">
                <a href={primaryHref} className="inline-flex h-12 items-center gap-2 rounded-full bg-primary px-7 text-base font-semibold text-primary-foreground">
                  {primaryLabel}
                  <HugeiconsIcon icon={ArrowRight01Icon} strokeWidth={2} className="size-4 rtl:rotate-180" />
                </a>
              </span>
              <a href={secondaryHref} className="inline-flex h-12 items-center rounded-full border border-border px-7 text-base font-semibold">
                {secondaryLabel}
              </a>
            </div>
            <div className="op-rise op-rise-3 mt-2 flex items-end gap-4 border-t border-border pt-5">
              <p className="text-4xl leading-none font-semibold tracking-[-0.04em] tabular-nums lg:text-6xl">{services.length}</p>
              <div className="min-w-0 pb-0.5 text-start text-sm leading-snug lg:pb-1.5">
                <p className="font-medium">{countLabel}</p>
                <p className="truncate text-muted-foreground">{countNote}</p>
              </div>
            </div>
          </div>
        </div>
      </div>

      <div data-op-cursor aria-hidden="true" className="op-fade pointer-events-none absolute start-0 top-0 z-20">
        <CursorMark name={tags[0]} cursor="text-rose-500" tag="bg-rose-500 text-white" />
      </div>
      <div data-op-cursor aria-hidden="true" className="op-fade pointer-events-none absolute start-0 top-0 z-20">
        <CursorMark name={tags[1]} cursor="text-sky-600" tag="bg-sky-600 text-white" />
      </div>
      <span data-op-you hidden aria-hidden="true" className="pointer-events-none absolute start-0 top-0 z-30 mt-5 ms-3 rounded-full bg-emerald-600 px-2.5 py-1 text-xs font-semibold text-white md:text-sm">
        {youLabel}
      </span>
    </section>
  );
};

export { OnePlatform };
