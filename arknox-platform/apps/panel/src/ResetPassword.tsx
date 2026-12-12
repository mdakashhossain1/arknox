import { useState } from 'react'
import { api } from './api'
import { m } from './paraglide/messages'
import { useSubmit } from './useSubmit'

export function ResetPassword() {
  const [done, setDone] = useState(false)
  // The token sits after '#', which browsers never send to servers or in Referer headers.
  const token = window.location.hash.slice(1)
  const { busy, error, onSubmit } = useSubmit(async ({ password }) => {
    await api('/auth/reset', 'POST', { token, password })
    setDone(true)
  })

  return (
    <main className="card narrow">
      <h1>{m.reset_heading()}</h1>
      {done ? (
        <p className="notice">
          {m.reset_done()} <a href="/">{m.auth_login()}</a>
        </p>
      ) : (
        <form onSubmit={onSubmit}>
          <label>
            {m.reset_new_password()}
            <input
              name="password"
              type="password"
              dir="ltr"
              required
              minLength={10}
              maxLength={128}
              autoComplete="new-password"
            />
          </label>
          {error && <p className="error">{error}</p>}
          <button type="submit" disabled={busy}>{m.reset_save()}</button>
        </form>
      )}
    </main>
  )
}
