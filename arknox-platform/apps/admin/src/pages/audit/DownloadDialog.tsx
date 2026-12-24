import { Alert02Icon, FileDownloadIcon, InformationCircleIcon } from '@hugeicons/core-free-icons'
import { useEffect, useState, type FormEvent } from 'react'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Button } from '@/components/ui/button'
import { Dialog, DialogClose, DialogDescription, DialogFooter, DialogHeader, DialogPanel, DialogPopup, DialogTitle } from '@/components/ui/dialog'
import { Form } from '@/components/ui/form'
import { CodeInput } from '../../components/CodeInput'
import { CopyId } from '../../components/CopyId'
import { Icon } from '../../components/Icon'
import { activityApi, type ActivityMonth, type DownloadLink } from '../../data'
import { errorMessage } from '../../errorMessage'
import { formatFileSize } from '../../format'
import { getLocale } from '../../paraglide/runtime'
import { m } from '../../paraglide/messages'
import { errorCode } from '../../useLoad'
import { useReturnFocus } from '../../useReturnFocus'
import { monthLabel } from './labels'

type Props = { month: ActivityMonth; opener?: Element; onClose: () => void }

/** How often the time left on the link is written again. */
const TICK_MS = 30_000

const minutes = (ms: number) =>
  new Intl.NumberFormat(getLocale(), { style: 'unit', unit: 'minute', unitDisplay: 'long' }).format(Math.max(1, Math.ceil(ms / 60_000)))

export function DownloadDialog({ month, opener, onClose }: Props) {
  useReturnFocus(opener)
  const [code, setCode] = useState('')
  const [round, setRound] = useState(0)
  const [busy, setBusy] = useState(false)
  const [failure, setFailure] = useState<string>()
  const [link, setLink] = useState<DownloadLink>()
  const [started, setStarted] = useState(false)
  const [now, setNow] = useState(Date.now)
  const file = month.file
  const left = link ? new Date(link.expiresAt).getTime() - now : 0
  const expired = !!link && left <= 0

  useEffect(() => {
    if (!link) return
    const timer = setInterval(() => setNow(Date.now()), TICK_MS)
    const end = setTimeout(() => setNow(Date.now()), Math.max(0, new Date(link.expiresAt).getTime() - Date.now()) + 50)
    return () => {
      clearInterval(timer)
      clearTimeout(end)
    }
  }, [link])

  async function submit(event: FormEvent) {
    event.preventDefault()
    if (!month.pid || code.length < 6) return
    setBusy(true)
    setFailure(undefined)
    try {
      setLink(await activityApi.downloadLink(month.pid, code))
      setNow(Date.now())
      setStarted(false)
      setCode('')
    } catch (error) {
      setFailure(errorMessage(error))
      if (errorCode(error) === 'invalid_code') {
        setCode('')
        setRound((value) => value + 1)
      }
    }
    setBusy(false)
  }

  function again() {
    setLink(undefined)
    setCode('')
    setFailure(undefined)
    setRound((value) => value + 1)
  }

  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogPopup className="max-w-md">
        <Form className="contents" onSubmit={submit}>
          <DialogHeader>
            <DialogTitle>{link ? m.log_download_ready() : m.log_download_title({ month: monthLabel(month.month) })}</DialogTitle>
            <DialogDescription>{link ? m.log_download_recorded() : m.log_download_warning()}</DialogDescription>
          </DialogHeader>
          <DialogPanel className="flex flex-col gap-4" aria-live="polite">
            {failure && (
              <Alert variant="error">
                <Icon icon={InformationCircleIcon} />
                <AlertDescription>{failure}</AlertDescription>
              </Alert>
            )}
            {file && (
              <p className="text-sm">
                <bdi dir="ltr" className="font-mono text-xs">
                  activity-{month.month}.zip
                </bdi>{' '}
                {m.log_download_contents({ size: formatFileSize(file.size) })}
              </p>
            )}
            {!link ? (
              <>
                <CodeInput key={round} label={m.your_code()} value={code} onChange={setCode} autoFocus />
                <p className="text-muted-foreground text-xs">{m.log_download_code_note()}</p>
              </>
            ) : (
              <>
                {expired ? (
                  <Alert variant="warning">
                    <Icon icon={Alert02Icon} />
                    <AlertDescription>{m.log_download_expired()}</AlertDescription>
                  </Alert>
                ) : (
                  <p className="text-sm">{m.log_download_expires({ time: minutes(left) })}</p>
                )}
                {file && (
                  <div className="flex flex-col gap-1">
                    <span className="text-muted-foreground text-xs">{m.log_detail_sha()}</span>
                    <CopyId id={file.sha256} />
                  </div>
                )}
                {started && <p className="text-muted-foreground text-sm">{m.log_download_started()}</p>}
              </>
            )}
          </DialogPanel>
          <DialogFooter>
            <DialogClose render={<Button variant="ghost" />}>{m.close()}</DialogClose>
            {!link ? (
              <Button type="submit" loading={busy} disabled={code.length < 6}>
                {m.log_download_get_link()}
              </Button>
            ) : expired || started ? (
              <Button type="button" onClick={again}>
                {m.log_download_new_link()}
              </Button>
            ) : (
              <Button render={<a href={link.url} download />} onClick={() => setTimeout(() => setStarted(true))}>
                <Icon icon={FileDownloadIcon} />
                {m.log_download_button()}
              </Button>
            )}
          </DialogFooter>
        </Form>
      </DialogPopup>
    </Dialog>
  )
}
