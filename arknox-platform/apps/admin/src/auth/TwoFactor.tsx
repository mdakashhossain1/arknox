import { useState } from 'react'
import { Navigate, useLocation } from 'react-router'
import { Button } from '@/components/ui/button'
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field'
import { Form } from '@/components/ui/form'
import { Input } from '@/components/ui/input'
import { toastManager } from '@/components/ui/toast'
import { CodeInput } from '../components/CodeInput'
import { api } from '../data'
import { formatNumber } from '../format'
import { m } from '../paraglide/messages'
import { useSession } from '../session'
import { useSignOut } from '../shell/useSignOut'
import { AuthError, AuthLayout } from './AuthLayout'
import { useSubmit } from './useSubmit'

export function TwoFactor() {
  const { session, setSession } = useSession()
  const { state } = useLocation()
  const signOut = useSignOut()
  const [backup, setBackup] = useState(false)
  const [code, setCode] = useState('')

  const { busy, error, submit, clear } = useSubmit(async () => {
    try {
      const result = await api.verifyCode(code)
      if (result.backupCodesLeft !== undefined) {
        toastManager.add({ type: 'info', title: m.backup_codes_left({ count: formatNumber(result.backupCodesLeft) }) })
      }
      setSession(result.session)
    } catch (failed) {
      setCode('')
      throw failed
    }
  })

  if (session.step === 'anonymous') return <Navigate to="/sign-in" replace />
  if (session.step === 'setup') return <Navigate to="/two-factor/setup" replace />
  if (session.step === 'ready') return <Navigate to={state?.from ?? '/'} replace />

  return (
    <AuthLayout title={m.code_title()} description={backup ? m.backup_description() : m.code_description()}>
      <AuthError error={error} />
      <Form className="flex flex-col gap-4" onSubmit={submit}>
        {backup ? (
          <Field name="backup">
            <FieldLabel>{m.backup_code()}</FieldLabel>
            <Input autoFocus dir="ltr" className="font-mono uppercase" placeholder="XXXX-XXXX" value={code} onChange={(event) => setCode(event.target.value)} />
            <FieldDescription>{m.backup_hint()}</FieldDescription>
          </Field>
        ) : (
          <div className="flex justify-center">
            <CodeInput label={m.code_label()} hideLabel autoFocus value={code} onChange={setCode} invalid={!!error} />
          </div>
        )}
        <Button type="submit" size="lg" className="w-full" loading={busy} disabled={code.length < (backup ? 8 : 6)}>
          {m.verify()}
        </Button>
      </Form>
      <div className="flex flex-col items-center gap-2 text-sm">
        <Button
          variant="link"
          onClick={() => {
            setBackup(!backup)
            setCode('')
            clear()
          }}
        >
          {backup ? m.use_authenticator() : m.use_backup_code()}
        </Button>
        <p className="text-center text-muted-foreground">{m.lost_both()}</p>
        <Button variant="link" className="text-muted-foreground" onClick={() => void signOut()}>
          {m.back_to_sign_in()}
        </Button>
      </div>
    </AuthLayout>
  )
}
