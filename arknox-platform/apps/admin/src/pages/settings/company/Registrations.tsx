import { Certificate01Icon, Delete02Icon, Edit02Icon } from '@hugeicons/core-free-icons'
import type { ColumnDef } from '@tanstack/react-table'
import { useState } from 'react'
import { Badge } from '@/components/ui/badge'
import { MenuItem } from '@/components/ui/menu'
import { Switch } from '@/components/ui/switch'
import { toastManager } from '@/components/ui/toast'
import { Field, FieldLabel } from '@/components/ui/field'
import { ActionDialog, type Action } from '../../../components/ActionDialog'
import { DataTable } from '../../../components/DataTable'
import { DateField } from '../../../components/DateField'
import { FileField } from '../../../components/FileField'
import { Column, FormDialog } from '../../../components/FormDialog'
import { Icon } from '../../../components/Icon'
import { RowMenu } from '../../../components/RowMenu'
import { EmptyState } from '../../../components/states'
import { TextField } from '../../../components/TextField'
import { api, type Registration, type RegistrationInput } from '../../../data'
import { daysUntil } from '../../../data/salesMath'
import { fileRules } from '../../../files'
import { formatDueDate } from '../../../format'
import { errorText } from '../../../labels'
import { m } from '../../../paraglide/messages'
import { getLocale } from '../../../paraglide/runtime'
import { errorCode } from '../../../useLoad'
import { ListHeading } from '../mail/shared'

function Expiry({ until }: { until?: string }) {
  if (!until) return null
  const left = daysUntil(until)
  if (left < 0) {
    return (
      <Badge size="sm" variant="error">
        {m.company_expired()}
      </Badge>
    )
  }
  return left <= 60 ? (
    <Badge size="sm" variant="warning">
      {m.company_expires_in({ when: new Intl.RelativeTimeFormat(getLocale(), { numeric: 'auto' }).format(left, 'day') })}
    </Badge>
  ) : null
}

export function Registrations({ registrations, reload }: { registrations: Registration[]; reload: () => void }) {
  const [editing, setEditing] = useState<Registration | 'new'>()
  const [removal, setRemoval] = useState<Action>()
  const expired = registrations.some((item) => item.show && item.until && daysUntil(item.until) < 0)

  async function show(item: Registration, next: boolean) {
    try {
      const { file: _file, ...rest } = item
      await api.saveRegistration({ ...rest, show: next }, () => {})
      toastManager.add({ type: 'success', title: m.saved() })
      reload()
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    }
  }

  const name = (item: Registration) => (
    <span className="flex flex-wrap items-center gap-2">
      <bdi className="font-semibold">{item.name}</bdi>
      <Expiry until={item.until} />
    </span>
  )
  const number = (item: Registration) => (
    <bdi dir="ltr" className="break-all">
      {item.number}
    </bdi>
  )
  const date = (value?: string) => (value ? formatDueDate(value) : '—')
  const file = (item: Registration) =>
    item.file ? (
      <a href={item.file.url} download={item.file.name} className="underline" aria-label={m.file_download({ name: `${item.name}, ${item.file.name}` })}>
        {m.company_view_file()}
      </a>
    ) : (
      '—'
    )
  const toggle = (item: Registration) => (
    <Switch checked={item.show} onCheckedChange={(next) => void show(item, next)} aria-label={m.company_show_named({ name: item.name })} />
  )
  const menu = (item: Registration) => (
    <RowMenu name={item.name}>
      <MenuItem onClick={() => setEditing(item)}>
        <Icon icon={Edit02Icon} />
        {m.edit()}
      </MenuItem>
      <MenuItem
        variant="destructive"
        onClick={() =>
          setRemoval({
            title: m.company_remove_title({ name: item.name }),
            description: m.company_remove_description(),
            submitLabel: m.remove(),
            destructive: true,
            reason: false,
            done: m.saved(),
            run: () => api.removeRegistration(item.pid),
          })
        }
      >
        <Icon icon={Delete02Icon} />
        {m.remove()}
      </MenuItem>
    </RowMenu>
  )

  const columns: ColumnDef<Registration>[] = [
    { id: 'name', header: m.name(), enableSorting: false, cell: ({ row }) => name(row.original) },
    { id: 'number', header: m.company_number(), enableSorting: false, cell: ({ row }) => number(row.original) },
    { id: 'from', header: m.company_from(), enableSorting: false, cell: ({ row }) => date(row.original.from) },
    { id: 'until', header: m.company_until(), enableSorting: false, cell: ({ row }) => date(row.original.until) },
    { id: 'file', header: m.company_file(), enableSorting: false, cell: ({ row }) => file(row.original) },
    { id: 'show', header: m.company_on_documents(), enableSorting: false, cell: ({ row }) => toggle(row.original) },
    {
      id: 'actions',
      header: () => <span className="sr-only">{m.column_actions()}</span>,
      enableSorting: false,
      meta: { className: 'w-12 text-end' },
      cell: ({ row }) => menu(row.original),
    },
  ]

  return (
    <>
      <ListHeading
        title={m.company_registrations()}
        description={expired ? m.company_expired_notice() : m.company_registrations_description()}
        action={m.company_add_certificate()}
        onAction={() => setEditing('new')}
      />
      <DataTable
        label={m.company_registrations()}
        columns={columns}
        rows={registrations}
        rowId={(item) => item.pid}
        empty={<EmptyState icon={Certificate01Icon} title={m.company_no_registrations()} description={m.company_no_registrations_hint()} />}
        renderCard={(item) => (
          <div className="flex items-start gap-3">
            <div className="flex min-w-0 flex-1 flex-col gap-2 text-sm">
              {name(item)}
              {number(item)}
              <span className="text-muted-foreground text-xs">
                {m.company_from()}: {date(item.from)} · {m.company_until()}: {date(item.until)}
              </span>
              <span className="flex flex-wrap items-center gap-4">
                <span className="flex items-center gap-2">
                  {toggle(item)}
                  <span className="text-muted-foreground text-xs">{m.company_on_documents()}</span>
                </span>
                {item.file && file(item)}
              </span>
            </div>
            {menu(item)}
          </div>
        )}
      />
      {editing && <RegistrationDialog registration={editing === 'new' ? undefined : editing} onClose={() => setEditing(undefined)} onSaved={reload} />}
      <ActionDialog action={removal} onClose={() => setRemoval(undefined)} onDone={reload} />
    </>
  )
}

