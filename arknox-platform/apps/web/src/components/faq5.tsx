import { cn } from "@/lib/utils";

interface FaqItem {
  question: string;
  answer: string;
  lang?: string;
  dir?: string;
}

interface Faq5Props {
  badge: string;
  heading: string;
  description: string;
  faqs: FaqItem[];
  all?: { text: string; url: string };
  className?: string;
}

const Faq5 = ({ badge, heading, description, faqs, all, className }: Faq5Props) => (
  <section id="faq" className={cn("py-32", className)}>
    <div className="wrap">
      <div className="text-center">
        <span className="inline-flex items-center rounded-md bg-primary px-2 py-0.5 text-xs font-medium text-primary-foreground">{badge}</span>
        <h2 className="mt-4 text-4xl font-semibold">{heading}</h2>
        <p className="mt-6 font-medium text-muted-foreground">{description}</p>
      </div>
      <div className="mx-auto mt-14 max-w-xl">
        {faqs.map((faq, index) => (
          <div key={faq.question} className="mb-8 flex gap-4" lang={faq.lang} dir={faq.dir}>
            <span className="flex size-6 shrink-0 items-center justify-center rounded-sm bg-secondary font-mono text-xs text-primary">{index + 1}</span>
            <div>
              <div className="mb-2 flex items-center justify-between">
                <h3 className="font-medium">{faq.question}</h3>
              </div>
              <p className="text-sm text-muted-foreground">{faq.answer}</p>
            </div>
          </div>
        ))}
        {all && (
          <a href={all.url} className="inline-flex text-sm font-semibold text-primary underline-offset-4 hover:underline">{all.text}</a>
        )}
      </div>
    </div>
  </section>
);

export { Faq5 };
