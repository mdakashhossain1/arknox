import { Alert02Icon, CheckmarkCircle02Icon, Copy01Icon, InformationCircleIcon, ArrowRight01Icon, CancelCircleIcon } from '@hugeicons/core-free-icons'
import type { ReactNode } from 'react'
import { Link } from 'react-router'
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardHeader, CardPanel } from '@/components/ui/card'
import { Skeleton } from '@/components/ui/skeleton'
import { Icon } from '../../components/Icon'
import { LoadFailure } from '../../components/states'
import { copyText } from '../../copyText'
import { api, type RazorpayStatus } from '../../data'
import { formatDateTime, formatList, formatMoney, formatRelative } from '../../format'
import { gateways } from '../../gateways'
import { m } from '../../paraglide/messages'
import { useLoad } from '../../useLoad'

const razorpay = gateways.find((gateway) => gateway.id === 'razorpay')!

const localDay = (date: Date) =>
  `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`

/** The audit log filtered to one action over the last 30 days, today included. The Audit page reads a lone `from`
 * as that one day, so the link names both ends. */
function auditLink(action: string, now = new Date()) {
  const from = new Date(now.getTime() - 30 * 86_400_000)
  return `/audit?${new URLSearchParams({ action, from: localDay(from), to: localDay(now) })}`
}

/** Read-only status of the payment gateway the API host has set up. Keys live in the host's environment, so
 * nothing here can change them; no secret ever reaches this screen. */
export function Payments() {
  const { data, error, reload } = useLoad(api.paymentSettings, 'payment-settings')
  if (error) return <LoadFailure error={error} onRetry={reload} />
  if (!data) return <Skeleton className="h-96 rounded-2xl" />
  return <RazorpayCard status={data.razorpay} />
}

function StatusBadge({ status }: { status: RazorpayStatus }) {
  const dot = <span className="size-1.5 rounded-full bg-current" aria-hidden="true" />
  if (!status.on)
    return (
      <Badge variant="secondary">
        {dot}
        {m.payments_off_badge()}
      </Badge>
    )
  return status.mode === 'live' ? (
    <Badge variant="success">
      {dot}
      {m.payments_on_live()}
    </Badge>
  ) : (
    <Badge variant="warning">
      {dot}
      {m.payments_on_test()}
    </Badge>
  )
}

function Row({ label, hint, children }: { label: string; hint?: string; children: ReactNode }) {
  return (
    <div className="grid gap-1 py-3 @xl:grid-cols-[12rem_minmax(0,1fr)] @xl:gap-6">
      <dt className="flex flex-col">
        <span className="font-medium text-sm">{label}</span>
        {hint && <span className="text-muted-foreground text-xs">{hint}</span>}
      </dt>
      <dd className="min-w-0 text-sm">{children}</dd>
    </div>
  )
}

function Code({ children }: { children: ReactNode }) {
  return (
    <bdi dir="ltr" className="break-all rounded-md bg-muted px-1.5 py-0.5 font-mono text-xs">
      {children}
    </bdi>
  )
}

function Warning({ count, text, to, link }: { count: number; text: (count: number) => string; to: string; link: string }) {
  if (!count) return null
  return (
    <Alert variant="warning">
      <Icon icon={Alert02Icon} />
      <AlertTitle>{text(count)}</AlertTitle>
      <AlertDescription>
        <Link to={to} className="inline-flex items-center gap-1 font-medium underline-offset-4 hover:underline">
          {link}
          <Icon icon={ArrowRight01Icon} className="size-4 rtl:-scale-x-100" />
        </Link>
      </AlertDescription>
    </Alert>
  )
}

