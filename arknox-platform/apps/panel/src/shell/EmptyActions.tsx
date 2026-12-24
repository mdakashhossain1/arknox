import { Link } from 'react-router'
import { Button } from '@/components/ui/button'
import { siteLink } from '../links'
import { m } from '../paraglide/messages'
import { canManage, usePanel } from './panel'

/** The way out of an empty page for an owner or admin: ask us on the website, or look in the store. A member sees only the sentence. */
export function AskActions({ label, store }: { label: string; store?: boolean }) {
  const { current } = usePanel()
  if (!current || !canManage(current)) return null

  return (
    <div className="flex flex-wrap items-center justify-center gap-2">
      <Button render={<a href={siteLink('contact')} target="_blank" rel="noopener" />}>{label}</Button>
      {store && (
        <Button variant="ghost" render={<Link to={`/o/${current.pid}/store`} />}>
          {m.empty_browse_store()}
        </Button>
      )}
    </div>
  )
}
