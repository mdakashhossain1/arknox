import { ArrowRight01Icon, CheckmarkCircle02Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import type { IconSvgElement } from "@hugeicons/react";
import { cn } from "@/lib/utils";

interface Card {
  title: string;
  text: string;
  icon: IconSvgElement;
}

interface Hero768Props {
  label: string;
  heading: string;
  description: string;
  primaryLabel: string;
  primaryHref: string;
  secondaryLabel: string;
  secondaryHref: string;
  tags: [string, string, string];
  columns: [string, string, string];
  cards: Card[];
  className?: string;
}

const colLeft = ["left-[1.2%]", "left-[34.2%]", "left-[67.2%]"];

const Face = ({ card, done, className }: { card: Card; done?: boolean; className?: string }) => (
  <div className={cn("flex size-full flex-col justify-between rounded-lg bg-card p-2 text-start ring-1 ring-border md:p-3", className)}>
    <div className="flex items-start justify-between gap-1">
      <p className="flex items-center gap-1.5 text-[11px] leading-tight font-semibold md:text-sm">
        <HugeiconsIcon icon={card.icon} strokeWidth={1.75} className="hidden size-4 shrink-0 text-primary md:block" />
        {card.title}
      </p>
      {done && <HugeiconsIcon icon={CheckmarkCircle02Icon} strokeWidth={1.75} className="wb-done size-3.5 shrink-0 text-emerald-500 md:size-4" />}
    </div>
    <p className="truncate text-[10px] text-muted-foreground md:text-xs">{card.text}</p>
  </div>
);

const Cursor = ({ n, cursor, tag, label }: { n: number; cursor: string; tag: string; label: string }) => (
  <div aria-hidden="true" className={cn("wb-cur pointer-events-none absolute z-20 origin-top-left", `wb-cur${n}`)}>
    <div className="flex items-start">
      <svg viewBox="0 0 20 22" className={cn("size-5", cursor)}>
        <path d="M2 1.5 18 9.6l-7.2 1.8L7.6 19.5Z" fill="currentColor" stroke="white" strokeWidth="1.5" strokeLinejoin="round" />
      </svg>
      <span className={cn("mt-4 -ms-1 rounded-full px-2 py-0.5 text-xs font-semibold whitespace-nowrap", tag)}>{label}</span>
    </div>
  </div>
);

const cursorStyles = [
  { cursor: "text-violet-500", tag: "bg-violet-500 text-white" },
  { cursor: "text-sky-600", tag: "bg-sky-600 text-white" },
  { cursor: "text-amber-500", tag: "bg-amber-500 text-white" },
];

const Hero768 = ({ label, heading, description, primaryLabel, primaryHref, secondaryLabel, secondaryHref, tags, columns, cards, className }: Hero768Props) => (
  <section className={cn("overflow-hidden py-16 md:py-28", className)}>
    <div className="wrap">
      <div className="mx-auto flex max-w-5xl flex-col items-center gap-8 text-center">
        <span className="rounded-full border border-border bg-surface px-3 py-1 text-xs font-semibold text-muted-foreground">{label}</span>
        <h2 className="max-w-4xl text-4xl leading-[1.05] font-semibold tracking-tighter text-balance text-foreground md:text-6xl lg:text-7xl">{heading}</h2>
        <p className="max-w-2xl text-lg text-muted-foreground md:text-xl">{description}</p>
        <div className="flex flex-wrap justify-center gap-3">
          <a href={primaryHref} className="inline-flex h-11 items-center gap-2 rounded-full bg-primary px-6 font-semibold text-primary-foreground">
            {primaryLabel}
            <HugeiconsIcon icon={ArrowRight01Icon} strokeWidth={2} className="size-4 rtl:rotate-180" />
          </a>
          <a href={secondaryHref} className="inline-flex h-11 items-center rounded-full border border-border px-6 font-semibold">{secondaryLabel}</a>
        </div>

        <div dir="ltr" className="relative mt-4 aspect-[1.55/1] w-full rounded-2xl border border-border bg-card md:aspect-[2.6/1]">
          {columns.map((title, i) => (
            <div key={title} className={cn("absolute top-[2.5%] bottom-[2.5%] w-[31.6%] rounded-xl", i === 1 ? "bg-primary/10 ring-1 ring-primary/30" : "bg-surface", colLeft[i])}>
              <p className={cn("px-2 pt-2 text-start text-[11px] font-semibold md:px-3 md:pt-3 md:text-sm", i === 1 ? "text-primary" : "text-muted-foreground")}>{title}</p>
            </div>
          ))}

          <div className="absolute z-10 h-[22%] w-[27.6%] left-[69.2%] top-[19%]">
            <Face card={cards[3]} done />
          </div>
          <div className="absolute z-10 h-[22%] w-[27.6%] left-[69.2%] top-[45%]">
            <Face card={cards[4]} done />
          </div>

          {[1, 2, 3].map((n) => (
            <div key={n} className={cn("wb-card absolute z-10 h-[22%] w-[27.6%] rounded-lg", `wb-card${n}`)}>
              <Face card={cards[n - 1]} done />
            </div>
          ))}

          {tags.map((t, i) => (
            <Cursor key={t} n={i + 1} cursor={cursorStyles[i].cursor} tag={cursorStyles[i].tag} label={t} />
          ))}
        </div>
      </div>
    </div>
  </section>
);

export { Hero768 };
