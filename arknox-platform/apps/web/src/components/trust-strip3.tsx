import type { IconSvgElement } from "@hugeicons/react";
import { HugeiconsIcon } from "@hugeicons/react";
import { cn } from "@/lib/utils";

interface Certification {
  icon: IconSvgElement;
  name: string;
  href?: string;
}

interface TrustStrip3Props {
  certifications: Certification[];
  guarantees?: string[];
  className?: string;
}

const TrustStrip3 = ({ certifications, guarantees = [], className }: TrustStrip3Props) => {
  return (
    <section className={cn("border-y border-border py-6", className)}>
      <div className="wrap">
        <div className="flex flex-col items-center gap-6 md:flex-row md:justify-between">
          <ul className="flex flex-wrap items-center justify-center gap-3 md:justify-start">
            {certifications.map((cert) => (
              <li key={cert.name}>
                <a
                  href={cert.href}
                  className="flex items-center gap-2 rounded-full bg-surface px-3 py-1.5 transition-colors duration-150 hover:bg-tint"
                >
                  <HugeiconsIcon icon={cert.icon} className="size-5 text-primary" />
                  <span className="text-sm font-medium">{cert.name}</span>
                </a>
              </li>
            ))}
          </ul>
          <ul className="flex flex-wrap items-center justify-center gap-4 text-sm text-muted-foreground md:justify-end">
            {guarantees.map((guarantee) => (
              <li key={guarantee} className="flex items-center gap-1.5">
                <span className="size-1.5 rounded-full bg-primary" />
                {guarantee}
              </li>
            ))}
          </ul>
        </div>
      </div>
    </section>
  );
};

export { TrustStrip3 };
