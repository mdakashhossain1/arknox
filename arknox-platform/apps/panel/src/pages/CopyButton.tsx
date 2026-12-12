import { Copy01Icon, Tick02Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { m } from '../paraglide/messages'

export function CopyButton({ value, label }: { value: string; label: string }) {
  const [state, setState] = useState<'idle' | 'copied' | 'failed'>('idle')

  async function copy() {
    try {
      await navigator.clipboard.writeText(value)
      setState('copied')
    } catch {
      setState('failed')
    }
  }

  return (
    <>
      <Button variant="outline" size="icon" className="shrink-0 bg-window" aria-label={label} onClick={copy}>
        <HugeiconsIcon
          icon={state === 'copied' ? Tick02Icon : Copy01Icon}
          className={state === 'copied' ? 'text-success-foreground' : ''}
          aria-hidden="true"
        />
      </Button>
      <span role="status" className={state === 'failed' ? 'basis-full text-sm text-destructive-foreground' : 'sr-only'}>
        {state === 'copied' && m.copied()}
        {state === 'failed' && m.copy_failed()}
      </span>
    </>
  )
}
