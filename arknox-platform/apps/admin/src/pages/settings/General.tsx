import { Add01Icon, Delete02Icon, Link01Icon, PencilEdit02Icon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { CardPanel } from '@/components/ui/card'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { MenuItem } from '@/components/ui/menu'
import { Switch } from '@/components/ui/switch'
import { Textarea } from '@/components/ui/textarea'
import { ActionDialog, type Action } from '../../components/ActionDialog'
import { FormCard } from '../../components/FormCard'
import { Icon } from '../../components/Icon'
import { RowMenu } from '../../components/RowMenu'
import { EmptyState } from '../../components/states'
import { Section } from '../../components/Section'
import { TextField } from '../../components/TextField'
import { api, type Settings, type SocialLink } from '../../data'
import { m } from '../../paraglide/messages'
import { useDraft } from '../../useDraft'
import { LinkDialog } from './LinkDialog'
import { platformName } from './platforms'

type Props = { settings: Settings; reload: () => void }

export function General({ settings, reload }: Props) {
  const { draft, saved, dirty, set, commit } = useDraft(settings.maintenance)
  const [action, setAction] = useState<Action>()
  const [editing, setEditing] = useState<SocialLink | 'new'>()

  async function save() {
    await api.saveMaintenance(draft)
    commit(draft)
    reload()
  }

  async function submit() {
    if (!draft.on || saved.on) return save()
    setAction({
      title: m.maintenance_confirm(),
      description: m.maintenance_confirm_description(),
      submitLabel: m.turn_on(),
      destructive: true,
      reason: false,
      done: m.saved(),
      run: save,
    })
    return false
  }

  const remove = (link: SocialLink) =>
    setAction({
      title: m.link_remove({ name: platformName[link.platform] }),
      description: m.link_remove_description(),
      submitLabel: m.remove(),
      destructive: true,
      reason: false,
      done: m.saved(),
      run: async () => {
        await api.removeSocialLink(link.pid)
        reload()
      },
    })

  return (
    <>
      <FormCard title={m.maintenance_title()} description={m.maintenance_description()} dirty={dirty} onSave={submit}>
        <Field name="maintenance">
          <FieldLabel>
            <Switch checked={draft.on} onCheckedChange={(on) => set({ on })} />
            {m.maintenance_switch()}
          </FieldLabel>
        </Field>
        <TextField
          name="title"
          label={m.maintenance_heading()}
          dir="auto"
          required
          maxLength={120}
          value={draft.title}
          onValueChange={(title) => set({ title })}
        />
        <Field name="message">
          <FieldLabel>{m.maintenance_message()}</FieldLabel>
          <Textarea dir="auto" required maxLength={500} value={draft.message} onChange={(event) => set({ message: event.target.value })} />
          <FieldError match="valueMissing">{m.field_required()}</FieldError>
        </Field>
      </FormCard>

      <Section
        title={m.links_title()}
        description={m.links_description()}
        aside={
          <Button variant="outline" size="sm" className="mt-2" onClick={() => setEditing('new')}>
            <Icon icon={Add01Icon} />
            {m.link_add()}
          </Button>
        }
      >
        <CardPanel>
          {settings.links.length === 0 ? (
            <EmptyState icon={Link01Icon} title={m.links_empty()} className="py-6 md:py-6" />
          ) : (
            <ul className="divide-y rounded-lg border">
              {settings.links.map((link) => (
                <li key={link.pid} className="flex items-center gap-3 p-3">
                  <div className="flex min-w-0 flex-1 flex-col gap-0.5 text-sm">
                    <span className="flex flex-wrap items-center gap-2 font-medium">
                      {platformName[link.platform]}
                      <Badge variant={link.active ? 'success' : 'secondary'}>{link.active ? m.link_shown() : m.link_hidden()}</Badge>
                    </span>
                    <bdi dir="ltr" className="truncate text-muted-foreground text-xs rtl:text-end">
                      {link.url}
                    </bdi>
                  </div>
                  <RowMenu name={platformName[link.platform]}>
                    <MenuItem onClick={() => setEditing(link)}>
                      <Icon icon={PencilEdit02Icon} />
                      {m.edit()}
                    </MenuItem>
                    <MenuItem variant="destructive" onClick={() => remove(link)}>
                      <Icon icon={Delete02Icon} />
                      {m.remove()}
                    </MenuItem>
                  </RowMenu>
                </li>
              ))}
            </ul>
          )}
        </CardPanel>
      </Section>

      <LinkDialog link={editing} onClose={() => setEditing(undefined)} onSaved={reload} />
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={() => {}} />
    </>
  )
}
