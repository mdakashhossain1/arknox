import { Download04Icon, Invoice01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useCallback, useId, useState } from 'react'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Select, SelectItem, SelectPopup, SelectTrigger, SelectValue } from '@/components/ui/select'
import { Skeleton } from '@/components/ui/skeleton'
import { currencyDigits, formatDay, formatMoney } from '../format'
import { m } from '../paraglide/messages'
import { paymentsSource, toCsv, type PaymentRow, type ReportFilter } from '../payments/source'
import { projectsSource } from '../projects/source'
import { useSource } from '../projects/useSource'
import { LoadFailure, Message, Page, Section } from '../shell/Page'
import { usePanel } from '../shell/panel'
import { MethodName } from './MethodName'
import { methodLabel } from './methodLabels'

const ALL = 'all'

/** Every payment across the organization's projects and the money added to its balance, with a CSV download. */
export function Payments() {
  const { current } = usePanel()
  const [filter, setFilter] = useState<ReportFilter>({})
  const projects = useSource(current?.pid, projectsSource.projects)
  const load = useCallback((orgPid: string) => paymentsSource.report(orgPid, filter), [filter])
  const report = useSource(current?.pid, load)
  const id = useId()
  const rows = report.data

  function download() {
    if (!rows) return
    const header = [m.balance_date(), m.payments_column_what(), m.payments_column_receipt(), m.pay_method(), m.pay_reference(), m.payments_column_currency(), m.payments_column_amount(), m.payments_column_tax()]
    const plain = (minor: number, currency: string) => (minor / 10 ** currencyDigits(currency)).toFixed(currencyDigits(currency))
    const lines = rows.map((row) => [
      row.date,
      describe(row),
      row.receipt ?? '',
      methodLabel(row.method),
      row.reference ?? '',
      row.currency,
      plain(row.amount, row.currency),
      plain(row.tax, row.currency),
    ])
    const url = URL.createObjectURL(new Blob([toCsv(header, lines)], { type: 'text/csv;charset=utf-8' }))
    const link = document.createElement('a')
    link.href = url
    link.download = `payments-${filter.from ?? 'start'}-${filter.to ?? 'today'}.csv`
    link.click()
    setTimeout(() => URL.revokeObjectURL(url), 1000)
  }

  return (
    <Page
      title={m.menu_payments()}
      description={m.payments_description()}
      action={
        <Button size="lg" variant="outline" disabled={!rows?.length} onClick={download}>
          <HugeiconsIcon icon={Download04Icon} aria-hidden="true" />
          {m.payments_download()}
        </Button>
      }
    >
      <Section title={m.payments_filters()}>
        <div className="grid gap-4 sm:grid-cols-3">
          <div className="flex flex-col gap-1.5">
            <label htmlFor={`${id}-from`} className="text-sm font-semibold">
              {m.payments_from()}
            </label>
            <Input id={`${id}-from`} type="date" dir="ltr" value={filter.from ?? ''} max={filter.to} onChange={(event) => setFilter({ ...filter, from: event.target.value || undefined })} />
          </div>
          <div className="flex flex-col gap-1.5">
            <label htmlFor={`${id}-to`} className="text-sm font-semibold">
              {m.payments_to()}
            </label>
            <Input id={`${id}-to`} type="date" dir="ltr" value={filter.to ?? ''} min={filter.from} onChange={(event) => setFilter({ ...filter, to: event.target.value || undefined })} />
          </div>
          <div className="flex flex-col gap-1.5">
            <span id={`${id}-project`} className="text-sm font-semibold">
              {m.payments_project()}
            </span>
            <Select
              value={filter.project ?? ALL}
              onValueChange={(value) => setFilter({ ...filter, project: value && value !== ALL ? (value as string) : undefined })}
            >
              <SelectTrigger aria-labelledby={`${id}-project`} className="bg-window">
                <SelectValue>
                  {(value: string | null) =>
                    !value || value === ALL ? m.payments_all_projects() : (projects.data?.find((project) => project.pid === value)?.name ?? '')
                  }
                </SelectValue>
              </SelectTrigger>
              <SelectPopup alignItemWithTrigger={false} className="max-h-80">
                <SelectItem value={ALL} label={m.payments_all_projects()}>
                  {m.payments_all_projects()}
                </SelectItem>
                {projects.data?.map((project) => (
                  <SelectItem key={project.pid} value={project.pid} label={project.name}>
                    <bdi>{project.name}</bdi>
                  </SelectItem>
                ))}
              </SelectPopup>
            </Select>
          </div>
        </div>
      </Section>
      <Section title={m.payments_list()}>
        {report.failed ? (
          <LoadFailure message={m.error_generic()} onRetry={report.reload} />
        ) : !rows ? (
          <Skeleton className="h-40 rounded-xl motion-reduce:animate-none" />
        ) : rows.length === 0 ? (
          <Message icon={Invoice01Icon} title={m.payments_empty()}>
            <p className="text-muted-foreground">{m.payments_empty_text()}</p>
          </Message>
        ) : (
          <PaymentTable rows={rows} />
        )}
      </Section>
    </Page>
  )
}

