import { useState } from 'react'
import { api, type User } from './api'
import { m } from './paraglide/messages'
import { useSubmit } from './useSubmit'

type Mode = 'login' | 'register' | 'forgot'

const titles = {
  login: m.auth_login,
  register: m.auth_register,
  forgot: m.auth_forgot,
}

export function AuthScreen({ onSignedIn }: { onSignedIn: (user: User) => void }) {
  const [mode, setMode] = useState<Mode>('login')
  const [notice, setNotice] = useState('')
  const { busy, error, onSubmit, clearError } = useSubmit(async (fields) => {
    setNotice('')
    if (mode === 'login') {
      onSignedIn(await api<User>('/auth/login', 'POST', fields))
      return
    }
    await api(`/auth/${mode}`, 'POST', fields)
    setNotice(
      mode === 'register'
        ? m.auth_registered()
        : m.auth_reset_sent(),
    )
    setMode('login')
  })

  return (
    <main className="card narrow">
      <h1>{titles[mode]()}</h1>
      {notice && <p className="notice">{notice}</p>}
      <form key={mode} onSubmit={onSubmit}>
        {mode === 'register' && (
          <label>
            {m.field_name()}
            <input name="name" required minLength={2} maxLength={100} autoComplete="name" />
          </label>
        )}
        <label>
          {m.field_email()}
          <input name="email" type="email" dir="ltr" required autoComplete="email" />
        </label>
        {mode !== 'forgot' && (
          <label>
            {m.field_password()}
            <input
              name="password"
              type="password"
              dir="ltr"
              required
              minLength={mode === 'register' ? 10 : undefined}
              maxLength={128}
              autoComplete={mode === 'register' ? 'new-password' : 'current-password'}
            />
          </label>
        )}
        {error && <p className="error">{error}</p>}
        <button type="submit" disabled={busy}>{titles[mode]()}</button>
      </form>
      <p className="links">
        {(['login', 'register', 'forgot'] as const)
          .filter((other) => other !== mode)
          .map((other) => (
            <button key={other} type="button" className="link" onClick={() => {
              clearError()
              setMode(other)
            }}>
              {titles[other]()}
            </button>
          ))}
      </p>
    </main>
  )
}
