import { useEffect, useState } from 'react'
import { Button } from '@/components/ui/button'
import { api, errorText } from '../api'
import { FormError } from '../auth/parts'
import { isProviderId, providerNames, type ProviderId } from '../auth/providers'
import { ProviderLogo } from '../auth/ProviderLogo'
import { formatDateTime } from '../format'
import { m } from '../paraglide/messages'
import { Section } from '../shell/Page'

type Linked = { provider: ProviderId; linked_at: string; can_unlink: boolean }

/** The sign-in accounts connected to this account; nothing is shown while there are none. */
export function LinkedAccounts() {
  const [items, setItems] = useState<Linked[]>([])
  const [busy, setBusy] = useState<ProviderId | null>(null)
  const [error, setError] = useState('')

  useEffect(() => {
    let stale = false
    api<{ identities: (Omit<Linked, 'provider'> & { provider: string })[] }>('/auth/identities').then(
      (answer) =>
        !stale &&
        setItems(
          (answer?.identities ?? []).flatMap((item) =>
            isProviderId(item.provider) ? [{ ...item, provider: item.provider }] : [],
          ),
        ),
      () => undefined,
    )
    return () => {
      stale = true
    }
  }, [])

  async function unlink(provider: ProviderId) {
    setBusy(provider)
    setError('')
    try {
      await api(`/auth/identities/${provider}`, 'DELETE')
      setItems((current) => current.filter((item) => item.provider !== provider))
    } catch (cause) {
      setError(errorText(cause))
    } finally {
      setBusy(null)
    }
  }

  if (items.length === 0) return null
  return (
    <Section title={m.oauth_accounts_title()} description={m.oauth_accounts_text()}>
      <ul className="flex flex-col divide-y rounded-lg border" aria-label={m.oauth_accounts_title()}>
        {items.map((item) => (
          <li key={item.provider} className="flex flex-wrap items-center gap-3 p-3 sm:px-4">
            <ProviderLogo provider={item.provider} className="size-5 shrink-0" />
            <span className="flex min-w-0 flex-1 flex-col">
              <span className="font-semibold">{providerNames[item.provider]}</span>
              <span className="text-sm text-muted-foreground">
                {item.can_unlink ? m.oauth_linked_on({ date: formatDateTime(item.linked_at) }) : m.oauth_unlink_last()}
              </span>
            </span>
            <Button
              variant="outline"
              disabled={!item.can_unlink || busy !== null}
              onClick={() => void unlink(item.provider)}
              aria-label={m.oauth_unlink_named({ provider: providerNames[item.provider] })}
            >
              {busy === item.provider ? m.oauth_unlinking() : m.oauth_unlink()}
            </Button>
          </li>
        ))}
      </ul>
      <FormError error={error} />
    </Section>
  )
}
