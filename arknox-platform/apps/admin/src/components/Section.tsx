import type { ReactNode } from 'react'
import { Card } from '@/components/ui/card'

type Props = { title: ReactNode; description: string; aside?: ReactNode; children: ReactNode }

export function Section({ title, description, aside, children }: Props) {
  return (
    <section className="@container">
      <div className="grid gap-3 @3xl:grid-cols-[minmax(0,1fr)_minmax(0,2fr)] @3xl:gap-8">
        <div className="flex flex-col items-start gap-1.5 @3xl:pt-2">
          <h2 className="font-semibold text-base">{title}</h2>
          <p className="max-w-prose text-muted-foreground text-sm">{description}</p>
          {aside}
        </div>
        <Card className="min-w-0">{children}</Card>
      </div>
    </section>
  )
}
