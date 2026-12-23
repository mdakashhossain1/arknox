import { Add01Icon, Briefcase01Icon, Delete02Icon, PencilEdit02Icon, StarIcon, Upload01Icon } from '@hugeicons/core-free-icons'
import { useRef, useState } from 'react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardPanel } from '@/components/ui/card'
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field'
import { MenuItem } from '@/components/ui/menu'
import { Skeleton } from '@/components/ui/skeleton'
import { Switch } from '@/components/ui/switch'
import { Textarea } from '@/components/ui/textarea'
import { ActionDialog, type Action } from '../../components/ActionDialog'
import { FormDialog } from '../../components/FormDialog'
import { Icon } from '../../components/Icon'
import { RowMenu } from '../../components/RowMenu'
import { EmptyState, LoadFailure } from '../../components/states'
import { TextField } from '../../components/TextField'
import type { TextLanguage } from '../../data'
import { contentApi, contentImageUrl, parseTags, writtenTexts, type PortfolioImage, type PortfolioItem, type PortfolioText, type Texts } from '../../data/contentApi'
import { acceptOf, fileProblem, fileRuleHint, fileRules } from '../../files'
import { formatNumber } from '../../format'
import { errorText } from '../../labels'
import { m } from '../../paraglide/messages'
import { errorCode, useLoad } from '../../useLoad'
import { announce, LanguageTabs, moved, OrderButtons, reorder, ShownBadge, SiteNotice } from './shared'

const imageLimit = 10

export function Portfolio() {
  const { data, error, reload } = useLoad(contentApi.portfolio, 'portfolio')
  const [editing, setEditing] = useState<PortfolioItem | 'new'>()
  const [action, setAction] = useState<Action>()

  if (error) return <LoadFailure error={error} onRetry={reload} />
  if (!data) return <Skeleton className="h-72 rounded-2xl" />
  const items = data.items

  const remove = (item: PortfolioItem) =>
    setAction({
      title: m.content_portfolio_delete({ title: item.texts.en?.title ?? item.slug }),
      description: m.content_delete_description(),
      submitLabel: m.content_delete(),
      destructive: true,
      reason: false,
      done: m.content_deleted(),
      run: async () => {
        announce((await contentApi.removePortfolio(item.pid)).site, m.content_deleted())
        reload()
      },
    })

  return (
    <>
      <SiteNotice deployHook={data.deployHook} />
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p className="max-w-prose text-muted-foreground text-sm">{m.content_portfolio_description()}</p>
        <Button onClick={() => setEditing('new')}>
          <Icon icon={Add01Icon} />
          {m.content_portfolio_add()}
        </Button>
      </div>
      <Card>
        <CardPanel>
          {items.length === 0 ? (
            <EmptyState icon={Briefcase01Icon} title={m.content_portfolio_empty()} description={m.content_portfolio_empty_text()} className="py-6 md:py-6" />
          ) : (
            <ul className="divide-y rounded-lg border">
              {items.map((item, index) => {
                const title = item.texts.en?.title ?? item.slug
                const primary = item.images.find((image) => image.primary) ?? item.images[0]
                return (
                  <li key={item.pid} className="flex items-center gap-3 p-3">
                    <OrderButtons name={title} index={index} count={items.length} onMove={(step) => void reorder(() => contentApi.orderPortfolio(moved(items, index, step).map((row) => row.pid)), reload)} />
                    <span className="h-12 w-16 shrink-0 overflow-hidden rounded-md bg-muted">{primary && <img src={contentImageUrl(primary.pid)} alt="" className="size-full object-cover" />}</span>
                    <div className="flex min-w-0 flex-1 flex-col gap-1 text-sm">
                      <span className="flex flex-wrap items-center gap-2 font-medium">
                        {title}
                        <ShownBadge shown={item.shown} />
                      </span>
                      <span className="truncate text-muted-foreground text-xs">
                        {item.client && <bdi>{item.client} · </bdi>}
                        <bdi dir="ltr">/portfolio/{item.slug}</bdi>
                      </span>
                    </div>
                    <RowMenu name={title}>
                      <MenuItem onClick={() => setEditing(item)}>
                        <Icon icon={PencilEdit02Icon} />
                        {m.edit()}
                      </MenuItem>
                      <MenuItem variant="destructive" onClick={() => remove(item)}>
                        <Icon icon={Delete02Icon} />
                        {m.content_delete()}
                      </MenuItem>
                    </RowMenu>
                  </li>
                )
              })}
            </ul>
          )}
        </CardPanel>
      </Card>
      {editing && <PortfolioDialog item={editing === 'new' ? undefined : editing} onClose={() => setEditing(undefined)} onSaved={reload} />}
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={() => {}} />
    </>
  )
}

