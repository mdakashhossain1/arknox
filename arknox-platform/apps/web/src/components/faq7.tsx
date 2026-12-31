import { ArrowDown01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { cn } from "@/lib/utils";

import { Button } from "@/components/ui/button";

interface Faq {
  question: string;
  answer: string;
  lang?: string;
  dir?: string;
}

interface Faq7Props {
  heading: string;
  lead: string;
  contact: { text: string; url: string };
  all: { text: string; url: string };
  faqs: Faq[];
  openFirst?: boolean;
  className?: string;
}

const Faq7 = ({ heading, lead, contact, all, faqs, openFirst = true, className }: Faq7Props) => {
  return (
    <section id="faq" className={cn("py-16 md:py-24", className)}>
      <div className="wrap">
        <div className="mx-auto grid max-w-7xl gap-10 md:grid-cols-2">
          <div className="flex flex-col gap-6 md:sticky md:top-28 md:self-start">
            <h2 className="text-3xl font-semibold tracking-tight text-balance md:text-4xl">{heading}</h2>
            <p className="text-lg text-muted-foreground">{lead}</p>
            <div className="flex flex-wrap gap-3">
              <Button size="lg" variant="outline" asChild>
                <a href={contact.url}>{contact.text}</a>
              </Button>
              <Button size="lg" asChild>
                <a href={all.url}>{all.text}</a>
              </Button>
            </div>
          </div>
          <div className="border-t border-border">
            {faqs.map((faq, index) => (
              <details key={faq.question} name="faq" open={openFirst && index === 0} className="group border-b border-border" lang={faq.lang} dir={faq.dir}>
                <summary className="flex cursor-pointer list-none items-center justify-between gap-4 py-4 text-start font-medium transition-colors hover:text-primary [&::-webkit-details-marker]:hidden">
                  {faq.question}
                  <HugeiconsIcon icon={ArrowDown01Icon} className="size-5 shrink-0 text-muted-foreground transition-transform duration-200 group-open:rotate-180" />
                </summary>
                <p className="pb-4 text-muted-foreground text-pretty">{faq.answer}</p>
              </details>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
};

export { Faq7 };
