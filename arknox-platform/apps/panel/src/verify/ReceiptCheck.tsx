import { Alert02Icon, CheckmarkBadge02Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useEffect, useState } from 'react'
import { useParams } from 'react-router'
import { Spinner } from '@/components/ui/spinner'
import { api, ApiError } from '../api'
import { formatDay, formatMoney } from '../format'
import { LanguageSelect } from '../LanguageSelect'
import { m } from '../paraglide/messages'

type Receipt = { number: string; paidOn: string; amount: number; currency: string; reversed: boolean }
type State = { status: 'loading' } | { status: 'found'; receipt: Receipt } | { status: 'missing' } | { status: 'failed' }

export function ReceiptCheck() {
  const { payment = '' } = useParams()
  const [state, setState] = useState<State>({ status: 'loading' })

  useEffect(() => {
    let gone = false
    api<Receipt>(`/verify/receipt/${encodeURIComponent(payment)}`).then(
      (receipt) => !gone && setState({ status: 'found', receipt }),
      (cause) => !gone && setState({ status: cause instanceof ApiError && cause.status === 404 ? 'missing' : 'failed' }),
    )
    return () => {
      gone = true
    }
  }, [payment])

  return (
    <main className="grid min-h-svh place-items-center bg-stage p-4">
      <div className="flex w-full max-w-md flex-col gap-5 rounded-xl border bg-card p-6 shadow-xs sm:p-8">
        {state.status === 'loading' && (
          <div className="grid place-items-center py-8">
            <Spinner className="size-8" />
          </div>
        )}
        {state.status === 'found' && <Found receipt={state.receipt} />}
        {(state.status === 'missing' || state.status === 'failed') && (
          <div className="flex flex-col items-center gap-3 text-center">
            <HugeiconsIcon icon={Alert02Icon} className="size-10 text-destructive" aria-hidden="true" />
            <h1 className="text-xl font-bold">{state.status === 'missing' ? m.verify_receipt_missing() : m.verify_receipt_failed()}</h1>
            <p className="text-sm text-muted-foreground">{state.status === 'missing' ? m.verify_receipt_missing_text() : m.error_generic()}</p>
          </div>
        )}
        <div className="flex justify-center">
          <LanguageSelect />
        </div>
      </div>
    </main>
  )
}

function Found({ receipt }: { receipt: Receipt }) {
  return (
    <div className="flex flex-col gap-5">
      <div className="flex flex-col items-center gap-3 text-center">
        <HugeiconsIcon
          icon={receipt.reversed ? Alert02Icon : CheckmarkBadge02Icon}
          className={receipt.reversed ? 'size-10 text-warning-foreground' : 'size-10 text-success-foreground'}
          aria-hidden="true"
        />
        <h1 className="text-xl font-bold">{receipt.reversed ? m.verify_receipt_reversed() : m.verify_receipt_valid()}</h1>
        <p className="text-sm text-muted-foreground">{m.verify_receipt_text()}</p>
      </div>
      <dl className="grid gap-px overflow-hidden rounded-lg border bg-border text-sm">
        {[
          [m.verify_receipt_number(), receipt.number],
          [m.verify_receipt_date(), formatDay(receipt.paidOn)],
          [m.verify_receipt_amount(), formatMoney(receipt.amount, receipt.currency)],
        ].map(([label, value]) => (
          <div key={label} className="flex items-center justify-between gap-4 bg-card px-4 py-3">
            <dt className="text-muted-foreground">{label}</dt>
            <dd className="font-semibold tabular-nums">
              <bdi>{value}</bdi>
            </dd>
          </div>
        ))}
      </dl>
    </div>
  )
}
