import { useEffect } from 'react'
import { m } from './paraglide/messages'

export function usePageTitle(title: string) {
  useEffect(() => {
    document.title = `${title} · ${m.app_title()}`
  }, [title])
}
