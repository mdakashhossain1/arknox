import { Delete02Icon, Search01Icon, Tick02Icon, ViewOffIcon } from '@hugeicons/core-free-icons'
import { useState, type ReactNode } from 'react'
import { Link, useParams } from 'react-router'
import { Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator } from '@/components/ui/breadcrumb'
import { Button } from '@/components/ui/button'
import { Card, CardPanel } from '@/components/ui/card'
import { Field, FieldLabel } from '@/components/ui/field'
import { NumberField, NumberFieldGroup, NumberFieldInput } from '@/components/ui/number-field'
import { Skeleton } from '@/components/ui/skeleton'
import { Textarea } from '@/components/ui/textarea'
import { toastManager } from '@/components/ui/toast'
import { CurrencyField } from '../../components/CurrencyField'
import { FileField } from '../../components/FileField'
import { FormCard } from '../../components/FormCard'
import { Icon } from '../../components/Icon'
import { MoneyField } from '../../components/MoneyField'
import { RichTextEditor } from '../../components/RichTextEditor'
import { Section } from '../../components/Section'
import { SelectField } from '../../components/SelectField'
import { EmptyState, LoadFailure } from '../../components/states'
import { TextField } from '../../components/TextField'
import { textLanguages, type TextLanguage } from '../../data'
import { storeApi, type Localized, type Product, type ProductInput } from '../../data/store'
import { fileRules } from '../../files'
import { formatFileSize, formatMoney } from '../../format'
import { errorText } from '../../labels'
import { m } from '../../paraglide/messages'
import { getLocale } from '../../paraglide/runtime'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { useDraft } from '../../useDraft'
import { errorCode, useLoad } from '../../useLoad'
import { usePageTitle } from '../../usePageTitle'
import { LanguageTabs } from '../content/shared'
import { NotFound } from '../NotFound'
import { ProductStatusBadge } from './parts'


export function ProductEditor() {
  const staff = useStaff()
  return can(staff.role, 'billing') ? <Page /> : <NotFound />
}

function Page() {
  const { pid = '' } = useParams()
  const { data, error, reload } = useLoad(() => storeApi.product(pid), `store-product:${pid}`)
  usePageTitle(data?.title.en ?? m.nav_store())
  const crumbs = (
    <Breadcrumb>
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink render={<Link to="/store" />}>{m.nav_store()}</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbPage>{data?.title.en ?? '…'}</BreadcrumbPage>
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
  )
  if (error) {
    return (
      <>
        {crumbs}
        <Card>
          {error === 'not_found' ? (
            <EmptyState icon={Search01Icon} title={errorText.not_found()} description={m.not_found_hint()} />
          ) : (
            <LoadFailure error={error} onRetry={reload} />
          )}
        </Card>
      </>
    )
  }
  if (!data || data.pid !== pid) {
    return (
      <div className="flex flex-col gap-6" aria-busy="true" aria-label={m.loading()}>
        <Skeleton className="h-12 w-72" />
        <Skeleton className="h-96 rounded-2xl" />
      </div>
    )
  }
  // Not keyed by the last change: putting it on sale or adding a file must keep what is typed.
  // The editor takes over what changed on the server itself.
  return <Editor key={data.pid} product={data} reload={reload} crumbs={crumbs} />
}

const text = (value: Localized, language: TextLanguage) => (language === 'en' ? value.en : (value[language] ?? ''))
const set = (value: Localized, language: TextLanguage, next: string): Localized => ({ ...value, [language]: next })
const clean = (value: Localized): Localized => ({ en: value.en.trim(), hi: value.hi?.trim() || undefined, ar: value.ar?.trim() || undefined })

const inputOf = (product: Product): ProductInput => ({
  slug: product.slug,
  categoryPid: product.categoryPid,
  title: product.title,
  summary: product.summary,
  description: product.description,
  currency: product.currency,
  price: product.price,
  downloadLimit: product.downloadLimit,
  downloadDays: product.downloadDays,
})

