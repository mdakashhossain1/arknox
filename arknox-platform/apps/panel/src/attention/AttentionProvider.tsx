import { useCallback, useEffect, useRef, useState, type ReactNode } from 'react'
import { canManage, usePanel } from '../shell/panel'
import { AttentionContext } from './context'
import { attentionSource, moneyMovedEvent } from './source'
import type { AttentionItem } from './types'

/** Auto-pay runs just after money arrives, so what it paid shows on a second look. */
const SETTLE_MS = 2_000

type Read = { org: string; items: AttentionItem[] }

export function AttentionProvider({ children }: { children: ReactNode }) {
  const { current } = usePanel()
  const org = current && canManage(current) ? current.pid : undefined
  const [read, setRead] = useState<Read>()
  const latest = useRef(0)

  const load = useCallback(() => {
    if (!org) return
    const request = ++latest.current
    attentionSource.items(org).then(
      (items) => request === latest.current && setRead({ org, items }),
      () => request === latest.current && setRead((last) => ({ org, items: last?.org === org ? last.items : [] })),
    )
  }, [org])

  useEffect(() => load(), [load])

  useEffect(() => {
    let later: ReturnType<typeof setTimeout> | undefined
    const onMoney = () => {
      load()
      clearTimeout(later)
      later = setTimeout(load, SETTLE_MS)
    }
    window.addEventListener(moneyMovedEvent, onMoney)
    return () => {
      window.removeEventListener(moneyMovedEvent, onMoney)
      clearTimeout(later)
    }
  }, [load])

  const dismiss = useCallback(
    async (key: string) => {
      if (!org) return
      await attentionSource.dismiss(org, key)
      setRead((last) => last && { org: last.org, items: last.items.filter((item) => item.key !== key) })
    },
    [org],
  )

  const mine = read?.org === org ? read : undefined
  const status = !org || mine ? 'ready' : 'loading'
  return <AttentionContext value={{ status, items: org ? (mine?.items ?? []) : [], dismiss }}>{children}</AttentionContext>
}
