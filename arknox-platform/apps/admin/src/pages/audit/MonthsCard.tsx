import { ArrowDown01Icon, ArrowRight01Icon, Database01Icon } from '@hugeicons/core-free-icons'
import { Fragment, useEffect, useState, type ReactNode } from 'react'
import { useSearchParams } from 'react-router'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardDescription, CardHeader, CardPanel, CardTitle } from '@/components/ui/card'
import { MenuItem } from '@/components/ui/menu'
import { Skeleton } from '@/components/ui/skeleton'
import { Spinner } from '@/components/ui/spinner'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table'
import { cn } from '@/lib/utils'
import { Icon } from '../../components/Icon'
import { RowMenu } from '../../components/RowMenu'
import { EmptyState, LoadFailure } from '../../components/states'
import type { ActivityMonth } from '../../data'
import { formatDate, formatDateTime, formatFileSize, formatNumber } from '../../format'
import { m } from '../../paraglide/messages'
import { useMediaQuery } from '../../useMediaQuery'
import { useAuditData } from './auditData'
import { ArchiveDialog } from './ArchiveDialog'
import { DeleteDialog, type Removal } from './DeleteDialog'
import { DownloadDialog } from './DownloadDialog'
import { monthLabel, statusIcon, statusLabel, statusTone } from './labels'
import { byYear, deletableIn, isBusy, isLive, isProtected, protectedUntil, yearMayGo, type Group } from './months'

type Dialog =
  | { kind: 'archive'; month: ActivityMonth; opener?: Element }
  | { kind: 'download'; month: ActivityMonth; opener?: Element }
  | { kind: 'delete'; removal: Removal; opener?: Element }

type RowAction = { id: string; label: string; destructive?: boolean; run: (opener?: Element) => void }

export function MonthsCard() {
  const { months, now } = useAuditData()
  const [params] = useSearchParams()
  const target = params.get('month')
  const thisYear = new Date(now).getUTCFullYear()
  const [opened, setOpened] = useState<number[]>(() => [thisYear, ...(target ? [Number(target.slice(0, 4))] : [])])
  const [dialog, setDialog] = useState<Dialog>()
  const groups = months.data ? byYear(months.data) : []

  useEffect(() => {
    if (!target || !months.data) return
    document.getElementById(`month-${target}`)?.scrollIntoView({ block: 'center' })
  }, [target, months.data])

  function actionsFor(month: ActivityMonth): RowAction[] {
    if (isBusy(month) || month.status === 'deleted') return []
    const live = isLive(month, now)
    const list: RowAction[] = []
    const archive: RowAction = {
      id: 'archive',
      label: month.status === 'failed' ? m.log_action_retry() : live ? m.log_action_copy() : m.log_action_archive(),
      run: (opener) => setDialog({ kind: 'archive', month, opener }),
    }
    if (month.status === 'delete_incomplete') {
      list.push({ id: 'retry-delete', label: m.log_action_retry_delete(), run: (opener) => setDialog({ kind: 'delete', removal: { kind: 'retry', month }, opener }) })
      return list
    }
    if (month.status === 'none' || month.status === 'copy_only' || month.status === 'failed') list.push(archive)
    if (month.pid && (month.status === 'ready' || month.status === 'copy_only')) {
      list.push({ id: 'download', label: m.log_action_download(), run: (opener) => setDialog({ kind: 'download', month, opener }) })
    }
    if (month.deletable) {
      list.push({
        id: 'delete',
        label: m.log_action_delete(),
        destructive: true,
        run: (opener) => setDialog({ kind: 'delete', removal: { kind: 'month', month }, opener }),
      })
    }
    return list
  }

  const toggle = (year: number) => setOpened((list) => (list.includes(year) ? list.filter((value) => value !== year) : [...list, year]))
  const body: ReactNode = months.error ? (
    <LoadFailure error={months.error} onRetry={months.reload} />
  ) : !months.data ? (
    <div className="flex flex-col gap-3" aria-busy="true">
      {[0, 1, 2, 3].map((row) => (
        <Skeleton key={row} className="h-10 rounded-lg" />
      ))}
    </div>
  ) : months.data.length === 0 ? (
    <EmptyState icon={Database01Icon} title={m.log_months_empty()} description={m.log_months_empty_hint()} />
  ) : (
    <div className="flex flex-col gap-4">
      {groups.map((group) => (
        <Year
          key={group.year}
          group={group}
          open={opened.includes(group.year)}
          onToggle={() => toggle(group.year)}
          now={now}
          target={target}
          actionsFor={actionsFor}
          onDeleteYear={(opener) => setDialog({ kind: 'delete', removal: { kind: 'year', year: group.year, months: deletableIn(group) }, opener })}
        />
      ))}
      <Totals months={months.data} />
    </div>
  )

  return (
    <Card>
      <CardHeader>
        <CardTitle className="text-base" render={<h2 />}>
          {m.log_months_title()}
        </CardTitle>
        <CardDescription>{m.log_months_description()}</CardDescription>
      </CardHeader>
      <CardPanel>{body}</CardPanel>
      {dialog?.kind === 'archive' && (
        <ArchiveDialog month={dialog.month} live={isLive(dialog.month, now)} opener={dialog.opener} onClose={() => setDialog(undefined)} onDone={months.reload} />
      )}
      {dialog?.kind === 'download' && <DownloadDialog month={dialog.month} opener={dialog.opener} onClose={() => setDialog(undefined)} />}
      {dialog?.kind === 'delete' && <DeleteDialog removal={dialog.removal} opener={dialog.opener} onClose={() => setDialog(undefined)} onDone={months.reload} />}
    </Card>
  )
}

