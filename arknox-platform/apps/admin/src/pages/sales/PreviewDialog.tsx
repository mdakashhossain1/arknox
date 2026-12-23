import { Alert02Icon, Download01Icon, FileViewIcon, RefreshIcon, Share01Icon } from '@hugeicons/core-free-icons'
import { useEffect, useState } from 'react'
import { Alert, AlertAction, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Button } from '@/components/ui/button'
import { Dialog, DialogClose, DialogFooter, DialogHeader, DialogPanel, DialogPopup, DialogTitle } from '@/components/ui/dialog'
import { Spinner } from '@/components/ui/spinner'
import { Icon } from '../../components/Icon'
import { copyText } from '../../copyText'
import { api, ApiError } from '../../data'
import { errorText } from '../../labels'
import { m } from '../../paraglide/messages'
import { useMediaQuery } from '../../useMediaQuery'
import { useReturnFocus } from '../../useReturnFocus'
import { errorCode, useLoad } from '../../useLoad'
import { downloadUnavailable } from './shared'

type Props = {
  pid: string
  title: string
  facts: { label: string; value: React.ReactNode }[]
  link?: string
  onSend?: () => void
  onClose: () => void
}

export function PreviewDialog({ pid, title, facts, link, onSend, onClose }: Props) {
  useReturnFocus()
  const phone = useMediaQuery('max-md')
  const [reference, setReference] = useState<string>()
  const built = useLoad(
    () =>
      api.buildPreview(pid).catch((error: unknown) => {
        setReference(error instanceof ApiError ? error.detail : undefined)
        throw error
      }),
    pid,
  )
  const url = built.data || undefined
  useEffect(() => () => (url ? URL.revokeObjectURL(url) : undefined), [url])
  const save = () => {
    if (!url) return downloadUnavailable()
    const link = document.createElement('a')
    link.href = url
    link.download = `${title}.pdf`
    link.click()
  }
  const open = () => (url ? void window.open(url, '_blank', 'noopener') : downloadUnavailable())

  const share = () => (link && navigator.share ? void navigator.share({ title, url: link }).catch(() => {}) : link ? void copyText(link, m.quote_link_copied()) : downloadUnavailable())

  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogPopup className="max-w-5xl">
        <DialogHeader>
          <DialogTitle>{title}</DialogTitle>
        </DialogHeader>
        <DialogPanel className="flex flex-col">
          {built.loading ? (
            <div role="status" className="grid min-h-[55svh] place-content-center justify-items-center gap-3 text-muted-foreground text-sm">
              <Spinner className="size-6" />
              {m.quote_building_pdf()}
            </div>
          ) : built.error ? (
            <Alert variant="error">
              <Icon icon={Alert02Icon} />
              <AlertTitle>{errorText[errorCode(new ApiError(built.error))]()}</AlertTitle>
              {reference && <AlertDescription>{m.quote_reference_code({ code: reference })}</AlertDescription>}
              <AlertAction>
                <Button size="sm" variant="outline" onClick={built.reload}>
                  <Icon icon={RefreshIcon} />
                  {m.retry()}
                </Button>
              </AlertAction>
            </Alert>
          ) : url ? (
            <iframe src={url} title={title} className="min-h-[70svh] w-full rounded-xl border bg-muted/40" />
          ) : (
            <div className="grid min-h-[55svh] place-content-center justify-items-center gap-4 rounded-xl border border-dashed bg-muted/40 p-6 text-center">
              <Icon icon={FileViewIcon} className="size-10 text-muted-foreground" />
              <p className="font-semibold">{m.quote_preview_placeholder()}</p>
              <p className="max-w-md text-muted-foreground text-sm">{m.quote_preview_placeholder_hint()}</p>
              <dl className="grid gap-x-6 gap-y-1 text-sm sm:grid-cols-[auto_auto] sm:text-start">
                {facts.map((fact) => (
                  <div key={fact.label} className="contents">
                    <dt className="text-muted-foreground">{fact.label}</dt>
                    <dd className="font-medium">{fact.value}</dd>
                  </div>
                ))}
              </dl>
            </div>
          )}
        </DialogPanel>
        <DialogFooter>
          <DialogClose render={<Button variant="ghost" />}>{m.close()}</DialogClose>
          {phone ? (
            <>
              <Button variant="outline" disabled={built.loading} onClick={open}>
                <Icon icon={FileViewIcon} />
                {m.quote_open_pdf()}
              </Button>
              <Button variant="outline" disabled={built.loading} onClick={share}>
                <Icon icon={Share01Icon} />
                {m.quote_share()}
              </Button>
            </>
          ) : (
            <Button variant="outline" disabled={built.loading} onClick={save}>
              <Icon icon={Download01Icon} />
              {m.download()}
            </Button>
          )}
          {onSend && (
            <Button disabled={built.loading || !!built.error} onClick={onSend}>
              {m.quote_send()}
            </Button>
          )}
        </DialogFooter>
      </DialogPopup>
    </Dialog>
  )
}
