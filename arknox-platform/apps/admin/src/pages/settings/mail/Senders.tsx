import { Delete02Icon, Edit02Icon, MailAtSign01Icon, MailSend01Icon, StarIcon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useState } from 'react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { MenuItem, MenuSeparator } from '@/components/ui/menu'
import { toastManager } from '@/components/ui/toast'
import { ActionDialog, type Action } from '../../../components/ActionDialog'
import { DataTable } from '../../../components/DataTable'
import { Icon } from '../../../components/Icon'
import { RowMenu } from '../../../components/RowMenu'
import { EmptyState } from '../../../components/states'
import { api, type MailSender } from '../../../data'
import { senderInUse } from '../../../data/mailRules'
import { errorText } from '../../../labels'
import { m } from '../../../paraglide/messages'
import { useStaff } from '../../../session'
import { useCodeSave } from '../../../useCodeSave'
import { errorCode } from '../../../useLoad'
import { SenderDialog } from './SenderDialog'
import { ListHeading, type MailProps } from './shared'

export function Senders({ mail, reload, onOpenTab }: MailProps) {
  const staff = useStaff()
  const [editing, setEditing] = useState<MailSender | 'new'>()
  const [removal, setRemoval] = useState<Action>()
  const [testing, setTesting] = useState<string>()
  const [ask, codeDialog] = useCodeSave()
  const canAdd = mail.connections.length > 0

  async function test(sender: MailSender) {
    setTesting(sender.pid)
    try {
      await api.sendTestEmail(sender.pid)
      toastManager.add({ type: 'success', title: m.mail_test_sent({ email: staff.email }) })
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    }
    setTesting(undefined)
    reload()
  }

  const makeDefault = (sender: MailSender) =>
    void ask(async (code) => {
      await api.setDefaultMailSender(sender.pid, code)
      reload()
    })

  const remove = (sender: MailSender) =>
    setRemoval({
      title: m.mail_delete_title({ name: sender.fromAddress }),
      description: m.mail_sender_delete_description(),
      submitLabel: m.mail_sender_delete(),
      destructive: true,
      reason: false,
      code: true,
      done: m.saved(),
      run: ({ code }) => api.removeMailSender(sender.pid, code),
    })

  const name = (sender: MailSender) => (
    <span className="flex min-w-0 flex-wrap items-center gap-2">
      <bdi className="font-semibold">{sender.fromName}</bdi>
      {sender.isDefault && (
        <Badge size="sm" variant="info">
          {m.mail_default()}
        </Badge>
      )}
      {!sender.on && (
        <Badge size="sm" variant="secondary">
          {m.mail_off()}
        </Badge>
      )}
    </span>
  )
  const address = (sender: MailSender) => (
    <span className="flex min-w-0 flex-col">
      <bdi dir="ltr" className="break-all rtl:text-end">
        {sender.fromAddress}
      </bdi>
      {sender.replyTo && (
        <span className="break-all text-muted-foreground text-xs">
          {m.mail_reply_to()}: <bdi dir="ltr">{sender.replyTo}</bdi>
        </span>
      )}
    </span>
  )
  const connection = (sender: MailSender) => <bdi>{mail.connections.find((item) => item.pid === sender.connection)?.name}</bdi>

  const testButton = (sender: MailSender) => (
    <Button
      variant="outline"
      size="sm"
      aria-label={m.mail_test_label({ address: sender.fromAddress })}
      loading={testing === sender.pid}
      disabled={!!testing}
      onClick={() => void test(sender)}
    >
      <Icon icon={MailSend01Icon} />
      {m.mail_test()}
    </Button>
  )

  const menu = (sender: MailSender) => {
    const used = senderInUse(mail, sender)
    return (
      <RowMenu name={sender.fromAddress}>
        <MenuItem onClick={() => setEditing(sender)}>
          <Icon icon={Edit02Icon} />
          {m.edit()}
        </MenuItem>
        <MenuItem disabled={sender.isDefault || !sender.on} onClick={() => makeDefault(sender)}>
          <Icon icon={StarIcon} />
          {m.mail_make_default()}
        </MenuItem>
        <MenuItem variant="destructive" disabled={used} onClick={() => remove(sender)}>
          <Icon icon={Delete02Icon} />
          {m.mail_sender_delete()}
        </MenuItem>
        {used && (
          <>
            <MenuSeparator />
            <p className="max-w-56 px-2 py-1 text-muted-foreground text-xs">
              {sender.isDefault ? m.mail_sender_is_default() : m.mail_sender_in_use()}
            </p>
          </>
        )}
      </RowMenu>
    )
  }

  const columns: ColumnDef<MailSender>[] = [
    { id: 'name', accessorKey: 'fromName', header: m.mail_from_name(), cell: ({ row }) => name(row.original) },
    { id: 'address', accessorKey: 'fromAddress', header: m.mail_from_address(), cell: ({ row }) => address(row.original) },
    { id: 'connection', header: m.mail_connection(), cell: ({ row }) => connection(row.original) },
    {
      id: 'actions',
      header: () => <span className="sr-only">{m.column_actions()}</span>,
      meta: { className: 'text-end' },
      cell: ({ row }) => (
        <div className="flex items-center justify-end gap-2">
          {testButton(row.original)}
          {menu(row.original)}
        </div>
      ),
    },
  ]

  return (
    <>
      <ListHeading
        title={m.mail_tab_senders()}
        description={m.mail_senders_description({ email: staff.email })}
        action={m.mail_sender_add()}
        disabled={!canAdd}
        onAction={() => setEditing('new')}
      />
      <DataTable
        label={m.mail_tab_senders()}
        columns={columns}
        rows={mail.senders}
        rowId={(sender) => sender.pid}
        empty={
          <EmptyState
            icon={MailAtSign01Icon}
            title={m.mail_no_senders()}
            description={canAdd ? m.mail_no_senders_description() : m.mail_needs_connection()}
          >
            {!canAdd && (
              <Button variant="outline" onClick={() => onOpenTab('connections')}>
                {m.mail_tab_connections()}
              </Button>
            )}
          </EmptyState>
        }
        renderCard={(sender) => (
          <div className="flex flex-col gap-3">
            <div className="flex items-start gap-3">
              <div className="flex min-w-0 flex-1 flex-col gap-1 text-sm">
                {name(sender)}
                {address(sender)}
                <span className="text-muted-foreground text-xs">{connection(sender)}</span>
              </div>
              {menu(sender)}
            </div>
            <div>{testButton(sender)}</div>
          </div>
        )}
      />
      {editing && (
        <SenderDialog
          mail={mail}
          sender={editing === 'new' ? undefined : editing}
          onClose={() => setEditing(undefined)}
          onSaved={reload}
        />
      )}
      <ActionDialog action={removal} onClose={() => setRemoval(undefined)} onDone={reload} />
      {codeDialog}
    </>
  )
}