function Totals({ months }: { months: ActivityMonth[] }) {
  const rows = months.reduce((sum, month) => sum + month.rowsHeld, 0)
  const held = months.reduce((sum, month) => sum + month.heldSize, 0)
  const files = months.reduce((sum, month) => sum + (month.status === 'deleted' ? 0 : (month.file?.size ?? 0)), 0)
  return (
    <p className="flex flex-wrap gap-x-4 gap-y-1 border-t pt-3 text-sm tabular-nums">
      <span className="font-medium">{m.log_totals()}</span>
      <span>
        {m.log_col_rows()}: {formatNumber(rows)}
      </span>
      <span>
        {m.log_col_size()}: {formatFileSize(held)}
      </span>
      <span>
        {m.log_col_file_size()}: {formatFileSize(files)}
      </span>
    </p>
  )
}

type YearProps = {
  group: Group
  open: boolean
  now: number
  target: string | null
  onToggle: () => void
  actionsFor: (month: ActivityMonth) => RowAction[]
  onDeleteYear: (opener?: Element) => void
}

function Year({ group, open, now, target, onToggle, actionsFor, onDeleteYear }: YearProps) {
  const [details, setDetails] = useState<string[]>([])
  const showDetails = (month: string) => setDetails((list) => (list.includes(month) ? list.filter((value) => value !== month) : [...list, month]))
  const id = `year-${group.year}`
  const wide = useMediaQuery('(min-width: 1024px)')
  const canDeleteYear = yearMayGo(group.year, now) && deletableIn(group).length > 0

  return (
    <section className="flex flex-col gap-2" aria-labelledby={`${id}-title`}>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <Button variant="ghost" size="sm" aria-expanded={open} aria-controls={id} aria-label={m.log_year_toggle({ year: String(group.year) })} onClick={onToggle}>
          <Icon icon={open ? ArrowDown01Icon : ArrowRight01Icon} className={open ? '' : 'rtl:rotate-180'} />
          <span id={`${id}-title`} className="font-semibold">
            <bdi dir="ltr">{group.year}</bdi>
          </span>
          <span className="font-normal text-muted-foreground">{m.log_year_summary({ count: formatNumber(group.months.length) })}</span>
        </Button>
        {canDeleteYear && (
          <Button variant="destructive-outline" size="sm" onClick={(event) => onDeleteYear(event.currentTarget)}>
            {m.log_action_delete_year({ year: String(group.year) })}
          </Button>
        )}
      </div>
      {open && (
        <div id={id}>
          {wide ? (
          <div className="rounded-lg border">
            <Table aria-label={m.log_months_title()}>
              <TableHeader>
                <TableRow className="hover:bg-transparent">
                  <TableHead className="w-10">
                    <span className="sr-only">{m.log_detail_sha()}</span>
                  </TableHead>
                  <TableHead>{m.log_col_month()}</TableHead>
                  <TableHead className="text-end">{m.log_col_rows()}</TableHead>
                  <TableHead className="text-end">{m.log_col_size()}</TableHead>
                  <TableHead>{m.log_col_status()}</TableHead>
                  <TableHead className="text-end">{m.log_col_file_size()}</TableHead>
                  <TableHead>{m.log_col_archived_on()}</TableHead>
                  <TableHead>{m.log_col_actions()}</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {group.months.map((month) => {
                  const actions = actionsFor(month)
                  const expanded = details.includes(month.month)
                  return (
                    <Fragment key={month.month}>
                      <TableRow id={`month-${month.month}`} className={cn(target === month.month && 'bg-primary/5')} aria-busy={isBusy(month)}>
                        <TableCell>
                          {month.file && (
                            <Button variant="ghost" size="icon-xs" aria-expanded={expanded} aria-label={m.log_detail_toggle({ month: monthLabel(month.month) })} onClick={() => showDetails(month.month)}>
                              <Icon icon={expanded ? ArrowDown01Icon : ArrowRight01Icon} className={expanded ? '' : 'rtl:rotate-180'} />
                            </Button>
                          )}
                        </TableCell>
                        <TableCell className="font-medium">
                          <bdi dir="ltr">{month.month}</bdi>
                        </TableCell>
                        <TableCell className="text-end tabular-nums">{formatNumber(month.rowsHeld)}</TableCell>
                        <TableCell className="text-end text-muted-foreground tabular-nums">{formatFileSize(month.heldSize)}</TableCell>
                        <TableCell>
                          <Status month={month} />
                        </TableCell>
                        <TableCell className="text-end text-muted-foreground tabular-nums">{month.file ? formatFileSize(month.file.size) : '-'}</TableCell>
                        <TableCell className="text-muted-foreground">{month.file ? formatDate(month.file.archivedAt) : '-'}</TableCell>
                        <TableCell>
                          <Actions month={month} actions={actions} now={now} />
                        </TableCell>
                      </TableRow>
                      {expanded && month.file && (
                        <TableRow className="hover:bg-transparent">
                          <TableCell />
                          <TableCell colSpan={7} className="whitespace-normal py-3">
                            <Detail month={month} />
                          </TableCell>
                        </TableRow>
                      )}
                    </Fragment>
                  )
                })}
              </TableBody>
            </Table>
          </div>
          ) : (
          <ul className="flex flex-col gap-3" aria-label={m.log_months_title()}>
            {group.months.map((month) => {
              const actions = actionsFor(month)
              const [primary, ...others] = actions
              return (
                <li key={month.month} id={`month-${month.month}`} className={cn('flex flex-col gap-3 rounded-xl border p-4', target === month.month && 'bg-primary/5')} aria-busy={isBusy(month)}>
                  <div className="flex items-start justify-between gap-2">
                    <span className="font-semibold">
                      <bdi dir="ltr">{month.month}</bdi>
                    </span>
                    <Status month={month} />
                  </div>
                  <dl className="grid grid-cols-2 gap-x-4 gap-y-2 text-sm">
                    <Fact label={m.log_col_rows()}>{formatNumber(month.rowsHeld)}</Fact>
                    <Fact label={m.log_col_size()}>{formatFileSize(month.heldSize)}</Fact>
                    <Fact label={m.log_col_file_size()}>{month.file ? formatFileSize(month.file.size) : '-'}</Fact>
                    <Fact label={m.log_col_archived_on()}>{month.file ? formatDate(month.file.archivedAt) : '-'}</Fact>
                  </dl>
                  {month.file && <Detail month={month} />}
                  <div className="flex items-center justify-between gap-2">
                    {primary ? (
                      <Button variant={primary.destructive ? 'destructive-outline' : 'default'} size="sm" onClick={(event) => primary.run(event.currentTarget)}>
                        {primary.label}
                      </Button>
                    ) : (
                      <Actions month={month} actions={[]} now={now} />
                    )}
                    {others.length > 0 && (
                      <RowMenu name={monthLabel(month.month)}>
                        {others.map((action) => (
                          <MenuItem key={action.id} variant={action.destructive ? 'destructive' : undefined} onClick={() => action.run()}>
                            {action.label}
                          </MenuItem>
                        ))}
                      </RowMenu>
                    )}
                  </div>
                </li>
              )
            })}
          </ul>
          )}
        </div>
      )}
    </section>
  )
}

