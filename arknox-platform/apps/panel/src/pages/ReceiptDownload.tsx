import { useState, type ReactNode } from 'react'
import { Button } from '@/components/ui/button'
import { errorText } from '../api'
import { saveFile } from '../download'
import { paymentsSource } from '../payments/source'
import { usePanel } from '../shell/panel'

type Props = {
  projectPid: string
  paymentPid: string
  label?: string
  variant: 'link' | 'outline'
  className?: string
  children: ReactNode
}

/** Downloads a payment's receipt; what went wrong is said under the button, not on a page of its own. */
export function ReceiptDownload({ projectPid, paymentPid, label, children, ...look }: Props) {
  const { current } = usePanel()
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')

  async function download() {
    setBusy(true)
    setError('')
    try {
      const { blob, name } = await paymentsSource.receipt(current!.pid, projectPid, paymentPid)
      saveFile(blob, name ?? 'receipt.pdf')
    } catch (cause) {
      setError(errorText(cause))
    } finally {
      setBusy(false)
    }
  }

  return (
    <span className="inline-flex max-w-60 flex-col items-start gap-1">
      <Button size="sm" aria-label={label} loading={busy} onClick={() => void download()} {...look}>
        {children}
      </Button>
      {error && (
        <span role="alert" className="text-sm whitespace-normal text-destructive-foreground">
          {error}
        </span>
      )}
    </span>
  )
}
