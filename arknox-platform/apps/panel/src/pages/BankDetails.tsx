import { useId } from 'react'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import { m } from '../paraglide/messages'
import type { BankAccount } from '../projects/types'
import { richText } from '../richText'
import { CopyButton } from './CopyButton'

const fields: [Exclude<keyof BankAccount, 'on' | 'transfers'>, () => string][] = [
  ['holder', () => m.bank_holder()],
  ['bankName', () => m.bank_name()],
  ['accountNumber', () => m.bank_account_number()],
  ['ifsc', () => m.bank_ifsc()],
  ['upiId', () => m.bank_upi()],
  ['swift', () => m.bank_swift()],
  ['instructions', () => m.bank_instructions()],
]

const prose =
  '[&_a]:text-primary [&_a]:underline [&_blockquote]:border-s-2 [&_blockquote]:ps-3 [&_h2]:font-bold [&_h3]:font-semibold [&_ol]:list-decimal [&_ol]:ps-5 [&_ul]:list-disc [&_ul]:ps-5'

type Props = { data: BankAccount | undefined; failed: boolean; reload: () => void }

export function BankDetails({ data, failed, reload }: Props) {
  const id = useId()
  const filled = fields.flatMap(([key, label]) => {
    const value = data?.[key]?.trim()
    if (!value) return []
    const rich = key === 'instructions' ? richText(value) : undefined
    const text = rich ? rich.text : value
    return text ? [{ key, label: label(), text, html: rich?.html }] : []
  })

  return (
    <div className="flex flex-col gap-1.5">
      <p id={id} className="text-sm font-semibold">
        {m.bank_title()}
      </p>
      {!data && !failed && (
        <div role="status" aria-label={m.loading()}>
          <Skeleton className="h-24 motion-reduce:animate-none" />
        </div>
      )}
      {failed && (
        <div className="flex flex-wrap items-center gap-2">
          <p role="alert" className="text-sm text-destructive-foreground">
            {m.load_failed()}
          </p>
          <Button type="button" variant="outline" size="sm" onClick={reload}>
            {m.retry()}
          </Button>
        </div>
      )}
      {data && !filled.length && <p className="text-sm text-muted-foreground">{m.bank_none()}</p>}
      {!!filled.length && (
        <dl aria-labelledby={id} className="grid gap-x-4 gap-y-2 rounded-lg border bg-muted/30 px-4 py-3 text-sm sm:grid-cols-2">
          {filled.map(({ key, label, text, html }) => (
            <div key={key} className={`min-w-0 ${html === undefined ? '' : 'sm:col-span-2'}`}>
              <dt className="text-muted-foreground">{label}</dt>
              <dd className="flex flex-wrap items-center gap-2">
                {html === undefined ? (
                  <bdi className="min-w-0 flex-1 font-semibold wrap-anywhere">{text}</bdi>
                ) : (
                  <div
                    dir="auto"
                    className={`flex min-w-0 flex-1 flex-col gap-1 wrap-anywhere ${prose}`}
                    dangerouslySetInnerHTML={{ __html: html }}
                  />
                )}
                <CopyButton value={text} label={m.bank_copy({ field: label })} />
              </dd>
            </div>
          ))}
        </dl>
      )}
    </div>
  )
}
