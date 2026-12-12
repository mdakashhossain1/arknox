import { Tick02Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import type { ReactNode } from 'react'

export function Saved({ children }: { children: ReactNode }) {
  return (
    <span role="status" className="flex items-center gap-1.5 text-sm font-medium text-success-foreground">
      {children && <HugeiconsIcon icon={Tick02Icon} className="size-4.5 shrink-0" aria-hidden="true" />}
      {children}
    </span>
  )
}
