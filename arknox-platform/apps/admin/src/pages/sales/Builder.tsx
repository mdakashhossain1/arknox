import { Add01Icon, Alert02Icon, Search01Icon } from '@hugeicons/core-free-icons'
import { useRef, useState, type FormEvent, type ReactNode } from 'react'
import { Link, Navigate, useNavigate, useParams, useSearchParams } from 'react-router'
import { Alert, AlertAction, AlertDescription } from '@/components/ui/alert'
import { Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator } from '@/components/ui/breadcrumb'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { Checkbox } from '@/components/ui/checkbox'
import { Combobox, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList, ComboboxPopup } from '@/components/ui/combobox'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { Form } from '@/components/ui/form'
import { Label } from '@/components/ui/label'
import { Skeleton } from '@/components/ui/skeleton'
import { toastManager } from '@/components/ui/toast'
import { CurrencyField } from '../../components/CurrencyField'
import { DateField } from '../../components/DateField'
import { Icon } from '../../components/Icon'
import { MoneyField } from '../../components/MoneyField'
import { RichTextEditor } from '../../components/RichTextEditor'
import { SelectField } from '../../components/SelectField'
import { EmptyState, LoadFailure } from '../../components/states'
import { TextField } from '../../components/TextField'
import { UnsavedGuard } from '../../components/UnsavedGuard'
import {
  api,
  ApiError,
  quoteBlocks,
  taxModes,
  type Lead,
  type Quotation,
  type QuoteDocument,
  type SalesClient,
  type SalesDefaults,
} from '../../data'
import { minorUnits } from '../../data/projectMath'
import { addDays, hasProblems, quoteProblems, quoteTotals, taxKind } from '../../data/salesMath'
import { errorMessage } from '../../errorMessage'
import { documentLanguages } from '../../languages'
import { formatCountry, formatDueDate, formatList, formatMoney, formatRate, formatState } from '../../format'
import { blockLabel, errorText, taxLineLabel, taxModeLabel } from '../../labels'
import { m } from '../../paraglide/messages'
import { errorCode, useLoad } from '../../useLoad'
import { usePageTitle } from '../../usePageTitle'
import { ClientDialog } from '../clients/ClientDialog'
import { blankLine, BuilderCard, Items, Schedule, Sections } from './builderParts'
import { PreviewDialog } from './PreviewDialog'
import { SendDialog } from './SendDialog'
import { Money, QuoteNumber, SalesOnly } from './shared'

export function Builder() {
  return (
    <SalesOnly>
      <Loader />
    </SalesOnly>
  )
}

type Loaded = { key: string; at: number; defaults: SalesDefaults; clients: SalesClient[]; quote?: Quotation; lead?: Lead }

function Loader() {
  const { pid } = useParams()
  const [params] = useSearchParams()
  const leadPid = params.get('lead') ?? undefined
  const clientPid = params.get('client') ?? undefined
  const key = `${pid ?? 'new'}:${leadPid ?? ''}:${clientPid ?? ''}`
  const { data, error, reload, loading } = useLoad<Loaded>(async () => {
    const [defaults, clients, quote, lead] = await Promise.all([
      api.salesDefaults(),
      api.clientOptions(),
      pid ? api.quotation(pid) : undefined,
      !pid && leadPid ? api.lead(leadPid) : undefined,
    ])
    // Its own client is always there, or the quotation could not be saved; one that is gone is left out.
    const own = quote?.client.pid ?? lead?.client?.pid ?? clientPid
    if (own && !clients.some((item) => item.pid === own)) {
      const client = quote?.client ?? (await api.salesClient(own).catch(() => undefined))
      if (client) clients.push(client)
    }
    return { key, at: Date.now(), defaults, clients, quote, lead }
  }, key)
  usePageTitle(pid ? m.quote_edit_title() : m.quote_new())

  if (error) {
    return (
      <Card>
        {error === 'not_found' ? (
          <EmptyState icon={Search01Icon} title={errorText.not_found()} description={m.not_found_hint()}>
            <Button variant="outline" render={<Link to="/sales/quotations" />}>
              {m.sales_tab_quotations()}
            </Button>
          </EmptyState>
        ) : (
          <LoadFailure error={error} onRetry={reload} />
        )}
      </Card>
    )
  }

  if (!data || data.key !== key) {
    return (
      <div className="flex flex-col gap-6" aria-busy="true" aria-label={m.loading()}>
        <Skeleton className="h-4 w-48" />
        <Skeleton className="h-10 w-72" />
        <div className="grid gap-4 lg:grid-cols-[minmax(0,1fr)_20rem]">
          <div className="flex flex-col gap-4">
            <Skeleton className="h-44 rounded-2xl" />
            <Skeleton className="h-72 rounded-2xl" />
          </div>
          <Skeleton className="h-64 rounded-2xl" />
        </div>
      </div>
    )
  }

  if (data.quote && !data.quote.draft) return <Navigate to={`/sales/quotations/${data.quote.pid}`} replace />

  return <Editor key={data.at} data={data} reload={reload} reloading={loading} />
}

