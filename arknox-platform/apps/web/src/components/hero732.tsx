import { ArrowRight01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import type { IconSvgElement } from "@hugeicons/react";
import { cn } from "@/lib/utils";

import { Pic } from "@/components/ui/pic";
import type { PhotoData } from "@/data/photos";

type Frame =
  | { kind: "photo"; photo: PhotoData }
  | { kind: "code"; label: string; code: string }
  | { kind: "icon"; icon: IconSvgElement; label: string };

interface Hero732Props {
  titleLines: [string, string];
  description: string;
  cta: { text: string; url: string };
  frames: Frame[];
  className?: string;
}

const DELAYS = [
  "h732-n0", "h732-n1", "h732-n2", "h732-n3", "h732-n4", "h732-n5", "h732-n6", "h732-n7",
  "h732-n8", "h732-n9", "h732-n10", "h732-n11", "h732-n12", "h732-n13", "h732-n14", "h732-n15",
  "h732-n16", "h732-n17", "h732-n18", "h732-n19", "h732-n20", "h732-n21", "h732-n22", "h732-n23",
  "h732-n24", "h732-n25", "h732-n26", "h732-n27", "h732-n28", "h732-n29", "h732-n30", "h732-n31",
];

const PER_SIDE = 16;

const FrameFace = ({ frame }: { frame: Frame }) => {
  if (frame.kind === "photo") return <Pic photo={frame.photo} alt="" sizes="220px" className="size-full object-cover" />;
  if (frame.kind === "code") {
    return (
      <div className="flex size-full flex-col bg-night-deep p-3 text-on-night" dir="ltr">
        <div className="mb-2 flex items-center gap-1.5">
          <span className="size-2 rounded-full bg-white/30" />
          <span className="size-2 rounded-full bg-white/30" />
          <span className="size-2 rounded-full bg-primary" />
          <span className="ms-auto text-[10px] text-white/60">{frame.label}</span>
        </div>
        <pre className="overflow-hidden font-mono text-[10.5px] leading-[1.5] text-white/85">{frame.code}</pre>
      </div>
    );
  }
  return (
    <div className="flex size-full flex-col items-center justify-center gap-3 bg-surface">
      <HugeiconsIcon icon={frame.icon} className="size-12 text-primary" />
      <span className="text-sm font-medium text-foreground">{frame.label}</span>
    </div>
  );
};

const Hero732 = ({ titleLines, description, cta, frames, className }: Hero732Props) => {
  const cards = Array.from({ length: PER_SIDE * 2 }, (_, i) => {
    const side = i % 2 === 0 ? "h732-l" : "h732-r";
    const row = Math.floor(i / 2) % 2 === 0 ? "h732-up" : "h732-down";
    return { frame: frames[i % frames.length], side, row, delay: DELAYS[i] };
  });

  return (
    <section className={cn("relative h-[46rem] min-h-[640px] overflow-hidden bg-background text-foreground", className)}>
      <div className="h732-stage pointer-events-none absolute inset-0" aria-hidden="true">
        {cards.map((card, i) => (
          <div key={i} className={cn("h732-card overflow-hidden rounded-xl bg-surface", card.side, card.row, card.delay)}>
            <FrameFace frame={card.frame} />
          </div>
        ))}
      </div>

      <div className="relative z-10 flex h-full flex-col items-center justify-center px-6 pb-8 text-center">
        <div className="h732-rise max-w-2xl rounded-3xl bg-background/85 px-4 py-6">
          <h2 className="font-serif text-4xl leading-[1.05] tracking-tight md:text-6xl">
            {titleLines[0]}
            <br />
            <span>{titleLines[1]}</span>
          </h2>
          <p className="mx-auto mt-5 max-w-md text-base text-muted-foreground">{description}</p>
        </div>

        <a
          href={cta.url}
          className="h732-rise h732-rise-late group mt-6 flex w-full max-w-xl items-center gap-2 rounded-2xl border border-border bg-background p-2 shadow-sm"
        >
          <span className="min-w-0 flex-1 truncate px-3 py-2 text-start text-sm text-muted-foreground">{cta.text}</span>
          <span className="grid size-10 shrink-0 place-items-center rounded-xl bg-primary text-white">
            <HugeiconsIcon icon={ArrowRight01Icon} className="size-4 transition-transform group-hover:translate-x-0.5 rtl:-scale-x-100 rtl:group-hover:-translate-x-0.5" />
          </span>
        </a>
      </div>
    </section>
  );
};

export { Hero732 };
export type { Frame };
