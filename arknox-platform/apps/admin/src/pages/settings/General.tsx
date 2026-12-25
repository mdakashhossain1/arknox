import { Add01Icon, Delete02Icon, Link01Icon, PencilEdit02Icon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { CardPanel } from '@/components/ui/card'
import { Field, FieldError, FieldLabel } from '@/components/ui/field'
import { MenuItem } from '@/components/ui/menu'
import { Switch } from '@/components/ui/switch'
import { Tabs, TabsList, TabsPanel, TabsTab } from '@/components/ui/tabs'
import { Textarea } from '@/components/ui/textarea'
import { toastManager } from '@/components/ui/toast'
import { ActionDialog, type Action } from '../../components/ActionDialog'
import { FormCard } from '../../components/FormCard'
import { Icon } from '../../components/Icon'
import { RowMenu } from '../../components/RowMenu'
import { EmptyState } from '../../components/states'
import { Section } from '../../components/Section'
import { TextField } from '../../components/TextField'
import { api, textLanguages, type Maintenance, type Settings, type SocialLink, type TextLanguage } from '../../data'
import { errorText } from '../../labels'
import { languages } from '../../languages'
import { m } from '../../paraglide/messages'
import { useDraft } from '../../useDraft'
import { useInvalidTab } from '../../useInvalidTab'
import { errorCode } from '../../useLoad'
import { FiscalYear } from './FiscalYear'
import { LinkDialog } from './LinkDialog'
import { platformName } from './platforms'

type Props = { settings: Settings; reload: () => void }

export function General({ settings, reload }: Props) {
  const { draft, saved, dirty, set, commit, rebase } =useDraft(settings.maintenance)
  const [action, setAction] = useState<Action>()
  const [editing, setEditing] = useState<SocialLink | 'new'>()
  const [language, setLanguage] = useState<TextLanguage>('en')
  const root = useInvalidTab(language, setLanguage)

  const setText = (code: TextLanguage, part: 'title' | 'message', value: string) => {
    const current = draft.texts[code] ?? { title: '', message: '' }
    set({ texts: { ...draft.texts, [code]: { ...current, [part]: value } } })
  }

  async function save() {
    const texts: Maintenance['texts'] = {}
    for (const code of textLanguages) {
      const text = draft.texts[code]
      const title = text?.title.trim() ?? ''
      const message = text?.message.trim() ?? ''
      if (code === 'en' || title || message) texts[code] = { title, message }
    }
    await api.saveMaintenance({ on: saved.on, texts })
    commit({ on: saved.on, texts }, draft)
    reload()
  }

  async function switchTo(on: boolean) {
    await api.saveMaintenance({ on, texts: saved.texts })
    rebase({ ...saved, on })
    reload()
  }

  async function toggle(on: boolean) {
    if (on) {
      setAction({
        title: m.maintenance_confirm(),
        description: m.maintenance_confirm_description(),
        submitLabel: m.turn_on(),
        destructive: true,
        reason: false,
        done: m.saved(),
        run: () => switchTo(true),
      })
      return
    }
    try {
      await switchTo(false)
      toastManager.add({ type: 'success', title: m.saved() })
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    }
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
      <FormCard
        title={m.maintenance_title()}
        description={m.maintenance_description()}
        dirty={dirty}
        onSave={save}
      >
        <Field name="maintenance">
          <FieldLabel>
            <Switch checked={saved.on} onCheckedChange={(on) => void toggle(on)} />
            {m.maintenance_switch()}
          </FieldLabel>
        </Field>
        <Tabs ref={root} value={language} onValueChange={(next) => setLanguage(next as TextLanguage)}>
          <TabsList variant="underline">
            {textLanguages.map((code) => (
              <TabsTab key={code} value={code}>
                {languages.find((item) => item.value === code)?.label ?? code}
              </TabsTab>
            ))}
          </TabsList>
          {textLanguages.map((code) => {
            const text = draft.texts[code] ?? { title: '', message: '' }
            const needed = code === 'en' || !!text.title.trim() || !!text.message.trim()
            return (
              <TabsPanel key={code} value={code} data-tab={code} keepMounted className="flex flex-col gap-4 pt-4">
                {code !== 'en' && <p className="text-muted-foreground text-sm">{m.maintenance_fallback()}</p>}
                <TextField
                  name={`title-${code}`}
                  label={m.maintenance_heading()}
                  dir="auto"
                  lang={code}
                  required={needed}
                  maxLength={120}
                  pattern={needed ? '[^<>]*[^<>\\s][^<>]*' : '[^<>]*'}
                  value={text.title}
                  onValueChange={(title) => setText(code, 'title', title)}
                />
                <Field name={`message-${code}`} validate={(value) => (needed && value && !String(value).trim() ? m.field_required() : null)}>
                  <FieldLabel>{m.maintenance_message()}</FieldLabel>
                  <Textarea
                    dir="auto"
                    lang={code}
                    required={needed}
                    maxLength={500}
                    value={text.message}
                    onChange={(event) => setText(code, 'message', event.target.value)}
                  />
                  <FieldError match="valueMissing">{m.field_required()}</FieldError>
                  <FieldError match="customError">{m.field_required()}</FieldError>
                </Field>
              </TabsPanel>
            )
          })}
        </Tabs>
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

      <FiscalYear settings={settings} reload={reload} />

      <LinkDialog link={editing} onClose={() => setEditing(undefined)} onSaved={reload} />
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={() => {}} />
    </>
  )
}