function blank({ defaults, lead }: Loaded, clientPid: string): QuoteDocument {
  return {
    clientPid,
    title: lead?.title ?? '',
    currency: lead?.currency || 'INR',
    validUntil: addDays(15, defaults.today),
    language: 'en',
    lines: [blankLine()],
    discount: 0,
    tax: 'auto',
    stages: [],
    sections: [],
    terms: defaults.terms,
    show: { company: true, certificates: true, bank: true, signature: true },
  }
}

const inCurrency = (document: QuoteDocument, currency: string): QuoteDocument => {
  const convert = (amount: number) => Math.round((amount / minorUnits(document.currency)) * minorUnits(currency))
  return {
    ...document,
    currency,
    discount: convert(document.discount),
    lines: document.lines.map((line) => ({ ...line, rate: convert(line.rate) })),
    stages: document.stages.map((stage) => ({ ...stage, amount: convert(stage.amount) })),
  }
}

function Editor({ data, reload, reloading }: { data: Loaded; reload: () => void; reloading: boolean }) {
  const [params] = useSearchParams()
  const navigate = useNavigate()
  const { defaults, lead } = data
  const [quote, setQuote] = useState(data.quote)
  const [clients, setClients] = useState(data.clients)
  const [document, setDocument] = useState<QuoteDocument>(
    () => data.quote?.draft ?? blank(data, lead?.client?.pid ?? params.get('client') ?? ''),
  )
  const [saved, setSaved] = useState(() => JSON.stringify(document))
  const [busy, setBusy] = useState<string>()
  const [failure, setFailure] = useState<unknown>()
  const [tried, setTried] = useState(false)
  const [checked, setChecked] = useState(false)
  const [dialog, setDialog] = useState<'client' | 'preview' | 'send'>()
  const [terms, setTerms] = useState({ key: 0, value: document.terms })
  const bypass = useRef(false)
  // The Idempotency-Key of a new quotation: a double click or a retry sends the same one, a changed document another.
  const request = useRef({ body: '', key: '' })

  const set = (changes: Partial<QuoteDocument>) => setDocument((current) => ({ ...current, ...changes }))
  const client = clients.find((item) => item.pid === document.clientPid)
  const totals = quoteTotals(document, defaults.taxRate, defaults.seller, client)
  const problems = quoteProblems(document, totals)
  const { over } = problems
  // The server refuses a draft with one of these, so saving waits for them; the fields say which.
  const refused = hasProblems(problems)
  const shown = checked ? problems : undefined
  const changedBy = failure instanceof ApiError && failure.code === 'stale' ? failure.detail : undefined
  const dirty = JSON.stringify(document) !== saved
  const missing = [
    !client && m.quote_missing_client(),
    client && !client.address && m.quote_missing_address(),
    client && !client.country && m.quote_missing_country(),
    !document.title.trim() && m.quote_missing_title(),
    !document.lines.some((line) => line.name.trim() && line.rate > 0 && line.quantity > 0) && m.quote_missing_item(),
    !(document.validUntil >= defaults.today) && m.quote_missing_validity(),
  ].filter(Boolean) as string[]

  async function save() {
    const body = JSON.stringify(document)
    if (request.current.body !== body) request.current = { body, key: crypto.randomUUID() }
    const result = await api.saveQuotation(
      {
        pid: quote?.pid,
        revision: quote?.revision,
        leadPid: lead?.pid,
        document,
      },
      request.current.key,
    )
    setQuote(result)
    setSaved(body)
    return result
  }

  async function addClient(pid: string) {
    try {
      const added = await api.salesClient(pid)
      setClients((current) => [added, ...current.filter((item) => item.pid !== pid)])
      set({ clientPid: pid })
    } catch (error) {
      toastManager.add({ type: 'error', title: errorMessage(error) })
    }
  }

  function moveToSaved(pid: string) {
    bypass.current = true
    void navigate(`/sales/quotations/${pid}/edit`, { replace: true })
  }

  const intentOf = (event: FormEvent) => ((event.nativeEvent as SubmitEvent).submitter as HTMLButtonElement | null)?.value ?? 'save'

  // Before the form's own check, which stops at a field already marked: everything wrong shows at once.
  function mark(event: FormEvent) {
    setTried(intentOf(event) !== 'save')
    setChecked(refused)
  }

  async function submit(event: FormEvent) {
    event.preventDefault()
    const intent = intentOf(event)
    setFailure(undefined)
    if (!client) return setTried(true)
    if (refused || (intent === 'send' && missing.length)) return
    setBusy(intent)
    try {
      const result = await save()
      if (intent === 'save') {
        toastManager.add({ type: 'success', title: m.quote_draft_saved() })
        if (!data.quote) moveToSaved(result.pid)
      } else if (!quote && result.revision !== 1) {
        // A lost answer: the draft was made before and changed since, so it is opened, not sent as it stands here.
        moveToSaved(result.pid)
      } else {
        setDialog(intent as 'preview' | 'send')
      }
    } catch (error) {
      setFailure(error)
    }
    setBusy(undefined)
  }

  function closeDialog() {
    setDialog(undefined)
    // A sent quotation is already on its way to its own page.
    if (!data.quote && quote && !bypass.current) moveToSaved(quote.pid)
  }

  const number = quote?.number
  const version = (quote?.versions.length ?? 0) + 1
  const crumbTitle = quote ? (number ? <QuoteNumber number={number} version={version} /> : m.quote_draft_title()) : m.quote_new()

  const kind = taxKind(document.tax, defaults.seller, client)
  const reason =
    document.tax !== 'auto' || !client
      ? undefined
      : client.country !== defaults.seller.country
        ? m.quote_tax_reason_abroad({ place: client.country ? formatCountry(client.country) : '—', tax: m.quote_tax_interstate() })
        : m.quote_tax_reason({ place: formatState(client.state) || '—', tax: kind === 'local' ? m.quote_tax_local() : m.quote_tax_interstate() })

  const previewButton = (
    <Button type="submit" value="preview" variant="outline" loading={busy === 'preview'} disabled={!!busy}>
      {m.quote_preview()}
    </Button>
  )
  const sendButton = (
    <Button type="submit" value="send" loading={busy === 'send'} disabled={!!busy || over}>
      {m.quote_send()}
    </Button>
  )

  const facts: { label: string; value: ReactNode }[] = [
    { label: m.quote_column_number(), value: <QuoteNumber number={number} version={version} /> },
    { label: m.column_client(), value: <bdi>{client?.legalName}</bdi> },
    { label: m.money_total(), value: <Money amount={totals.total} currency={document.currency} /> },
    { label: m.quote_valid_until(), value: document.validUntil && formatDueDate(document.validUntil) },
  ]

  return (
    <>
      <Form className="flex flex-col gap-4" onSubmitCapture={mark} onSubmit={submit}>
        <Breadcrumb>
          <BreadcrumbList>
            <BreadcrumbItem>
              <BreadcrumbLink render={<Link to="/sales/quotations" />}>{m.nav_sales()}</BreadcrumbLink>
            </BreadcrumbItem>
            <BreadcrumbSeparator />
            <BreadcrumbItem>
              <BreadcrumbPage>{crumbTitle}</BreadcrumbPage>
            </BreadcrumbItem>
          </BreadcrumbList>
        </Breadcrumb>
        <div className="flex flex-wrap items-center justify-between gap-3">
          <h1 className="font-semibold text-2xl tracking-tight">{quote ? m.quote_edit_title() : m.quote_new()}</h1>
          <div className="flex flex-wrap gap-2">
            <Button type="submit" value="save" variant="outline" loading={busy === 'save'} disabled={!!busy || (!!quote && !dirty)}>
              {m.quote_save_draft()}
            </Button>
            <span className="flex gap-2 max-lg:hidden">
              {previewButton}
              {sendButton}
            </span>
          </div>
        </div>

        {!!failure && (
          <Alert variant="error">
            <Icon icon={Alert02Icon} />
            <AlertDescription>{changedBy ? m.quote_changed_by({ name: changedBy }) : errorMessage(failure)}</AlertDescription>
            {errorCode(failure) === 'stale' && (
              <AlertAction>
                <Button
                  size="sm"
                  variant="outline"
                  loading={reloading}
                  onClick={() => {
                    bypass.current = true
                    reload()
                  }}
                >
                  {m.quote_reload()}
                </Button>
              </AlertAction>
            )}
          </Alert>
        )}
        {checked && refused && (
          <Alert variant="error" role="alert">
            <Icon icon={Alert02Icon} />
            <AlertDescription>{m.quote_check_marked()}</AlertDescription>
          </Alert>
        )}
        {tried && !!missing.length && (
          <Alert variant="warning" role="alert">
            <Icon icon={Alert02Icon} />
            <AlertDescription>{m.quote_still_needed_list({ items: formatList(missing) })}</AlertDescription>
          </Alert>
        )}
        {quote && quote.versions.length > 0 && (
          <Alert variant="info">
            <AlertDescription>{m.quote_editing_version({ next: version, current: quote.versions.length })}</AlertDescription>
          </Alert>
        )}

        <div className="grid items-start gap-4 lg:grid-cols-[minmax(0,1fr)_20rem]">
          <div className="flex min-w-0 flex-col gap-4">
            <BuilderCard title={m.quote_basics()}>
              <div className="grid items-start gap-4 sm:grid-cols-2">
                <div className="flex flex-col items-start gap-2">
                  <Field name="client" className="w-full">
                    <FieldLabel>{m.column_client()}</FieldLabel>
                    <Combobox
                      items={clients}
                      value={client ?? null}
                      onValueChange={(item: SalesClient | null) => set({ clientPid: item?.pid ?? '' })}
                      itemToStringLabel={(item: SalesClient) => item.legalName}
                      disabled={!!quote?.versions.length}
                      required
                    >
                      <ComboboxInput placeholder={m.client_search()} />
                      <ComboboxPopup>
                        <ComboboxEmpty>{m.no_match()}</ComboboxEmpty>
                        <ComboboxList>
                          {(item: SalesClient) => (
                            <ComboboxItem key={item.pid} value={item}>
                              {item.legalName}
                            </ComboboxItem>
                          )}
                        </ComboboxList>
                      </ComboboxPopup>
                    </Combobox>
                    <FieldError match="valueMissing">{m.field_required()}</FieldError>
                  </Field>
                  {!quote?.versions.length && (
                    <Button variant="link" onClick={() => setDialog('client')}>
                      <Icon icon={Add01Icon} />
                      {m.client_add_title()}
                    </Button>
                  )}
                </div>
                <TextField name="title" label={m.quote_column_title()} dir="auto" required pattern=".*\S.*" maxLength={150} value={document.title} onValueChange={(title) => set({ title })} />
                <CurrencyField name="currency" label={m.currency()} value={document.currency} onValueChange={(currency) => setDocument((current) => inCurrency(current, currency))} />
                <DateField label={m.quote_valid_until()} required value={document.validUntil} onValueChange={(validUntil) => set({ validUntil: validUntil ?? '' })} />
                <div className="flex flex-col gap-1.5">
                  <SelectField
                    name="language"
                    label={m.quote_language()}
                    value={document.language}
                    onValueChange={(language) => set({ language })}
                    items={documentLanguages}
                  />
                  <p className="text-muted-foreground text-xs">{m.quote_language_hint()}</p>
                </div>
              </div>
            </BuilderCard>
            <Items lines={document.lines} currency={document.currency} problems={shown?.quantities} details={problems.details} onChange={(lines) => set({ lines })} />
            <Schedule stages={document.stages} currency={document.currency} base={totals.taxable} problems={shown?.stages} onChange={(stages) => set({ stages })} />
            <Sections sections={document.sections} onChange={(sections) => set({ sections })} />
            <BuilderCard
              title={m.quote_terms()}
              action={
                <Button
                  variant="outline"
                  size="sm"
                  disabled={document.terms === defaults.terms}
                  onClick={() => {
                    set({ terms: defaults.terms })
                    setTerms({ key: terms.key + 1, value: defaults.terms })
                  }}
                >
                  {m.quote_reset_terms()}
                </Button>
              }
            >
              <RichTextEditor key={terms.key} label={m.quote_terms_text()} value={terms.value} onValueChange={(value) => set({ terms: value })} />
              <fieldset className="flex flex-wrap items-center gap-x-5 gap-y-2">
                <legend className="mb-2 font-medium text-sm">{m.quote_on_pdf()}</legend>
                {quoteBlocks.map((block) => (
                  <Label key={block} className="flex items-center gap-2">
                    <Checkbox checked={document.show[block]} onCheckedChange={(checked) => set({ show: { ...document.show, [block]: checked } })} />
                    {blockLabel[block]()}
                  </Label>
                ))}
              </fieldset>
            </BuilderCard>
          </div>

          <aside className="flex min-w-0 flex-col gap-4 lg:sticky lg:top-0" aria-label={m.quote_summary()}>
            <BuilderCard title={m.quote_summary()}>
              <dl className="flex flex-col gap-2 text-sm">
                <Row label={m.quote_subtotal()}>
                  <Money amount={totals.subtotal} currency={document.currency} />
                </Row>
              </dl>
              <MoneyField
                name="discount"
                label={m.quote_discount()}
                currency={document.currency}
                value={document.discount}
                onValueChange={(discount) => set({ discount: discount ?? 0 })}
                error={problems.discount && (checked || document.discount > totals.subtotal) ? m.quote_discount_too_large() : undefined}
              />
              <dl className="flex flex-col gap-2 text-sm">
                {totals.taxes.map((tax) => (
                  <Row key={tax.kind} label={taxLineLabel[tax.kind]({ rate: formatRate(tax.rate) })}>
                    <Money amount={tax.amount} currency={document.currency} />
                  </Row>
                ))}
                <Row label={m.money_total()} strong>
                  <Money amount={totals.total} currency={document.currency} />
                </Row>
              </dl>
              <SelectField
                name="tax"
                label={m.tax()}
                value={document.tax}
                onValueChange={(tax) => set({ tax })}
                // Staff cannot choose the tax until the CA has answered (sales-backend.md, Decisions).
                items={taxModes.filter((value) => value === 'auto').map((value) => ({ value, label: taxModeLabel[value]() }))}
              />
              {reason && <p className="text-muted-foreground text-xs">{reason}</p>}
            </BuilderCard>
            {!!missing.length && (
              <Card className="gap-2 p-4 text-sm">
                <h2 className="font-semibold">{m.quote_still_needed()}</h2>
                <ul className="list-disc ps-5 text-muted-foreground">
                  {missing.map((item) => (
                    <li key={item}>{item}</li>
                  ))}
                </ul>
                {client && (!client.address || !client.country) && (
                  <Link to={`/clients/${client.pid}`} className="font-medium underline">
                    {m.client_open()}
                  </Link>
                )}
              </Card>
            )}
          </aside>
        </div>

        <div className="sticky bottom-0 z-10 -mx-4 flex items-center gap-3 border-t bg-background px-4 py-3 lg:hidden">
          <span className="flex min-w-0 flex-1 flex-col">
            <span className="text-muted-foreground text-xs">{m.money_total()}</span>
            <bdi className="truncate font-semibold tabular-nums">{formatMoney(totals.total, document.currency)}</bdi>
          </span>
          {previewButton}
          {sendButton}
        </div>
      </Form>

      <UnsavedGuard dirty={dirty} bypass={bypass} />
      {dialog === 'client' && (
        <ClientDialog
          initial={lead && !lead.client ? { contactName: lead.contactName, email: lead.email, phone: lead.phone, country: lead.country } : { country: defaults.seller.country }}
          onClose={() => setDialog(undefined)}
          onSaved={(pid) => void addClient(pid)}
        />
      )}
      {dialog === 'preview' && quote && (
        <PreviewDialog
          pid={quote.pid}
          title={m.quote_preview_title({ name: number ?? document.title })}
          facts={facts}
          link={quote.link?.url}
          onSend={over || missing.length ? undefined : () => setDialog('send')}
          onClose={closeDialog}
        />
      )}
      {dialog === 'send' && quote && (
        <SendDialog
          quote={quote}
          defaults={defaults}
          onClose={closeDialog}
          onSent={() => {
            bypass.current = true
            void navigate(`/sales/quotations/${quote.pid}`, { replace: true })
          }}
        />
      )}
    </>
  )
}

function Row({ label, strong, children }: { label: string; strong?: boolean; children: ReactNode }) {
  return (
    <div className={strong ? 'flex justify-between gap-3 border-t pt-2 font-semibold text-base' : 'flex justify-between gap-3'}>
      <dt className={strong ? undefined : 'text-muted-foreground'}>{label}</dt>
      <dd>{children}</dd>
    </div>
  )
}
