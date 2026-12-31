import { Award01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { cn } from "@/lib/utils";

import { Button } from "@/components/ui/button";
import { Pic } from "@/components/ui/pic";
import type { PhotoData } from "@/data/photos";

interface TeamProfileProps {
  eyebrow: string;
  name: string;
  role: string;
  story: string;
  since: string;
  photo: PhotoData;
  photoAlt: string;
  cta: { text: string; url: string };
  educationTitle: string;
  education: { title: string; place: string }[];
  notes: string[];
  className?: string;
}

const TeamProfile = ({ eyebrow, name, role, story, since, photo, photoAlt, cta, educationTitle, education, notes, className }: TeamProfileProps) => (
  <section aria-labelledby="leader-name" className={cn("py-12 md:py-20", className)}>
    <div className="wrap">
      <div className="grid items-center gap-8 rounded-2xl border border-border bg-card p-6 sm:grid-cols-[13rem_1fr] sm:p-8 lg:grid-cols-[16rem_1fr] lg:gap-12">
        <Pic photo={photo} alt={photoAlt} sizes="(min-width: 1024px) 256px, 208px" className="mx-auto aspect-3/4 w-48 rounded-2xl object-cover sm:w-full" />
        <div>
          <p className="text-sm font-semibold text-primary">{eyebrow}</p>
          <h2 id="leader-name" className="mt-3 text-3xl font-semibold tracking-tight lg:text-4xl">{name}</h2>
          <p className="mt-2 text-lg text-muted-foreground">{role}</p>
          <p className="mt-4 max-w-xl text-pretty">{story}</p>
          <p className="mt-5 inline-flex rounded-full bg-tint px-3 py-1 text-sm font-semibold text-primary">{since}</p>
          <div className="mt-6">
            <Button size="lg" asChild>
              <a href={cta.url}>{cta.text}</a>
            </Button>
          </div>
        </div>
        <div className="border-t border-border pt-6 sm:col-span-2">
          <h3 className="text-sm font-semibold text-muted-foreground">{educationTitle}</h3>
          <ul className="mt-4 grid gap-x-10 gap-y-4 sm:grid-cols-2">
            {education.map((item) => (
              <li key={item.title} className="flex items-start gap-3">
                <span className="flex size-9 shrink-0 items-center justify-center rounded-lg bg-tint text-primary">
                  <HugeiconsIcon icon={Award01Icon} className="size-4" />
                </span>
                <div>
                  <p className="font-semibold">{item.title}</p>
                  <p className="text-sm text-muted-foreground">{item.place}</p>
                </div>
              </li>
            ))}
          </ul>
          {notes.map((note) => (
            <p key={note} className="mt-4 max-w-3xl text-sm text-muted-foreground">{note}</p>
          ))}
        </div>
      </div>
    </div>
  </section>
);

export { TeamProfile };
