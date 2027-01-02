import { clearRangeMemory } from './range/useRange'

export const lastOrganizationKey = 'arknox.org'
const cartPrefix = 'arknox.cart.'
export const kycPromptPrefix = 'arknox.kyc_prompt.'

/** Forgets what the browser remembers for the person who was signed in: the last organization, carts, KYC prompt dismissal and chosen ranges. */
export function forgetSession() {
  try {
    localStorage.removeItem(lastOrganizationKey)
    for (const key of Object.keys(localStorage)) {
      if (key.startsWith(cartPrefix)) localStorage.removeItem(key)
    }
    for (const key of Object.keys(sessionStorage)) {
      if (key.startsWith(kycPromptPrefix)) sessionStorage.removeItem(key)
    }
  } catch {
    // Storage may be blocked; there is nothing remembered then.
  }
  clearRangeMemory()
}
