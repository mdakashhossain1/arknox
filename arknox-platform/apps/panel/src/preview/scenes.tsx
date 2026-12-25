import { Logo } from '@/components/Logo'
import {
  Add01Icon,
  BubbleChatIcon,
  Clock01Icon,
  Copy01Icon,
  GitBranchIcon,
  Mail01Icon,
  SentIcon,
  SmartPhone01Icon,
  Tick02Icon,
  TickDouble02Icon,
  UserAdd01Icon,
  UserIcon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon, type IconSvgElement } from '@hugeicons/react'
import type { ReactNode } from 'react'
import { Badge, type BadgeProps } from '@/components/ui/badge'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'

const sampleTime = (day: number, hour: number, options: Intl.DateTimeFormatOptions) =>
  new Intl.DateTimeFormat(getLocale(), options).format(new Date(2026, 0, day, hour, 24))

const sampleDate = (day: number) => sampleTime(day, 9, { day: 'numeric', month: 'short' })

const delay = (seconds: number) => ({ animationDelay: `${seconds}s` })

function In({ at = 0, className = '', children }: { at?: number; className?: string; children: ReactNode }) {
  return (
    <div className={`animate-enter ${className}`} style={delay(at)}>
      {children}
    </div>
  )
}

function Panel({ at, className = '', children }: { at?: number; className?: string; children: ReactNode }) {
  return (
    <In at={at} className={`rounded-xl border bg-window shadow-xs/5 ${className}`}>
      {children}
    </In>
  )
}

function Status({ variant, children }: { variant: BadgeProps['variant']; children: ReactNode }) {
  return (
    <Badge variant={variant} className="shrink-0 rounded-full">
      {children}
    </Badge>
  )
}

function Chip({ icon, children }: { icon?: IconSvgElement; children: ReactNode }) {
  return (
    <span className="inline-flex shrink-0 items-center gap-1.5 rounded-lg bg-primary px-2.5 py-1.5 font-semibold text-primary-foreground">
      {icon && <HugeiconsIcon icon={icon} className="size-3.5" />}
      {children}
    </span>
  )
}

function KeyTable({ at = 0 }: { at?: number }) {
  const rows = [
    { name: m.key_sample_web(), key: 'ak_7f2c', used: sampleDate(12) },
    { name: m.key_sample_mobile(), key: 'ak_91be', used: sampleDate(9) },
    { name: m.key_sample_server(), key: 'ak_3kd9', used: m.keys_never() },
    { name: m.key_sample_staging(), key: 'ak_5qa8', used: sampleDate(7) },
    { name: m.key_sample_billing(), key: 'ak_c20d', used: sampleDate(3) },
  ]
  const columns = 'grid grid-cols-[1.2fr_1fr_0.8fr] gap-2 px-3.5 py-2.5'

  return (
    <Panel at={at} className="overflow-hidden">
      <div className={`${columns} border-b bg-stage/60 font-semibold text-muted-foreground`}>
        <span>{m.keys_column_name()}</span>
        <span>{m.keys_column_key()}</span>
        <span>{m.keys_column_last_used()}</span>
      </div>
      {rows.map((row, index) => (
        <In key={row.key} at={at + 0.15 * (index + 1)} className={`${columns} items-center border-b last:border-b-0`}>
          <span className="truncate font-semibold">{row.name}</span>
          <span className="truncate font-mono text-muted-foreground">
            <bdi dir="ltr">{row.key}••••</bdi>
          </span>
          <span className="truncate text-muted-foreground">{row.used}</span>
        </In>
      ))}
    </Panel>
  )
}

export function KeysScene() {
  return (
    <>
      <In className="flex items-center justify-between gap-2">
        <span className="h-7.5 w-2/5 rounded-lg border bg-window" />
        <Chip icon={Add01Icon}>{m.keys_create()}</Chip>
      </In>
      <Panel at={0.5} className="flex flex-col gap-2 border-primary/40 bg-accent p-3.5">
        <p className="font-semibold">{m.keys_copy_now()}</p>
        <div className="flex items-center gap-2 rounded-lg border bg-window py-1.5 ps-3 pe-1.5">
          <span className="min-w-0 flex-1 truncate font-mono">
            <bdi dir="ltr">ak_3kd9••••••••••••••••</bdi>
          </span>
          <span className="relative grid size-7 place-items-center rounded-md border">
            <HugeiconsIcon icon={Copy01Icon} className="size-3.5" />
            <span
              className="absolute inset-0 grid animate-pop place-items-center rounded-md bg-success text-white"
              style={delay(2)}
            >
              <HugeiconsIcon icon={Tick02Icon} className="size-4" />
            </span>
          </span>
        </div>
      </Panel>
      <KeyTable at={0.2} />
    </>
  )
}

