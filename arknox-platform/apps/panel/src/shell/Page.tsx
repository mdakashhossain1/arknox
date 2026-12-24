import { AlertCircleIcon, ArrowLeft01Icon, Compass01Icon, RefreshIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon, type IconSvgElement } from '@hugeicons/react'
import { useContext, type ReactNode } from 'react'
import { Link } from 'react-router'
import { Button } from '@/components/ui/button'
import { usePageTitle } from '../usePageTitle'
import { m } from '../paraglide/messages'
import { PanelContext } from './panel'

type PageProps = {
  title: string
  description?: ReactNode
  action?: ReactNode
  back?: { to: string; label: string }
  children: ReactNode
}

export function Page({ title, description, action, back, children }: PageProps) {
  usePageTitle(title)
  const current = useContext(PanelContext)?.current

  return (
    <div className="mx-auto flex w-full max-w-400 flex-col gap-7">
      <Link
        to={back?.to ?? (current ? `/o/${current.pid}` : '/')}
        className="-mb-3 inline-flex min-h-8 items-center gap-1.5 self-start rounded-md text-sm font-semibold text-muted-foreground transition-colors hover:text-foreground"
      >
        <HugeiconsIcon icon={ArrowLeft01Icon} className="size-4.5 rtl:-scale-x-100" aria-hidden="true" />
        {back?.label ?? m.menu_home()}
      </Link>
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div className="flex min-w-0 flex-col gap-1.5">
          <h1 className="text-[1.75rem] leading-tight font-bold tracking-tight wrap-anywhere sm:text-[2.125rem]">{title}</h1>
          {description && <p className="wrap-anywhere text-muted-foreground">{description}</p>}
        </div>
        {action}
      </div>
      {children}
    </div>
  )
}

export const surface = 'rounded-xl border bg-window shadow-[0_1px_2px_rgb(0_0_0/0.04),0_8px_24px_-16px_rgb(0_0_0/0.16)]'

export function Section({ title, description, children }: { title: ReactNode; description?: string; children: ReactNode }) {
  return (
    <section className={`${surface} flex flex-col gap-5 p-5 sm:p-7`}>
      <div className="flex flex-col gap-1">
        <h2 className="flex flex-wrap items-center gap-2.5 text-lg font-bold">{title}</h2>
        {description && <p className="text-muted-foreground">{description}</p>}
      </div>
      {children}
    </section>
  )
}

type MessageProps = { icon: IconSvgElement; title: string; heading?: boolean; children?: ReactNode }

export function Message({ icon, title, heading, children }: MessageProps) {
  const Title = heading ? 'h1' : 'p'

  return (
    <div className="mx-auto flex max-w-sm flex-col items-center gap-4 py-8 text-center">
      <span className="grid size-14 place-items-center rounded-2xl bg-accent text-primary">
        <HugeiconsIcon icon={icon} className="size-7" aria-hidden="true" />
      </span>
      <Title className="text-lg font-bold text-balance">{title}</Title>
      {children}
    </div>
  )
}

export function LoadFailure({ message, onRetry }: { message: string; onRetry: () => void }) {
  return (
    <div role="alert">
      <Message icon={AlertCircleIcon} title={message}>
        <Button variant="outline" onClick={onRetry}>
          <HugeiconsIcon icon={RefreshIcon} aria-hidden="true" />
          {m.retry()}
        </Button>
      </Message>
    </div>
  )
}

export function NotFound() {
  usePageTitle(m.not_found_title())
  const current = useContext(PanelContext)?.current

  return (
    <div className="mx-auto">
      <Message icon={Compass01Icon} title={m.not_found_title()} heading>
        <p className="text-muted-foreground">{m.not_found_text()}</p>
        <Button render={<Link to={current ? `/o/${current.pid}` : '/'} />}>{m.not_found_home()}</Button>
      </Message>
    </div>
  )
}
