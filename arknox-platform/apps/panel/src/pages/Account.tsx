import { Logout01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useEffect, useRef, useState, type FormEvent } from 'react'
import { useLocation, useNavigate } from 'react-router'
import {
  AlertDialog,
  AlertDialogClose,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogPopup,
  AlertDialogTitle,
  AlertDialogTrigger,
} from '@/components/ui/alert-dialog'
import { Button } from '@/components/ui/button'
import { Form } from '@/components/ui/form'
import { Spinner } from '@/components/ui/spinner'
import { DeleteAccount } from '../account/DeleteAccount'
import { Profile } from '../account/Profile'
import { api, ApiError, errorText } from '../api'
import { PasswordField } from '../auth/fields'
import { FormError } from '../auth/parts'
import { m } from '../paraglide/messages'
import { Page, Section } from '../shell/Page'
import { usePanel } from '../shell/panel'
import { Saved } from './Saved'

export function Account() {
  const { signOut } = usePanel()

  return (
    <Page title={m.account()}>
      <div className="grid grid-cols-1 gap-7 lg:grid-cols-2 xl:grid-cols-3">
      <Section title={m.profile()}>
        <Profile />
      </Section>
      <Section title={m.password_change()} description={m.password_change_text()}>
        <Password />
      </Section>
      <Section title={m.sessions()} description={m.sessions_text()}>
        <div className="flex flex-wrap gap-3">
          <Button variant="outline" onClick={() => void signOut()}>
            <HugeiconsIcon icon={Logout01Icon} className="rtl:-scale-x-100" aria-hidden="true" />
            {m.sign_out()}
          </Button>
          <AlertDialog>
            <AlertDialogTrigger render={<Button variant="destructive-outline" />}>
              {m.sign_out_everywhere()}
            </AlertDialogTrigger>
            <AlertDialogPopup>
              <AlertDialogHeader>
                <AlertDialogTitle>{m.sign_out_everywhere_title()}</AlertDialogTitle>
                <AlertDialogDescription>{m.sign_out_everywhere_text()}</AlertDialogDescription>
              </AlertDialogHeader>
              <AlertDialogFooter>
                <AlertDialogClose render={<Button variant="ghost" />}>{m.cancel()}</AlertDialogClose>
                <AlertDialogClose render={<Button variant="destructive" />} onClick={() => void signOut(true)}>
                  {m.sign_out_everywhere()}
                </AlertDialogClose>
              </AlertDialogFooter>
            </AlertDialogPopup>
          </AlertDialog>
        </div>
      </Section>
      <Section title={m.delete_account()} description={m.delete_account_text()}>
        <DeleteAccount />
      </Section>
      </div>
    </Page>
  )
}

function Password() {
  const { user } = usePanel()
  const location = useLocation()
  const navigate = useNavigate()
  const form = useRef<HTMLFormElement>(null)
  const [state, setState] = useState<{ busy?: boolean; done?: boolean; error?: string; wrong?: string }>({})
  const [round, setRound] = useState(0)
  const asked = !!(location.state as { password?: boolean } | null)?.password

  useEffect(() => {
    if (!asked) return
    void navigate(location.pathname, { replace: true, state: null })
    // Waits for Find to hand focus back before taking it.
    setTimeout(() => form.current?.querySelector<HTMLInputElement>('[name="current_password"]')?.focus(), 50)
  }, [asked, location.pathname, navigate])

  async function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const fields = new FormData(event.currentTarget)
    setState({ busy: true })
    try {
      await api('/auth/password', 'POST', {
        current_password: fields.get('current_password'),
        password: fields.get('password'),
      })
      setRound((last) => last + 1)
      setState({ done: true })
    } catch (cause) {
      if (cause instanceof ApiError && cause.code === 'invalid_current_password') {
        setState({ wrong: m.password_wrong_current() })
        form.current?.querySelector<HTMLInputElement>('[name="current_password"]')?.focus()
      } else setState({ error: errorText(cause) })
    }
  }

  return (
    <Form ref={form} className="flex flex-col gap-4" onSubmit={onSubmit}>
      <input type="text" autoComplete="username" value={user.email} readOnly hidden />
      <FormError error={state.error ?? ''} />
      <div key={round} className="flex flex-col gap-4">
        <PasswordField
          name="current_password"
          label={m.password_current()}
          busy={!!state.busy}
          error={state.wrong}
          onEdit={() => state.wrong && setState({})}
        />
        <PasswordField label={m.reset_new_password()} busy={!!state.busy} isNew known={[user.name, user.email]} />
      </div>
      <div className="flex flex-wrap items-center gap-3">
        <Button type="submit" disabled={state.busy}>
          {state.busy && <Spinner aria-hidden="true" />}
          {m.password_change()}
        </Button>
        <Saved>{state.done && m.password_changed()}</Saved>
      </div>
    </Form>
  )
}
