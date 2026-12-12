import { useState } from 'react'
import { Button } from '@/components/ui/button'
import {
  Dialog,
  DialogClose,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogPanel,
  DialogPopup,
  DialogTitle,
} from '@/components/ui/dialog'
import { Form } from '@/components/ui/form'
import { toastManager } from '@/components/ui/toast'
import { AuthError } from '../auth/AuthLayout'
import { BackupCodes, Connect } from '../auth/TwoFactorSetup'
import { useSubmit } from '../auth/useSubmit'
import { CodeInput } from '../components/CodeInput'
import { api } from '../data'
import { m } from '../paraglide/messages'

export type TwoFactorTask = 'codes' | 'authenticator'

type Props = { task?: TwoFactorTask; onClose: () => void; onDone: () => void }

export function TwoFactorDialog({ task, onClose, onDone }: Props) {
  const [shown, setShown] = useState(task)
  if (task && task !== shown) setShown(task)

  function close() {
    onClose()
    onDone()
  }

  return (
    <Dialog open={!!task} onOpenChange={(open) => !open && close()}>
      <DialogPopup className="max-w-lg">{shown && <Steps key={shown} task={shown} onClose={close} />}</DialogPopup>
    </Dialog>
  )
}

function Steps({ task, onClose }: { task: TwoFactorTask; onClose: () => void }) {
  const [step, setStep] = useState<'confirm' | 'connect' | 'codes'>('confirm')
  const [code, setCode] = useState('')
  const [codes, setCodes] = useState<string[]>([])
  const { busy, error, submit } = useSubmit(async () => {
    try {
      if (task === 'codes') {
        setCodes((await api.replaceBackupCodes(code)).backupCodes)
        setStep('codes')
      } else {
        await api.checkOwnCode(code)
        setStep('connect')
      }
    } catch (failed) {
      setCode('')
      throw failed
    }
  })

  if (step === 'confirm') {
    return (
      <Form className="contents" onSubmit={submit}>
        <DialogHeader>
          <DialogTitle>{m.confirm_it_is_you()}</DialogTitle>
          <DialogDescription>{m.confirm_code_description()}</DialogDescription>
        </DialogHeader>
        <DialogPanel className="flex flex-col gap-4">
          <AuthError error={error} />
          <CodeInput label={m.your_code()} value={code} onChange={setCode} invalid={!!error} autoFocus />
        </DialogPanel>
        <DialogFooter>
          <DialogClose render={<Button variant="ghost" />}>{m.cancel()}</DialogClose>
          <Button type="submit" loading={busy} disabled={code.length < 6}>
            {m.continue_action()}
          </Button>
        </DialogFooter>
      </Form>
    )
  }

  return (
    <>
      <DialogHeader>
        <DialogTitle>{step === 'connect' ? m.setup_title() : m.backup_title()}</DialogTitle>
        <DialogDescription>{step === 'connect' ? m.setup_description() : m.backup_save_description()}</DialogDescription>
      </DialogHeader>
      <DialogPanel className="flex flex-col gap-5">
        {step === 'connect' ? (
          <Connect
            onDone={(next) => {
              toastManager.add({ type: 'success', title: m.authenticator_done() })
              setCodes(next)
              setStep('codes')
            }}
          />
        ) : (
          <BackupCodes codes={codes} onFinish={async () => onClose()} />
        )}
      </DialogPanel>
    </>
  )
}