function RazorpayCard({ status }: { status: RazorpayStatus }) {
  const webhook = status.webhookUrl ?? status.webhookPath
  return (
    <div className="flex flex-col gap-4">
      <Card className="@container min-w-0">
        <CardHeader className="flex flex-row flex-wrap items-center gap-3">
          <span className="inline-flex size-10 shrink-0 items-center justify-center rounded-xl bg-white p-1.5 ring-1 ring-border">
            <img src={razorpay.logo} alt="" className="size-full object-contain" />
          </span>
          <div className="flex min-w-0 flex-1 flex-col">
            <h2 className="font-semibold text-base">{razorpay.name}</h2>
            <p className="text-muted-foreground text-sm">{m.payments_razorpay_hint()}</p>
          </div>
          <StatusBadge status={status} />
        </CardHeader>
        <CardPanel className="pt-0">
          {status.on ? (
            <dl className="divide-y border-t">
              <Row label={m.payments_key_id()} hint={m.payments_from_server()}>
                {status.keyIdEnd ? <Code>{`…${status.keyIdEnd}`}</Code> : '—'}
              </Row>
              <Row label={m.payments_webhook_secret()}>
                {status.webhookSecretSet ? (
                  <span className="inline-flex items-center gap-1.5 text-success-foreground">
                    <Icon icon={CheckmarkCircle02Icon} className="size-4" />
                    {m.payments_secret_set()}
                  </span>
                ) : (
                  <span className="inline-flex items-center gap-1.5 text-destructive-foreground">
                    <Icon icon={CancelCircleIcon} className="size-4" />
                    {m.payments_secret_missing()}
                  </span>
                )}
              </Row>
              <Row label={m.payments_webhook_address()} hint={status.webhookUrl ? undefined : m.payments_webhook_path_hint()}>
                <span className="flex flex-wrap items-center gap-2">
                  <Code>{webhook}</Code>
                  <Button variant="outline" size="xs" onClick={() => void copyText(webhook)}>
                    <Icon icon={Copy01Icon} />
                    {m.copy()}
                  </Button>
                </span>
              </Row>
              <Row label={m.payments_events()} hint={m.payments_events_hint()}>
                <ul className="flex flex-wrap gap-1.5">
                  {status.events.map((event) => (
                    <li key={event}>
                      <Code>{event}</Code>
                    </li>
                  ))}
                </ul>
              </Row>
              <Row label={m.payments_currencies()}>{status.currencies.length ? formatList(status.currencies) : '—'}</Row>
              <Row label={m.payments_largest()} hint={m.payments_largest_hint()}>
                {status.maxAmount !== undefined && status.currencies.length ? (
                  <span className="flex flex-wrap gap-x-3 gap-y-1">
                    {status.currencies.map((currency) => (
                      <bdi key={currency} className="tabular-nums">
                        {formatMoney(status.maxAmount!, currency)}
                      </bdi>
                    ))}
                  </span>
                ) : (
                  '—'
                )}
              </Row>
              <Row label={m.payments_last_credited()}>
                {status.lastCredited ? (
                  <time dateTime={status.lastCredited} title={formatDateTime(status.lastCredited)}>
                    {formatRelative(status.lastCredited)}
                  </time>
                ) : (
                  <span className="text-muted-foreground">{m.payments_none_yet()}</span>
                )}
              </Row>
            </dl>
          ) : (
            <div className="flex flex-col gap-1 border-t pt-4">
              <p className="font-medium text-sm">{m.payments_off_title()}</p>
              <p className="text-muted-foreground text-sm">{m.payments_off_body()}</p>
            </div>
          )}
        </CardPanel>
      </Card>
      <Warning count={status.uncredited} text={(count) => m.payments_uncredited({ count })} to="/billing?tab=approvals" link={m.payments_open_approvals()} />
      <Warning count={status.projectUnpaid30d} text={(count) => m.payments_project_unpaid({ count })} to={auditLink('gateway_project_unpaid')} link={m.payments_open_audit()} />
      <Alert variant="info">
        <Icon icon={InformationCircleIcon} />
        <AlertTitle>{m.payments_keys_note()}</AlertTitle>
        <AlertDescription>{status.on && status.mode === 'test' && !status.liveAllowed ? m.payments_live_blocked() : m.payments_keys_note_body()}</AlertDescription>
      </Alert>
    </div>
  )
}
