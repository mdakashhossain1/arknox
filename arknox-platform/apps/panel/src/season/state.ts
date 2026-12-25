import { useSyncExternalStore } from 'react'
import { lookFor, looks, type Look } from './looks'

// The same key as the website, so one choice follows the person.
const KEY = 'arknox-season-motion'
const asks = (query: string) => !!window.matchMedia?.(query).matches
const listeners = new Set<() => void>()
let remembered: string | null = null

const stored = () => {
  try {
    return localStorage.getItem(KEY) ?? remembered
  } catch {
    return remembered
  }
}

function subscribe(listener: () => void) {
  listeners.add(listener)
  addEventListener('storage', listener)
  return () => {
    listeners.delete(listener)
    removeEventListener('storage', listener)
  }
}

/** Whether the person wants the movement: their own choice, else no when the system asks for less motion. */
export const isMoving = () => {
  const choice = stored()
  return choice ? choice === 'on' : !asks('(prefers-reduced-motion: reduce)')
}

export function setMoving(on: boolean) {
  remembered = on ? 'on' : 'off'
  try {
    localStorage.setItem(KEY, remembered)
  } catch {
    // Storage is blocked: the choice lasts for this page only.
  }
  listeners.forEach((listener) => listener())
}

export const useMoving = () => useSyncExternalStore(subscribe, isMoving)

/** The pause and play control's state; nothing on a day without a look. */
export function useSeasonSwitch() {
  const moving = useMoving()
  return todaysLook() ? { moving, toggle: () => setMoving(!moving) } : undefined
}

function choose(): Look | undefined {
  if (asks('(prefers-reduced-data: reduce)')) return undefined
  const asked = new URLSearchParams(location.search).get('look')
  return looks.find((look) => look === asked) ?? lookFor(new Date(), Intl.DateTimeFormat().resolvedOptions().timeZone)
}

let today: { look: Look | undefined } | undefined

/** Decided once, on the first call: a sign-in redirect would otherwise drop `?look=` from the address. */
export function todaysLook() {
  today ??= { look: choose() }
  return today.look
}
