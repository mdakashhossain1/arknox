import { m } from '../paraglide/messages'
import { providerNames, type ProviderId } from './providers'

const problems: Record<string, (inputs: { provider: string }) => string> = {
  unavailable: m.oauth_error_unavailable,
  cancelled: m.oauth_error_cancelled,
  unverified_email: m.oauth_error_unverified,
  account_unverified: m.oauth_error_account_unverified,
  failed: m.oauth_error_failed,
}

/** A problem code from a provider sign-in, said in words; an unknown code is the general problem. */
export function problemText(id: ProviderId, code: string) {
  const provider = providerNames[id]
  // Own keys only, so a made-up code cannot reach the object's prototype.
  return (Object.hasOwn(problems, code) ? problems[code] : m.oauth_error_failed)({ provider })
}
