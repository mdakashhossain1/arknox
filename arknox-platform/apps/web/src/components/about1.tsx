import { cn } from "@/lib/utils";

import { Pic } from "@/components/ui/pic";
import type { PhotoData } from "@/data/photos";

interface Section {
  title: string;
  text: string;
}

interface About1Props {
  heading?: string;
  sections: Section[];
  photo?: PhotoData;
  photoAlt?: string;
  className?: string;
}

const About1 = ({ heading, sections, photo, photoAlt = "", className }: About1Props) => {
  return (
    <section className={cn("py-16 md:py-24", className)}>
      <div className="wrap">
        <div className="flex flex-col gap-12 lg:gap-16">
          {photo && (
            <Pic
              photo={photo}
              alt={photoAlt}
              sizes="(min-width: 1200px) 1120px, 100vw"
              className="aspect-4/3 w-full rounded-2xl object-cover md:aspect-21/9"
            />
          )}
          {heading && <h2 className="max-w-3xl text-3xl font-semibold tracking-tight text-balance md:text-5xl">{heading}</h2>}
          <div className="grid gap-12 md:grid-cols-3 md:gap-10">
            {sections.map((section, index) => (
              <div key={section.title} className="flex flex-col gap-4 border-t border-border pt-6">
                <p className="text-sm font-semibold text-primary tabular-nums">{String(index + 1).padStart(2, "0")}</p>
                <h3 className="text-2xl font-semibold tracking-tight">{section.title}</h3>
                <p className="text-lg leading-8 text-pretty text-muted-foreground">{section.text}</p>
              </div>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
};

export { About1 };