export function EmailScene() {
  const mails = [
    { subject: m.mail_welcome(), to: 'asha@example.com', status: m.status_opened(), variant: 'info' },
    { subject: m.mail_receipt(), to: 'sam@example.com', status: m.status_delivered(), variant: 'success' },
    { subject: m.mail_reset(), to: 'lina@example.com', status: m.status_sent(), variant: 'secondary' },
    { subject: m.mail_summary(), to: 'noor@example.com', status: m.status_queued(), variant: 'warning' },
  ] as const

  const journey = [m.status_queued(), m.status_sent(), m.status_delivered(), m.status_opened()]

  return (
    <div className="grid gap-3 @md:grid-cols-[1.25fr_1fr]">
      <Panel className="overflow-hidden">
        {mails.map((mail, index) => (
          <In
            key={mail.to}
            at={0.12 * index}
            className={`flex items-center gap-2.5 border-b px-3 py-2.5 last:border-b-0 ${index === 0 ? 'bg-accent' : ''}`}
          >
            <span className="grid size-7 shrink-0 place-items-center rounded-lg border bg-window text-primary">
              <HugeiconsIcon icon={Mail01Icon} className="size-3.5" />
            </span>
            <span className="flex min-w-0 flex-1 flex-col">
              <span className="truncate font-semibold">{mail.subject}</span>
              <span className="truncate text-muted-foreground">
                <bdi dir="ltr">{mail.to}</bdi>
              </span>
            </span>
            <Status variant={mail.variant}>{mail.status}</Status>
          </In>
        ))}
      </Panel>
      <Panel at={0.45} className="hidden flex-col gap-2.5 p-3.5 @md:flex">
        <p className="text-sm font-bold">{m.mail_welcome()}</p>
        <div className="flex flex-col gap-2.5 rounded-lg bg-stage p-3">
          <Logo plain className="size-6" />
          {['w-11/12', 'w-full', 'w-3/5'].map((width, index) => (
            <span
              key={width}
              className={`h-1.5 animate-enter rounded-full bg-border ${width}`}
              style={delay(0.7 + 0.12 * index)}
            />
          ))}
          <span className="h-6 w-20 animate-pop rounded-md bg-primary" style={delay(1.2)} />
        </div>
      </Panel>
      <Panel at={0.6} className="grid grid-cols-4 px-2 py-3.5 @md:col-span-2">
        {journey.map((label, index) => (
          <div key={label} className="relative flex flex-col items-center gap-1.5 text-center">
            {index > 0 && (
              <span className="absolute end-[calc(50%+0.875rem)] top-2.5 h-0.5 w-[calc(100%-1.75rem)] bg-border">
                <span className="block h-full animate-grow bg-success" style={delay(0.7 + 0.45 * index)} />
              </span>
            )}
            <span className="grid size-5.5 place-items-center rounded-full border-2">
              <span
                className="grid size-5.5 animate-pop place-items-center rounded-full bg-success text-white"
                style={delay(1 + 0.45 * index)}
              >
                <HugeiconsIcon icon={Tick02Icon} className="size-3.5" />
              </span>
            </span>
            <span className="w-full truncate font-semibold">{label}</span>
          </div>
        ))}
      </Panel>
    </div>
  )
}

function Bubble({ at, mine, children }: { at: number; mine?: boolean; children: ReactNode }) {
  return (
    <In
      at={at}
      className={`max-w-[80%] rounded-2xl border px-3 py-2 ${
        mine ? 'self-end rounded-ee-sm border-success/20 bg-success/10' : 'self-start rounded-es-sm bg-window'
      }`}
    >
      {children}
    </In>
  )
}

export function WhatsAppScene() {
  return (
    <Panel className="flex flex-col overflow-hidden">
      <div className="flex items-center gap-2.5 border-b px-3.5 py-2.5">
        <span className="grid size-8 place-items-center rounded-full bg-accent text-primary">
          <HugeiconsIcon icon={UserIcon} className="size-4" />
        </span>
        <p className="text-sm font-bold">{m.chat_contact()}</p>
      </div>
      <div className="flex min-h-80 flex-col justify-end gap-2.5 bg-stage p-3.5">
        <Bubble at={0.2} mine>
          <p>{m.chat_order()}</p>
          <span className="mt-2 flex flex-wrap gap-1.5">
            {[m.chat_yes(), m.chat_later()].map((reply) => (
              <span key={reply} className="rounded-full border bg-window px-2.5 py-1 font-semibold text-primary">
                {reply}
              </span>
            ))}
          </span>
        </Bubble>
        <Bubble at={1.1}>{m.chat_yes()}</Bubble>
        <div className="grid">
          <div className="col-start-1 row-start-1 animate-enter justify-self-end" style={delay(1.6)}>
            <span className="flex animate-[vanish_0s_2.8s_forwards] gap-1 rounded-2xl rounded-ee-sm border bg-window px-3 py-2.5">
              {[0, 0.15, 0.3].map((offset) => (
                <span key={offset} className="loop size-1.5 animate-typing rounded-full bg-muted-foreground" style={delay(offset)} />
              ))}
            </span>
          </div>
          <div className="col-start-1 row-start-1 flex justify-end">
            <Bubble at={2.8} mine>
              {m.chat_thanks()}
              <HugeiconsIcon icon={TickDouble02Icon} className="ms-1 inline size-3.5 text-info" />
            </Bubble>
          </div>
        </div>
      </div>
      <div className="flex items-center gap-2 border-t p-2.5">
        <span className="min-w-0 flex-1 truncate rounded-full border px-3 py-1.5 text-muted-foreground">
          {m.chat_compose()}
        </span>
        <span className="grid size-8 place-items-center rounded-full bg-primary text-primary-foreground">
          <HugeiconsIcon icon={SentIcon} className="size-4 rtl:-scale-x-100" />
        </span>
      </div>
    </Panel>
  )
}

