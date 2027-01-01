import { ArrowRight01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { cn } from "@/lib/utils";

interface Place {
  name: string;
  landmark: string;
  image: string;
  hub: boolean;
}

interface GlobeReachProps {
  heading: string;
  description: string;
  primaryLabel: string;
  primaryHref: string;
  secondaryLabel: string;
  secondaryHref: string;
  creditsLabel: string;
  credits: { place: string; author: string; licence: string; url: string }[];
  places: Place[];
  geo: string;
  arcs: string;
  className?: string;
}

const GlobeReach = ({ heading, description, primaryLabel, primaryHref, secondaryLabel, secondaryHref, creditsLabel, credits, places, geo, arcs, className }: GlobeReachProps) => {
  const words = heading.split(" ");
  return (
    <section data-globe data-globe-places={geo} data-globe-arcs={arcs} className={cn("relative isolate h-svh max-h-[1100px] min-h-[760px] w-full touch-pan-y overflow-hidden bg-background text-foreground select-none", className)}>
      <div data-globe-mount aria-hidden="true" className="absolute inset-0" />

      <div className="absolute inset-0">
        {places.map((place, i) => (
          <div key={place.name} data-globe-av={i} className="g-av absolute start-0 top-0 opacity-0 will-change-transform">
            <div className="relative size-full transition-opacity duration-500">
              <img src={place.image} alt={place.landmark} draggable={false} width={256} height={256} className={cn("g-img size-full rounded-full object-cover ring-background", place.hub ? "ring-[5px]" : "ring-[3px]")} />
              <div className="g-label pointer-events-none absolute start-1/2 top-full mt-2.5 hidden -translate-x-1/2 text-center whitespace-nowrap transition-opacity duration-300 md:block rtl:translate-x-1/2" data-hub={place.hub ? "" : undefined}>
                <p className="bg-background/85 px-1 text-sm leading-tight font-medium">{place.name}</p>
                <p className="bg-background/85 px-1 text-xs leading-tight text-muted-foreground">{place.landmark}</p>
              </div>
            </div>
          </div>
        ))}
      </div>

      <div className="pointer-events-none relative z-[200] mx-auto flex max-w-6xl flex-col items-center px-6 pt-16 text-center sm:pt-20 lg:pt-24">
        <h2 className="text-[2.7rem] leading-[0.92] font-semibold tracking-[-0.05em] text-balance sm:text-6xl lg:text-[5.75rem]">
          {words.map((word, i) => (
            <span key={`${word}-${i}`} className={cn("inline-block overflow-hidden pb-[0.1em] align-bottom", i < words.length - 1 && "me-[0.25em]")}>
              <span className={cn("g-word inline-block", `g-w${Math.min(i, 11)}`)}>
                {word}
              </span>
            </span>
          ))}
        </h2>
        <p className="g-rise g-rise-1 mt-5 max-w-lg text-base text-pretty text-muted-foreground lg:mt-7 lg:text-lg">{description}</p>
        <div className="g-rise g-rise-2 pointer-events-auto mt-7 flex flex-wrap justify-center gap-3">
          <a href={primaryHref} className="inline-flex h-12 items-center gap-2 rounded-full bg-primary px-7 text-base font-semibold text-primary-foreground">
            {primaryLabel}
            <HugeiconsIcon icon={ArrowRight01Icon} strokeWidth={2} className="size-4 rtl:rotate-180" />
          </a>
          <a href={secondaryHref} className="inline-flex h-12 items-center rounded-full border border-border bg-background px-7 text-base font-semibold">
            {secondaryLabel}
          </a>
        </div>
      </div>

      <p className="pointer-events-auto absolute inset-x-0 bottom-3 z-[200] px-6 text-center text-[11px] leading-snug text-muted-foreground">
        {creditsLabel}:{" "}
        {credits.map((credit, i) => (
          <span key={credit.place}>
            <a href={credit.url} rel="noopener noreferrer" className="underline-offset-2 hover:underline">
              {credit.place} · {credit.author}, {credit.licence}
            </a>
            {i < credits.length - 1 ? "; " : ""}
          </span>
        ))}
      </p>
    </section>
  );
};

export { GlobeReach };