function Fact({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex flex-col">
      <dt className="text-muted-foreground text-xs">{label}</dt>
      <dd className="tabular-nums">{children}</dd>
    </div>
  )
}

function Status({ month }: { month: ActivityMonth }) {
  const busy = isBusy(month)
  return (
    <span className="flex flex-col items-start gap-1">
      <Badge variant={statusTone[month.status]} size="sm">
        {busy ? <Spinner className="size-3" /> : <Icon icon={statusIcon[month.status]} className="size-3" />}
        {statusLabel[month.status]()}
      </Badge>
      {month.status === 'deleted' && month.deletedAt && <span className="text-muted-foreground text-xs">{m.log_deleted_on({ date: formatDate(month.deletedAt) })}</span>}
      {month.status === 'none' && month.archiveOn && <span className="text-muted-foreground text-xs">{m.log_due_on({ date: formatDate(`${month.archiveOn}T00:00:00Z`) })}</span>}
    </span>
  )
}

function Actions({ month, actions, now }: { month: ActivityMonth; actions: RowAction[]; now: number }) {
  if (!actions.length) {
    if (!isBusy(month) && month.status !== 'deleted' && isProtected(month, now)) {
      return <span className="text-muted-foreground text-xs">{m.log_protected_until({ date: formatDate(new Date(protectedUntil(month.month)).toISOString()) })}</span>
    }
    return <span className="text-muted-foreground text-xs">{isBusy(month) || month.status === 'deleted' ? '-' : m.log_no_actions()}</span>
  }
  return (
    <span className="flex flex-wrap items-center gap-2">
      {actions.map((action) => (
        <Button key={action.id} variant={action.destructive ? 'destructive-outline' : 'outline'} size="xs" onClick={(event) => action.run(event.currentTarget)}>
          {action.label}
        </Button>
      ))}
      {!month.deletable && isProtected(month, now) && month.status !== 'delete_incomplete' && (
        <span className="text-muted-foreground text-xs">{m.log_protected_until({ date: formatDate(new Date(protectedUntil(month.month)).toISOString()) })}</span>
      )}
    </span>
  )
}

function Detail({ month }: { month: ActivityMonth }) {
  const file = month.file
  if (!file) return null
  return (
    <dl className="grid gap-x-6 gap-y-2 text-sm sm:grid-cols-2">
      <Fact label={m.log_detail_sha()}>
        <bdi dir="ltr" className="break-all font-mono text-xs">
          {file.sha256}
        </bdi>
      </Fact>
      <Fact label={m.log_detail_file_rows()}>{formatNumber(file.rows)}</Fact>
      <Fact label={m.log_detail_version()}>{formatNumber(file.version)}</Fact>
      {month.firstAt && <Fact label={m.log_detail_first_row()}>{formatDateTime(month.firstAt)}</Fact>}
      {month.lastAt && <Fact label={m.log_detail_last_row()}>{formatDateTime(month.lastAt)}</Fact>}
    </dl>
  )
}
