import { useEffect, useState } from 'react'
import { useLocation } from 'react-router'

const pageModules = import.meta.glob('../pages/**/*.tsx')

export function NavProgress() {
  const location = useLocation()
  const [pending, setPending] = useState(false)

  useEffect(() => {
    const preload = () => Object.values(pageModules).forEach((load) => void load().catch(() => undefined))
    const id = window.setTimeout(preload, 1500)
    return () => window.clearTimeout(id)
  }, [])

  useEffect(() => {
    const start = (event: MouseEvent) => {
      if (event.defaultPrevented || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey) return
      const link = (event.target as Element).closest('a[href]')
      if (!link || link.getAttribute('target') === '_blank') return
      const url = new URL(link.getAttribute('href') ?? '', window.location.href)
      if (url.origin === window.location.origin && url.pathname + url.search !== window.location.pathname + window.location.search) setPending(true)
    }
    document.addEventListener('click', start)
    return () => document.removeEventListener('click', start)
  }, [])

  useEffect(() => {
    setPending(false)
  }, [location.pathname, location.search])

  useEffect(() => {
    if (!pending) return
    const id = window.setTimeout(() => setPending(false), 10000)
    return () => window.clearTimeout(id)
  }, [pending])

  if (!pending) return null
  return (
    <div role="progressbar" aria-busy="true" className="pointer-events-none fixed inset-x-0 top-0 z-[100] h-0.5 overflow-hidden bg-primary/15">
      <div className="h-full w-1/3 animate-nav-progress rounded-full bg-primary" />
    </div>
  )
}
