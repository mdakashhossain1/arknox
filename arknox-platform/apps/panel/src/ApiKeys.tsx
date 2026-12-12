import { useCallback, useEffect, useState } from 'react'
import { api, type ApiKey, type IssuedKey, type Organization } from './api'
import { useSubmit } from './useSubmit'

export function ApiKeys({ organization }: { organization: Organization }) {
  const path = `/organizations/${organization.pid}/api-keys`
  const [keys, setKeys] = useState<ApiKey[]>([])
  const [issued, setIssued] = useState('')

  const load = useCallback(() => api<ApiKey[]>(path).then(setKeys), [path])
  useEffect(() => void load(), [load])

  const { busy, error, onSubmit } = useSubmit(async (fields) => {
    const result = await api<IssuedKey>(path, 'POST', fields)
    setIssued(result.key)
    await load()
  })

  async function revoke(key: ApiKey) {
    if (!window.confirm(`Revoke "${key.name}"? Anything using it stops working.`)) return
    await api(`${path}/${key.pid}`, 'DELETE')
    await load()
  }

  return (
    <section className="card">
      <h2>API keys — {organization.name}</h2>
      <form className="row" onSubmit={onSubmit}>
        <input name="name" placeholder="Key name" required minLength={2} maxLength={100} />
        <button disabled={busy}>Create key</button>
      </form>
      {error && <p className="error">{error}</p>}
      {issued && (
        <p className="notice">
          Copy this key now, it is not shown again: <code>{issued}</code>
        </p>
      )}
      <table>
        <thead>
          <tr>
            <th>Name</th>
            <th>Key</th>
            <th>Last used</th>
            <th />
          </tr>
        </thead>
        <tbody>
          {keys.map((key) => (
            <tr key={key.pid}>
              <td>{key.name}</td>
              <td>
                <code>{key.prefix}…</code>
              </td>
              <td>{key.last_used_at ? new Date(key.last_used_at).toLocaleString() : 'Never'}</td>
              <td>
                <button type="button" className="link danger" onClick={() => revoke(key)}>
                  Revoke
                </button>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  )
}
