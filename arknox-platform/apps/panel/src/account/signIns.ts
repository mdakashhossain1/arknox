import { useCallback, useEffect, useState } from 'react'
import { api, errorText } from '../api'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'

export type SignIn = { at: string; country: string | null; device: { browser: string; system: string } | null }

export type SignIns = { kind: 'loading' } | { kind: 'failed'; error: string } | { kind: 'ready'; items: SignIn[] }

const browsers: Record<string, string> = {
  edge: 'Edge',
  opera: 'Opera',
  samsung: 'Samsung Internet',
  firefox: 'Firefox',
  chrome: 'Chrome',
  safari: 'Safari',
}

const systems: Record<string, string> = {
  ios: 'iOS',
  android: 'Android',
  windows: 'Windows',
  chromeos: 'ChromeOS',
  macos: 'macOS',
  linux: 'Linux',
}

export const isPhone = (device: SignIn['device']) => device?.system === 'ios' || device?.system === 'android'

/** The device as words; product names stay as they are and an unknown part reads as "Other". */
export function deviceText(device: SignIn['device']) {
  if (!device) return m.signins_device_unknown()
  const browser = browsers[device.browser]
  const system = systems[device.system]
  if (browser && system) return m.signins_device({ browser, system })
  return browser ?? system ?? m.signins_device_other()
}

export const placeText = (country: string | null) =>
  country ? (new Intl.DisplayNames(getLocale(), { type: 'region' }).of(country) ?? country) : m.signins_place_unknown()

/** The person's own recent sign-ins, read once for the Account page. */
export function useSignIns() {
  const [state, setState] = useState<SignIns>({ kind: 'loading' })
  const [attempt, setAttempt] = useState(0)

  useEffect(() => {
    let stale = false
    api<SignIn[]>('/auth/sign-ins').then(
      (items) => !stale && setState({ kind: 'ready', items: items ?? [] }),
      (cause: unknown) => !stale && setState({ kind: 'failed', error: errorText(cause) }),
    )
    return () => {
      stale = true
    }
  }, [attempt])

  const reload = useCallback(() => {
    setState({ kind: 'loading' })
    setAttempt((value) => value + 1)
  }, [])

  return { state, reload }
}
