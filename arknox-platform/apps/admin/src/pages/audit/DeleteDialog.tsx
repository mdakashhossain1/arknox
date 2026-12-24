import { InformationCircleIcon } from '@hugeicons/core-free-icons'
import { useState, type FormEvent } from 'react'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Button } from '@/components/ui/button'
import { Checkbox } from '@/components/ui/checkbox'
import { Dialog, DialogClose, DialogDescription, DialogFooter, DialogHeader, DialogPanel, DialogPopup, DialogTitle } from '@/components/ui/dialog'
import { Form } from '@/components/ui/form'
import { Label } from '@/components/ui/label'
import { toastManager } from '@/components/ui/toast'
import { CodeInput } from '../../components/CodeInput'
import { Icon } from '../../components/Icon'
import { activityApi, type ActivityMonth } from '../../data'
import { errorMessage } from '../../errorMessage'
import { formatFileSize, formatList, formatNumber } from '../../format'
import { m } from '../../paraglide/messages'
import { errorCode } from '../../useLoad'
import { useReturnFocus } from '../../useReturnFocus'
import { monthLabel } from './labels'

export type Removal = { kind: 'month' | 'retry'; month: ActivityMonth } | { kind: 'year'; year: number; months: ActivityMonth[] }

type Props = { removal: Removal; opener?: Element; onClose: () => void; onDone: () => void }

/** A month with no archive file: deleting it loses its rows for good. */
const neverArchived = (month: ActivityMonth) => !month.file

export function DeleteDialog({ removal, opener, onClose, onDone }: Props) {
  useReturnFocus(opener)
  const months = removal.kind === 'year' ? removal.months : [removal.month]
  const lost = months.filter(neverArchived)
  const [code, setCode] = useState('')
  const [round, setRound] = useState(0)
  const [understood, setUnderstood] = useState(false)
  const [busy, setBusy] = useState(false)
  const [failure, setFailure] = useState<string>()

  const rows = months.reduce((sum, month) => sum + month.rowsHeld, 0)
  const held = months.reduce((sum, month) => sum + month.heldSize, 0)
  const files = months.reduce((sum, month) => sum + (month.file && month.status !== 'deleted' ? month.file.size : 0), 0)
  const period = removal.kind === 'year' ? String(removal.year) : monthLabel(removal.month.month)
  const title =
    removal.kind === 'year'
      ? m.log_delete_year_title({ year: String(removal.year) })
      : removal.kind === 'retry'
        ? m.log_delete_retry_title({ month: period })
        : m.log_delete_month_title({ month: period })
  const blocked = code.length < 6 || (lost.length > 0 && !understood) || months.length === 0

  async function submit(event: FormEvent) {
    event.preventDefault()
    setBusy(true)
    setFailure(undefined)
    try {
      await activityApi.deleteMonths(
        months.map((month) => month.month),
        code,
      )
      toastManager.add({ type: 'success', title: m.log_delete_started() })
      onDone()
      onClose()
      return
    } catch (error) {
      setFailure(errorMessage(error))
      if (errorCode(error) === 'invalid_code') {
        setCode('')
        setRound((value) => value + 1)
      } else if (errorCode(error) !== 'network') {
        onDone()
      }
    }
    setBusy(false)
  }

  return (
    <Dialog open onOpenChange={(open) => !open && !busy && onClose()}>
      <DialogPopup className="max-w-md">
        <Form className="contents" onSubmit={submit}>
          <DialogHeader>
            <DialogTitle>{title}</DialogTitle>
            <DialogDescription>{m.log_delete_intro()}</DialogDescription>
          </DialogHeader>
          <DialogPanel className="flex flex-col gap-4">
            {failure && (
              <Alert variant="error">
                <Icon icon={InformationCircleIcon} />
                <AlertDescription>{failure}</AlertDescription>
              </Alert>
            )}
            {removal.kind === 'year' && (
              <div className="flex flex-col gap-1.5">
                <span className="font-medium text-sm">{m.log_delete_months_label()}</span>
                <ul className="max-h-36 overflow-y-auto rounded-lg border p-2 text-sm" tabIndex={0} aria-label={m.log_delete_months_label()}>
                  {months.map((month) => (
                    <li key={month.month} className="flex justify-between gap-3 py-0.5">
                      <bdi dir="ltr">{month.month}</bdi>
                      <span className="text-muted-foreground tabular-nums">{formatFileSize(month.heldSize + (month.file?.size ?? 0))}</span>
                    </li>
                  ))}
                </ul>
              </div>
            )}
            <ul className="flex list-disc flex-col gap-1 ps-5 text-sm tabular-nums">
              <li>{m.log_delete_rows({ count: formatNumber(rows), size: formatFileSize(held) })}</li>
              <li>{files > 0 ? m.log_delete_file({ size: formatFileSize(files) }) : m.log_delete_no_file()}</li>
              <li className="font-medium">{m.log_delete_total({ size: formatFileSize(held + files) })}</li>
            </ul>
            <p className="text-muted-foreground text-sm">{m.log_delete_trail_safe()}</p>
            {lost.length > 0 && (
              <Label className="items-start gap-2 text-sm">
                <Checkbox checked={understood} onCheckedChange={(checked) => setUnderstood(checked === true)} className="mt-0.5" />
                {m.log_delete_confirm({ months: formatList(lost.map((month) => monthLabel(month.month))) })}
              </Label>
            )}
            <CodeInput key={round} label={m.your_code()} value={code} onChange={setCode} autoFocus />
          </DialogPanel>
          <DialogFooter>
            <DialogClose render={<Button variant="ghost" />}>{m.cancel()}</DialogClose>
            <Button type="submit" variant="destructive" loading={busy} disabled={blocked}>
              {m.log_delete_button({ period })}
            </Button>
          </DialogFooter>
        </Form>
      </DialogPopup>
    </Dialog>
  )
}
