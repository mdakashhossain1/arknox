import { useEffect, useRef } from 'react'
import { getLocale } from '../paraglide/runtime'
import { usePlatform } from './status'

type Turnstile = {
  render: (element: HTMLElement, options: Record<string, unknown>) => string
  remove: (id: string) => void
}

declare global {
  interface Window {
    turnstile?: Turnstile
  }
}

/** Cloudflare's script, loaded once and only when a form needs the check. */
const SCRIPT = 'https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit'
let loading: Promise<Turnstile> | undefined

function loadTurnstile() {
  if (window.turnstile) return Promise.resolve(window.turnstile)
  loading ??= new Promise<Turnstile>((resolve, reject) => {
    const script = document.createElement('script')
    script.src = SCRIPT
    script.async = true
    script.onload = () => (window.turnstile ? resolve(window.turnstile) : reject(new Error('turnstile')))
    script.onerror = () => {
      loading = undefined
      reject(new Error('turnstile'))
    }
    document.head.append(script)
  })
  return loading
}

/** The form field Turnstile fills; it travels to the API as a header, never in the body. */
export const BOT_CHECK_FIELD = 'cf-turnstile-response'

/**
 * Splits the check's token off a form's fields. Answers the remaining fields and the header to
 * send with them.
 */
export function withBotCheck(fields: Record<string, string>): [Record<string, string>, Record<string, string> | undefined] {
  const { [BOT_CHECK_FIELD]: token, ...rest } = fields
  return [rest, token ? { [BOT_CHECK_FIELD]: token } : undefined]
}

/**
 * The Turnstile check, shown inside a form while the platform requires it. A token works once,
 * so give a new `round` after each sending to get a fresh check.
 */
export function BotCheck({ round = 0 }: { round?: number }) {
  const status = usePlatform()
  const siteKey = status?.bot_check?.site_key
  const box = useRef<HTMLDivElement>(null)

  useEffect(() => {
    if (!siteKey) return
    let gone = false
    let id: string | undefined
    loadTurnstile().then(
      (turnstile) => {
        if (gone || !box.current) return
        id = turnstile.render(box.current, {
          sitekey: siteKey,
          language: getLocale(),
          theme: 'auto',
          size: 'flexible',
          'response-field-name': BOT_CHECK_FIELD,
        })
      },
      () => {},
    )
    return () => {
      gone = true
      if (id) window.turnstile?.remove(id)
    }
  }, [siteKey, round])

  if (!siteKey) return null
  return <div ref={box} className="min-h-16.5" data-testid="bot-check" />
}
