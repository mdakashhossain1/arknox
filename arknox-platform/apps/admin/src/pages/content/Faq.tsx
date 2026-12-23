import { Add01Icon, Delete02Icon, HelpCircleIcon, PencilEdit02Icon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { Card, CardHeader, CardPanel, CardTitle } from '@/components/ui/card'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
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
import { contentApi, writtenTexts, type FaqGroup, type FaqItem, type FaqText, type NameText, type Texts } from '../../data/contentApi'
import { m } from '../../paraglide/messages'
import { useLoad } from '../../useLoad'
import { announce, LanguageTabs, moved, OrderButtons, reorder, ShownBadge, SiteNotice } from './shared'

type Editing = { kind: 'group'; group?: FaqGroup } | { kind: 'item'; group: string; item?: FaqItem }

const groupName = (group: FaqGroup) => group.texts.en?.name ?? ''

export function Faq() {
  const { data, error, reload } = useLoad(contentApi.faq, 'faq')
  const [editing, setEditing] = useState<Editing>()
  const [action, setAction] = useState<Action>()

  if (error) return <LoadFailure error={error} onRetry={reload} />
  if (!data) return <Skeleton className="h-72 rounded-2xl" />
  const groups = data.groups

  const order = (next: FaqGroup[]) => void reorder(() => contentApi.orderFaq(next.map((group) => ({ pid: group.pid, items: group.items.map((item) => item.pid) }))), reload)
  const moveItem = (groupIndex: number, index: number, step: -1 | 1) =>
    order(groups.map((group, at) => (at === groupIndex ? { ...group, items: moved(group.items, index, step) } : group)))

  const confirm = (title: string, run: () => Promise<{ site: 'unchanged' | 'started' | 'failed' | 'next_build' }>) =>
    setAction({
      title,
      description: m.content_delete_description(),
      submitLabel: m.content_delete(),
      destructive: true,
      reason: false,
      done: m.content_deleted(),
      run: async () => {
        announce((await run()).site, m.content_deleted())
        reload()
      },
    })

  return (
    <>
      <SiteNotice deployHook={data.deployHook} />
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p className="max-w-prose text-muted-foreground text-sm">{m.content_faq_description()}</p>
        <Button variant="outline" onClick={() => setEditing({ kind: 'group' })}>
          <Icon icon={Add01Icon} />
          {m.content_faq_group_add()}
        </Button>
      </div>
      {groups.length === 0 ? (
        <Card>
          <EmptyState icon={HelpCircleIcon} title={m.content_faq_empty()} description={m.content_faq_empty_text()} />
        </Card>
      ) : (
        groups.map((group, groupIndex) => (
          <Card key={group.pid}>
            <CardHeader className="flex flex-row items-center gap-3">
              <OrderButtons name={groupName(group)} index={groupIndex} count={groups.length} onMove={(step) => order(moved(groups, groupIndex, step))} />
              <CardTitle className="flex-1 text-base">{groupName(group)}</CardTitle>
              <Button variant="outline" size="sm" onClick={() => setEditing({ kind: 'item', group: group.pid })}>
                <Icon icon={Add01Icon} />
                {m.content_faq_add()}
              </Button>
              <RowMenu name={groupName(group)}>
                <MenuItem onClick={() => setEditing({ kind: 'group', group })}>
                  <Icon icon={PencilEdit02Icon} />
                  {m.content_faq_group_rename()}
                </MenuItem>
                <MenuItem variant="destructive" onClick={() => confirm(m.content_faq_group_delete({ name: groupName(group) }), () => contentApi.removeGroup(group.pid))}>
                  <Icon icon={Delete02Icon} />
                  {m.content_delete()}
                </MenuItem>
              </RowMenu>
            </CardHeader>
            <CardPanel>
              {group.items.length === 0 ? (
                <p className="rounded-lg border border-dashed p-4 text-center text-muted-foreground text-sm">{m.content_faq_group_empty()}</p>
              ) : (
                <ul className="divide-y rounded-lg border">
                  {group.items.map((item, index) => {
                    const question = item.texts.en?.question ?? ''
                    return (
                      <li key={item.pid} className="flex items-center gap-3 p-3">
                        <OrderButtons name={question} index={index} count={group.items.length} onMove={(step) => moveItem(groupIndex, index, step)} />
                        <div className="flex min-w-0 flex-1 flex-col gap-1 text-sm">
                          <span className="font-medium">{question}</span>
                          <span>
                            <ShownBadge shown={item.shown} />
                          </span>
                        </div>
                        <RowMenu name={question}>
                          <MenuItem onClick={() => setEditing({ kind: 'item', group: group.pid, item })}>
                            <Icon icon={PencilEdit02Icon} />
                            {m.edit()}
                          </MenuItem>
                          <MenuItem variant="destructive" onClick={() => confirm(m.content_faq_delete(), () => contentApi.removeFaq(item.pid))}>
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
        ))
      )}
      {editing?.kind === 'group' && <GroupDialog group={editing.group} onClose={() => setEditing(undefined)} onSaved={reload} />}
      {editing?.kind === 'item' && <ItemDialog groups={groups} group={editing.group} item={editing.item} onClose={() => setEditing(undefined)} onSaved={reload} />}
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={() => {}} />
    </>
  )
}

function GroupDialog({ group, onClose, onSaved }: { group?: FaqGroup; onClose: () => void; onSaved: () => void }) {
  const [texts, setTexts] = useState<Texts<NameText>>(group?.texts ?? { en: { name: '' } })
  return (
    <FormDialog
      title={group ? m.content_faq_group_rename() : m.content_faq_group_add()}
      submitLabel={m.save()}
      done={m.saved()}
      onClose={onClose}
      onSubmit={async () => {
        announce((await contentApi.saveGroup(group?.pid, writtenTexts(texts))).site)
        onSaved()
        onClose()
        return false
      }}
    >
      <LanguageTabs filled={(code) => !!texts[code]?.name.trim()}>
        {(code, needed) => (
          <TextField name={`name-${code}`} label={m.content_faq_group_name()} lang={code} dir="auto" required={needed} maxLength={100} value={texts[code]?.name ?? ''} onValueChange={(name) => setTexts((current) => ({ ...current, [code]: { name } }))} />
        )}
      </LanguageTabs>
    </FormDialog>
  )
}

function ItemDialog({ groups, group, item, onClose, onSaved }: { groups: FaqGroup[]; group: string; item?: FaqItem; onClose: () => void; onSaved: () => void }) {
  const [inGroup, setInGroup] = useState(group)
  const [shown, setShown] = useState(item?.shown ?? true)
  const [texts, setTexts] = useState<Texts<FaqText>>(item?.texts ?? { en: { question: '', answer: '' } })
  const setText = (code: TextLanguage, changes: Partial<FaqText>) =>
    setTexts((current) => ({ ...current, [code]: { question: '', answer: '', ...current[code], ...changes } }))

  return (
    <FormDialog
      wide
      title={item ? m.content_faq_edit() : m.content_faq_add()}
      submitLabel={m.save()}
      done={m.saved()}
      onClose={onClose}
      onSubmit={async () => {
        announce((await contentApi.saveFaq(item?.pid, { group: inGroup, texts: writtenTexts(texts), shown })).site)
        onSaved()
        onClose()
        return false
      }}
    >
      <div className="col-span-full flex flex-col gap-4">
        <LanguageTabs filled={(code) => !!(texts[code]?.question.trim() || texts[code]?.answer.trim())}>
          {(code, needed) => (
            <>
              <TextField name={`question-${code}`} label={m.content_faq_question()} lang={code} dir="auto" required={needed} maxLength={300} value={texts[code]?.question ?? ''} onValueChange={(question) => setText(code, { question })} />
              <Field name={`answer-${code}`}>
                <FieldLabel>{m.content_faq_answer()}</FieldLabel>
                <Textarea lang={code} dir="auto" required={needed} maxLength={3000} className="min-h-32" value={texts[code]?.answer ?? ''} onChange={(event) => setText(code, { answer: event.target.value })} />
                <FieldError match="valueMissing">{m.field_required()}</FieldError>
              </Field>
            </>
          )}
        </LanguageTabs>
        <SelectField name="group" label={m.content_faq_group()} value={inGroup} items={groups.map((value) => ({ value: value.pid, label: groupName(value) }))} onValueChange={setInGroup} />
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
