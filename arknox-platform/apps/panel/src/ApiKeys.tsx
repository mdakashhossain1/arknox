import { useCallback, useEffect, useState } from 'react'
import { api, errorText, type ApiKey, type IssuedKey, type Organization } from './api'
import { m } from './paraglide/messages'
import { getLocale } from './paraglide/runtime'
import { useSubmit } from './useSubmit'

const formatDate = (value: string) =>
  new Intl.DateTimeFormat(getLocale(), { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(value))

export function ApiKeys({ organization }: { organization: Organization }) {
  const path = `/organizations/${organization.pid}/api-keys`
  const [keys, setKeys] = useState<ApiKey[]>([])
  const [issued, setIssued] = useState<IssuedKey | null>(null)
  const [failure, setFailure] = useState('')

  const load = useCallback(() => api<ApiKey[]>(path).then(setKeys), [path])
  useEffect(() => void load().catch((cause) => setFailure(errorText(cause))), [load])

  const { busy, error, onSubmit } = useSubmit(async (fields) => {
    const result = await api<IssuedKey>(path, 'POST', fields)
    setIssued(result)
    await load()
  })

  async function revoke(key: ApiKey) {
    if (!window.confirm(m.keys_revoke_confirm({ name: key.name }))) return
    setFailure('')
    try {
      await api(`${path}/${key.pid}`, 'DELETE')
      if (issued?.details.pid === key.pid) setIssued(null)
      await load()
    } catch (cause) {
      setFailure(errorText(cause))
    }
  }

  return (
    <section className="card">
      <h2>{m.keys_heading({ organization: organization.name })}</h2>
      <form className="row" onSubmit={onSubmit}>
        <input name="name" placeholder={m.keys_name_placeholder()} aria-label={m.keys_name_placeholder()} required minLength={2} maxLength={100} />
        <button type="submit" disabled={busy}>{m.keys_create()}</button>
      </form>
      {(error || failure) && <p className="error">{error || failure}</p>}
      {issued && (
        <p className="notice">
          {m.keys_copy_now()} <code dir="ltr">{issued.key}</code>
        </p>
      )}
      <table>
        <thead>
          <tr>
            <th>{m.keys_column_name()}</th>
            <th>{m.keys_column_key()}</th>
            <th>{m.keys_column_last_used()}</th>
            <th />
          </tr>
        </thead>
        <tbody>
          {keys.map((key) => (
            <tr key={key.pid}>
              <td>{key.name}</td>
              <td>
                <code dir="ltr">{key.prefix}…</code>
              </td>
              <td>{key.last_used_at ? formatDate(key.last_used_at) : m.keys_never()}</td>
              <td>
                <button type="button" className="link danger" onClick={() => revoke(key)}>
                  {m.keys_revoke()}
                </button>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  )
}
