import { createContext, useContext } from 'react'

/** What `GET /platform` answers before anyone signs in; all of it is public. */
export type PlatformStatus = {
  maintenance: { on: false } | { on: true; title: string; message: string }
  links: { platform: string; url: string }[]
  /** Present while sign-in, sign-up and password reset ask for a Turnstile check. */
  bot_check: { site_key: string } | null
  /** Present while clients may sign in with Google. */
  google?: boolean
  /** True while an SMS provider can check phone numbers. */
  phone_verification?: boolean
}

export const PlatformContext = createContext<PlatformStatus | null>(null)

/** `null` when the status could not be read: the panel then works as if every switch is off. */
export const usePlatform = () => useContext(PlatformContext)

/** The event `api` sends when the server answers that maintenance has started. */
export const maintenanceEvent = 'arknox:maintenance'
