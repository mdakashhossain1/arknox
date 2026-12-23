import { Add01Icon, Delete02Icon, Megaphone01Icon, PencilEdit02Icon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardPanel } from '@/components/ui/card'
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field'
import { Input } from '@/components/ui/input'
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
import { contentApi, contentImageUrl, fromLocalInput, toLocalInput, writtenTexts, type Banner, type BannerText, type Texts } from '../../data/contentApi'
import { formatDateTime } from '../../format'
import { m } from '../../paraglide/messages'
import { useLoad } from '../../useLoad'
import { announce, ImageField, LanguageTabs, moved, OrderButtons, reorder, SiteNotice } from './shared'

/** Where a banner stands now: hidden, waiting for its start, showing, or ended. */
function bannerState(banner: Banner, now = Date.now()) {
  if (!banner.shown) return { variant: 'secondary', label: m.content_hidden() } as const
  if (banner.endsAt && Date.parse(banner.endsAt) <= now) return { variant: 'secondary', label: m.content_banner_ended() } as const
  if (banner.startsAt && Date.parse(banner.startsAt) > now) return { variant: 'info', label: m.content_banner_waiting() } as const
  return { variant: 'success', label: m.content_shown() } as const
}

export function Banners() {
  const { data, error, reload } = useLoad(contentApi.banners, 'banners')
  const [editing, setEditing] = useState<Banner | 'new'>()
  const [action, setAction] = useState<Action>()

  if (error) return <LoadFailure error={error} onRetry={reload} />
  if (!data) return <Skeleton className="h-72 rounded-2xl" />
  const items = data.items

  const remove = (banner: Banner) =>
    setAction({
      title: m.content_banner_delete({ title: banner.texts.en?.title ?? '' }),
      description: m.content_delete_description(),
      submitLabel: m.content_delete(),
      destructive: true,
      reason: false,
      done: m.content_deleted(),
      run: async () => {
        announce((await contentApi.removeBanner(banner.pid)).site, m.content_deleted())
        reload()
      },
    })

  return (
    <>
      <SiteNotice deployHook={data.deployHook} />
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p className="max-w-prose text-muted-foreground text-sm">{m.content_banners_description()}</p>
        <Button onClick={() => setEditing('new')}>
          <Icon icon={Add01Icon} />
          {m.content_banner_add()}
        </Button>
      </div>
      <Card>
        <CardPanel>
          {items.length === 0 ? (
            <EmptyState icon={Megaphone01Icon} title={m.content_banners_empty()} description={m.content_banners_empty_text()} className="py-6 md:py-6" />
          ) : (
            <ul className="divide-y rounded-lg border">
              {items.map((banner, index) => {
                const title = banner.texts.en?.title ?? ''
                const state = bannerState(banner)
                return (
                  <li key={banner.pid} className="flex items-center gap-3 p-3">
                    <OrderButtons name={title} index={index} count={items.length} onMove={(step) => void reorder(() => contentApi.orderBanners(moved(items, index, step).map((row) => row.pid)), reload)} />
                    <span className="h-12 w-16 shrink-0 overflow-hidden rounded-md bg-muted">{banner.image && <img src={contentImageUrl(banner.image)} alt="" className="size-full object-cover" />}</span>
                    <div className="flex min-w-0 flex-1 flex-col gap-1 text-sm">
                      <span className="flex flex-wrap items-center gap-2 font-medium">
                        {title}
                        <Badge variant={state.variant}>{state.label}</Badge>
                      </span>
                      {(banner.startsAt || banner.endsAt) && (
                        <span className="text-muted-foreground text-xs">
                          {m.content_banner_dates({ starts: banner.startsAt ? formatDateTime(banner.startsAt) : '–', ends: banner.endsAt ? formatDateTime(banner.endsAt) : '–' })}
                        </span>
                      )}
                    </div>
                    <RowMenu name={title}>
                      <MenuItem onClick={() => setEditing(banner)}>
                        <Icon icon={PencilEdit02Icon} />
                        {m.edit()}
                      </MenuItem>
                      <MenuItem variant="destructive" onClick={() => remove(banner)}>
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
      {editing && <BannerDialog banner={editing === 'new' ? undefined : editing} onClose={() => setEditing(undefined)} onSaved={reload} />}
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={() => {}} />
    </>
  )
}

function BannerDialog({ banner, onClose, onSaved }: { banner?: Banner; onClose: () => void; onSaved: () => void }) {
  const [texts, setTexts] = useState<Texts<BannerText>>(banner?.texts ?? { en: { title: '', text: '', linkLabel: '' } })
  const [image, setImage] = useState(banner?.image ?? null)
  const [link, setLink] = useState(banner?.link ?? '')
  const [startsAt, setStartsAt] = useState(toLocalInput(banner?.startsAt))
  const [endsAt, setEndsAt] = useState(toLocalInput(banner?.endsAt))
  const [shown, setShown] = useState(banner?.shown ?? false)
  const setText = (code: TextLanguage, changes: Partial<BannerText>) =>
    setTexts((current) => ({ ...current, [code]: { title: '', text: '', linkLabel: '', ...current[code], ...changes } }))

  return (
    <FormDialog
      wide
      title={banner ? m.content_banner_edit() : m.content_banner_add()}
      submitLabel={m.save()}
      done={m.saved()}
      onClose={onClose}
      onSubmit={async () => {
        const input = { texts: writtenTexts(texts), image, link: link.trim() || null, startsAt: fromLocalInput(startsAt), endsAt: fromLocalInput(endsAt), shown }
        announce((await contentApi.saveBanner(banner?.pid, input)).site)
        onSaved()
        onClose()
        return false
      }}
    >
      <div className="col-span-full flex flex-col gap-4">
        <LanguageTabs filled={(code) => !!(texts[code]?.title.trim() || texts[code]?.text.trim() || texts[code]?.linkLabel.trim())}>
          {(code, needed) => (
            <>
              <TextField name={`title-${code}`} label={m.content_banner_title()} lang={code} dir="auto" required={needed} maxLength={100} value={texts[code]?.title ?? ''} onValueChange={(title) => setText(code, { title })} />
              <Field name={`text-${code}`}>
                <FieldLabel>{m.content_banner_text()}</FieldLabel>
                <Textarea lang={code} dir="auto" maxLength={300} value={texts[code]?.text ?? ''} onChange={(event) => setText(code, { text: event.target.value })} />
              </Field>
              <TextField name={`label-${code}`} label={m.content_banner_link_label()} hint={m.content_banner_link_label_hint()} lang={code} dir="auto" maxLength={40} value={texts[code]?.linkLabel ?? ''} onValueChange={(linkLabel) => setText(code, { linkLabel })} />
            </>
          )}
        </LanguageTabs>
        <TextField name="link" label={m.content_banner_link()} hint={m.content_banner_link_hint()} dir="ltr" maxLength={300} pattern="(/[A-Za-z0-9\/_\-]*|https://.+)" value={link} onValueChange={setLink} />
        <div className="grid gap-4 md:grid-cols-2">
          <Field name="startsAt">
            <FieldLabel>{m.content_banner_starts()}</FieldLabel>
            <Input type="datetime-local" value={startsAt} onChange={(event) => setStartsAt(event.target.value)} />
          </Field>
          <Field name="endsAt">
            <FieldLabel>{m.content_banner_ends()}</FieldLabel>
            <Input type="datetime-local" min={startsAt || undefined} value={endsAt} onChange={(event) => setEndsAt(event.target.value)} />
            <FieldDescription>{m.content_banner_dates_hint()}</FieldDescription>
          </Field>
        </div>
        <ImageField label={m.content_banner_image()} value={image} onValueChange={setImage} />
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
