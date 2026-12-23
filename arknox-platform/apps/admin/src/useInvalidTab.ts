import { useEffect, useRef } from 'react'
import { flushSync } from 'react-dom'

const invalid = (panel: Element) =>
  [...panel.querySelectorAll<HTMLInputElement | HTMLTextAreaElement>('input, textarea')].some(
    // Only spaces in a required field is refused too, but by the field's own check, not by the browser.
    (field) => !field.validity.valid || (field.required && !field.value.trim()),
  )

/**
 * For language tabs in a form: a required field in a hidden tab would stop the form with nothing
 * to see. When the form is sent, this opens the first tab with an invalid field, unless the open
 * one has one too. Put the ref on the tabs and `data-tab` on each panel.
 */
export function useInvalidTab<T extends string>(open: T, onOpen: (tab: T) => void) {
  const root = useRef<HTMLDivElement>(null)
  const latest = useRef({ open, onOpen })
  useEffect(() => {
    latest.current = { open, onOpen }
  })

  useEffect(() => {
    const form = root.current?.closest('form')
    if (!form) return
    // Before the form's own check, which moves the focus to the first invalid field it can reach.
    const show = () => {
      const panels = [...(root.current?.querySelectorAll<HTMLElement>('[data-tab]') ?? [])].filter(invalid)
      const first = panels[0]?.dataset.tab as T | undefined
      if (!first || panels.some((panel) => panel.dataset.tab === latest.current.open)) return
      flushSync(() => latest.current.onOpen(first))
    }
    form.addEventListener('submit', show, true)
    return () => form.removeEventListener('submit', show, true)
  }, [])

  return root
}