function Editor({ product, reload, crumbs }: { product: Product; reload: () => void; crumbs: ReactNode }) {
  const { data: categories } = useLoad(storeApi.categories, 'store-categories')
  const { draft, dirty, set: change, commit, rebase } = useDraft(inputOf(product))
  const [seen, setSeen] = useState(product)
  // The rich text editor reads its text only when it opens, so a replaced description opens a new one.
  const [replaced, setReplaced] = useState({ en: 0, hi: 0, ar: 0 })
  if (product !== seen) {
    setSeen(product)
    const { description } = rebase(inputOf(product))
    const changed = textLanguages.filter((code) => text(description, code) !== text(draft.description, code))
    if (changed.length) setReplaced((counts) => ({ ...counts, ...Object.fromEntries(changed.map((code) => [code, counts[code] + 1])) }))
  }
  const [busy, setBusy] = useState(false)
  const onSale = product.status === 'active'

  async function toggle() {
    setBusy(true)
    try {
      await storeApi.setProductStatus(product.pid, onSale ? 'inactive' : 'active')
      toastManager.add({ type: 'success', title: onSale ? m.store_taken_off_sale() : m.store_put_on_sale() })
      reload()
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    } finally {
      setBusy(false)
    }
  }

  return (
    <>
      <div className="flex flex-col gap-4">
        {crumbs}
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex min-w-0 flex-col gap-1">
            <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
              <h1 className="font-semibold text-2xl tracking-tight">{product.title.en}</h1>
              <ProductStatusBadge status={product.status} />
            </div>
            <p className="text-muted-foreground text-sm">
              <bdi>{formatMoney(product.price, product.currency)}</bdi> · {m.store_tax_note()}
            </p>
          </div>
          <Button variant={onSale ? 'outline' : 'default'} loading={busy} onClick={() => void toggle()}>
            <Icon icon={onSale ? ViewOffIcon : Tick02Icon} />
            {onSale ? m.store_take_off_sale() : m.store_put_on_sale_action()}
          </Button>
        </div>
      </div>

      <FormCard
        title={m.store_details()}
        description={m.store_details_hint()}
        dirty={dirty}
        onSave={async () => {
          const next = { ...draft, title: clean(draft.title), summary: clean(draft.summary), description: draft.description }
          await storeApi.saveProduct(product.pid, next)
          commit(next, draft)
          reload()
        }}
      >
        <LanguageTabs filled={(code) => !!(text(draft.title, code).trim() || text(draft.summary, code).trim() || text(draft.description, code).trim())}>
          {(code) => (
            <>
              <TextField
                name={`title_${code}`}
                label={m.store_title()}
                lang={code}
                dir="auto"
                required={code === 'en'}
                minLength={code === 'en' ? 2 : undefined}
                maxLength={150}
                autoComplete="off"
                value={text(draft.title, code)}
                onValueChange={(value) => change({ title: set(draft.title, code, value) })}
              />
              <Field name={`summary_${code}`}>
                <FieldLabel>{m.store_summary()}</FieldLabel>
                <Textarea lang={code} dir="auto" maxLength={300} value={text(draft.summary, code)} onChange={(event) => change({ summary: set(draft.summary, code, event.target.value) })} />
              </Field>
              <RichTextEditor
                key={replaced[code]}
                label={m.store_description_label()}
                maxLength={100_000}
                value={text(draft.description, code)}
                onValueChange={(html) => change({ description: set(draft.description, code, html) })}
              />
            </>
          )}
        </LanguageTabs>
        <div className="grid gap-4 @xl:grid-cols-2">
          <TextField name="slug" label={m.store_slug()} hint={m.store_slug_hint()} required dir="ltr" pattern="[a-z0-9]+(-[a-z0-9]+)*" value={draft.slug} onValueChange={(slug) => change({ slug })} />
          <SelectField
            name="category"
            label={m.store_category()}
            value={draft.categoryPid ?? 'none'}
            items={[{ value: 'none', label: m.store_no_category() }, ...(categories ?? []).map((category) => ({ value: category.pid, label: category.name.en }))]}
            onValueChange={(value) => change({ categoryPid: value === 'none' ? undefined : value })}
          />
          <MoneyField name="price" label={m.store_price_before_tax()} currency={draft.currency} value={draft.price} onValueChange={(price) => change({ price: price ?? 0 })} />
          <CurrencyField name="currency" label={m.currency()} value={draft.currency} onValueChange={(currency) => change({ currency })} />
          <Count name="downloadLimit" label={m.store_download_limit()} min={1} max={100} value={draft.downloadLimit} onValueChange={(downloadLimit) => change({ downloadLimit })} />
          <Count name="downloadDays" label={m.store_download_days()} min={1} max={3650} value={draft.downloadDays} onValueChange={(downloadDays) => change({ downloadDays })} />
        </div>
      </FormCard>

      <Uploads product={product} reload={reload} />
    </>
  )
}

