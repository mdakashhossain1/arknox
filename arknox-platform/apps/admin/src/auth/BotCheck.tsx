import { useEffect, useRef } from 'react'
import { getLocale } from '../paraglide/runtime'

type Turnstile = {
  render: (element: HTMLElement, options: Record<string, unknown>) => string
  remove: (id: string) => void
}

declare global {
  interface Window {
    turnstile?: Turnstile
  }
}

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

type Props = { siteKey: string | null; onToken: (token: string) => void; round: number }

/** The invisible Turnstile check of staff sign-in. A token works once, so a new `round` gets a fresh one. */
export function BotCheck({ siteKey, onToken, round }: Props) {
  const box = useRef<HTMLDivElement>(null)
  const report = useRef(onToken)

  useEffect(() => {
    report.current = onToken
  }, [onToken])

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
          appearance: 'interaction-only',
          callback: (token: string) => report.current(token),
          'expired-callback': () => report.current(''),
        })
      },
      () => {},
    )
    return () => {
      gone = true
      report.current('')
      if (id) window.turnstile?.remove(id)
    }
  }, [siteKey, round])

  if (!siteKey) return null
  return <div ref={box} data-testid="bot-check" />
}
