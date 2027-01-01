import { cn } from "@/lib/utils";

interface SealProps {
  main: string;
  sub: string;
  className?: string;
}

const Seal = ({ main, sub, className }: SealProps) => (
  <svg viewBox="0 0 120 120" role="img" aria-label={`${main} ${sub}`} className={cn("size-28 shrink-0 text-primary", className)}>
    <circle cx="60" cy="60" r="56" fill="none" stroke="currentColor" strokeWidth="3" />
    <circle cx="60" cy="60" r="49" fill="none" stroke="currentColor" strokeWidth="1" strokeDasharray="2 3.5" />
    <circle cx="60" cy="60" r="41" fill="currentColor" fillOpacity="0.1" stroke="currentColor" strokeWidth="1.5" />
    <text x="60" y="63" textAnchor="middle" fontSize="23" fontWeight="700" fill="currentColor" fontFamily="var(--font-display, serif)">
      {main}
    </text>
    <text x="60" y="80" textAnchor="middle" fontSize="8.5" fontWeight="600" letterSpacing="1.2" fill="currentColor">
      {sub}
    </text>
  </svg>
);

export { Seal };
export type { SealProps };
