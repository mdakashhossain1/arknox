import { ArrowRight01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import type { IconSvgElement } from "@hugeicons/react";
import { cn } from "@/lib/utils";

interface Node {
  title: string;
  icon: IconSvgElement;
  href: string;
}

interface Platform841Props {
  label: string;
  heading: string;
  description: string;
  hub: string;
  primaryLabel: string;
  primaryHref: string;
  secondaryLabel: string;
  secondaryHref: string;
  tags: [string, string];
  nodes: Node[];
  className?: string;
}

const hubX = 50;
const hubY = 50;
const nodeSpots = [[62.4, 13.9], [82.4, 27.7], [90.0, 50.0], [82.4, 72.3], [62.4, 86.1], [37.6, 86.1], [17.6, 72.3], [10.0, 50.0], [17.6, 27.7], [37.6, 13.9]];

const Cursor = ({ cls, cursor, tag, label }: { cls: string; cursor: string; tag: string; label: string }) => (
  <div aria-hidden="true" className={cn("op-cur", cls)}>
    <div className="flex items-start">
      <svg viewBox="0 0 20 22" className={cn("size-5", cursor)}>
        <path d="M2 1.5 18 9.6l-7.2 1.8L7.6 19.5Z" fill="currentColor" stroke="white" strokeWidth="1.5" strokeLinejoin="round" />
      </svg>
      <span className={cn("mt-4 -ms-1 rounded-full px-2 py-0.5 text-xs font-semibold whitespace-nowrap", tag)}>{label}</span>
    </div>
  </div>
);

const Platform841 = ({ label, heading, description, hub, primaryLabel, primaryHref, secondaryLabel, secondaryHref, tags, nodes, className }: Platform841Props) => (
  <section data-platform className={cn("overflow-hidden py-16 md:py-28", className)}>
    <div className="wrap">
      <div className="mx-auto flex max-w-5xl flex-col items-center gap-8 text-center">
        <span className="rounded-full border border-border bg-surface px-3 py-1 text-xs font-semibold text-muted-foreground">{label}</span>
        <h2 className="max-w-4xl text-4xl leading-[1.05] font-semibold tracking-tighter text-balance text-foreground md:text-6xl lg:text-7xl">{heading}</h2>
        <p className="max-w-2xl text-lg text-muted-foreground md:text-xl">{description}</p>
        <div className="flex flex-wrap items-center justify-center gap-6 pt-4">
          <div dir="ltr" className="relative">
            <a href={primaryHref} className="relative z-10 inline-flex h-11 items-center gap-2 rounded-full bg-primary px-6 font-semibold text-primary-foreground">
              {primaryLabel}
              <HugeiconsIcon icon={ArrowRight01Icon} strokeWidth={2} className="size-4" />
            </a>
            <svg viewBox="0 0 100 40" preserveAspectRatio="none" aria-hidden="true" className="pointer-events-none absolute inset-0 z-10 size-full overflow-visible">
              <path className="op-ink op-ring" pathLength={1} d="M102.6 9.9 L105.0 12.4 L106.7 14.9 L107.7 17.6 L108.0 20.3 L107.6 23.0 L106.4 25.6 L104.5 28.2 L102.0 30.6 L98.8 33.0 L95.0 35.2 L90.6 37.1 L85.7 38.9 L80.4 40.4 L74.7 41.7 L68.6 42.7 L62.4 43.4 L56.0 43.9 L49.5 44.0 L43.0 43.8 L36.6 43.4 L30.4 42.6 L24.4 41.5 L18.8 40.2 L13.5 38.7 L8.7 36.8 L4.4 34.8 L0.7 32.6 L-2.4 30.3 L-4.9 27.8 L-6.6 25.2 L-7.7 22.5 L-8.0 19.9 L-7.6 17.2 L-6.5 14.5 L-4.6 12.0 L-2.1 9.5 L1.0 7.1 L4.8 5.0 L9.2 3.0 L14.0 1.2 L19.3 -0.4 L25.0 -1.7 L31.0 -2.7 L37.3 -3.4 L43.7 -3.9 L50.2 -4.0 L56.6 -3.8 L63.0 -3.4 L69.3 -2.6 L75.3 -1.6 L80.9 -0.3 L86.2 1.3 L91.1 3.1 L95.4 5.1 L99.1 7.3 L102.3 9.6 L104.8 12.1 L106.6 14.7 L107.6 17.3 L108.0 20.0" />
              <path className="op-ink op-arrow" pathLength={1} d="M-34.0 66.0 L-33.1 64.6 L-32.1 63.2 L-31.1 61.8 L-30.1 60.5 L-29.0 59.2 L-28.0 58.0 L-26.9 56.8 L-25.8 55.7 L-24.6 54.6 L-23.4 53.6 L-22.3 52.6 L-21.0 51.6 L-19.8 50.7 L-18.5 49.8 L-17.2 49.0 L-15.9 48.2 L-14.6 47.5 L-13.2 46.8 L-11.9 46.2 L-10.4 45.6 L-9.0 45.0 L-7.6 44.5 L-6.1 44.0 L-4.6 43.6 L-3.0 43.2 L-1.5 42.9 L0.1 42.6 L1.7 42.4 L3.3 42.2 L5.0 42.0" />
              <path className="op-ink op-arrow op-head" d="M5.0 42.0 L-2.4 39.0 M5.0 42.0 L-1.5 46.7" />
            </svg>
            <Cursor cls="op-cur-a" cursor="text-sky-600" tag="bg-sky-600 text-white" label={tags[0]} />
            <Cursor cls="op-cur-b" cursor="text-rose-500" tag="bg-rose-500 text-white" label={tags[1]} />
          </div>
          <a href={secondaryHref} className="inline-flex h-11 items-center rounded-full border border-border px-6 font-semibold">{secondaryLabel}</a>
        </div>

        <div dir="ltr" className="relative mt-8 aspect-square w-full rounded-2xl border border-border bg-card md:aspect-[2.3/1]">
          <svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true" className="absolute inset-0 size-full">
            {nodeSpots.slice(0, nodes.length).map(([x, y], i) => (
              <g key={i}>
                <line className={cn("op-e text-border", `op-e${i}`)} x1={hubX} y1={hubY} x2={x} y2={y} pathLength={1} stroke="currentColor" strokeWidth="1.5" vectorEffect="non-scaling-stroke" />
                <line className={cn("op-sp text-primary", `op-s${i}`)} x1={hubX} y1={hubY} x2={x} y2={y} pathLength={1} stroke="currentColor" strokeWidth="2.5" strokeLinecap="round" vectorEffect="non-scaling-stroke" />
              </g>
            ))}
          </svg>
          <div className="op-hub absolute start-1/2 top-1/2 z-10 flex size-16 -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-full bg-primary text-sm font-bold text-primary-foreground md:size-24 md:text-xl">{hub}</div>
          {nodes.slice(0, nodeSpots.length).map((node, i) => (
            <a key={node.title} href={node.href} title={node.title} className={cn("op-node absolute z-10 flex items-center gap-2 rounded-full border border-border bg-surface p-2 text-sm font-medium whitespace-nowrap md:px-4 md:py-2", `op-p${i}`, `op-n${i}`)}>
              <HugeiconsIcon icon={node.icon} strokeWidth={1.75} className="size-5 shrink-0 text-primary" />
              <span className="sr-only md:not-sr-only">{node.title}</span>
            </a>
          ))}
        </div>
      </div>
    </div>
  </section>
);

export { Platform841 };
