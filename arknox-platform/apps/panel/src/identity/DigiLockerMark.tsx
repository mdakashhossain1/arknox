import { cn } from '@/lib/utils'
import { formatNumber } from '../format'
import { m } from '../paraglide/messages'

/**
 * Clean vector mark representing DigiLocker on a white rounded tile so it reads
 * identically in both light and dark themes (matching apps/panel/src/assets/brands/).
 * Replace with an official press-kit asset once approved before launch.
 */
export function DigiLockerMark({ className }: { className?: string }) {
  return (
    <span
      className={cn(
        'inline-grid size-9 shrink-0 place-items-center rounded-lg border border-border/80 bg-white shadow-xs',
        className,
      )}
      aria-hidden="true"
    >
      <svg viewBox="0 0 32 32" className="size-6" fill="none" xmlns="http://www.w3.org/2000/svg">
        <defs>
          <linearGradient id="dl-cloud" x1="4" y1="6" x2="28" y2="26" gradientUnits="userSpaceOnUse">
            <stop stopColor="#4F46E5" />
            <stop offset="1" stopColor="#2563EB" />
          </linearGradient>
        </defs>
        <path
          d="M9.5 23.5h13.2a5.3 5.3 0 0 0 .9-10.52A7.5 7.5 0 0 0 9.4 10.6a4.8 4.8 0 0 0 .1 12.9Z"
          fill="url(#dl-cloud)"
        />
        <circle cx="16" cy="15.8" r="2.1" fill="#ffffff" />
        <path d="M14.7 17.3h2.6l.45 3.2h-3.5l.45-3.2Z" fill="#ffffff" />
      </svg>
    </span>
  )
}

export function DigiLockerBadge({ className }: { className?: string }) {
  return (
    <span
      dir="ltr"
      className={cn(
        'inline-flex items-center gap-1.5 rounded-full border border-indigo-200 bg-white px-2.5 py-0.5 text-xs font-semibold text-indigo-700 shadow-xs dark:border-indigo-500/30 dark:bg-white dark:text-indigo-700',
        className,
      )}
    >
      <svg viewBox="0 0 32 32" className="size-3.5 shrink-0" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
        <path
          d="M9.5 23.5h13.2a5.3 5.3 0 0 0 .9-10.52A7.5 7.5 0 0 0 9.4 10.6a4.8 4.8 0 0 0 .1 12.9Z"
          fill="#4F46E5"
        />
        <circle cx="16" cy="15.8" r="2.2" fill="#ffffff" />
        <path d="M14.6 17.3h2.8l.45 3.2h-3.7l.45-3.2Z" fill="#ffffff" />
      </svg>
      DigiLocker
    </span>
  )
}

/** Compact row of accepted eKYC method pills (DigiLocker, PAN, GST, +3 more). */
export function VerificationMethodChips({ className }: { className?: string }) {
  return (
    <span className={cn('inline-flex flex-wrap items-center gap-1.5', className)}>
      <DigiLockerBadge />
      <span className="inline-flex items-center rounded-full border border-border bg-background/90 px-2 py-0.5 text-[0.6875rem] font-semibold text-foreground shadow-xs dark:bg-card">
        PAN
      </span>
      <span className="inline-flex items-center rounded-full border border-border bg-background/90 px-2 py-0.5 text-[0.6875rem] font-semibold text-foreground shadow-xs dark:bg-card">
        GST
      </span>
      <span className="inline-flex items-center rounded-full border border-border/80 bg-muted/80 px-2 py-0.5 text-[0.6875rem] font-medium text-muted-foreground">
        {m.identity_more_methods({ count: formatNumber(3) })}
      </span>
    </span>
  )
}
