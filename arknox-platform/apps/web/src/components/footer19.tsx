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
  "mb-2.5 text-sm font-semibold leading-normal text-on-night";
const link =
  "text-sm leading-normal text-on-night/70 transition-colors duration-150 hover:text-on-night";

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
    <section className={cn("relative overflow-hidden border-t border-white/10 bg-night-deep text-on-night print:hidden", className)}>
      <footer className="wrap relative z-10 pt-16 lg:pt-20">
        <div className="grid gap-12 lg:grid-cols-[1.3fr_repeat(4,1fr)_1.2fr]">
          <div className="flex flex-col gap-6 lg:pe-6">
            <a href={home} aria-label={brand} className="inline-flex items-center gap-2.5 font-display text-2xl text-on-night">
              <span data-logo className="relative inline-flex size-9 shrink-0">
                <img src={logo} alt="" width="36" height="36" className="size-full" />
              </span>
              {brand}
            </a>
            <p className="max-w-xs text-sm text-on-night/70">{tagline}</p>
            <ul className="flex flex-wrap gap-2">
              {proofs.map((proof) => (
                <li key={proof.label}>
                  <a
                    href={proof.href}
                    className="inline-flex rounded-full border border-white/20 bg-white/5 px-3 py-1 text-xs font-medium text-on-night transition-colors hover:border-primary"
                  >
                    {proof.label}
                  </a>
                </li>
              ))}
            </ul>
            <ul className="flex items-center gap-2">
              {socials.map((item) => (
                <li key={item.label}>
                  <a
                    href={item.href}
                    aria-label={item.label}
                    rel="noopener"
                    className="flex size-10 items-center justify-center rounded-full border border-white/15 text-on-night/80 transition-colors duration-150 hover:border-primary hover:bg-primary hover:text-white"
                  >
                    <HugeiconsIcon icon={item.icon} className="size-5" />
                  </a>
                </li>
              ))}
            </ul>
          </div>
          {groups.map((group) => (
            <nav key={group.title} aria-label={group.title}>
              <h2 className={heading}>{group.title}</h2>
              <ul className="flex flex-col gap-3">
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
          <div>
            <h2 className={heading}>{contactTitle}</h2>
            <ul className="flex flex-col gap-3">
              {contacts.map((item) => (
                <li key={item.href}>
                  <a href={item.href} className={cn(link, "flex w-fit items-center gap-2.5")}>
                    <HugeiconsIcon icon={item.icon} className="size-4 shrink-0 text-primary" />
                    {item.dir ? <bdi dir={item.dir}>{item.label}</bdi> : item.label}
                  </a>
                </li>
              ))}
            </ul>
          </div>
        </div>
        <nav aria-label={policiesTitle} className="mt-14 border-t border-white/10 pt-6">
          <h2 className="sr-only">{policiesTitle}</h2>
          <ul className="flex flex-wrap gap-x-6 gap-y-2">
            {policies.map((item) => (
              <li key={item.href}>
                <a className={cn(link, "text-[0.8125rem]")} href={item.href}>
                  {item.name}
                </a>
              </li>
            ))}
          </ul>
        </nav>
        <div className="mt-6 flex flex-wrap items-center justify-between gap-4 pb-8 text-sm text-on-night/60">
          <p>{copyright}</p>
          <a href="#content" className="inline-flex items-center gap-1.5 transition-colors hover:text-on-night">
            <HugeiconsIcon icon={ArrowUp01Icon} className="size-4" />
            {backToTop}
          </a>
        </div>
      </footer>
      <p aria-hidden="true" className="pointer-events-none -mt-6 select-none text-center font-display text-[24vw] leading-[0.8] font-semibold tracking-tight text-white/[0.04]">
        {brand}
      </p>
    </section>
  );
};

export { Footer19 };
export type { Footer19Props };
