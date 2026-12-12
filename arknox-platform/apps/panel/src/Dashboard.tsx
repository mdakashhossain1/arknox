import { useEffect, useState } from 'react'
import { ApiKeys } from './ApiKeys'
import { api, type Organization, type User } from './api'

export function Dashboard({ user, onSignedOut }: { user: User; onSignedOut: () => void }) {
  const [organizations, setOrganizations] = useState<Organization[]>([])

  useEffect(() => void api<Organization[]>('/organizations').then(setOrganizations), [])

  async function signOut(path: '/auth/logout' | '/auth/logout-all') {
    await api(path, 'POST')
    onSignedOut()
  }

  return (
    <main>
      <header className="card">
        <div>
          <h1>Arknox</h1>
          <p>
            {user.name} · {user.email}
          </p>
        </div>
        <div className="row">
          <button type="button" onClick={() => signOut('/auth/logout')}>
            Sign out
          </button>
          <button type="button" className="link" onClick={() => signOut('/auth/logout-all')}>
            Sign out everywhere
          </button>
        </div>
      </header>
      {organizations
        .filter((organization) => organization.role !== 'member')
        .map((organization) => (
          <ApiKeys key={organization.pid} organization={organization} />
        ))}
    </main>
  )
}
