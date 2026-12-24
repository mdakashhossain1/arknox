import { AlertCircleIcon, ArrowLeft01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon, type IconSvgElement } from '@hugeicons/react'
import { useEffect, useRef, type ReactNode } from 'react'
import { Link } from 'react-router'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Button } from '@/components/ui/button'
import { Spinner } from '@/components/ui/spinner'
import { siteLink } from '../links'
import { m } from '../paraglide/messages'
import { usePageTitle } from '../usePageTitle'

type ScreenProps = { title: string; description?: string; children: ReactNode }

export function Screen({ title, description, children }: ScreenProps) {
  usePageTitle(title)

  return (
    <div className="flex flex-col gap-7">
      <div className="flex flex-col gap-2">
        <h1 className="text-[2rem] leading-tight font-bold tracking-tight">{title}</h1>
        {description && <p className="text-muted-foreground">{description}</p>}
      </div>
      {children}
    </div>
  )
}

type StatusProps = { icon: IconSvgElement; title: string; description: string; children: ReactNode }

export function Status({ icon, title, description, children }: StatusProps) {
  const heading = useRef<HTMLHeadingElement>(null)
  usePageTitle(title)
  useEffect(() => heading.current?.focus(), [])

  return (
    <div className="flex flex-col items-center gap-4 text-center">
      <span className="grid size-16 place-items-center rounded-2xl bg-accent text-primary">
        <HugeiconsIcon icon={icon} className="size-8" aria-hidden="true" />
      </span>
      <h1 ref={heading} tabIndex={-1} className="text-[1.75rem] leading-tight font-bold tracking-tight outline-none">
        {title}
      </h1>
      <p className="text-muted-foreground">{description}</p>
      <div className="mt-3">{children}</div>
    </div>
  )
}

const linkClass = 'rounded-sm font-semibold text-primary underline-offset-4 hover:underline'

export function AuthLink({ to, children, reload }: { to: string; children: ReactNode; reload?: boolean }) {
  return (
    <Link to={to} reloadDocument={reload} className={linkClass}>
      {children}
    </Link>
  )
}

export function BackLink() {
  return (
    <Link
      to="/login"
      className="inline-flex items-center gap-1 self-center rounded-sm font-medium text-muted-foreground hover:text-foreground"
    >
      <HugeiconsIcon icon={ArrowLeft01Icon} className="size-4.5 rtl:-scale-x-100" aria-hidden="true" />
      {m.auth_back_to_login()}
    </Link>
  )
}

export function FormError({ error }: { error: string }) {
  return (
    error && (
      <Alert variant="error">
        <HugeiconsIcon icon={AlertCircleIcon} aria-hidden="true" />
        <AlertDescription className="text-destructive-foreground">{error}</AlertDescription>
      </Alert>
    )
  )
}

export const primaryButton = 'h-12 w-full text-base font-semibold sm:h-12 sm:text-base'

export function SubmitButton({ busy, busyLabel, children }: { busy: boolean; busyLabel: string; children: ReactNode }) {
  return (
    <Button type="submit" className={primaryButton} disabled={busy}>
      {busy && <Spinner aria-hidden="true" />}
      {busy ? busyLabel : children}
    </Button>
  )
}

/** What someone agrees to by opening an account. */
export function Agreement() {
  const links = {
    '[terms]': { href: siteLink('terms'), label: m.legal_terms() },
    '[privacy]': { href: siteLink('privacy'), label: m.legal_privacy() },
  }
  const parts = m.auth_agree({ terms: '[terms]', privacy: '[privacy]' }).split(/(\[terms\]|\[privacy\])/)

  return (
    <p className="text-sm text-muted-foreground">
      {parts.map((part) => {
        const link = links[part as keyof typeof links]
        return link ? (
          <a key={part} href={link.href} target="_blank" rel="noopener" className="underline underline-offset-4">
            {link.label}
          </a>
        ) : (
          part
        )
      })}
    </p>
  )
}
