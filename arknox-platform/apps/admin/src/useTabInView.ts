import { useEffect, useState } from 'react'

export function useTabInView(tab: string) {
  const [node, setNode] = useState<HTMLElement | null>(null)

  useEffect(() => {
    if (!node) return
    node.dataset.tabBar = ''
    const update = () => {
      const offset = Math.abs(node.scrollLeft)
      node.toggleAttribute('data-more-start', offset > 1)
      node.toggleAttribute('data-more-end', offset + node.clientWidth < node.scrollWidth - 1)
    }
    update()
    node.addEventListener('scroll', update, { passive: true })
    const observer = typeof ResizeObserver === 'undefined' ? undefined : new ResizeObserver(update)
    observer?.observe(node)
    return () => {
      node.removeEventListener('scroll', update)
      observer?.disconnect()
    }
  }, [node])

  useEffect(() => {
    node?.querySelector('[role=tab][aria-selected=true]')?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
  }, [node, tab])

  return setNode
}
