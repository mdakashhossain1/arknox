import { useEffect } from 'react'
import { m } from './paraglide/messages'

export function usePageTitle(title: string) {
  useEffect(() => {
    document.title = `${title} · ${m.panel_title()}`
  }, [title])
}