function RegistrationDialog({ registration, onClose, onSaved }: { registration?: Registration; onClose: () => void; onSaved: () => void }) {
  const [input, setInput] = useState<RegistrationInput>(() => ({
    pid: registration?.pid,
    name: registration?.name ?? '',
    number: registration?.number ?? '',
    from: registration?.from,
    until: registration?.until,
    nextAudit: registration?.nextAudit,
    show: registration?.show ?? true,
  }))
  const set = (changes: Partial<RegistrationInput>) => setInput((current) => ({ ...current, ...changes }))
  const [progress, setProgress] = useState<number>()
  const reversed = !!input.from && !!input.until && input.until < input.from

  return (
    <FormDialog
      wide
      title={registration ? m.company_edit_certificate() : m.company_add_certificate()}
      submitLabel={m.save()}
      done={m.saved()}
      blocked={reversed}
      onClose={onClose}
      onSubmit={async () => {
        try {
          await api.saveRegistration(input, setProgress)
        } finally {
          setProgress(undefined)
        }
        onSaved()
      }}
    >
      <Column>
        <TextField name="name" label={m.name()} dir="auto" required pattern=".*\S.*" value={input.name} onValueChange={(name) => set({ name })} />
        <TextField name="number" label={m.company_number()} dir="ltr" required pattern=".*\S.*" value={input.number} onValueChange={(number) => set({ number })} />
        <FileField name="file" label={m.company_file()} rule={fileRules.document} current={registration?.file?.name} progress={progress} onValueChange={(upload) => set({ upload })} />
      </Column>
      <Column>
        <div className="grid gap-4 sm:grid-cols-2">
          <DateField label={m.company_from()} value={input.from} onValueChange={(from) => set({ from })} />
          <DateField label={m.company_until()} value={input.until} onValueChange={(until) => set({ until })} />
        </div>
        {reversed && (
          <p role="alert" className="text-destructive-foreground text-xs">
            {m.company_dates_reversed()}
          </p>
        )}
        <DateField label={m.company_next_audit()} value={input.nextAudit} onValueChange={(nextAudit) => set({ nextAudit })} />
        <Field name="show">
          <FieldLabel>
            <Switch checked={input.show} onCheckedChange={(show) => set({ show })} />
            {m.company_show_on_documents()}
          </FieldLabel>
        </Field>
      </Column>
    </FormDialog>
  )
}
