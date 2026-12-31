import { createContext, useContext } from 'react'

/** What `GET /platform` answers before anyone signs in; all of it is public. */
export type PlatformStatus = {
  maintenance: { on: false } | { on: true; title: string; message: string }
  links: { platform: string; url: string }[]
  /** Present while sign-in, sign-up and password reset ask for a Turnstile check. */
  bot_check: { site_key: string } | null
  /** Which providers clients may sign in with: each is true while it is on and set up. */
  google?: boolean
  github?: boolean
  claude?: boolean
  chatgpt?: boolean
  /** Present while Google sign-in is on: the public client id One Tap starts with. */
  google_one_tap?: { client_id: string } | null
  /** True while an SMS provider can check phone numbers. */
  phone_verification?: boolean
  /** The month a financial year starts in, 1 to 12; "This year" and "Last year" follow it. */
  fiscal_year_start_month?: number
  /** The company's billing time zone, whose midnight ends a day on every range. */
  time_zone?: string
}

export const PlatformContext = createContext<PlatformStatus | null>(null)

/** `null` when the status could not be read: the panel then works as if every switch is off. */
export const usePlatform = () => useContext(PlatformContext)

/** The event `api` sends when the server answers that maintenance has started. */
export const maintenanceEvent = 'arknox:maintenance'
