import { cn } from "@/lib/utils";

import { Separator } from "@/components/ui/separator";

interface TimelinePhase {
  date: string;
  title: string;
  description: string;
  tag?: string;
}

interface Timeline10Props {
  eyebrow?: string;
  heading: string;
  description?: string;
  phases: TimelinePhase[];
  className?: string;
}

const Timeline10 = ({ eyebrow, heading, description, phases, className }: Timeline10Props) => {
  return (
    <section className={cn("py-16 md:py-24", className)}>
      <div className="wrap">
        <div className="max-w-2xl">
          {eyebrow && <p className="mb-3 text-sm font-semibold text-primary">{eyebrow}</p>}
          <h2 className="text-3xl font-semibold tracking-tight text-balance md:text-4xl">{heading}</h2>
          {description && <p className="mt-4 text-lg text-muted-foreground">{description}</p>}
        </div>
        <div className="relative w-full pt-10 md:pt-24">
          <div className="relative flex flex-col items-center">
            <Separator className="absolute -top-8 start-0 hidden md:block" />
            <div className="absolute -top-8 start-0 hidden h-0.5 w-full bg-primary md:block" />
            <ol className="grid w-full gap-8 md:grid-cols-4">
              {phases.map((phase) => (
                <li key={phase.title} className="relative space-y-2">
                  <Separator orientation="vertical" className="absolute top-6 start-0 block md:hidden" />
                  <div className="absolute top-0 -start-[9px] z-10 flex size-5 items-center justify-center rounded-full bg-primary p-1 md:-top-10 md:start-0">
                    <div className="size-full rounded-full bg-background" />
                  </div>
                  <div className="ps-7 md:ps-0">
                    <p className="text-sm font-medium text-primary tabular-nums">
                      <bdi>{phase.date}</bdi>
                    </p>
                    <h3 className="mt-1 text-xl font-semibold tracking-tight">
                      {phase.title}
                      {phase.tag && <span className="ms-2 rounded-full bg-tint px-2 py-0.5 align-middle font-sans text-xs font-semibold text-primary">{phase.tag}</span>}
                    </h3>
                    <p className="mt-1 text-sm text-muted-foreground">{phase.description}</p>
                  </div>
                </li>
              ))}
            </ol>
          </div>
        </div>
      </div>
    </section>
  );
};

export { Timeline10 };
