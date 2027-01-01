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
  description: string;
  stats: Stat[];
  photos: [Photo, Photo, Photo];
  cta?: { text: string; url: string };
  className?: string;
}

const placement = ["start-0 top-[12%] h-[78%] w-[34%]", "start-[24%] top-[44%] h-[52%] w-[46%]", "end-0 top-[20%] h-[70%] w-[32%]"];

const Resources10 = ({ publisher, edition, heading, description, stats, photos, cta, className }: Resources10Props) => {
  const lead = stats[0];
  return (
    <section className={cn("overflow-hidden py-16 md:py-24", className)}>
      <div className="wrap">
        <div className="grid gap-12 lg:grid-cols-12 lg:items-center lg:gap-16">
          <div className="lg:col-span-6">
            <div className="flex items-center justify-between gap-6 border-b border-border pb-3 text-sm font-medium">
              <span className="text-foreground">{publisher}</span>
              <span className="text-muted-foreground">{edition}</span>
            </div>
            <div className="relative mt-6 h-[19rem] sm:h-[24rem] lg:h-[28rem]">
              {photos.map((item, index) => (
                <div key={index} className={cn("absolute transition-transform duration-500 hover:-translate-y-1.5", placement[index])}>
                  <Pic photo={item.photo} alt={item.alt ?? ""} className="size-full rounded-lg border-4 border-background object-cover md:rounded-xl md:border-[6px]" />
                </div>
              ))}
              {lead && (
                <div className="absolute start-[33%] top-0 w-[40%] sm:w-[32%]">
                  <div
                    aria-hidden="true"
                    className="flex aspect-square flex-col justify-between overflow-hidden rounded-lg border-4 border-background bg-primary p-3 text-white sm:p-4 md:rounded-xl md:border-[6px] md:p-5"
                  >
                    <span className="text-3xl font-semibold tracking-tighter sm:text-4xl md:text-5xl">{lead.value}</span>
                    <span className="text-[11px] leading-snug font-medium sm:text-xs md:text-sm">{lead.label}</span>
                  </div>
                </div>
              )}
            </div>
          </div>
          <div className="lg:col-span-6">
            <h2 className="text-4xl font-semibold tracking-tight text-balance md:text-5xl">{heading}</h2>
            <p className="mt-4 max-w-xl text-muted-foreground md:text-lg">{description}</p>
            <dl className="mt-8 grid grid-cols-2 border-y border-border sm:grid-cols-4">
              {stats.map((item, index) => (
                <div key={item.label} className={cn("py-4", index > 0 && "sm:border-s sm:border-border sm:ps-4")}>
                  <dt className="text-xs text-muted-foreground">{item.label}</dt>
                  <dd className="mt-1 text-2xl font-semibold tabular-nums">{item.value}</dd>
                </div>
              ))}
            </dl>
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
