import { ArrowUpRight01Icon } from "@hugeicons/core-free-icons";
import type { IconSvgElement } from "@hugeicons/react";
import { HugeiconsIcon } from "@hugeicons/react";
import { cn } from "@/lib/utils";

import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Pic } from "@/components/ui/pic";
import type { PhotoData } from "@/data/photos";

interface Service {
  title: string;
  summary: string;
  href: string;
  icon: IconSvgElement;
  photo?: PhotoData;
}

interface Services12Props {
  heading: string;
  description: string;
  cta: { text: string; url: string };
  items: Service[];
  featured?: number;
  className?: string;
}

const Tile = ({ service, tall }: { service: Service; tall: boolean }) => (
  <a href={service.href} className="group block h-full rounded-xl focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary">
    <Card className="h-full gap-0 overflow-hidden p-0 transition-colors duration-200 group-hover:border-primary">
      <div className={cn("relative overflow-hidden bg-tint", tall ? "aspect-[4/3]" : "aspect-[16/9]")}>
        {service.photo ? (
          <Pic
            photo={service.photo}
            alt=""
            sizes="(min-width: 1024px) 380px, (min-width: 640px) 50vw, 100vw"
            className="size-full object-cover transition-transform duration-500 group-hover:scale-105"
          />
        ) : (
          <span className="flex size-full items-center justify-center text-primary">
            <HugeiconsIcon icon={service.icon} className="size-12" />
          </span>
        )}
      </div>
      <div className="flex items-start justify-between gap-4 p-5">
        <div>
          <h3 className="font-semibold">{service.title}</h3>
          <p className="mt-1.5 line-clamp-3 text-sm text-muted-foreground">{service.summary}</p>
        </div>
        <HugeiconsIcon
          icon={ArrowUpRight01Icon}
          className="size-5 shrink-0 text-muted-foreground transition-transform duration-200 group-hover:-translate-y-0.5 group-hover:translate-x-0.5 group-hover:text-primary rtl:-scale-x-100"
        />
      </div>
    </Card>
  </a>
);

const Services12 = ({ heading, description, cta, items, featured = 2, className }: Services12Props) => {
  return (
    <section className={cn("py-16 md:py-24", className)}>
      <div className="wrap grid grid-cols-1 gap-10 lg:grid-cols-3">
        <div className="flex flex-col justify-between lg:col-span-1">
          <div>
            <h2 className="mb-4 text-3xl font-semibold tracking-tight text-balance text-foreground md:text-5xl">{heading}</h2>
            <p className="max-w-xs text-base text-muted-foreground">{description}</p>
          </div>
          <Button variant="outline" className="mt-8 w-fit" asChild>
            <a href={cta.url}>
              {cta.text}
              <HugeiconsIcon icon={ArrowUpRight01Icon} className="ms-2 size-4 rtl:-scale-x-100" />
            </a>
          </Button>
        </div>
        <div className="grid grid-cols-1 gap-6 sm:grid-cols-2 lg:col-span-2">
          {items.slice(0, featured).map((service) => (
            <Tile key={service.href + service.title} service={service} tall />
          ))}
          <div className="col-span-full grid grid-cols-1 gap-4 sm:grid-cols-2">
            {items.slice(featured).map((service) => (
              <Tile key={service.href + service.title} service={service} tall={false} />
            ))}
          </div>
        </div>
      </div>
    </section>
  );
};

export { Services12 };
