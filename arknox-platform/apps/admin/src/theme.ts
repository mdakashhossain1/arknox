import { useSyncExternalStore } from 'react'
import { m } from './paraglide/messages'

export const themes = ['system', 'light', 'dark'] as const
export type Theme = (typeof themes)[number]

const key = 'arknox.theme'
const listeners = new Set<() => void>()
const prefersDark = () => window.matchMedia?.('(prefers-color-scheme: dark)')

const storedTheme = (): Theme => themes.find((theme) => theme === localStorage.getItem(key)) ?? 'system'

function apply() {
  const theme = storedTheme()
  document.documentElement.classList.toggle('dark', theme === 'dark' || (theme === 'system' && !!prefersDark()?.matches))
}

export function setTheme(theme: Theme) {
  localStorage.setItem(key, theme)
  apply()
  listeners.forEach((listener) => listener())
}

export function watchTheme() {
  apply()
  prefersDark()?.addEventListener('change', apply)
}

export function useTheme() {
  return useSyncExternalStore((onChange) => {
    listeners.add(onChange)
    return () => listeners.delete(onChange)
  }, storedTheme)
}

export const themeLabel = { system: m.theme_system, light: m.theme_light, dark: m.theme_dark }
