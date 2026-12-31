import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";

interface Action {
  text: string;
  url: string;
  variant?: "default" | "outline";
  external?: boolean;
}

interface Cta10Props {
  heading: string;
  description: string;
  actions: Action[];
  className?: string;
}

const Cta10 = ({ heading, description, actions, className }: Cta10Props) => {
  return (
    <section className={cn("py-12 md:py-16 lg:py-24", className)}>
      <div className="wrap">
        <div className="flex w-full flex-col gap-10 overflow-hidden rounded-lg bg-surface p-8 md:rounded-xl lg:flex-row lg:items-center lg:p-12">
          <div className="flex flex-1 flex-col gap-3 md:gap-4 lg:gap-6">
            <h2 className="text-2xl font-semibold tracking-tight text-balance md:text-4xl">{heading}</h2>
            <p className="max-w-xl text-muted-foreground lg:text-lg">{description}</p>
          </div>
          <div className="flex shrink-0 flex-col gap-2 sm:flex-row sm:flex-wrap">
            {actions.map((action) => (
              <Button key={action.url + action.text} variant={action.variant ?? "default"} size="lg" asChild>
                <a href={action.url} rel={action.external ? "noopener" : undefined}>
                  {action.text}
                </a>
              </Button>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
};

export { Cta10 };
