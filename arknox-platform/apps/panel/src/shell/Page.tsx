import { AlertCircleIcon, Compass01Icon, RefreshIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon, type IconSvgElement } from '@hugeicons/react'
import { useContext, type ReactNode } from 'react'
import { Link } from 'react-router'
import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from '@/components/ui/breadcrumb'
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
    <div className="mx-auto flex w-full max-w-7xl flex-col gap-6">
      <Breadcrumb className="-mb-2">
        <BreadcrumbList>
          <BreadcrumbItem>
            <BreadcrumbLink render={<Link to={back?.to ?? (current ? `/o/${current.pid}` : '/')} />}>
              {back?.label ?? current?.name ?? m.menu_home()}
            </BreadcrumbLink>
          </BreadcrumbItem>
          <BreadcrumbSeparator />
          <BreadcrumbItem>
            <BreadcrumbPage>{title}</BreadcrumbPage>
          </BreadcrumbItem>
        </BreadcrumbList>
      </Breadcrumb>
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div className="flex min-w-0 flex-col gap-1">
          <h1 className="text-2xl leading-tight font-bold tracking-tight wrap-anywhere sm:text-[1.75rem]">{title}</h1>
          {description && <p className="text-sm wrap-anywhere text-muted-foreground sm:text-[0.9375rem]">{description}</p>}
        </div>
        {action && <div className="flex flex-wrap items-center gap-2">{action}</div>}
      </div>
      {children}
    </div>
  )
}

/** Unified flat bordered coss ui card surface matching apps/admin. */
export const surface = 'rounded-xl border bg-card text-card-foreground'

export function Section({ title, description, children }: { title: ReactNode; description?: string; children: ReactNode }) {
  return (
    <section className={`${surface} flex flex-col gap-5 p-5 sm:p-6`}>
      <div className="flex flex-col gap-1">
        <h2 className="flex flex-wrap items-center gap-2.5 text-base font-semibold sm:text-lg">{title}</h2>
        {description && <p className="text-sm text-muted-foreground">{description}</p>}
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
