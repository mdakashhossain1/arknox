import { Mail01Icon, Notification01Icon, RefreshIcon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { toastManager } from '@/components/ui/toast'
import { DataTable } from '../../components/DataTable'
import { Icon } from '../../components/Icon'
import { EmptyState } from '../../components/states'
import { DeliveryBadge } from '../../components/status'
import { api, type Project, type ProjectMessage } from '../../data'
import { formatDateTime } from '../../format'
import { errorText } from '../../labels'
import { m } from '../../paraglide/messages'
import { errorCode } from '../../useLoad'

const kindLabel = { payment_received: m.message_payment_received, amount_changed: m.message_amount_changed, reminder: m.message_reminder }

export function Messages({ project, reload }: { project: Project; reload: () => void }) {
  const [sending, setSending] = useState<string>()

  async function resend(message: ProjectMessage) {
    setSending(message.pid)
    try {
      await api.resendMessage(project.pid, message.pid)
      toastManager.add({ type: 'success', title: m.message_resent() })
      reload()
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    }
    setSending(undefined)
  }

  const channel = (message: ProjectMessage) => (
    <span className="inline-flex items-center gap-2">
      <Icon icon={message.channel === 'email' ? Mail01Icon : Notification01Icon} className="size-4 text-muted-foreground" />
      {message.channel === 'email' ? m.channel_email() : m.channel_notification()}
    </span>
  )
  const button = (message: ProjectMessage) => (
    <Button
      variant={message.status === 'failed' ? 'outline' : 'ghost'}
      size="sm"
      loading={sending === message.pid}
      onClick={() => void resend(message)}
    >
      <Icon icon={RefreshIcon} />
      {m.message_resend()}
    </Button>
  )

  const columns: ColumnDef<ProjectMessage>[] = [
    { id: 'at', accessorKey: 'at', header: m.column_sent(), cell: ({ row }) => formatDateTime(row.original.at) },
    { id: 'channel', accessorKey: 'channel', header: m.column_channel(), cell: ({ row }) => channel(row.original) },
    { id: 'kind', header: m.column_about(), enableSorting: false, cell: ({ row }) => kindLabel[row.original.kind]() },
    {
      id: 'to',
      header: m.column_to(),
      enableSorting: false,
      cell: ({ row }) => (
        <bdi dir="ltr" className="text-muted-foreground">
          {row.original.to}
        </bdi>
      ),
    },
    { id: 'status', accessorKey: 'status', header: m.column_status(), cell: ({ row }) => <DeliveryBadge status={row.original.status} /> },
    {
      id: 'actions',
      header: () => <span className="sr-only">{m.column_actions()}</span>,
      enableSorting: false,
      meta: { className: 'w-28 text-end' },
      cell: ({ row }) => button(row.original),
    },
  ]

  return (
    <div className="flex flex-col gap-3">
      <p className="text-muted-foreground text-sm">{m.messages_hint()}</p>
      <DataTable
        label={m.tab_messages()}
        columns={columns}
        rows={project.messages.toSorted((a, b) => b.at.localeCompare(a.at))}
        rowId={(row) => row.pid}
        empty={<EmptyState icon={Mail01Icon} title={m.messages_empty()} description={m.messages_empty_hint()} />}
        renderCard={(message) => (
          <div className="flex flex-col gap-2">
            <div className="flex items-center justify-between gap-3">
              <span className="font-semibold">{kindLabel[message.kind]()}</span>
              <DeliveryBadge status={message.status} />
            </div>
            <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-muted-foreground text-xs">
              {channel(message)}
              <span>{formatDateTime(message.at)}</span>
              <bdi dir="ltr">{message.to}</bdi>
            </div>
            <div>{button(message)}</div>
          </div>
        )}
      />
    </div>
  )
}
