import { useEffect, useState } from 'react'

export function useTabInView(tab: string) {
  const [node, setNode] = useState<HTMLElement | null>(null)

  useEffect(() => {
    node?.querySelector('[role=tab][aria-selected=true]')?.scrollIntoView({ block: 'nearest', inline: 'center' })
  }, [node, tab])

  return setNode
}
