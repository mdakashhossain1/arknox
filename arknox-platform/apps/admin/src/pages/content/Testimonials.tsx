import { Add01Icon, Delete02Icon, PencilEdit02Icon, QuoteDownIcon, StarIcon, UserIcon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { Card, CardPanel } from '@/components/ui/card'
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field'
import { MenuItem } from '@/components/ui/menu'
import { Skeleton } from '@/components/ui/skeleton'
import { Switch } from '@/components/ui/switch'
import { Textarea } from '@/components/ui/textarea'
import { ActionDialog, type Action } from '../../components/ActionDialog'
import { FormDialog } from '../../components/FormDialog'
import { Icon } from '../../components/Icon'
import { RowMenu } from '../../components/RowMenu'
import { SelectField } from '../../components/SelectField'
import { EmptyState, LoadFailure } from '../../components/states'
import { TextField } from '../../components/TextField'
import type { TextLanguage } from '../../data'
import { contentApi, contentImageUrl, writtenTexts, type Testimonial, type TestimonialText, type Texts } from '../../data/contentApi'
import { formatNumber } from '../../format'
import { m } from '../../paraglide/messages'
import { useLoad } from '../../useLoad'
import { announce, ImageField, LanguageTabs, moved, OrderButtons, reorder, ShownBadge, SiteNotice } from './shared'

export function Testimonials() {
  const { data, error, reload } = useLoad(contentApi.testimonials, 'testimonials')
  const [editing, setEditing] = useState<Testimonial | 'new'>()
  const [action, setAction] = useState<Action>()

  if (error) return <LoadFailure error={error} onRetry={reload} />
  if (!data) return <Skeleton className="h-72 rounded-2xl" />
  const items = data.items

  const remove = (item: Testimonial) =>
    setAction({
      title: m.content_testimonial_delete({ name: item.name }),
      description: m.content_delete_description(),
      submitLabel: m.content_delete(),
      destructive: true,
      reason: false,
      done: m.content_deleted(),
      run: async () => {
        announce((await contentApi.removeTestimonial(item.pid)).site, m.content_deleted())
        reload()
      },
    })

  return (
    <>
      <SiteNotice deployHook={data.deployHook} />
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p className="max-w-prose text-muted-foreground text-sm">{m.content_testimonials_description()}</p>
        <Button onClick={() => setEditing('new')}>
          <Icon icon={Add01Icon} />
          {m.content_testimonial_add()}
        </Button>
      </div>
      <Card>
        <CardPanel>
          {items.length === 0 ? (
            <EmptyState icon={QuoteDownIcon} title={m.content_testimonials_empty()} description={m.content_testimonials_empty_text()} className="py-6 md:py-6" />
          ) : (
            <ul className="divide-y rounded-lg border">
              {items.map((item, index) => (
                <li key={item.pid} className="flex items-center gap-3 p-3">
                  <OrderButtons name={item.name} index={index} count={items.length} onMove={(step) => void reorder(() => contentApi.orderTestimonials(moved(items, index, step).map((row) => row.pid)), reload)} />
                  <span className="flex size-10 shrink-0 items-center justify-center overflow-hidden rounded-full bg-muted">
                    {item.photo ? <img src={contentImageUrl(item.photo)} alt="" className="size-full object-cover" /> : <Icon icon={UserIcon} className="text-muted-foreground" />}
                  </span>
                  <div className="flex min-w-0 flex-1 flex-col gap-1 text-sm">
                    <span className="flex flex-wrap items-center gap-2 font-medium">
                      <bdi>{item.name}</bdi>
                      <ShownBadge shown={item.shown} />
                      {item.rating && (
                        <span className="inline-flex items-center gap-0.5 text-muted-foreground text-xs">
                          <Icon icon={StarIcon} className="size-3.5" />
                          {formatNumber(item.rating)}
                        </span>
                      )}
                    </span>
                    <span className="line-clamp-1 text-muted-foreground">{item.texts.en?.quote}</span>
                  </div>
                  <RowMenu name={item.name}>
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
              ))}
            </ul>
          )}
        </CardPanel>
      </Card>
      {editing && <TestimonialDialog item={editing === 'new' ? undefined : editing} onClose={() => setEditing(undefined)} onSaved={reload} />}
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={() => {}} />
    </>
  )
}

function TestimonialDialog({ item, onClose, onSaved }: { item?: Testimonial; onClose: () => void; onSaved: () => void }) {
  const [name, setName] = useState(item?.name ?? '')
  const [texts, setTexts] = useState<Texts<TestimonialText>>(item?.texts ?? { en: { role: '', quote: '' } })
  const [photo, setPhoto] = useState(item?.photo ?? null)
  const [rating, setRating] = useState(item?.rating ? String(item.rating) : '')
  const [shown, setShown] = useState(item?.shown ?? false)
  const setText = (code: TextLanguage, changes: Partial<TestimonialText>) =>
    setTexts((current) => ({ ...current, [code]: { role: '', quote: '', ...current[code], ...changes } }))
  const ratings = [{ value: '', label: m.content_rating_none() }, ...[5, 4, 3, 2, 1].map((value) => ({ value: String(value), label: m.content_rating_value({ rating: formatNumber(value) }) }))]

  return (
    <FormDialog
      wide
      title={item ? m.content_testimonial_edit() : m.content_testimonial_add()}
      description={m.content_testimonial_hint()}
      submitLabel={m.save()}
      done={m.saved()}
      onClose={onClose}
      onSubmit={async () => {
        const input = { name: name.trim(), texts: writtenTexts(texts), photo, rating: rating ? Number(rating) : null, shown }
        announce((await contentApi.saveTestimonial(item?.pid, input)).site)
        onSaved()
        onClose()
        return false
      }}
    >
      <div className="col-span-full flex flex-col gap-4">
        <TextField name="name" label={m.content_person_name()} dir="auto" required maxLength={100} value={name} onValueChange={setName} />
        <LanguageTabs filled={(code) => !!(texts[code]?.role.trim() || texts[code]?.quote.trim())}>
          {(code, needed) => (
            <>
              <TextField name={`role-${code}`} label={m.content_person_role()} hint={m.content_person_role_hint()} lang={code} dir="auto" maxLength={100} value={texts[code]?.role ?? ''} onValueChange={(role) => setText(code, { role })} />
              <Field name={`quote-${code}`}>
                <FieldLabel>{m.content_quote()}</FieldLabel>
                <Textarea lang={code} dir="auto" required={needed} maxLength={1000} className="min-h-28" value={texts[code]?.quote ?? ''} onChange={(event) => setText(code, { quote: event.target.value })} />
                <FieldError match="valueMissing">{m.field_required()}</FieldError>
                <FieldDescription>{m.content_quote_hint()}</FieldDescription>
              </Field>
            </>
          )}
        </LanguageTabs>
        <div className="grid gap-4 md:grid-cols-2">
          <SelectField name="rating" label={m.content_rating()} value={rating} items={ratings} onValueChange={setRating} />
          <ImageField label={m.content_photo()} value={photo} onValueChange={setPhoto} />
        </div>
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
