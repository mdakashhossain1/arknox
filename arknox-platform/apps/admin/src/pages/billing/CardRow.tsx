import type { ReactNode } from 'react'

/** One labelled fact in a card's `<dl>`: beside its label, or under it on a phone. */
export function CardRow({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex flex-col gap-0.5 sm:flex-row sm:gap-3">
      <dt className="shrink-0 text-muted-foreground text-sm sm:w-28">{label}</dt>
      <dd className="min-w-0 text-sm tabular-nums">{children}</dd>
    </div>
  )
}
