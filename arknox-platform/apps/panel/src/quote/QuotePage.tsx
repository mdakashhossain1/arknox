import { Download04Icon, LinkSquare02Icon, Mail01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useCallback, useEffect, useRef, useState, type ReactNode } from 'react'
import { useLocation } from 'react-router'
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Button } from '@/components/ui/button'
import { Card, CardPanel } from '@/components/ui/card'
import { Skeleton } from '@/components/ui/skeleton'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table'
import { ApiError, errorText } from '../api'
import { quoteApi } from '../data/mockSales'
import type { PublicQuote } from '../data/sales'
import { formatDay, formatMoney, formatNumber, formatPercent } from '../format'
import { LanguageSelect } from '../LanguageSelect'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'
import { richText } from '../richText'
import { AcceptDialog } from './AcceptDialog'

type Line = PublicQuote['lines'][number]

const quantityText = ({ quantity, unit }: Line) =>
  unit === 'fixed'
    ? formatNumber(quantity)
    : new Intl.NumberFormat(getLocale(), { style: 'unit', unit, unitDisplay: 'short' }).format(quantity)

const taxLabel = { cgst: m.quote_tax_cgst, sgst: m.quote_tax_sgst, igst: m.quote_tax_igst }

const gone = (cause: unknown) => cause instanceof ApiError && cause.code === 'link_unavailable'

export function QuotePage() {
  const token = useLocation().hash.slice(1)
  return <Quote key={token} token={token} />
}

function Quote({ token }: { token: string }) {
  const [quote, setQuote] = useState<PublicQuote>()
  const [failure, setFailure] = useState<unknown>()
  const [updated, setUpdated] = useState(false)
  const [justAccepted, setJustAccepted] = useState(false)
  const [accepting, setAccepting] = useState(false)
  const shown = useRef<number>(undefined)
  const notice = useRef<HTMLDivElement>(null)

  const load = useCallback(
    (quiet = false) => {
      quoteApi.quote(token).then(
        (next) => {
          if (shown.current !== undefined && shown.current !== next.version) setUpdated(true)
          shown.current = next.version
          setQuote(next)
          setFailure(undefined)
        },
        (cause) => {
          if (quiet && !gone(cause)) return
          setQuote(undefined)
          setFailure(cause)
        },
      )
    },
    [token],
  )

  useEffect(() => load(), [load])
  useEffect(() => {
    const check = () => {
      if (document.visibilityState === 'visible' && shown.current !== undefined) load(true)
    }
    document.addEventListener('visibilitychange', check)
    return () => document.removeEventListener('visibilitychange', check)
  }, [load])

  useEffect(() => {
    document.title = quote ? `${m.quote_document({ number: quote.number })} · ${quote.company.name}` : m.quote_word()
  }, [quote])

  const stale = useCallback(() => load(true), [load])

  return (
    <div className="flex min-h-svh flex-col bg-stage">
      <meta name="robots" content="noindex, nofollow" />
      <meta name="referrer" content="no-referrer" />
      <header className="border-b bg-card">
        <div className="mx-auto flex w-full max-w-5xl items-center justify-between gap-3 px-4 py-3">
          <div className="flex min-w-0 items-center gap-2.5">
            {quote?.company.logoUrl && <img src={quote.company.logoUrl} alt="" className="size-8" />}
            {quote && (
              <span className="truncate font-bold text-lg" dir="auto">
                {quote.company.name}
              </span>
            )}
          </div>
          <div className="text-muted-foreground text-sm">
            <LanguageSelect />
          </div>
        </div>
      </header>

      {failure ? (
        <Message title={gone(failure) ? m.quote_unavailable() : m.quote_failed()}>
          <p className="text-muted-foreground">{gone(failure) ? m.quote_unavailable_hint() : errorText(failure)}</p>
          {!gone(failure) && (
            <Button
              onClick={() => {
                setFailure(undefined)
                load()
              }}
            >
              {m.retry()}
            </Button>
          )}
        </Message>
      ) : !quote ? (
        <Loading />
      ) : (
        <>
          <main className="mx-auto flex w-full max-w-5xl flex-1 flex-col gap-4 px-4 py-6">
            <div className="flex flex-wrap items-end justify-between gap-x-6 gap-y-1">
              <div className="min-w-0">
                <h1 className="font-extrabold text-2xl">
                  {m.quote_heading({ number: quote.number, version: formatNumber(quote.version) })}
                </h1>
                <p className="text-muted-foreground">{m.quote_for({ name: quote.clientName })}</p>
              </div>
              {quote.status === 'open' && (
                <p className="text-sm">{m.quote_valid_until({ date: formatDay(quote.validUntil) })}</p>
              )}
            </div>

            {updated && (
              <Alert variant="info" role="status">
                <AlertDescription>{m.quote_updated()}</AlertDescription>
              </Alert>
            )}
            {quote.status === 'expired' && (
              <Alert variant="warning">
                <AlertTitle>{m.quote_expired({ date: formatDay(quote.validUntil) })}</AlertTitle>
                <AlertDescription>
                  <a className="underline" href={mail(quote)}>
                    {m.quote_expired_ask()}
                  </a>
                </AlertDescription>
              </Alert>
            )}
            {quote.status === 'accepted' && quote.acceptance && (
              <Alert
                variant="success"
                className="outline-none focus-visible:ring-2 focus-visible:ring-ring"
                ref={notice}
                tabIndex={-1}
                role="status"
              >
                <AlertTitle>{justAccepted ? m.quote_thanks() : m.quote_already()}</AlertTitle>
                <AlertDescription>
                  {m.quote_accepted_by({ name: quote.acceptance.name, date: formatDay(quote.acceptance.at) })}
                </AlertDescription>
              </Alert>
            )}

            <div className="grid items-start gap-4 lg:grid-cols-[minmax(0,1fr)_20rem]">
              <Details quote={quote} />
              <Summary quote={quote} onAccept={() => setAccepting(true)} />
            </div>
          </main>

          <footer className="mx-auto w-full max-w-5xl px-4 pb-6 text-muted-foreground text-sm">
            <p>
              <bdi>
                {quote.company.legalName}, {quote.company.address}
              </bdi>
            </p>
            {quote.company.gstin && (
              <p>
                {m.quote_gstin()} <bdi>{quote.company.gstin}</bdi>
              </p>
            )}
          </footer>

          {quote.status === 'open' && (
            <div className="sticky bottom-0 z-10 flex items-center justify-between gap-3 border-t bg-card px-4 pt-3 pb-[calc(0.75rem+env(safe-area-inset-bottom))] lg:hidden">
              <div className="min-w-0">
                <p className="text-muted-foreground text-xs">{m.quote_total()}</p>
                <p className="truncate font-extrabold text-lg tabular-nums">{formatMoney(quote.total, quote.currency)}</p>
              </div>
              <Button size="lg" onClick={() => setAccepting(true)}>
                {m.quote_accept_quotation()}
              </Button>
            </div>
          )}

          <AcceptDialog
            token={token}
            quote={quote}
            open={accepting}
            onOpenChange={setAccepting}
            onStale={stale}
            onAccepted={(next) => {
              setJustAccepted(true)
              setQuote(next)
            }}
            finalFocus={() => notice.current ?? true}
          />
        </>
      )}
    </div>
  )
}

