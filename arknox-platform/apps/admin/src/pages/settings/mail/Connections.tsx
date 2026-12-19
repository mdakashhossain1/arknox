import { Delete02Icon, Edit02Icon, ServerStack01Icon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useState } from 'react'
import { Badge } from '@/components/ui/badge'
import { MenuItem, MenuSeparator } from '@/components/ui/menu'
import { ActionDialog, type Action } from '../../../components/ActionDialog'
import { DataTable } from '../../../components/DataTable'
import { Icon } from '../../../components/Icon'
import { RowMenu } from '../../../components/RowMenu'
import { EmptyState } from '../../../components/states'
import { api, type MailConnection } from '../../../data'
import { formatRelative } from '../../../format'
import { m } from '../../../paraglide/messages'
import { ConnectionDialog } from './ConnectionDialog'
import { encryptionLabel, ListHeading, type MailProps } from './shared'

export function Connections({ mail, reload }: MailProps) {
  const [editing, setEditing] = useState<MailConnection | 'new'>()
  const [removal, setRemoval] = useState<Action>()

  const remove = (connection: MailConnection) =>
    setRemoval({
      title: m.mail_delete_title({ name: connection.name }),
      description: m.mail_connection_delete_description(),
      submitLabel: m.mail_connection_delete(),
      destructive: true,
      reason: false,
      code: true,
      done: m.saved(),
      run: ({ code }) => api.removeMailConnection(connection.pid, code),
    })

  const name = (connection: MailConnection) => <bdi className="font-semibold">{connection.name}</bdi>
  const server = (connection: MailConnection) => (
    <span className="flex min-w-0 flex-col">
      <bdi dir="ltr" className="break-all rtl:text-end">
        {connection.host}:{connection.port}
      </bdi>
      <span className="text-muted-foreground text-xs">{encryptionLabel[connection.encryption]()}</span>
    </span>
  )
  const username = (connection: MailConnection) => (
    <bdi dir="ltr" className="break-all">
      {connection.username}
    </bdi>
  )
  const lastSend = ({ lastSend }: MailConnection) =>
    lastSend ? (
      <span className="flex flex-wrap items-center gap-2">
        <Badge variant={lastSend.ok ? 'success' : 'error'}>{lastSend.ok ? m.mail_last_ok() : m.mail_last_failed()}</Badge>
        <span className="text-muted-foreground text-xs">{formatRelative(lastSend.at)}</span>
      </span>
    ) : (
      <span className="text-muted-foreground">{m.mail_last_never()}</span>
    )

  const menu = (connection: MailConnection) => {
    const used = mail.senders.some((sender) => sender.connection === connection.pid)
    return (
      <RowMenu name={connection.name}>
        <MenuItem onClick={() => setEditing(connection)}>
          <Icon icon={Edit02Icon} />
          {m.edit()}
        </MenuItem>
        <MenuItem variant="destructive" disabled={used} onClick={() => remove(connection)}>
          <Icon icon={Delete02Icon} />
          {m.mail_connection_delete()}
        </MenuItem>
        {used && (
          <>
            <MenuSeparator />
            <p className="max-w-56 px-2 py-1 text-muted-foreground text-xs">{m.mail_connection_in_use()}</p>
          </>
        )}
      </RowMenu>
    )
  }

  const columns: ColumnDef<MailConnection>[] = [
    { id: 'name', accessorKey: 'name', header: m.name(), cell: ({ row }) => name(row.original) },
    { id: 'server', accessorKey: 'host', header: m.mail_host(), cell: ({ row }) => server(row.original) },
    { id: 'username', accessorKey: 'username', header: m.mail_username(), cell: ({ row }) => username(row.original) },
    { id: 'lastSend', header: m.mail_last_send(), cell: ({ row }) => lastSend(row.original) },
    {
      id: 'actions',
      header: () => <span className="sr-only">{m.column_actions()}</span>,
      meta: { className: 'w-12 text-end' },
      cell: ({ row }) => menu(row.original),
    },
  ]

  return (
    <>
      <ListHeading
        title={m.mail_tab_connections()}
        description={m.mail_connections_description()}
        action={m.mail_connection_add()}
        onAction={() => setEditing('new')}
      />
      <DataTable
        label={m.mail_tab_connections()}
        columns={columns}
        rows={mail.connections}
        rowId={(connection) => connection.pid}
        empty={<EmptyState icon={ServerStack01Icon} title={m.mail_no_connections()} description={m.mail_no_connections_description()} />}
        renderCard={(connection) => (
          <div className="flex items-start gap-3">
            <div className="flex min-w-0 flex-1 flex-col gap-2 text-sm">
              {name(connection)}
              {server(connection)}
              {username(connection)}
              {lastSend(connection)}
            </div>
            {menu(connection)}
          </div>
        )}
      />
      {editing && (
        <ConnectionDialog connection={editing === 'new' ? undefined : editing} onClose={() => setEditing(undefined)} onSaved={reload} />
      )}
      <ActionDialog action={removal} onClose={() => setRemoval(undefined)} onDone={reload} />
    </>
  )
}
