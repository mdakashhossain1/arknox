import { useState } from 'react'
import { api } from './api'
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
      <h1>Choose a new password</h1>
      {done ? (
        <p className="notice">
          If the link was still valid, your password is changed. <a href="/">Sign in</a>
        </p>
      ) : (
        <form onSubmit={onSubmit}>
          <label>
            New password
            <input
              name="password"
              type="password"
              required
              minLength={10}
              maxLength={128}
              autoComplete="new-password"
            />
          </label>
          {error && <p className="error">{error}</p>}
          <button disabled={busy}>Save password</button>
        </form>
      )}
    </main>
  )
}
