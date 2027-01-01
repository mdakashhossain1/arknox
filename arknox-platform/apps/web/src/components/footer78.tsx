import { cn } from "@/lib/utils";

interface FooterLink {
  label: string;
  href: string;
  dir?: "ltr";
}

interface FooterColumn {
  title: string;
  links: FooterLink[];
}

interface Footer78Props {
  brand: string;
  brandHref: string;
  logo: string;
  description: string;
  action: FooterLink;
  columns: FooterColumn[];
  company: string;
  legal: FooterLink[];
  social: FooterLink[];
  image: { src: string; alt: string };
  className?: string;
}

const Footer78 = ({ brand, brandHref, logo, description, action, columns, company, legal, social, image, className }: Footer78Props) => {
  return (
    <section className={cn(className)}>
      <footer>
        <div className="relative mx-auto w-[calc(100%-2rem)] max-w-[75rem] border-t border-border">
          <div className="grid gap-12 px-6 pt-16 pb-12 md:grid-cols-[1.3fr_repeat(4,1fr)] md:px-10">
            <div className="flex flex-col items-start gap-5">
              <a href={brandHref} aria-label={brand} className="group/logo flex items-center gap-2 text-[1.35rem] font-semibold tracking-[-0.04em]">
                <img src={logo} alt="" width="32" height="32" className="size-8 shrink-0" />
                <span>{brand}</span>
              </a>
              <p className="max-w-xs text-sm leading-relaxed text-muted-foreground">{description}</p>
              <a
                href={action.href}
                className="inline-flex h-10 items-center justify-center rounded-full border border-border bg-surface px-5 text-sm font-medium shadow-xs transition-colors hover:border-primary"
              >
                {action.label}
              </a>
            </div>

            <div className="grid grid-cols-2 gap-10 sm:grid-cols-4 md:col-span-4">
              {columns.map((group) => (
                <div key={group.title}>
                  <h2 className="text-sm text-muted-foreground">{group.title}</h2>
                  <ul className="mt-4 space-y-2.5">
                    {group.links.map((link) => (
                      <li key={link.label}>
                        <a href={link.href} dir={link.dir} className="text-sm transition-colors hover:text-primary">
                          {link.label}
                        </a>
                      </li>
                    ))}
                  </ul>
                </div>
              ))}
            </div>
          </div>

          <div className="mx-6 flex flex-col gap-4 border-t border-border py-6 text-sm md:mx-10 md:flex-row md:items-center md:justify-between">
            <p className="text-muted-foreground">{company}</p>
            <ul className="flex flex-wrap gap-x-6 gap-y-2">
              {legal.map((link) => (
                <li key={link.label}>
                  <a href={link.href} className="transition-colors hover:text-primary">
                    {link.label}
                  </a>
                </li>
              ))}
              {social.map((link) => (
                <li key={link.label}>
                  <a href={link.href} rel="noopener" className="text-muted-foreground transition-colors hover:text-foreground">
                    {link.label}
                  </a>
                </li>
              ))}
            </ul>
          </div>
        </div>

        <div className="relative h-72 md:h-[28rem]">
          <div aria-hidden className="f78-arch pointer-events-none absolute inset-0">
            <img src={image.src} alt={image.alt} width="1672" height="941" loading="lazy" decoding="async" className="absolute inset-0 size-full object-cover object-[50%_40%]" />
          </div>
          <div className="absolute inset-x-0 bottom-4 mx-auto w-[calc(100%-2rem)] max-w-[75rem] px-6 md:bottom-10 md:px-10">
            <canvas data-footer-shader data-text={brand} hidden aria-hidden className="font-serif aspect-[4.4/1] w-full" />
            <p data-footer-fallback aria-hidden className="font-serif text-center text-[22vw] leading-none font-bold tracking-tight text-primary md:text-[12rem]">
              {brand}
            </p>
          </div>
        </div>
      </footer>
    </section>
  );
};

export { Footer78 };