const mail = (quote: PublicQuote) =>
  `mailto:${quote.company.email}?subject=${encodeURIComponent(m.quote_document({ number: quote.number }))}`

function Message({ title, children }: { title: string; children: ReactNode }) {
  return (
    <main className="mx-auto flex w-full max-w-md flex-1 flex-col items-center justify-center gap-4 px-4 py-16 text-center">
      <HugeiconsIcon icon={LinkSquare02Icon} className="size-10 text-muted-foreground" aria-hidden="true" />
      <h1 className="font-extrabold text-2xl">{title}</h1>
      {children}
    </main>
  )
}

function Loading() {
  return (
    <main className="mx-auto w-full max-w-5xl flex-1 px-4 py-6" aria-busy="true">
      <span className="sr-only" role="status">
        {m.loading()}
      </span>
      <Skeleton className="h-8 w-64 max-w-full" />
      <Skeleton className="mt-2 h-5 w-40" />
      <div className="mt-6 grid items-start gap-4 lg:grid-cols-[minmax(0,1fr)_20rem]">
        <Skeleton className="h-96 rounded-2xl" />
        <Skeleton className="h-56 rounded-2xl" />
      </div>
    </main>
  )
}

function Html({ html, lang }: { html: string; lang: string }) {
  return (
    <div
      className="rich-text text-sm"
      lang={lang}
      dir="auto"
      dangerouslySetInnerHTML={{ __html: richText(html).html }}
    />
  )
}

function Heading({ id, children }: { id?: string; children: ReactNode }) {
  return (
    <h2 id={id} className="font-bold text-base" dir="auto">
      {children}
    </h2>
  )
}

