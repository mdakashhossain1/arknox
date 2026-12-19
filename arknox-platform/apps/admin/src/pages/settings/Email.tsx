import { useSearchParams } from 'react-router'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsList, TabsPanel, TabsTab } from '@/components/ui/tabs'
import { LoadFailure } from '../../components/states'
import { api } from '../../data'
import { m } from '../../paraglide/messages'
import { useLoad } from '../../useLoad'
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

// The mail settings come from the API on their own, not with the other settings.
export function Email() {
  const { data: mail, error, reload } = useLoad(api.mailSettings, 'mail-settings')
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
          {error ? (
            <LoadFailure error={error} onRetry={reload} />
          ) : mail ? (
            <Panel mail={mail} reload={reload} onOpenTab={open} />
          ) : (
            <Skeleton className="h-72 rounded-2xl" />
          )}
        </TabsPanel>
      ))}
    </Tabs>
  )
}