function Count({ name, label, min, max, value, onValueChange }: { name: string; label: string; min: number; max: number; value: number; onValueChange: (value: number) => void }) {
  return (
    <Field name={name}>
      <FieldLabel>{label}</FieldLabel>
      <NumberField required min={min} max={max} step={1} value={value} onValueChange={(next) => onValueChange(next ?? min)} locale={getLocale()}>
        <NumberFieldGroup>
          <NumberFieldInput className="text-start tabular-nums" />
        </NumberFieldGroup>
      </NumberField>
    </Field>
  )
}

function Uploads({ product, reload }: { product: Product; reload: () => void }) {
  const [progress, setProgress] = useState<{ kind: 'image' | 'file'; percent: number }>()
  const [busy, setBusy] = useState<string>()

  async function upload(kind: 'image' | 'file', file: File | undefined) {
    if (!file) return
    setProgress({ kind, percent: 0 })
    try {
      const onProgress = (percent: number) => setProgress({ kind, percent })
      await (kind === 'image' ? storeApi.addImage(product.pid, file, onProgress) : storeApi.addFile(product.pid, file, onProgress))
      toastManager.add({ type: 'success', title: m.store_uploaded() })
      reload()
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    } finally {
      setProgress(undefined)
    }
  }

  async function remove(kind: 'image' | 'file', pid: string) {
    setBusy(pid)
    try {
      await (kind === 'image' ? storeApi.removeImage(product.pid, pid) : storeApi.removeFile(product.pid, pid))
      reload()
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    } finally {
      setBusy(undefined)
    }
  }

  return (
    <>
      <Section title={m.store_pictures()} description={m.store_pictures_hint()}>
        <CardPanel className="flex flex-col gap-4">
          {product.images.length > 0 && (
            <ul className="grid grid-cols-2 gap-3 sm:grid-cols-4">
              {product.images.map((image, index) => (
                <li key={image.pid} className="relative overflow-hidden rounded-lg border">
                  <img src={image.url} alt={m.store_picture_number({ number: index + 1 })} className="aspect-square w-full object-cover" />
                  <Button
                    variant="outline"
                    size="icon-sm"
                    className="absolute end-2 top-2 bg-background/90"
                    aria-label={m.store_remove_picture({ number: index + 1 })}
                    loading={busy === image.pid}
                    onClick={() => void remove('image', image.pid)}
                  >
                    <Icon icon={Delete02Icon} />
                  </Button>
                </li>
              ))}
            </ul>
          )}
          <FileField name="image" label={m.store_add_picture()} rule={fileRules.productImage} progress={progress?.kind === 'image' ? progress.percent : undefined} onValueChange={(file) => void upload('image', file)} />
        </CardPanel>
      </Section>
      <Section title={m.store_files()} description={m.store_files_hint()}>
        <CardPanel className="flex flex-col gap-4">
          {product.files.length > 0 ? (
            <ul className="divide-y rounded-lg border">
              {product.files.map((file) => (
                <li key={file.pid} className="flex items-center justify-between gap-3 px-3 py-2">
                  <span className="flex min-w-0 flex-col">
                    <bdi className="truncate font-medium">{file.name}</bdi>
                    <span className="text-muted-foreground text-xs">{formatFileSize(file.size)}</span>
                  </span>
                  <Button variant="ghost" size="sm" loading={busy === file.pid} onClick={() => void remove('file', file.pid)}>
                    <Icon icon={Delete02Icon} />
                    {m.store_remove()}
                  </Button>
                </li>
              ))}
            </ul>
          ) : (
            <p className="text-muted-foreground text-sm">{m.store_no_files()}</p>
          )}
          <FileField name="file" label={m.store_add_file()} rule={fileRules.productFile} progress={progress?.kind === 'file' ? progress.percent : undefined} onValueChange={(file) => void upload('file', file)} />
        </CardPanel>
      </Section>
    </>
  )
}
