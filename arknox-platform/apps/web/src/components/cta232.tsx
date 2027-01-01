import { ArrowRight01Icon, ArrowUpRight01Icon, BankIcon, File01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";

import { cn } from "@/lib/utils";
import { illustration232 } from "@/data/illustration232";
import { marked } from "@/data/marked";
import { Button } from "@/components/ui/button";

interface Card {
  title: string;
  description: string;
  href: string;
}

interface Cta232Props {
  badge: string;
  heading: string;
  description: string;
  images: string[];
  primary: { text: string; url: string };
  secondary: { text: string; url: string };
  cards: [Card, Card];
  className?: string;
}

const icons = [BankIcon, File01Icon];

const Illustration = ({ className }: { className?: string }) => (
  <svg width="571" height="560" viewBox="0 0 571 560" fill="none" aria-hidden="true" className={cn("absolute top-1/2 hidden -translate-y-1/2 text-primary lg:block", className)}>
    <path className="opacity-20" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round" d={illustration232.under} />
    <path className="ill-draw" pathLength="1" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" d={illustration232.line} />
  </svg>
);

const GridLineHorizontal = ({ className }: { className?: string }) => (
  <div
    className={cn(
      "absolute left-[calc(var(--offset)/2*-1)] h-[var(--height)] w-[calc(100%+var(--offset))]",
      "[--background:#ffffff] [--color:rgba(0,0,0,0.2)] [--color-dark:rgba(255,255,255,0.2)] [--fade-stop:90%] [--height:1px] [--offset:20px] [--width:5px]",
      "bg-[linear-gradient(to_right,var(--color),var(--color)_50%,transparent_0,transparent)]",
      "[background-size:var(--width)_var(--height)]",
      "[mask:linear-gradient(to_left,var(--background)_var(--fade-stop),transparent),_linear-gradient(to_right,var(--background)_var(--fade-stop),transparent),_linear-gradient(black,black)]",
      "[mask-composite:exclude]",
      "z-30",
      "dark:bg-[linear-gradient(to_right,var(--color-dark),var(--color-dark)_50%,transparent_0,transparent)]",
      className,
    )}
  />
);

const GridLineVertical = ({ className }: { className?: string }) => (
  <div
    className={cn(
      "absolute top-[calc(var(--offset)/2*-1)] h-[calc(100%+var(--offset))] w-[var(--width)]",
      "[--background:#ffffff] [--color:rgba(0,0,0,0.2)] [--color-dark:rgba(255,255,255,0.2)] [--fade-stop:90%] [--height:5px] [--offset:80px] [--width:1px]",
      "bg-[linear-gradient(to_bottom,var(--color),var(--color)_50%,transparent_0,transparent)]",
      "[background-size:var(--width)_var(--height)]",
      "[mask:linear-gradient(to_top,var(--background)_var(--fade-stop),transparent),_linear-gradient(to_bottom,var(--background)_var(--fade-stop),transparent),_linear-gradient(black,black)]",
      "[mask-composite:exclude]",
      "z-30",
      "dark:bg-[linear-gradient(to_bottom,var(--color-dark),var(--color-dark)_50%,transparent_0,transparent)]",
      className,
    )}
  />
);

const ThreeDMarquee = ({ images, className }: { images: string[]; className?: string }) => {
  const chunkSize = Math.ceil(images.length / 4);
  const chunks = Array.from({ length: 4 }, (_, col) => images.slice(col * chunkSize, col * chunkSize + chunkSize));
  return (
    <div className={cn("mx-auto block h-[600px] overflow-hidden rounded-2xl max-sm:h-100", className)} aria-hidden="true">
      <div className="flex size-full items-center justify-center">
        <div className="size-[1720px] shrink-0 scale-50 sm:scale-75 lg:scale-100">
          <div className="relative top-96 right-[50%] grid size-full origin-top-left grid-cols-4 gap-8 transform-3d [transform:rotateX(55deg)_rotateY(0deg)_rotateZ(-45deg)]">
            {chunks.map((subarray, col) => (
              <div key={col} className={cn("flex flex-col items-start gap-8", col % 2 === 0 ? "mq3d-down" : "mq3d-up")}>
                <GridLineVertical className="-left-4" />
                {subarray.map((image, index) => (
                  <div className="relative" key={`${col}-${index}`}>
                    <GridLineHorizontal className="-top-4" />
                    <img src={image} alt="" loading="lazy" width={970} height={700} className="aspect-[970/700] rounded-lg object-cover ring ring-gray-950/5 transition-transform duration-300 ease-in-out hover:-translate-y-2.5 hover:shadow-2xl" />
                  </div>
                ))}
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
};

const Cta232 = ({ badge, heading, description, images, primary, secondary, cards, className }: Cta232Props) => {
  return (
    <section data-cta232 className={cn("relative isolate overflow-hidden py-24 md:py-32", className)}>
      <Illustration className="left-0" />
      <Illustration className="right-0 scale-x-[-1] scale-y-[-1]" />
      <div className="wrap relative z-10">
        <div className="mx-auto flex max-w-4xl flex-col items-center bg-background pb-3 text-center">
          <span className="text-md flex w-fit items-center gap-3 rounded-full bg-muted/60 px-5 py-1 tracking-tight">
            <span className="size-2 rounded-full bg-foreground" />
            {badge}
          </span>
          <h2 className="mt-5 text-5xl font-medium tracking-tighter text-balance md:text-7xl">
            {marked(heading).map((part, i) =>
              part.mark ? (
                <span key={i} className="line-shadow relative z-0 inline-flex text-foreground [--shadow-color:var(--color-primary)]" data-text={part.text}>
                  {part.text}
                </span>
              ) : (
                <span key={i} className="text-muted-foreground/60">
                  {part.text}
                </span>
              ),
            )}
          </h2>
        </div>

        <div className="mt-12 grid grid-cols-1 items-center gap-8 lg:grid-cols-2 lg:gap-5">
          <div className="flex flex-col justify-center gap-8 bg-background py-6 pe-6">
            <p className="max-w-xl text-lg text-muted-foreground">{description}</p>
            <div className="flex flex-wrap gap-4">
              <Button size="lg" className="group rounded-full" asChild>
                <a href={primary.url}>
                  {primary.text}
                  <HugeiconsIcon icon={ArrowRight01Icon} className="size-4 -rotate-45 transition-all ease-out group-hover:rotate-0 rtl:scale-x-[-1]" />
                </a>
              </Button>
              <Button size="lg" variant="secondary" className="rounded-full" asChild>
                <a href={secondary.url}>{secondary.text}</a>
              </Button>
            </div>
            <div className="divide-y divide-border overflow-hidden rounded-2xl border border-border bg-surface">
              {cards.map((card, index) => (
                <a key={card.href + card.title} href={card.href} className="group flex items-center gap-5 px-6 py-5 transition-colors hover:bg-background">
                  <span className="grid size-12 shrink-0 place-items-center rounded-xl border border-border bg-background text-primary">
                    <HugeiconsIcon icon={icons[index]} className="size-5" />
                  </span>
                  <span className="flex flex-1 flex-col gap-0.5">
                    <span className="text-lg font-medium tracking-tight">{card.title}</span>
                    <span className="text-sm text-muted-foreground">{card.description}</span>
                  </span>
                  <HugeiconsIcon icon={ArrowUpRight01Icon} className="size-5 shrink-0 text-muted-foreground transition-transform group-hover:-translate-y-0.5 group-hover:text-foreground rtl:-scale-x-100" />
                </a>
              ))}
            </div>
          </div>
          <div className="items-center justify-center">
            <ThreeDMarquee images={images} />
          </div>
        </div>
      </div>
    </section>
  );
};

export { Cta232 };
