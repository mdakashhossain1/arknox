import { Notification03Icon, RefreshIcon, TickDouble02Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useNavigate } from 'react-router'
import { Button } from '@/components/ui/button'
import { Menu, MenuItem, MenuPopup, MenuSeparator, MenuTrigger } from '@/components/ui/menu'
import { Skeleton } from '@/components/ui/skeleton'
import { formatDay, formatMoney, formatNumber, isolate } from '../format'
import { MethodName } from '../pages/MethodName'
import { m } from '../paraglide/messages'
import { projectsSource } from '../projects/source'
import type { ProjectNotification } from '../projects/types'
import { useSource } from '../projects/useSource'
import { canManage, managedPid, usePanel } from './panel'

function sentence(item: ProjectNotification) {
  // A typed name keeps its own punctuation order inside a right-to-left sentence.
  const project = isolate(item.projectName)
  const money = (amount: number) => formatMoney(amount, item.currency)
  switch (item.kind) {
    case 'projectCreated':
      return m.notification_project_created({ project, amount: money(item.amount) })
    case 'amountChanged':
      return m.notification_amount_changed({ project, from: money(item.from), to: money(item.to) })
    case 'paymentReceived':
      return m.notification_payment_received({ project, amount: money(item.amount) })
    case 'paymentReversed':
      return m.notification_payment_reversed({ project, amount: money(item.amount) })
    case 'paymentDue':
      return item.dueOn
        ? m.notification_payment_due({ project, amount: money(item.amount), date: formatDay(item.dueOn) })
        : m.notification_payment_due_undated({ project, amount: money(item.amount) })
    case 'serviceBill':
      return m.notification_service_bill({ project, amount: money(item.amount), date: formatDay(item.dueOn) })
    case 'transferRejected':
      return m.notification_transfer_rejected({
        project,
        amount: money(item.amount),
        reference: item.reference ?? '',
        reason: item.reason ?? '',
      })
  }
}

export function Notifications() {
  const { current, notify } = usePanel()
  const navigate = useNavigate()
  const source = useSource(managedPid(current), projectsSource.notifications)
  const manages = !!current && canManage(current)
  const data = manages ? source.data : []
  const { failed, reload } = source
  const unread = data?.filter((item) => !item.read) ?? []

  if (!current) return null

  const markRead = (pids: string[]) =>
    projectsSource.markRead(current.pid, pids).then(reload, () => notify(m.error_generic(), 'error'))

  return (
    <Menu onOpenChange={(open) => open && reload()}>
      <MenuTrigger
        aria-label={unread.length ? m.notifications_unread({ count: formatNumber(unread.length) }) : m.notifications()}
        data-tour="notifications"
        render={<Button variant="ghost" size="icon-lg" />}
      >
        <HugeiconsIcon icon={Notification03Icon} className="size-5!" aria-hidden="true" />
        {!!unread.length && (
          <span
            aria-hidden="true"
            className="absolute -end-0.5 -top-0.5 grid h-4.5 min-w-4.5 place-items-center rounded-full bg-primary px-1 text-[0.6875rem] leading-none font-bold text-primary-foreground"
          >
            {formatNumber(unread.length)}
          </span>
        )}
      </MenuTrigger>
      <MenuPopup align="end" className="w-[min(23rem,calc(100vw-1.5rem))]">
        <div className="px-2 py-1.5">
          <span className="font-bold">{m.notifications()}</span>
        </div>
        <MenuSeparator />
        {!data && !failed && (
          <div role="status" aria-label={m.loading()} className="flex flex-col gap-2 p-2">
            <Skeleton className="h-10 motion-reduce:animate-none" />
            <Skeleton className="h-10 motion-reduce:animate-none" />
          </div>
        )}
        {failed && (
          <>
            <p role="alert" className="px-2 py-2 text-sm">
              {m.load_failed()}
            </p>
            <MenuItem closeOnClick={false} onClick={reload}>
              <HugeiconsIcon icon={RefreshIcon} aria-hidden="true" />
              {m.retry()}
            </MenuItem>
          </>
        )}
        {data?.length === 0 && (
          <p className="px-2 py-4 text-center text-sm text-muted-foreground">{m.notifications_none()}</p>
        )}
        {data?.map((item) => (
          <MenuItem
            key={item.pid}
            className="items-start gap-2.5 py-2.5"
            onClick={() => {
              if (!item.read) void markRead([item.pid])
              void navigate(
                `/o/${current.pid}/${item.storeOrderPid ? `store/orders/${item.storeOrderPid}` : `projects/${item.projectPid}`}`,
              )
            }}
          >
            <span aria-hidden="true" className={`mt-1.5 size-2 shrink-0 rounded-full ${item.read ? '' : 'bg-primary'}`} />
            <span className="flex min-w-0 flex-col gap-0.5 whitespace-normal">
              {!item.read && <span className="sr-only">{m.notification_unread()}</span>}
              <span className={`wrap-anywhere ${item.read ? 'text-muted-foreground' : 'font-semibold'}`}>
                {sentence(item)}
              </span>
              {item.kind === 'paymentReceived' && (
                <span className="text-sm">
                  <MethodName method={item.method} />
                </span>
              )}
              <span className="text-xs text-muted-foreground">{formatDay(item.at)}</span>
            </span>
          </MenuItem>
        ))}
        {!!unread.length && (
          <>
            <MenuSeparator />
            <MenuItem closeOnClick={false} onClick={() => void markRead(unread.map((item) => item.pid))}>
              <HugeiconsIcon icon={TickDouble02Icon} aria-hidden="true" />
              {m.notifications_mark_read()}
            </MenuItem>
          </>
        )}
      </MenuPopup>
    </Menu>
  )
}