function PortfolioDialog({ item, onClose, onSaved }: { item?: PortfolioItem; onClose: () => void; onSaved: () => void }) {
  const [texts, setTexts] = useState<Texts<PortfolioText>>(item?.texts ?? { en: { title: '', description: '' } })
  const [slug, setSlug] = useState(item?.slug ?? '')
  const [client, setClient] = useState(item?.client ?? '')
  const [link, setLink] = useState(item?.link ?? '')
  const [tags, setTags] = useState(item?.tags.join(', ') ?? '')
  const [images, setImages] = useState<PortfolioImage[]>(item?.images ?? [])
  const [shown, setShown] = useState(item?.shown ?? false)
  const setText = (code: TextLanguage, changes: Partial<PortfolioText>) =>
    setTexts((current) => ({ ...current, [code]: { title: '', description: '', ...current[code], ...changes } }))

  return (
    <FormDialog
      wide
      title={item ? m.content_portfolio_edit() : m.content_portfolio_add()}
      submitLabel={m.save()}
      done={m.saved()}
      onClose={onClose}
      onSubmit={async () => {
        const input = { slug: slug.trim(), texts: writtenTexts(texts), client: client.trim(), link: link.trim() || null, tags: parseTags(tags), images, shown }
        announce((await contentApi.savePortfolio(item?.pid, input)).site)
        onSaved()
        onClose()
        return false
      }}
    >
      <div className="col-span-full flex flex-col gap-4">
        <LanguageTabs filled={(code) => !!(texts[code]?.title.trim() || texts[code]?.description.trim())}>
          {(code, needed) => (
            <>
              <TextField name={`title-${code}`} label={m.content_portfolio_title()} lang={code} dir="auto" required={needed} maxLength={150} value={texts[code]?.title ?? ''} onValueChange={(title) => setText(code, { title })} />
              <Field name={`description-${code}`}>
                <FieldLabel>{m.content_portfolio_text()}</FieldLabel>
                <Textarea lang={code} dir="auto" maxLength={2000} className="min-h-28" value={texts[code]?.description ?? ''} onChange={(event) => setText(code, { description: event.target.value })} />
              </Field>
            </>
          )}
        </LanguageTabs>
        <div className="grid gap-4 md:grid-cols-2">
          <TextField name="client" label={m.content_portfolio_client()} dir="auto" maxLength={100} value={client} onValueChange={setClient} />
          <TextField name="link" label={m.content_portfolio_link()} hint={m.content_link_hint()} type="url" pattern="https://.+" dir="ltr" maxLength={300} value={link} onValueChange={setLink} />
          <TextField name="slug" label={m.content_slug()} hint={m.content_slug_hint()} dir="ltr" maxLength={80} pattern="[a-z0-9]+(-[a-z0-9]+)*" value={slug} onValueChange={(value) => setSlug(value.toLowerCase())} />
          <TextField name="tags" label={m.content_tags()} hint={m.content_tags_hint()} dir="auto" maxLength={450} value={tags} onValueChange={setTags} />
        </div>
        <ImageList images={images} onChange={setImages} />
        <Field name="shown">
          <FieldLabel>
            <Switch checked={shown} onCheckedChange={setShown} />
            {m.content_show_on_site()}
          </FieldLabel>
        </Field>
      </div>
    </FormDialog>
  )
}

/** A portfolio item's pictures: at least one, exactly one marked as the main picture. */
function ImageList({ images, onChange }: { images: PortfolioImage[]; onChange: (images: PortfolioImage[]) => void }) {
  const input = useRef<HTMLInputElement>(null)
  const [busy, setBusy] = useState(false)
  const [problem, setProblem] = useState<string>()
  const rule = fileRules.contentImage

  async function add(file: File | undefined) {
    if (!file) return
    const found = fileProblem(file, rule)
    setProblem(found)
    if (found) return
    setBusy(true)
    try {
      const pid = await contentApi.uploadImage(file)
      onChange([...images, { pid, primary: images.length === 0 }])
    } catch (error) {
      setProblem(errorText[errorCode(error)]())
    } finally {
      setBusy(false)
      if (input.current) input.current.value = ''
    }
  }

  const remove = (pid: string) => {
    const next = images.filter((image) => image.pid !== pid)
    if (next.length && !next.some((image) => image.primary)) next[0] = { ...next[0]!, primary: true }
    onChange(next)
  }

  return (
    <Field name="images" invalid={!!problem}>
      <FieldLabel>{m.content_portfolio_images()}</FieldLabel>
      {images.length > 0 && (
        <ul className="grid w-full gap-2">
          {images.map((image, index) => (
            <li key={image.pid} className="flex items-center gap-3 rounded-lg border p-2">
              <OrderButtons name={m.content_portfolio_image({ number: formatNumber(index + 1) })} index={index} count={images.length} onMove={(step) => onChange(moved(images, index, step))} />
              <img src={contentImageUrl(image.pid)} alt="" className="h-14 w-20 rounded-md bg-muted object-cover" />
              <span className="flex-1 text-sm">{image.primary && <Badge variant="info">{m.content_portfolio_primary()}</Badge>}</span>
              {!image.primary && (
                <Button type="button" variant="ghost" size="sm" onClick={() => onChange(images.map((other) => ({ ...other, primary: other.pid === image.pid })))}>
                  <Icon icon={StarIcon} />
                  {m.content_portfolio_make_primary()}
                </Button>
              )}
              <Button type="button" variant="ghost" size="icon-sm" aria-label={m.content_portfolio_image_remove({ number: formatNumber(index + 1) })} onClick={() => remove(image.pid)}>
                <Icon icon={Delete02Icon} />
              </Button>
            </li>
          ))}
        </ul>
      )}
      <Button type="button" variant="outline" size="sm" loading={busy} disabled={images.length >= imageLimit} onClick={() => input.current?.click()}>
        <Icon icon={Upload01Icon} />
        {m.content_portfolio_image_add()}
      </Button>
      <input ref={input} type="file" className="sr-only" tabIndex={-1} aria-hidden="true" accept={acceptOf(rule)} onChange={(event) => void add(event.target.files?.[0])} />
      {problem && (
        <p role="alert" className="text-destructive-foreground text-xs">
          {problem}
        </p>
      )}
      <FieldDescription>
        <span className="block">{m.content_portfolio_images_hint()}</span>
        {fileRuleHint(rule)}
      </FieldDescription>
    </Field>
  )
}
