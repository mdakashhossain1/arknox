import { Copy01Icon } from '@hugeicons/core-free-icons'
import { Button } from '@/components/ui/button'
import { copyText } from '../copyText'
import { m } from '../paraglide/messages'
import { Icon } from './Icon'

/** An id from another system, such as a Razorpay payment, with a button to copy it. */
export function CopyId({ id }: { id: string }) {
  return (
    <span className="flex flex-wrap items-center gap-1">
      <bdi dir="ltr" className="break-all font-mono text-xs">
        {id}
      </bdi>
      <Button variant="ghost" size="icon-xs" aria-label={`${m.copy()} ${id}`} onClick={() => void copyText(id)}>
        <Icon icon={Copy01Icon} />
      </Button>
    </span>
  )
}
