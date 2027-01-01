import { cn } from "@/lib/utils";

import { Button } from "@/components/ui/button";

interface Photo {
  src: string;
  alt: string;
}

interface Stat {
  value: string;
  label: string;
}

interface About44Props {
  lineOne: string;
  lineTwo: string;
  story: string;
  stats: Stat[];
  cta: { text: string; url: string };
  secondary: { text: string; url: string };
  centre: Photo;
  photos: Photo[];
  className?: string;
}

const PLACEMENTS = [
  "a44-p1 left-[5%] top-[22%] w-[26vw] md:left-[13%] md:w-[13vw]",
  "a44-p2 right-[4%] top-[36%] w-[25vw] md:right-[14%] md:w-[12vw]",
  "a44-p3 left-[12%] bottom-[16%] w-[22vw] md:left-[24%] md:w-[10vw]",
];
const TILTS = ["-rotate-[9deg]", "rotate-[8deg]", "rotate-[5deg]"];

const About44 = ({ lineOne, lineTwo, story, stats, cta, secondary, centre, photos, className }: About44Props) => (
  <section className={cn("overflow-hidden bg-background py-20 text-foreground md:py-28", className)}>
    <div data-about44 className="relative h-[120vw] md:h-[46vw] md:max-h-[820px]">
      <h1 className="pointer-events-none absolute inset-0 z-10 flex flex-col justify-between text-[15vw] leading-[0.85] font-semibold tracking-[-0.06em] md:text-[10vw]">
        <span className="block overflow-hidden pb-[0.08em] ps-[4vw]">
          <span className="a44-rise block">{lineOne}</span>
        </span>
        <span className="block self-end overflow-hidden pe-[4vw] pb-[0.08em]">
          <span className="a44-rise a44-late block">{lineTwo}</span>
        </span>
      </h1>

      <div className="a44-centre absolute top-1/2 left-1/2 z-0 aspect-[4/5] w-[44vw] -translate-x-1/2 -translate-y-1/2 md:w-[20vw]">
        <div className="a44-enter a44-d3 size-full">
          <img src={centre.src} alt={centre.alt} className="a44-inner size-full object-cover" />
        </div>
      </div>

      {photos.slice(0, PLACEMENTS.length).map((photo, index) => (
        <div key={photo.src} className={cn("a44-layer absolute z-20", PLACEMENTS[index])}>
          <div className={cn("a44-enter", `a44-e${index}`)}>
            <div className={cn("a44-drift", `a44-f${index}`)}>
              <div className={cn("aspect-[4/5] bg-background p-1.5 shadow-sm ring-1 ring-border", TILTS[index])}>
                <img src={photo.src} alt={photo.alt} className="size-full object-cover" />
              </div>
            </div>
          </div>
        </div>
      ))}
    </div>

    <div className="mx-auto mt-14 grid max-w-7xl gap-12 px-5 md:mt-20 md:grid-cols-12 md:px-8">
      <div className="md:col-span-6">
        <p className="text-xl leading-snug tracking-tight md:text-2xl">{story}</p>
        <div className="mt-8 flex flex-wrap items-center gap-3">
          <Button asChild className="h-12 rounded-full px-7 text-base font-semibold">
            <a href={cta.url}>{cta.text}</a>
          </Button>
          <Button asChild variant="secondary" className="h-12 rounded-full px-7 text-base font-semibold">
            <a href={secondary.url}>{secondary.text}</a>
          </Button>
        </div>
      </div>
      <dl className="grid grid-cols-3 gap-6 self-end border-t border-border pt-6 md:col-span-5 md:col-start-8">
        {stats.map((stat) => (
          <div key={stat.label} className="flex flex-col gap-1">
            <dt className="order-2 text-xs text-muted-foreground md:text-sm">{stat.label}</dt>
            <dd className="order-1 text-3xl font-semibold tracking-tight tabular-nums md:text-5xl">{stat.value}</dd>
          </div>
        ))}
      </dl>
    </div>
  </section>
);

export { About44 };
