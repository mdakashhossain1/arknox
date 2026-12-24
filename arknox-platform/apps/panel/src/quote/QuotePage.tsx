import { Download04Icon, LinkSquare02Icon, Mail01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useCallback, useEffect, useRef, useState, type ReactNode } from 'react'
import { useLocation } from 'react-router'
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Button } from '@/components/ui/button'
import { Card, CardPanel } from '@/components/ui/card'
import { Skeleton } from '@/components/ui/skeleton'
import { Spinner } from '@/components/ui/spinner'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table'
import { ApiError, errorText } from '../api'
import type { PublicQuote } from '../data/sales'
import { saveFile } from '../download'
import { formatDay, formatMoney, formatNumber, formatPercent } from '../format'
import { LanguageSelect } from '../LanguageSelect'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'
import { richText } from '../richText'
import { AcceptDialog, type SentCode } from './AcceptDialog'
import { quoteSource } from './source'

type Line = PublicQuote['lines'][number]

const quantityText = ({ quantity, unit }: Line) =>
  unit === 'fixed'
    ? formatNumber(quantity)
    : new Intl.NumberFormat(getLocale(), { style: 'unit', unit, unitDisplay: 'short' }).format(quantity)

/** A kind the page does not know yet shows its code rather than breaking the page. */
const taxLabel: Partial<Record<string, (inputs: { rate: string }) => string>> = {
  cgst: m.quote_tax_cgst,
  sgst: m.quote_tax_sgst,
  igst: m.quote_tax_igst,
}

const gone = (cause: unknown) => cause instanceof ApiError && cause.code === 'link_unavailable'

/** Coming back to the tab checks for a newer version, but each view is counted, so not more often than this. */
const recheckAfter = 5 * 60_000

