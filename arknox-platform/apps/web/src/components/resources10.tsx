import type { PhotoData } from "@/data/photos";
import { cn } from "@/lib/utils";
import { Pic } from "@/components/ui/pic";

interface Stat {
  value: string;
  label: string;
}

interface Photo {
  photo: PhotoData;
  alt?: string;
}

interface Resources10Props {
  publisher: string;
  edition: string;
  heading: string;
  accent?: string;
  description: string;
  stats: Stat[];
  photos: [Photo, Photo, Photo];
  cta?: { text: string; url: string };
  className?: string;
}

const depths = [10, 22, 16];
const placement = ["start-0 top-[12%] h-[78%] w-[34%]", "start-[24%] top-[44%] h-[52%] w-[46%]", "end-0 top-[20%] h-[70%] w-[32%]"];

const Resources10 = ({ publisher, edition, heading, accent, description, stats, photos, cta, className }: Resources10Props) => {
  return (
    <section className={cn("overflow-hidden py-16 md:py-24", className)}>
      <div className="wrap">
        <div className="collage-root grid gap-12 lg:grid-cols-12 lg:items-center lg:gap-16">
          <div className="lg:col-span-6">
            <div className="flex items-center justify-between gap-6 border-b border-border pb-3 text-sm font-medium">
              <span className="text-foreground">{publisher}</span>
              <span className="text-muted-foreground">{edition}</span>
            </div>
            <div data-collage className="relative mt-6 h-[19rem] sm:h-[24rem] lg:h-[28rem]">
              {photos.map((item, index) => (
                <div key={index} data-depth={depths[index]} className={cn("absolute", placement[index])}>
                  <Pic photo={item.photo} alt={item.alt ?? ""} className="size-full rounded-lg border-4 border-background object-cover md:rounded-xl md:border-[6px]" />
                </div>
              ))}
              <div data-depth="28" className="absolute start-[33%] top-0 w-[40%] sm:w-[32%]">
                <div
                  aria-hidden="true"
                  className="relative aspect-square overflow-hidden rounded-lg border-4 border-background bg-primary text-white sm:p-0 md:rounded-xl md:border-[6px]"
                >
                  {stats.map((item) => (
                    <div key={item.label} className="stat-cycle absolute inset-0 flex flex-col justify-between p-3 sm:p-4 md:p-5">
                      <span className="text-3xl font-semibold tracking-tighter sm:text-4xl md:text-5xl">{item.value}</span>
                      <span className="text-[11px] leading-snug font-medium sm:text-xs md:text-sm">{item.label}</span>
                    </div>
                  ))}
                </div>
              </div>
            </div>
          </div>
          <div className="lg:col-span-6">
            <h2 className="text-4xl font-semibold tracking-tight text-balance md:text-5xl">
              {heading} {accent && <span className="text-muted-foreground">{accent}</span>}
            </h2>
            <p className="mt-4 max-w-xl text-muted-foreground md:text-lg">{description}</p>
            <ul className="mt-8 flex flex-col border-y border-border py-2">
              {stats.map((item) => (
                <li key={item.label} tabIndex={0} className="finding group/finding grid cursor-default grid-cols-[5.5rem_1fr] items-baseline gap-4 py-3 outline-none">
                  <span className="text-2xl font-semibold tracking-tight text-muted-foreground/60 tabular-nums transition-colors duration-300 group-hover/finding:text-primary group-focus/finding:text-primary md:text-3xl">{item.value}</span>
                  <span className="text-muted-foreground transition-colors duration-300 group-hover/finding:text-foreground group-focus/finding:text-foreground md:text-lg">{item.label}</span>
                </li>
              ))}
            </ul>
            {cta && (
              <a href={cta.url} className="mt-8 inline-flex h-11 items-center rounded-lg bg-primary px-6 text-sm font-semibold text-primary-foreground transition-colors hover:bg-primary/90">
                {cta.text}
              </a>
            )}
          </div>
        </div>
      </div>
    </section>
  );
};

export { Resources10 };
