import type { IconSvgElement } from "@hugeicons/react";
import { ArrowUp01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";

import { cn } from "@/lib/utils";

interface FooterLink {
  name: string;
  href: string;
}

interface FooterGroup {
  title: string;
  links: FooterLink[];
}

interface Social {
  label: string;
  href: string;
  icon: IconSvgElement;
}

interface Contact {
  label: string;
  href: string;
  icon: IconSvgElement;
  dir?: "ltr";
}

interface Footer19Props {
  brand: string;
  home: string;
  logo: string;
  tagline: string;
  proofs: { label: string; href: string }[];
  socials: Social[];
  groups: FooterGroup[];
  contactTitle: string;
  contacts: Contact[];
  policiesTitle: string;
  policies: FooterLink[];
  copyright: string;
  backToTop: string;
  className?: string;
}

const heading =
  "mb-2.5 text-sm font-semibold leading-normal text-foreground";
const link =
  "text-sm leading-normal text-muted-foreground transition-colors duration-150 hover:text-foreground";

const Footer19 = ({
  brand,
  home,
  logo,
  tagline,
  proofs,
  socials,
  groups,
  contactTitle,
  contacts,
  policiesTitle,
  policies,
  copyright,
  backToTop,
  className,
}: Footer19Props) => {
  return (
    <section className={cn("border-t border-border bg-background print:hidden", className)}>
      <footer className="wrap py-16 lg:py-20">
        <div className="flex w-full flex-col justify-between gap-12 lg:flex-row">
          <div className="flex basis-1/3 flex-col gap-6">
            <a href={home} aria-label={brand} className="inline-flex items-center gap-2.5 font-display text-2xl">
              <span data-logo className="relative inline-flex size-9 shrink-0">
                <img src={logo} alt="" width="36" height="36" className="size-full" />
              </span>
              {brand}
            </a>
            <p className="max-w-sm text-sm text-muted-foreground">{tagline}</p>
            <ul className="flex flex-wrap gap-2">
              {proofs.map((proof) => (
                <li key={proof.label}>
                  <a
                    href={proof.href}
                    className="inline-flex rounded-full border border-border bg-surface px-3 py-1 text-xs font-medium transition-colors hover:border-primary"
                  >
                    {proof.label}
                  </a>
                </li>
              ))}
            </ul>
            <ul className="flex items-center gap-1">
              {socials.map((item) => (
                <li key={item.label}>
                  <a
                    href={item.href}
                    aria-label={item.label}
                    rel="noopener"
                    className="flex size-10 items-center justify-center rounded-full text-muted-foreground transition-colors duration-150 hover:bg-surface hover:text-foreground"
                  >
                    <HugeiconsIcon icon={item.icon} className="size-5" />
                  </a>
                </li>
              ))}
            </ul>
          </div>
          <div className="flex w-full basis-2/3 flex-col gap-12">
            <div className="grid gap-8 sm:grid-cols-2 md:grid-cols-4">
              {groups.map((group) => (
                <nav key={group.title} aria-label={group.title}>
                  <h2 className={heading}>{group.title}</h2>
                  <ul className="flex flex-col gap-2.5">
                    {group.links.map((item) => (
                      <li key={item.href + item.name}>
                        <a className={link} href={item.href}>
                          {item.name}
                        </a>
                      </li>
                    ))}
                  </ul>
                </nav>
              ))}
            </div>
            <div className="grid gap-10 rounded-xl bg-surface p-6 lg:grid-cols-[0.8fr_1.2fr]">
              <div>
                <h2 className={heading}>{contactTitle}</h2>
                <ul className="flex flex-col gap-2.5">
                  {contacts.map((item) => (
                    <li key={item.href}>
                      <a href={item.href} className={cn(link, "flex w-fit items-center gap-2")}>
                        <HugeiconsIcon icon={item.icon} className="size-4 text-primary" />
                        {item.dir ? <bdi dir={item.dir}>{item.label}</bdi> : item.label}
                      </a>
                    </li>
                  ))}
                </ul>
              </div>
              <nav aria-label={policiesTitle}>
                <h2 className={heading}>{policiesTitle}</h2>
                <ul className="grid gap-x-8 gap-y-2.5 sm:grid-cols-2">
                  {policies.map((item) => (
                    <li key={item.href}>
                      <a className={cn(link, "text-[0.8125rem]")} href={item.href}>
                        {item.name}
                      </a>
                    </li>
                  ))}
                </ul>
              </nav>
            </div>
          </div>
        </div>
        <div className="mt-12 flex flex-wrap items-center justify-between gap-4 border-t border-border pt-6 text-sm text-muted-foreground">
          <p>{copyright}</p>
          <a href="#content" className="inline-flex items-center gap-1.5 transition-colors hover:text-foreground">
            <HugeiconsIcon icon={ArrowUp01Icon} className="size-4" />
            {backToTop}
          </a>
        </div>
      </footer>
    </section>
  );
};

export { Footer19 };
export type { Footer19Props };
