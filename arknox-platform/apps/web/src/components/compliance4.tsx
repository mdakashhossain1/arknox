import { ArrowRight01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { cn } from "@/lib/utils";

interface Feature {
  title: string;
  description: string;
}

interface Certification {
  name: string;
  description: string;
  status: string;
  seal: string;
}

interface Compliance4Props {
  badge: string;
  heading: string;
  description: string;
  features: Feature[];
  certifications: Certification[];
  note: string;
  cta: { text: string; url: string };
  secondary: { text: string; url: string };
  className?: string;
}

const Compliance4 = ({ badge, heading, description, features, certifications, note, cta, secondary, className }: Compliance4Props) => {
  return (
    <section className={cn("py-32", className)}>
      <div className="wrap">
        <div className="grid gap-16 lg:grid-cols-2">
          <div className="flex flex-col justify-center">
            <span className="mb-6 inline-flex w-fit items-center rounded-full border border-border px-2.5 py-0.5 text-xs font-medium">{badge}</span>
            <h2 className="mb-6 text-4xl font-semibold tracking-tight text-balance md:text-5xl xl:text-6xl">{heading}</h2>
            <p className="mb-10 text-pretty text-muted-foreground md:text-lg">{description}</p>
            <div className="grid gap-8 sm:grid-cols-2">
              {features.map((feature) => (
                <div key={feature.title} className="flex flex-col gap-2">
                  <h3 className="font-semibold">{feature.title}</h3>
                  <p className="text-sm text-muted-foreground">{feature.description}</p>
                </div>
              ))}
            </div>
            <div className="mt-10 flex flex-wrap gap-4">
              <a href={cta.url} className="inline-flex h-11 items-center justify-center rounded-md bg-primary px-6 text-sm font-medium text-white transition-colors hover:bg-primary/90">
                {cta.text}
              </a>
              <a href={secondary.url} className="group inline-flex h-11 items-center justify-center gap-1.5 rounded-md px-6 text-sm font-medium transition-colors hover:bg-surface">
                {secondary.text}
                <HugeiconsIcon icon={ArrowRight01Icon} className="size-4 rtl:-scale-x-100" />
              </a>
            </div>
          </div>
          <div>
            <div className="relative grid grid-cols-2 gap-4 sm:gap-6">
              {certifications.map((cert) => (
                <div key={cert.name} className="group flex flex-col justify-between gap-4 rounded-2xl border border-border bg-surface p-6 sm:p-8">
                  <img src={cert.seal} alt="" width="288" height="288" loading="lazy" className="mx-auto size-32 rounded-full transition-transform duration-300 group-hover:scale-105" />
                  <div>
                    <h4 className="font-semibold">{cert.name}</h4>
                    <p className="text-xs text-muted-foreground">{cert.description}</p>
                    <p className="mt-2 text-xs font-medium text-primary">{cert.status}</p>
                  </div>
                </div>
              ))}
            </div>
            <p className="mt-4 text-xs text-muted-foreground">{note}</p>
          </div>
        </div>
      </div>
    </section>
  );
};

export { Compliance4 };
