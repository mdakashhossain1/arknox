import { useSearchParams } from 'react-router'
import { Tabs, TabsList, TabsPanel, TabsTab } from '@/components/ui/tabs'
import type { Settings } from '../../data'
import { m } from '../../paraglide/messages'
import { useTabInView } from '../../useTabInView'
import { Connections } from './mail/Connections'
import { Purposes } from './mail/Purposes'
import { Senders } from './mail/Senders'
import type { MailTab } from './mail/shared'

const tabs = [
  { id: 'senders', label: m.mail_tab_senders, Panel: Senders },
  { id: 'connections', label: m.mail_tab_connections, Panel: Connections },
  { id: 'purposes', label: m.mail_tab_purposes, Panel: Purposes },
] as const

export function Email({ settings, reload }: { settings: Settings; reload: () => void }) {
  const [params, setParams] = useSearchParams()
  const tab = tabs.find(({ id }) => id === params.get('tab'))?.id ?? 'senders'
  const tabBar = useTabInView(tab)
  const open = (next: MailTab) =>
    setParams(
      (current) => {
        if (next === 'senders') current.delete('tab')
        else current.set('tab', next)
        return current
      },
      { replace: true },
    )

  return (
    <Tabs value={tab} onValueChange={(next) => open(next as MailTab)} className="gap-4">
      <div ref={tabBar} className="overflow-x-auto overflow-y-hidden">
        <TabsList aria-label={m.settings_email()}>
          {tabs.map(({ id, label }) => (
            <TabsTab key={id} value={id}>
              {label()}
            </TabsTab>
          ))}
        </TabsList>
      </div>
      {tabs.map(({ id, Panel }) => (
        <TabsPanel key={id} value={id} className="flex flex-col gap-4">
          <Panel mail={settings.mail} reload={reload} onOpenTab={open} />
        </TabsPanel>
      ))}
    </Tabs>
  )
}