function Details({ quote }: { quote: PublicQuote }) {
  const money = (amount: number) => formatMoney(amount, quote.currency)
  return (
    <Card>
      <CardPanel className="flex flex-col gap-8">
        <p className="font-semibold text-lg" dir="auto">
          {quote.title}
        </p>
        {quote.sections.map((section) => (
          <section key={section.pid} className="flex flex-col gap-2">
            <Heading>{section.heading}</Heading>
            <Html html={section.body} lang={quote.language} />
          </section>
        ))}

        <section className="flex flex-col gap-2" aria-labelledby="quote-items">
          <Heading id="quote-items">{m.quote_items()}</Heading>
          <div className="max-sm:hidden">
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>{m.quote_item()}</TableHead>
                  <TableHead className="text-end">{m.quote_quantity()}</TableHead>
                  <TableHead className="text-end">{m.quote_rate()}</TableHead>
                  <TableHead className="text-end">{m.quote_amount()}</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {quote.lines.map((line) => (
                  <TableRow key={line.pid}>
                    <TableCell className="whitespace-normal align-top">
                      <p className="font-medium" dir="auto">
                        {line.name}
                      </p>
                      {line.details && <Html html={line.details} lang={quote.language} />}
                    </TableCell>
                    <TableCell className="text-end align-top tabular-nums">{quantityText(line)}</TableCell>
                    <TableCell className="text-end align-top tabular-nums">{money(line.rate)}</TableCell>
                    <TableCell className="text-end align-top tabular-nums">{money(line.amount)}</TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </div>
          <ul className="flex flex-col gap-2 sm:hidden">
            {quote.lines.map((line) => (
              <li key={line.pid} className="rounded-xl border p-3">
                <p className="font-medium" dir="auto">
                  {line.name}
                </p>
                {line.details && <Html html={line.details} lang={quote.language} />}
                <p className="mt-2 flex flex-wrap justify-between gap-x-3 tabular-nums">
                  <span className="text-muted-foreground">
                    <bdi>{quantityText(line)}</bdi> × <bdi>{money(line.rate)}</bdi>
                  </span>
                  <span className="font-semibold">{money(line.amount)}</span>
                </p>
              </li>
            ))}
          </ul>
        </section>

        {quote.stages.length > 0 && (
          <section className="flex flex-col gap-2">
            <Heading>{m.quote_schedule()}</Heading>
            <ul className="divide-y">
              {quote.stages.map((stage) => (
                <li key={stage.pid} className="flex items-start justify-between gap-3 py-2">
                  <div className="min-w-0">
                    <p className="font-medium" dir="auto">
                      {stage.title}
                    </p>
                    <p className="text-muted-foreground text-sm">
                      {stage.due === 'acceptance'
                        ? m.quote_due_acceptance()
                        : stage.due === 'date' && stage.date
                          ? m.quote_due_date({ date: formatDay(stage.date) })
                          : m.quote_due_milestone()}
                    </p>
                  </div>
                  <span className="tabular-nums">{money(stage.amount)}</span>
                </li>
              ))}
            </ul>
          </section>
        )}

        {quote.terms && (
          <section className="flex flex-col gap-2">
            <Heading>{m.quote_terms()}</Heading>
            {getLocale() !== 'en' && <p className="text-muted-foreground text-xs">{m.quote_terms_english()}</p>}
            <div
              className="rich-text text-sm"
              lang="en"
              dir="ltr"
              dangerouslySetInnerHTML={{ __html: richText(quote.terms).html }}
            />
          </section>
        )}
      </CardPanel>
    </Card>
  )
}

function Summary({ quote, onAccept }: { quote: PublicQuote; onAccept: () => void }) {
  const [noPdf, setNoPdf] = useState(false)
  const money = (amount: number) => formatMoney(amount, quote.currency)
  const rows: [string, string][] = [
    [m.quote_subtotal(), money(quote.subtotal)],
    ...(quote.discount ? [[m.quote_discount(), money(-quote.discount)] as [string, string]] : []),
    ...quote.taxes.map(
      (tax) => [taxLabel[tax.kind]({ rate: formatPercent(tax.rate / 10_000) }), money(tax.amount)] as [string, string],
    ),
  ]
  return (
    <Card className="lg:sticky lg:top-4">
      <CardPanel className="flex flex-col gap-3">
        <dl className="flex flex-col gap-1.5 text-sm">
          {rows.map(([label, value]) => (
            <div key={label} className="flex justify-between gap-3">
              <dt className="text-muted-foreground">{label}</dt>
              <dd className="tabular-nums">{value}</dd>
            </div>
          ))}
          <div className="mt-2 flex items-baseline justify-between gap-3 border-t pt-3">
            <dt className="font-bold text-base">{m.quote_total()}</dt>
            <dd className="font-extrabold text-2xl tabular-nums">{money(quote.total)}</dd>
          </div>
        </dl>
        {quote.status === 'open' && (
          <Button size="lg" className="max-lg:hidden" onClick={onAccept}>
            {m.quote_accept_quotation()}
          </Button>
        )}
        <Button size="lg" variant="outline" onClick={() => setNoPdf(true)}>
          <HugeiconsIcon icon={Download04Icon} aria-hidden="true" />
          {m.quote_download()}
        </Button>
        <p className="text-muted-foreground text-xs empty:hidden" role="status">
          {noPdf ? m.quote_no_pdf() : ''}
        </p>
        <Button size="lg" variant="ghost" render={<a href={mail(quote)} />}>
          <HugeiconsIcon icon={Mail01Icon} aria-hidden="true" />
          {m.quote_questions()}
        </Button>
      </CardPanel>
    </Card>
  )
}
