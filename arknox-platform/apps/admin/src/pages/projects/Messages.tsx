import { Mail01Icon, MailReply01Icon, Notification01Icon } from '@hugeicons/core-free-icons'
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

const kindLabel = {
  project_created: m.message_project_created,
  payment_received: m.message_payment_received,
  payment_reversed: m.message_payment_reversed,
  amount_changed: m.message_amount_changed,
  reminder: m.message_reminder,
  payment_due: m.message_reminder,
  transfer_rejected: m.message_transfer_rejected,
  service_bill: m.message_service_bill,
}

// Each notice in the client's panel, with the mail sent for it to the client's owners and admins.
export function Messages({ project, reload }: { project: Project; reload?: () => void }) {
  const [busy, setBusy] = useState<string>()

  async function resend(message: ProjectMessage) {
    setBusy(message.pid)
    try {
      await api.resendMessage(project.pid, message.pid)
      toastManager.add({ type: 'success', title: m.message_resent() })
      reload?.()
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    } finally {
      setBusy(undefined)
    }
  }

  const resendButton = (message: ProjectMessage) => (
    <Button variant="ghost" size="sm" loading={busy === message.pid} onClick={() => void resend(message)}>
      <Icon icon={MailReply01Icon} />
      {m.message_resend()}
    </Button>
  )
  const channel = (message: ProjectMessage) => (
    <span className="inline-flex items-center gap-2">
      <Icon icon={message.channel === 'email' ? Mail01Icon : Notification01Icon} className="size-4 text-muted-foreground" />
      {message.channel === 'email' ? m.channel_email() : m.channel_notification()}
    </span>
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
      meta: { className: 'text-end' },
      cell: ({ row }) => resendButton(row.original),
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
            <div className="flex justify-end">{resendButton(message)}</div>
          </div>
        )}
      />
    </div>
  )
}
