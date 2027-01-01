import { Cancel01Icon, Add01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";

import { cn } from "@/lib/utils";

interface FaqItem {
  question: string;
  summary: string;
  answer: string[];
  lang?: string;
  dir?: string;
}

interface Faq38Props {
  heading: string;
  description: string;
  image: string;
  imageAlt: string;
  caption: string;
  closeLabel: string;
  items: FaqItem[];
  className?: string;
}

const Faq38 = ({ heading, description, image, imageAlt, caption, closeLabel, items, className }: Faq38Props) => {
  return (
    <section id="faq" className={cn("py-24 md:py-32", className)}>
      <div className="wrap">
        <div className="grid gap-14 lg:grid-cols-12 lg:gap-16">
          <div className="lg:col-span-5">
            <div className="lg:sticky lg:top-24">
              <h2 className="text-4xl font-semibold tracking-tight text-balance md:text-6xl">{heading}</h2>
              <p className="mt-5 max-w-md text-lg text-pretty text-muted-foreground">{description}</p>
              <figure className="mt-10 hidden lg:block">
                <img src={image} alt={imageAlt} loading="lazy" className="aspect-[4/5] w-full rounded-2xl object-cover" />
                <figcaption className="mt-3 text-sm text-muted-foreground">{caption}</figcaption>
              </figure>
            </div>
          </div>

          <ul className="border-b border-border lg:col-span-7">
            {items.map((item) => (
              <li key={item.question} className="border-t border-border" lang={item.lang} dir={item.dir}>
                <button
                  type="button"
                  data-faq-open
                  className="group flex w-full items-start gap-6 py-7 text-start outline-none focus-visible:ring-3 focus-visible:ring-ring/50 md:py-9"
                >
                  <span className="flex-1">
                    <span className="block text-2xl leading-tight font-semibold tracking-tight text-balance transition-colors group-hover:text-muted-foreground md:text-4xl">{item.question}</span>
                    <span className="mt-3 block text-muted-foreground md:text-lg">{item.summary}</span>
                  </span>
                  <span className="mt-1 flex size-10 shrink-0 items-center justify-center rounded-full border border-border transition-colors group-hover:bg-foreground group-hover:text-background md:mt-1.5">
                    <HugeiconsIcon icon={Add01Icon} strokeWidth={2} className="size-5" />
                  </span>
                </button>
                <dialog data-faq-dialog className="faq-dialog m-auto w-[calc(100%-2rem)] rounded-xl bg-background p-6 text-foreground ring-1 ring-border sm:max-w-xl">
                  <div className="flex items-start justify-between gap-4">
                    <div className="flex flex-col gap-2">
                      <h3 className="text-2xl leading-tight font-semibold tracking-tight">{item.question}</h3>
                      <p className="text-base text-muted-foreground">{item.summary}</p>
                    </div>
                    <button type="button" data-faq-close aria-label={closeLabel} className="flex size-8 shrink-0 items-center justify-center rounded-full border border-border">
                      <HugeiconsIcon icon={Cancel01Icon} strokeWidth={2} className="size-4" />
                    </button>
                  </div>
                  {item.answer.length > 0 && (
                    <div className="mt-5 space-y-4 border-t border-border pt-5 leading-relaxed text-muted-foreground">
                      {item.answer.map((paragraph) => (
                        <p key={paragraph}>{paragraph}</p>
                      ))}
                    </div>
                  )}
                </dialog>
              </li>
            ))}
          </ul>

          <figure className="lg:hidden">
            <img src={image} alt={imageAlt} loading="lazy" className="aspect-[4/3] w-full rounded-2xl object-cover" />
            <figcaption className="mt-3 text-sm text-muted-foreground">{caption}</figcaption>
          </figure>
        </div>
      </div>
    </section>
  );
};

export { Faq38 };