function describe(row: PaymentRow) {
  if (row.kind === 'deposit') return m.payments_added_to_balance()
  if (row.kind === 'reversal') return m.payments_reversal({ project: row.project ?? '' })
  return row.project ?? ''
}

export function PaymentTable({ rows }: { rows: PaymentRow[] }) {
  const { current } = usePanel()
  const head = 'border-b py-2 text-sm font-semibold whitespace-nowrap text-muted-foreground'
  const cell = 'border-b py-3.5 align-top group-last:border-b-0'

  return (
    <table className="w-full border-collapse tabular-nums">
      <thead className="max-sm:sr-only">
        <tr>
          <th scope="col" className={`${head} pe-4 text-start`}>{m.balance_date()}</th>
          <th scope="col" className={`${head} pe-4 text-start`}>{m.payments_column_what()}</th>
          <th scope="col" className={`${head} pe-4 text-start`}>{m.payments_column_receipt()}</th>
          <th scope="col" className={`${head} text-end`}>{m.payments_column_amount()}</th>
        </tr>
      </thead>
      <tbody>
        {rows.map((row) => (
          <tr key={row.pid} className="group">
            <td className={`${cell} pe-4 whitespace-nowrap max-sm:hidden`}>{formatDay(row.date)}</td>
            <td className={`${cell} w-full pe-4`}>
              <span className="block font-semibold wrap-anywhere">
                <bdi>{describe(row)}</bdi>
              </span>
              <span className="block text-sm text-muted-foreground">
                <MethodName method={row.method} />
                {row.reference && (
                  <>
                    {' · '}
                    <bdi dir="ltr">{row.reference}</bdi>
                  </>
                )}
              </span>
              {row.reversed && <span className="block text-sm text-warning-foreground">{m.payments_reversed()}</span>}
              <span className="block text-sm text-muted-foreground sm:hidden">{formatDay(row.date)}</span>
            </td>
            <td className={`${cell} pe-4 whitespace-nowrap`}>
              {row.receipt && row.projectPid && current ? (
                <a
                  href={paymentsSource.receiptUrl(current.pid, row.projectPid, row.pid)}
                  download
                  className="inline-flex items-center gap-1.5 text-sm font-semibold text-primary underline-offset-4 hover:underline"
                  aria-label={m.payments_receipt_named({ number: row.receipt })}
                >
                  <HugeiconsIcon icon={Download04Icon} className="size-4" aria-hidden="true" />
                  <bdi dir="ltr">{row.receipt}</bdi>
                </a>
              ) : (
                <span className="text-sm text-muted-foreground">—</span>
              )}
            </td>
            <td className={`${cell} text-end font-bold whitespace-nowrap ${row.amount < 0 ? 'text-destructive-foreground' : ''}`}>
              <bdi>{formatMoney(row.amount, row.currency)}</bdi>
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  )
}
