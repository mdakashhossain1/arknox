import { useEffect, useState } from 'react'
import { ApiKeys } from './ApiKeys'
import { api, errorText, type Organization, type User } from './api'
import { m } from './paraglide/messages'

export function Dashboard({ user, onSignedOut }: { user: User; onSignedOut: () => void }) {
  const [organizations, setOrganizations] = useState<Organization[]>([])
  const [failure, setFailure] = useState('')

  useEffect(
    () => void api<Organization[]>('/organizations').then(setOrganizations, (cause) => setFailure(errorText(cause))),
    [],
  )

  async function signOut(path: '/auth/logout' | '/auth/logout-all') {
    try {
      await api(path, 'POST')
      onSignedOut()
    } catch (cause) {
      setFailure(errorText(cause))
    }
  }

  return (
    <main>
      <header className="card">
        <div>
          <h1>Arknox</h1>
          <p>
            <bdi>{user.name}</bdi> · <bdi>{user.email}</bdi>
          </p>
        </div>
        <div className="row">
          <button type="button" onClick={() => signOut('/auth/logout')}>
            {m.sign_out()}
          </button>
          <button type="button" className="link" onClick={() => signOut('/auth/logout-all')}>
            {m.sign_out_everywhere()}
          </button>
        </div>
      </header>
      {failure && <p className="error">{failure}</p>}
      {organizations
        .filter((organization) => organization.role !== 'member')
        .map((organization) => (
          <ApiKeys key={organization.pid} organization={organization} />
        ))}
    </main>
  )
}
