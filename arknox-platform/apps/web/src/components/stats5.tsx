import { cn } from "@/lib/utils";

interface Stat {
  value: string;
  label: string;
}

interface Stats5Props {
  heading?: string;
  stats: Stat[];
  className?: string;
}

const Stats5 = ({ heading, stats, className }: Stats5Props) => {
  return (
    <section className={cn("py-16 md:py-24", className)}>
      <div className="wrap">
        {heading && <h2 className="mb-12 text-center text-3xl font-semibold tracking-tight md:text-4xl">{heading}</h2>}
        <div className="grid grid-cols-2 gap-10 lg:grid-cols-4">
          {stats.map((stat) => (
            <div key={stat.label} className="group w-full">
              <div className="relative mb-4 text-5xl font-bold text-primary tabular-nums transition-transform duration-300 group-hover:scale-105 md:mb-6 lg:text-6xl">
                <span>{stat.value}</span>
                <div className="absolute -bottom-2 start-0 h-1 w-12 rounded-full bg-primary" />
              </div>
              <p className="text-muted-foreground md:text-lg">{stat.label}</p>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
};

export { Stats5 };
