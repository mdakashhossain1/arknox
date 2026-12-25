import { AlertCircleIcon, Mail01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useEffect, useRef } from 'react'
import { Link } from 'react-router'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { isolate } from '../format'
import { m } from '../paraglide/messages'
import { usePageTitle } from '../usePageTitle'
import { primaryButton } from './parts'

const VERIFICATION_HOURS = 48

type CheckEmailProps = { email: string; onChange: () => void }

export function CheckEmail({ email, onChange }: CheckEmailProps) {
  const heading = useRef<HTMLHeadingElement>(null)
  usePageTitle(m.check_email_title())
  useEffect(() => heading.current?.focus(), [])

  const steps = [m.check_email_step_open(), m.check_email_step_confirm({ hours: VERIFICATION_HOURS }), m.check_email_step_sign_in()]

  return (
    <div className="flex flex-col items-center gap-6 text-center">
      <span className="relative grid size-20 place-items-center rounded-full bg-accent text-primary ring-8 ring-accent/40">
        <HugeiconsIcon icon={Mail01Icon} className="size-9" aria-hidden="true" />
      </span>
      <Alert variant="warning" className="text-start">
        <HugeiconsIcon icon={AlertCircleIcon} aria-hidden="true" />
        <AlertDescription>{m.check_email_warning()}</AlertDescription>
      </Alert>
      <div className="flex flex-col items-center gap-3">
        <h1 ref={heading} tabIndex={-1} className="text-[1.75rem] leading-tight font-bold tracking-tight outline-none">
          {m.check_email_title()}
        </h1>
        <p className="text-muted-foreground">{m.check_email_sent()}</p>
        <Badge variant="outline" size="lg" className="max-w-full font-semibold">
          <span className="truncate" dir="auto">
            {isolate(email)}
          </span>
        </Badge>
      </div>
      <Card className="w-full p-5 text-start">
        <ol className="flex flex-col gap-4">
          {steps.map((step, index) => (
            <li key={step} className="flex items-center gap-3">
              <span className="grid size-7 shrink-0 place-items-center rounded-full bg-accent text-sm font-bold text-primary">
                {index + 1}
              </span>
              <span>{step}</span>
            </li>
          ))}
        </ol>
      </Card>
      <div className="flex w-full flex-col gap-3">
        <Button className={primaryButton} render={<Link to="/login" />}>
          {m.auth_login()}
        </Button>
        <Button variant="ghost" className="w-full" onClick={onChange}>
          {m.check_email_change()}
        </Button>
      </div>
      <p className="text-sm text-muted-foreground">{m.check_email_spam()}</p>
    </div>
  )
}
