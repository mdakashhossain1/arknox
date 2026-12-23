import { Add01Icon, Delete02Icon, FolderLibraryIcon, PencilEdit02Icon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { CardPanel } from '@/components/ui/card'
import { MenuItem } from '@/components/ui/menu'
import { Skeleton } from '@/components/ui/skeleton'
import { ActionDialog, type Action } from '../../components/ActionDialog'
import { FormDialog } from '../../components/FormDialog'
import { Icon } from '../../components/Icon'
import { RowMenu } from '../../components/RowMenu'
import { Section } from '../../components/Section'
import { EmptyState, LoadFailure } from '../../components/states'
import { TextField } from '../../components/TextField'
import type { TextLanguage } from '../../data'
import { contentApi, writtenTexts, type Category, type NameText, type Texts } from '../../data/contentApi'
import { formatNumber } from '../../format'
import { m } from '../../paraglide/messages'
import { useLoad } from '../../useLoad'
import { announce, LanguageTabs, moved, OrderButtons, reorder } from './shared'

export function Categories() {
  const { data, error, reload } = useLoad(contentApi.categories, 'categories')
  const [editing, setEditing] = useState<Category | 'new'>()
  const [action, setAction] = useState<Action>()

  if (error) return <LoadFailure error={error} onRetry={reload} />
  if (!data) return <Skeleton className="h-60 rounded-2xl" />

  const remove = (category: Category) =>
    setAction({
      title: m.content_category_delete({ name: category.texts.en?.name ?? category.slug }),
      description: m.content_category_delete_description(),
      submitLabel: m.content_delete(),
      destructive: true,
      reason: false,
      done: m.content_deleted(),
      run: async () => {
        announce((await contentApi.removeCategory(category.pid)).site, m.content_deleted())
        reload()
      },
    })

  return (
    <>
      <Section
        title={m.content_categories()}
        description={m.content_categories_description()}
        aside={
          <Button variant="outline" size="sm" className="mt-2" onClick={() => setEditing('new')}>
            <Icon icon={Add01Icon} />
            {m.content_category_add()}
          </Button>
        }
      >
        <CardPanel>
          {data.length === 0 ? (
            <EmptyState icon={FolderLibraryIcon} title={m.content_categories_empty()} className="py-6 md:py-6" />
          ) : (
            <ul className="divide-y rounded-lg border">
              {data.map((category, index) => {
                const name = category.texts.en?.name ?? category.slug
                return (
                  <li key={category.pid} className="flex items-center gap-3 p-3">
                    <OrderButtons name={name} index={index} count={data.length} onMove={(step) => void reorder(() => contentApi.orderCategories(moved(data, index, step).map((item) => item.pid)), reload)} />
                    <div className="flex min-w-0 flex-1 flex-col gap-0.5 text-sm">
                      <span className="font-medium">{name}</span>
                      <span className="text-muted-foreground text-xs">
                        <bdi dir="ltr">/blog/category/{category.slug}</bdi> · {m.content_category_posts({ count: formatNumber(category.posts) })}
                      </span>
                    </div>
                    <RowMenu name={name}>
                      <MenuItem onClick={() => setEditing(category)}>
                        <Icon icon={PencilEdit02Icon} />
                        {m.edit()}
                      </MenuItem>
                      <MenuItem variant="destructive" onClick={() => remove(category)}>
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
      </Section>
      {editing && <CategoryDialog category={editing === 'new' ? undefined : editing} onClose={() => setEditing(undefined)} onSaved={reload} />}
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={() => {}} />
    </>
  )
}

function CategoryDialog({ category, onClose, onSaved }: { category?: Category; onClose: () => void; onSaved: () => void }) {
  const [slug, setSlug] = useState(category?.slug ?? '')
  const [texts, setTexts] = useState<Texts<NameText>>(category?.texts ?? { en: { name: '' } })
  const setName = (code: TextLanguage, name: string) => setTexts((current) => ({ ...current, [code]: { name } }))

  return (
    <FormDialog
      title={category ? m.content_category_edit() : m.content_category_add()}
      submitLabel={m.save()}
      done={m.saved()}
      onClose={onClose}
      onSubmit={async () => {
        announce((await contentApi.saveCategory(category?.pid, { slug: slug.trim(), texts: writtenTexts(texts) })).site)
        onSaved()
        onClose()
        return false
      }}
    >
      <LanguageTabs filled={(code) => !!texts[code]?.name.trim()}>
        {(code, needed) => (
          <TextField name={`name-${code}`} label={m.content_name()} lang={code} dir="auto" required={needed} maxLength={100} value={texts[code]?.name ?? ''} onValueChange={(name) => setName(code, name)} />
        )}
      </LanguageTabs>
      <TextField name="slug" label={m.content_slug()} hint={m.content_slug_hint()} dir="ltr" maxLength={80} pattern="[a-z0-9]+(-[a-z0-9]+)*" value={slug} onValueChange={(value) => setSlug(value.toLowerCase())} />
    </FormDialog>
  )
}