/** A file name from the quotation number, without characters that file systems refuse. */
const pdfName = (number: string) => `${number.replace(/[\\/:*?"<>|\s]+/g, '-') || 'quotation'}.pdf`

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
  const [refused, setRefused] = useState(false)
  const [sent, setSent] = useState<SentCode>()
  const shown = useRef<number>(undefined)
  const loadedAt = useRef(0)
  const notice = useRef<HTMLDivElement>(null)

  const load = useCallback(
    (quiet = false) => {
      loadedAt.current = Date.now()
      return quoteSource.view(token).then(
        (next) => {
          if (shown.current !== undefined && shown.current !== next.version) {
            // A new version ends the codes mailed for the old one, and the client should read
            // it before accepting, so the form closes and starts over.
            setUpdated(true)
            setSent(undefined)
            setAccepting(false)
            setRefused(false)
          }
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

  useEffect(() => {
    load()
  }, [load])
  useEffect(() => {
    const check = () => {
      if (document.visibilityState !== 'visible' || shown.current === undefined) return
      if (Date.now() - loadedAt.current >= recheckAfter) load(true)
    }
    document.addEventListener('visibilitychange', check)
    return () => document.removeEventListener('visibilitychange', check)
  }, [load])

  useEffect(() => {
    document.title = quote ? `${m.quote_document({ number: quote.number })} · ${quote.company.name}` : m.quote_word()
  }, [quote])

  const stale = useCallback(() => {
    load(true)
  }, [load])

  // Expired, accepted, withdrawn or changed shows by itself once reloaded; a quotation that is
  // still open as it was needs words, or the form would seem to close for nothing.
  const acceptRefused = useCallback(() => {
    const version = shown.current
    load(true).then(() => setRefused(shown.current === version))
  }, [load])

  const refusal = refused && quote?.state === 'open'
  useEffect(() => {
    if (refusal) notice.current?.focus()
  }, [refusal])

  function openAccept() {
    setRefused(false)
    setAccepting(true)
  }

  const accepted = useCallback(
    (name: string) => {
      setJustAccepted(true)
      // The page is reloaded from the server; if that fails the acceptance still stands, so show it.
      load(true).then(() => {
        setQuote((current) =>
          current && current.state !== 'accepted'
            ? { ...current, state: 'accepted', accepted: { on: new Date().toISOString().slice(0, 10), name } }
            : current,
        )
      })
    },
    [load],
  )

  return (
    <div className="flex min-h-svh flex-col bg-stage">
      <meta name="robots" content="noindex, nofollow" />
      <meta name="referrer" content="no-referrer" />
      <header className="border-b bg-card">
        <div className="mx-auto flex w-full max-w-5xl items-center justify-between gap-3 px-4 py-3">
          <div className="flex min-w-0 items-center gap-2.5">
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
                <p className="text-muted-foreground">{m.quote_for({ name: quote.client })}</p>
              </div>
              {quote.state === 'open' && (
                <p className="text-sm">{m.quote_valid_until({ date: formatDay(quote.linkExpiresOn) })}</p>
              )}
            </div>

            {updated && (
              <Alert variant="info" role="status">
                <AlertDescription>{m.quote_updated()}</AlertDescription>
              </Alert>
            )}
            {refusal && (
              <Alert
                variant="warning"
                className="outline-none focus-visible:ring-2 focus-visible:ring-ring"
                ref={notice}
                tabIndex={-1}
              >
                <AlertTitle>{m.quote_refused()}</AlertTitle>
                <AlertDescription>
                  {quote.company.email ? (
                    <a className="underline" href={mail(quote)}>
                      {m.quote_refused_contact()}
                    </a>
                  ) : (
                    m.quote_refused_contact()
                  )}
                </AlertDescription>
              </Alert>
            )}
            {quote.state === 'expired' && (
              <Alert variant="warning">
                <AlertTitle>{m.quote_expired({ date: formatDay(quote.linkExpiresOn) })}</AlertTitle>
                <AlertDescription>
                  {quote.company.email ? (
                    <a className="underline" href={mail(quote)}>
                      {m.quote_expired_ask()}
                    </a>
                  ) : (
                    m.quote_expired_ask()
                  )}
                </AlertDescription>
              </Alert>
            )}
            {quote.state === 'accepted' && quote.accepted && (
              <Alert
                variant="success"
                className="outline-none focus-visible:ring-2 focus-visible:ring-ring"
                ref={notice}
                tabIndex={-1}
                role="status"
              >
                <AlertTitle>{justAccepted ? m.quote_thanks() : m.quote_already()}</AlertTitle>
                <AlertDescription>
                  {quote.accepted.name
                    ? m.quote_accepted_by({ name: quote.accepted.name, date: formatDay(quote.accepted.on) })
                    : m.quote_accepted_on({ date: formatDay(quote.accepted.on) })}
                </AlertDescription>
              </Alert>
            )}

            <div className="grid items-start gap-4 lg:grid-cols-[minmax(0,1fr)_20rem]">
              <Details quote={quote} />
              <Summary token={token} quote={quote} onAccept={openAccept} onStale={stale} />
            </div>
          </main>

          <footer className="mx-auto w-full max-w-5xl px-4 pb-6 text-muted-foreground text-sm">
            <p dir="auto">
              <bdi>{[quote.company.name, ...quote.company.lines].filter(Boolean).join(', ')}</bdi>
            </p>
            {quote.company.taxId && (
              <p>
                {m.quote_tax_id()} <bdi>{quote.company.taxId}</bdi>
              </p>
            )}
          </footer>

          {quote.state === 'open' && (
            <div className="sticky bottom-0 z-10 flex items-center justify-between gap-3 border-t bg-card px-4 pt-3 pb-[calc(0.75rem+env(safe-area-inset-bottom))] lg:hidden">
              <div className="min-w-0">
                <p className="text-muted-foreground text-xs">{m.quote_total()}</p>
                <p className="truncate font-extrabold text-lg tabular-nums">{formatMoney(quote.totals.total, quote.currency)}</p>
              </div>
              <Button size="lg" onClick={openAccept}>
                {m.quote_accept_quotation()}
              </Button>
            </div>
          )}

          <AcceptDialog
            token={token}
            quote={quote}
            open={accepting}
            onOpenChange={setAccepting}
            sent={sent}
            onSent={setSent}
            onRefused={acceptRefused}
            onAccepted={accepted}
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
        {quote.sections.map((section, index) => (
          <section key={index} className="flex flex-col gap-2">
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
                {quote.lines.map((line, index) => (
                  <TableRow key={index}>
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
            {quote.lines.map((line, index) => (
              <li key={index} className="rounded-xl border p-3">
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
              {quote.stages.map((stage, index) => (
                <li key={index} className="flex items-start justify-between gap-3 py-2">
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

function Summary({
  token,
  quote,
  onAccept,
  onStale,
}: {
  token: string
  quote: PublicQuote
  onAccept: () => void
  onStale: () => void
}) {
  const [pdf, setPdf] = useState<'idle' | 'busy' | 'failed'>('idle')
  const { totals } = quote
  const money = (amount: number) => formatMoney(amount, quote.currency)
  const rows: [string, string][] = [
    [m.quote_subtotal(), money(totals.subtotal)],
    ...(totals.discount ? [[m.quote_discount(), money(-totals.discount)] as [string, string]] : []),
    ...totals.taxes.map(
      (tax) =>
        [taxLabel[tax.kind]?.({ rate: formatPercent(tax.rate / 10_000) }) ?? tax.kind, money(tax.amount)] as [
          string,
          string,
        ],
    ),
  ]

  async function download() {
    setPdf('busy')
    try {
      saveFile(await quoteSource.pdf(token), pdfName(quote.number))
      setPdf('idle')
    } catch (cause) {
      // A link that closed or expired meanwhile: the page reloads and shows why.
      if (cause instanceof ApiError && (cause.code === 'link_unavailable' || cause.code === 'expired')) {
        setPdf('idle')
        onStale()
      } else setPdf('failed')
    }
  }

  return (
    <Card className="lg:sticky lg:top-4">
      <CardPanel className="flex flex-col gap-3">
        <dl className="flex flex-col gap-1.5 text-sm">
          {rows.map(([label, value], index) => (
            <div key={index} className="flex justify-between gap-3">
              <dt className="text-muted-foreground">{label}</dt>
              <dd className="tabular-nums">{value}</dd>
            </div>
          ))}
          <div className="mt-2 flex items-baseline justify-between gap-3 border-t pt-3">
            <dt className="font-bold text-base">{m.quote_total()}</dt>
            <dd className="font-extrabold text-2xl tabular-nums">{money(totals.total)}</dd>
          </div>
        </dl>
        {totals.sampleTax && <p className="text-muted-foreground text-xs">{m.quote_sample_tax()}</p>}
        {quote.state === 'open' && (
          <Button size="lg" className="max-lg:hidden" onClick={onAccept}>
            {m.quote_accept_quotation()}
          </Button>
        )}
        {quote.state !== 'expired' && (
          <Button size="lg" variant="outline" disabled={pdf === 'busy'} onClick={download}>
            {pdf === 'busy' ? <Spinner aria-hidden="true" /> : <HugeiconsIcon icon={Download04Icon} aria-hidden="true" />}
            {m.quote_download()}
          </Button>
        )}
        <p className="text-destructive-foreground text-xs empty:hidden" role="status">
          {pdf === 'failed' ? m.quote_pdf_failed() : ''}
        </p>
        {quote.company.email && (
          <Button size="lg" variant="ghost" render={<a href={mail(quote)} />}>
            <HugeiconsIcon icon={Mail01Icon} aria-hidden="true" />
            {m.quote_questions()}
          </Button>
        )}
      </CardPanel>
    </Card>
  )
}
