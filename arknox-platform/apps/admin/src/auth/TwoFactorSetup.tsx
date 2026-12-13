import { Copy01Icon, Download01Icon, Tick02Icon } from '@hugeicons/core-free-icons'
import { QRCodeSVG } from 'qrcode.react'
import { useState } from 'react'
import { Navigate } from 'react-router'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Button } from '@/components/ui/button'
import { Checkbox } from '@/components/ui/checkbox'
import { Form } from '@/components/ui/form'
import { Label } from '@/components/ui/label'
import { Skeleton } from '@/components/ui/skeleton'
import { toastManager } from '@/components/ui/toast'
import { CodeInput } from '../components/CodeInput'
import { Icon } from '../components/Icon'
import { LoadFailure } from '../components/states'
import { api } from '../data'
import { formatNumber } from '../format'
import { m } from '../paraglide/messages'
import { useSession } from '../session'
import { useLoad } from '../useLoad'
import { AuthError, AuthLayout } from './AuthLayout'
import { useSubmit } from './useSubmit'

const copy = (text: string) => navigator.clipboard.writeText(text).then(() => toastManager.add({ type: 'success', title: m.copied() }))

function download(codes: string[]) {
  const link = document.createElement('a')
  link.href = URL.createObjectURL(new Blob([`${codes.join('\n')}\n`], { type: 'text/plain' }))
  link.download = 'arknox-admin-backup-codes.txt'
  link.click()
  URL.revokeObjectURL(link.href)
}

export function TwoFactorSetup() {
  const { session, setSession } = useSession()
  const [codes, setCodes] = useState<string[]>()

  if (session.step === 'anonymous') return <Navigate to="/sign-in" replace />
  if (session.step === 'code') return <Navigate to="/two-factor" replace />
  if (session.step === 'ready') return <Navigate to="/" replace />

  const step = codes ? 2 : 1
  const finish = async () => setSession(await api.finishTwoFactor())

  return (
    <AuthLayout
      wide
      title={codes ? m.backup_title() : m.setup_title()}
      description={
        <span className="flex flex-col gap-3">
          <span>{codes ? m.backup_save_description() : m.setup_description()}</span>
          <span className="flex items-center gap-2">
            <span className="flex flex-1 gap-1.5" aria-hidden="true">
              <span className="h-1 flex-1 rounded-full bg-primary" />
              <span className={step === 2 ? 'h-1 flex-1 rounded-full bg-primary' : 'h-1 flex-1 rounded-full bg-muted'} />
            </span>
            <span className="text-xs">{m.step_of({ step: formatNumber(step), total: formatNumber(2) })}</span>
          </span>
        </span>
      }
    >
      {codes ? <BackupCodes codes={codes} onFinish={finish} /> : <Connect onDone={setCodes} onConnected={finish} />}
    </AuthLayout>
  )
}

export function Connect({ onDone, onConnected }: { onDone: (codes: string[]) => void; onConnected?: () => Promise<void> }) {
  const secret = useLoad(api.twoFactorSecret, 'secret')
  const [code, setCode] = useState('')
  const { busy, error, submit } = useSubmit(async () => {
    try {
      onDone((await api.confirmTwoFactor(code)).backupCodes)
    } catch (failed) {
      setCode('')
      throw failed
    }
  })

  // Reloaded after the code was accepted: the server has no new secret to give.
  if (secret.error === 'not_found' && onConnected) return <Connected onFinish={onConnected} />
  if (secret.error) return <LoadFailure error={secret.error} onRetry={secret.reload} className="p-0 md:p-0" />
  if (!secret.data) {
    return (
      <div className="flex flex-col gap-5 sm:flex-row">
        <Skeleton className="size-44 self-center sm:self-start" />
        <div className="flex flex-1 flex-col gap-3">
          <Skeleton className="h-4 w-48" />
          <Skeleton className="h-10" />
          <Skeleton className="h-12" />
        </div>
      </div>
    )
  }

  const key = secret.data.secret.match(/.{1,4}/g)!.join(' ')

  return (
    <div className="flex flex-col gap-6 sm:flex-row">
      <div className="self-center rounded-xl border bg-white p-3 max-sm:order-2 sm:self-start">
        <QRCodeSVG value={secret.data.uri} size={152} title={m.qr_label()} />
      </div>
      <div className="flex min-w-0 flex-1 flex-col gap-5">
        <div className="flex flex-col gap-2">
          <p className="font-medium text-sm">{m.setup_key_label()}</p>
          <div className="flex items-center gap-2 rounded-lg border bg-muted py-1.5 ps-3 pe-1.5">
            <code className="min-w-0 flex-1 font-mono text-sm" dir="ltr">
              {key}
            </code>
            <Button variant="outline" size="sm" onClick={() => void copy(secret.data!.secret)}>
              <Icon icon={Copy01Icon} />
              {m.copy()}
            </Button>
          </div>
        </div>
        <Form className="flex flex-col gap-4" onSubmit={submit}>
          <AuthError error={error} />
          <CodeInput label={m.setup_code_label()} value={code} onChange={setCode} invalid={!!error} />
          <Button type="submit" size="lg" loading={busy} disabled={code.length < 6}>
            {m.verify()}
          </Button>
        </Form>
      </div>
    </div>
  )
}

function Connected({ onFinish }: { onFinish: () => Promise<void> }) {
  const { busy, error, submit } = useSubmit(onFinish)
  return (
    <Form className="flex flex-col gap-4" onSubmit={submit}>
      <AuthError error={error} />
      <p className="text-sm">{m.setup_already()}</p>
      <Button type="submit" size="lg" loading={busy}>
        {m.finish()}
      </Button>
    </Form>
  )
}

export function BackupCodes({ codes, onFinish }: { codes: string[]; onFinish: () => Promise<void> }) {
  const [saved, setSaved] = useState(false)
  const { busy, error, submit } = useSubmit(onFinish)
  return (
    <>
      <Alert variant="warning">
        <Icon icon={Tick02Icon} />
        <AlertDescription>{m.backup_once()}</AlertDescription>
      </Alert>
      <ul className="grid grid-cols-2 gap-x-6 gap-y-2 rounded-xl border bg-muted p-4 text-center font-mono text-sm tracking-wider" dir="ltr">
        {codes.map((code) => (
          <li key={code}>{code}</li>
        ))}
      </ul>
      <div className="flex flex-wrap gap-2">
        <Button variant="outline" onClick={() => void copy(codes.join('\n'))}>
          <Icon icon={Copy01Icon} />
          {m.copy()}
        </Button>
        <Button variant="outline" onClick={() => download(codes)}>
          <Icon icon={Download01Icon} />
          {m.download()}
        </Button>
      </div>
      <AuthError error={error} />
      <Form className="flex flex-wrap items-center justify-between gap-3 border-t pt-4" onSubmit={submit}>
        <Label>
          <Checkbox checked={saved} onCheckedChange={setSaved} />
          {m.backup_saved()}
        </Label>
        <Button type="submit" loading={busy} disabled={!saved}>
          {m.finish()}
        </Button>
      </Form>
    </>
  )
}
