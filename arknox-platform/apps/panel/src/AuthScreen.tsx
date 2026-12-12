import { useState } from 'react'
import { api, type User } from './api'
import { useSubmit } from './useSubmit'

type Mode = 'login' | 'register' | 'forgot'

const titles: Record<Mode, string> = {
  login: 'Sign in',
  register: 'Create account',
  forgot: 'Reset password',
}

export function AuthScreen({ onSignedIn }: { onSignedIn: (user: User) => void }) {
  const [mode, setMode] = useState<Mode>('login')
  const [notice, setNotice] = useState('')
  const { busy, error, onSubmit } = useSubmit(async (fields) => {
    setNotice('')
    if (mode === 'login') {
      onSignedIn(await api<User>('/auth/login', 'POST', fields))
      return
    }
    await api(`/auth/${mode}`, 'POST', fields)
    setNotice(
      mode === 'register'
        ? 'If that email is new, the account is ready. You can sign in now.'
        : 'If that email has an account, a reset link is on its way.',
    )
    setMode('login')
  })

  return (
    <main className="card narrow">
      <h1>{titles[mode]}</h1>
      {notice && <p className="notice">{notice}</p>}
      <form key={mode} onSubmit={onSubmit}>
        {mode === 'register' && (
          <label>
            Name
            <input name="name" required minLength={2} maxLength={100} autoComplete="name" />
          </label>
        )}
        <label>
          Email
          <input name="email" type="email" required autoComplete="email" />
        </label>
        {mode !== 'forgot' && (
          <label>
            Password
            <input
              name="password"
              type="password"
              required
              minLength={mode === 'register' ? 10 : undefined}
              maxLength={128}
              autoComplete={mode === 'register' ? 'new-password' : 'current-password'}
            />
          </label>
        )}
        {error && <p className="error">{error}</p>}
        <button disabled={busy}>{titles[mode]}</button>
      </form>
      <p className="links">
        {(['login', 'register', 'forgot'] as const)
          .filter((other) => other !== mode)
          .map((other) => (
            <button key={other} type="button" className="link" onClick={() => setMode(other)}>
              {titles[other]}
            </button>
          ))}
      </p>
    </main>
  )
}
