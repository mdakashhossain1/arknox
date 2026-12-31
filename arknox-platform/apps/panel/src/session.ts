import { clearRangeMemory } from './range/useRange'

export const lastOrganizationKey = 'arknox.org'
const cartPrefix = 'arknox.cart.'

/** Forgets what the browser remembers for the person who was signed in: the last organization, carts and chosen ranges. */
export function forgetSession() {
  try {
    localStorage.removeItem(lastOrganizationKey)
    for (const key of Object.keys(localStorage)) {
      if (key.startsWith(cartPrefix)) localStorage.removeItem(key)
    }
  } catch {
    // Storage may be blocked; there is nothing remembered then.
  }
  clearRangeMemory()
}