export function SmsScene() {
  const log = [
    { number: '••••••4821', hour: 14, status: m.status_verified(), variant: 'success' },
    { number: '••••••0367', hour: 13, status: m.status_delivered(), variant: 'info' },
    { number: '••••••9152', hour: 11, status: m.status_expired(), variant: 'secondary' },
    { number: '••••••2204', hour: 10, status: m.status_verified(), variant: 'success' },
  ] as const

  return (
    <>
      <Panel className="flex flex-col items-center gap-3 p-4">
        <span className="grid size-10 place-items-center rounded-xl bg-accent text-primary">
          <HugeiconsIcon icon={SmartPhone01Icon} className="size-5" />
        </span>
        <p className="text-sm font-bold">{m.otp_code()}</p>
        <div className="flex gap-1.5" dir="ltr">
          {[...'482913'].map((digit, index) => (
            <span key={index} className="grid h-10 w-8 place-items-center rounded-lg border-2 text-lg font-bold">
              <span className="animate-pop" style={delay(0.5 + 0.22 * index)}>
                {digit}
              </span>
            </span>
          ))}
        </div>
        <span className="animate-pop" style={delay(2)}>
          <Status variant="success">{m.status_verified()}</Status>
        </span>
      </Panel>
      <Panel at={0.3} className="overflow-hidden">
        <p className="border-b px-3.5 py-2.5 text-sm font-bold">{m.otp_log()}</p>
        {log.map((entry, index) => (
          <In
            key={entry.number}
            at={0.5 + 0.15 * index}
            className="flex items-center gap-3 border-b px-3.5 py-2 last:border-b-0"
          >
            <span className="min-w-0 flex-1 truncate font-mono">
              <bdi dir="ltr">{entry.number}</bdi>
            </span>
            <span className="text-muted-foreground">
              {sampleTime(12, entry.hour, { hour: 'numeric', minute: '2-digit' })}
            </span>
            <Status variant={entry.variant}>{entry.status}</Status>
          </In>
        ))}
      </Panel>
    </>
  )
}

function Step({ at, icon, children }: { at: number; icon: IconSvgElement; children: ReactNode }) {
  return (
    <Panel at={at} className="flex items-center gap-2.5 py-2 ps-2 pe-4">
      <span className="grid size-7 shrink-0 place-items-center rounded-lg bg-accent text-primary">
        <HugeiconsIcon icon={icon} className="size-4" />
      </span>
      <span className="font-semibold">{children}</span>
    </Panel>
  )
}

function Line({ at }: { at: number }) {
  return (
    <span className="relative h-5 w-0.5 animate-enter bg-border" style={delay(at)}>
      <span className="loop absolute -start-0.5 size-1.5 animate-travel rounded-full bg-primary" style={delay(at)} />
    </span>
  )
}

export function AutomationScene() {
  return (
    <div className="flex flex-col items-center rounded-xl border bg-[radial-gradient(var(--border)_1px,transparent_1px)] bg-size-[14px_14px] p-4">
      <Step at={0} icon={UserAdd01Icon}>
        {m.flow_signup()}
      </Step>
      <Line at={0.2} />
      <Step at={0.35} icon={Mail01Icon}>
        {m.mail_welcome()}
      </Step>
      <Line at={0.55} />
      <Step at={0.7} icon={Clock01Icon}>
        {m.flow_wait()}
      </Step>
      <Line at={0.9} />
      <Step at={1.05} icon={GitBranchIcon}>
        {m.flow_check()}
      </Step>
      <span className="h-3 w-0.5 bg-border" />
      <div className="grid w-full max-w-sm grid-cols-2">
        {[
          { answer: m.flow_yes(), icon: BubbleChatIcon, label: m.flow_whatsapp(), corner: 'ms-[50%] border-s-2 rounded-ss-lg' },
          { answer: m.flow_no(), icon: SmartPhone01Icon, label: m.flow_sms(), corner: 'me-[50%] border-e-2 rounded-se-lg' },
        ].map((branch, index) => (
          <div key={branch.answer} className="flex flex-col items-center">
            <span className={`h-4 self-stretch border-t-2 ${branch.corner}`} />
            <In at={1.25 + 0.15 * index} className="my-1">
              <Status variant="outline">{branch.answer}</Status>
            </In>
            <Step at={1.45 + 0.15 * index} icon={branch.icon}>
              {branch.label}
            </Step>
          </div>
        ))}
      </div>
    </div>
  )
}
