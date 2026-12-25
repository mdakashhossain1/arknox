import { Logo } from '@/components/Logo'
import { ArrowDown01Icon, PauseIcon, PlayIcon, Tick02Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useEffect, useLayoutEffect, useRef, useState, type FocusEvent } from 'react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { formatMoney, formatNumber, initial } from '../format'
import { m } from '../paraglide/messages'
import { productGroups, type Product, type ProductId } from '../products'
import { useMediaQuery } from '../useMediaQuery'
import { AutomationScene, EmailScene, KeysScene, SmsScene, WhatsAppScene } from './scenes'
import { timing } from './timing'

const features = [
  { id: 'home', toast: m.toast_checklist },
  { id: 'keys', toast: m.toast_key, Scene: KeysScene },
  { id: 'email', toast: m.toast_mail, Scene: EmailScene, soon: true },
  { id: 'whatsapp', toast: m.toast_chat, Scene: WhatsAppScene, soon: true },
  { id: 'sms', toast: m.toast_otp, Scene: SmsScene, soon: true },
  { id: 'automation', toast: m.toast_flow, Scene: AutomationScene, soon: true },
] as const

/** What the products already in use show on their sample tile; the others are coming soon. */
const live: Partial<Record<ProductId, () => string>> = {
  keys: () => m.keys_active({ count: formatNumber(5) }),
  projects: () => m.projects_ongoing({ count: formatNumber(2) }),
  services: () => m.services_active({ count: formatNumber(3) }),
  store: () => m.store_products_count({ count: 12 }),
  balance: () => formatMoney(25_000, 'USD'),
}

type Target = 'home' | ProductId

const indexOf = (id: Target) => features.findIndex((feature) => feature.id === id)
const products = productGroups.flatMap((group) => group.products)

export default function ProductPreview() {
  const reduced = useMediaQuery('(prefers-reduced-motion: reduce)')
  const [{ active, target, phase }, setStep] = useState<{ active: number; target: number; phase: keyof typeof timing }>({
    active: 0,
    target: 0,
    phase: 'dwell',
  })
  const [stopped, setStopped] = useState(false)
  const [hovered, setHovered] = useState(false)
  const [focused, setFocused] = useState(false)
  const [point, setPoint] = useState<{ x: number; y: number }>()
  const frame = useRef<HTMLDivElement>(null)
  const items = useRef<Partial<Record<Target, HTMLButtonElement | null>>>({})
  const running = !reduced && !stopped && !hovered && !focused

  useEffect(() => {
    if (!running) return
    const timer = setTimeout(() => {
      setStep((step) => {
        if (step.phase === 'dwell') return { ...step, target: (step.active + 1) % features.length, phase: 'move' }
        if (step.phase === 'move') return { ...step, phase: 'click' }
        return { active: step.target, target: step.target, phase: 'dwell' }
      })
    }, timing[phase])
    return () => clearTimeout(timer)
  }, [running, phase, active])

  // Measured rather than calculated, so the pointer lands correctly in right-to-left too.
  useLayoutEffect(() => {
    const measure = () => {
      const item = items.current[features[target].id]
      if (!item || !frame.current) return
      const outer = frame.current.getBoundingClientRect()
      const inner = item.getBoundingClientRect()
      setPoint({ x: inner.left - outer.left + inner.width * 0.55, y: inner.top - outer.top + inner.height * 0.55 })
    }
    measure()
    const settled = setTimeout(measure, 600)
    if (typeof ResizeObserver === 'undefined' || !frame.current) return () => clearTimeout(settled)
    const observer = new ResizeObserver(measure)
    observer.observe(frame.current)
    return () => {
      clearTimeout(settled)
      observer.disconnect()
    }
  }, [target, active])

  function onFocus(event: FocusEvent) {
    if (event.target.matches(':focus-visible')) setFocused(true)
  }

  function onBlur(event: FocusEvent) {
    if (!event.currentTarget.contains(event.relatedTarget)) setFocused(false)
  }

  const feature = features[active]
  const open = (id: Target) => setStep({ active: indexOf(id), target: indexOf(id), phase: 'dwell' })
  const register = (id: Target) => (node: HTMLButtonElement | null) => {
    items.current[id] = node
  }
  const itemProps = (id: Target) => ({
    ref: register(id),
    type: 'button' as const,
    onClick: () => open(id),
    'aria-current': feature.id === id ? ('true' as const) : undefined,
  })

  const tile = (product: Product) => {
    const index = indexOf(product.id)
    const state = live[product.id]
    const soon = !state
    const className = `flex w-full min-w-0 items-center gap-2 rounded-lg border p-2 text-start ${
      soon ? 'border-dashed border-foreground/22' : 'bg-window shadow-[0_8px_20px_-12px_rgb(0_0_0/0.3)]'
    }`
    const contents = (
      <>
        <HugeiconsIcon
          icon={product.icon}
          className={`size-4 shrink-0 ${soon ? 'text-muted-foreground' : 'text-primary'}`}
          aria-hidden="true"
        />
        <span className="flex min-w-0 flex-col">
          <span className="truncate font-semibold">{product.label()}</span>
          <span className="truncate text-[0.625rem] text-muted-foreground">
            {state ? state() : m.preview_soon()}
          </span>
        </span>
      </>
    )

    if (index < 0) return <div className={className}>{contents}</div>
    return (
      <button
        {...itemProps(product.id)}
        className={`${className} cursor-pointer outline-none transition-colors hover:border-primary/50 focus-visible:ring-2 focus-visible:ring-ring`}
      >
        {contents}
      </button>
    )
  }

  return (
    <div data-preview data-paused={running ? undefined : ''} className="flex min-h-0 flex-1 animate-enter flex-col">
      <div
        ref={frame}
        className="relative flex min-h-0 flex-1 flex-col overflow-hidden rounded-ss-2xl border-s border-t bg-window shadow-[0_1px_2px_rgb(0_0_0/0.04),0_12px_32px_-8px_rgb(0_0_0/0.08),0_40px_80px_-24px_rgb(0_0_0/0.18)]"
      >
        <div className="flex h-11 shrink-0 items-center gap-1.5 border-b px-4">
          <span className="size-2.5 rounded-full bg-border" />
          <span className="size-2.5 rounded-full bg-border" />
          <span className="size-2.5 rounded-full bg-border" />
          <Badge variant="outline" className="ms-auto rounded-full">
            {m.preview_sample()}
          </Badge>
          {!reduced && (
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={stopped ? m.preview_play() : m.preview_pause()}
              onClick={() => setStopped(!stopped)}
            >
              <HugeiconsIcon icon={stopped ? PlayIcon : PauseIcon} aria-hidden="true" />
            </Button>
          )}
        </div>

        <div
          className="flex min-h-0 flex-1 flex-col text-xs"
          data-testid="preview-body"
          onPointerEnter={() => setHovered(true)}
          onPointerLeave={() => setHovered(false)}
          onFocus={onFocus}
          onBlur={onBlur}
        >
          <div className="flex h-12 shrink-0 items-center gap-2.5 border-b px-4">
            <button
              {...itemProps('home')}
              aria-label={m.menu_home()}
              className="flex shrink-0 cursor-pointer items-center gap-1.5 rounded-md text-sm font-bold outline-none focus-visible:ring-2 focus-visible:ring-ring"
              dir="ltr"
            >
              <Logo plain className="size-5" />
              Arknox
            </button>
            <span aria-hidden="true" className="h-4 w-px shrink-0 bg-border" />
            <span aria-hidden="true" className="flex min-w-0 items-center gap-1 font-semibold">
              <span className="truncate">{m.preview_sample_org()}</span>
              <HugeiconsIcon icon={ArrowDown01Icon} className="size-3.5 shrink-0" />
            </span>
            <span
              aria-hidden="true"
              className="ms-auto hidden w-36 shrink-0 rounded-lg border py-1.5 ps-2.5 text-muted-foreground sm:block"
            >
              {m.find()}
            </span>
            <span
              aria-hidden="true"
              className="grid size-6.5 shrink-0 place-items-center rounded-full border border-foreground/70 bg-accent font-bold max-sm:ms-auto"
            >
              {initial(m.preview_sample_name())}
            </span>
          </div>

          <div data-scene={feature.id} className="relative flex min-h-0 flex-1 flex-col bg-stage">
            {feature.id === 'home' ? (
              <div className="mx-auto flex w-full max-w-2xl flex-col gap-3 p-4">
                <div aria-hidden="true" className="flex flex-col gap-3">
                  <p className="text-lg font-bold tracking-tight">
                    {m.greeting_morning({ name: m.preview_sample_name() })}
                  </p>
                  <StartSteps />
                </div>
                <nav aria-label={m.preview_menu()} className="flex animate-enter flex-col gap-2.5" style={{ animationDelay: '0.15s' }}>
                  {productGroups.map((group) => (
                    <div key={group.id}>
                      <p className="mb-1.5 font-semibold text-muted-foreground">{group.label()}</p>
                      <ul className="grid grid-cols-3 gap-2 xl:grid-cols-4">
                        {group.products.map((product) => (
                          <li key={product.id} className="min-w-0">
                            {tile(product)}
                          </li>
                        ))}
                      </ul>
                    </div>
                  ))}
                </nav>
              </div>
            ) : (
              <>
                <nav aria-label={m.preview_menu()} className="flex shrink-0 gap-1 border-b bg-window px-3 py-1.5">
                  {products
                    .filter((product) => indexOf(product.id) >= 0)
                    .map((product) => (
                      <button
                        key={product.id}
                        {...itemProps(product.id)}
                        className="flex min-w-0 cursor-pointer items-center gap-1.5 rounded-md px-2 py-1 font-medium text-muted-foreground outline-none transition-colors hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring aria-current:bg-accent aria-current:font-semibold aria-current:text-foreground"
                      >
                        <HugeiconsIcon icon={product.icon} className="size-3.5 shrink-0" aria-hidden="true" />
                        <span className="truncate">{product.label()}</span>
                      </button>
                    ))}
                </nav>
                <div aria-hidden="true" className="@container min-h-0 flex-1">
                  <div key={active} className="mx-auto flex max-w-2xl flex-col gap-3 p-4">
                    <p className="flex items-center gap-2.5 text-base font-bold">
                      {products.find((product) => product.id === feature.id)?.label()}
                      {'soon' in feature && (
                        <Badge variant="warning" className="rounded-full">
                          {m.preview_soon()}
                        </Badge>
                      )}
                    </p>
                    <feature.Scene />
                  </div>
                </div>
              </>
            )}
            <div
              aria-hidden="true"
              key={`toast-${active}`}
              className="absolute end-4 bottom-4 flex animate-enter items-center gap-2.5 rounded-xl border bg-window py-2.5 ps-3 pe-4 font-semibold shadow-[0_12px_32px_-8px_rgb(0_0_0/0.22)]"
              style={{ animationDelay: '2.4s' }}
            >
              <span className="grid size-6 place-items-center rounded-full bg-success/14 text-success-foreground">
                <HugeiconsIcon icon={Tick02Icon} className="size-4" />
              </span>
              {feature.toast()}
            </div>
          </div>
        </div>

        {!reduced && point && (
          <span
            aria-hidden="true"
            data-testid="preview-pointer"
            className={`pointer-events-none absolute top-0 left-0 z-10 transition-[translate,opacity] duration-[850ms] ease-[cubic-bezier(0.5,0,0.2,1)] ${hovered ? 'opacity-0' : ''}`}
            style={{ translate: `${point.x}px ${point.y}px` }}
          >
            {phase === 'click' && (
              <span className="absolute -top-4 -left-4 size-8 animate-ripple rounded-full bg-primary" />
            )}
            <svg
              viewBox="0 0 24 24"
              className={`relative size-6 drop-shadow-[0_3px_6px_rgb(0_0_0/0.3)] transition-transform ${phase === 'click' ? 'scale-85' : ''}`}
            >
              <path
                d="M4 3.5 19.5 10a1 1 0 0 1-.08 1.87l-5.6 1.95-1.95 5.6a1 1 0 0 1-1.87.08L3.5 4A.4.4 0 0 1 4 3.5Z"
                fill="var(--foreground)"
                stroke="var(--window)"
                strokeWidth="1.6"
                strokeLinejoin="round"
              />
            </svg>
          </span>
        )}
      </div>
    </div>
  )
}

function StartSteps() {
  const marker = 'relative grid size-6 shrink-0 place-items-center rounded-full border-2 font-bold'

  return (
    <div className="flex items-center gap-2 rounded-xl border bg-window p-3 font-semibold">
      <span className={`${marker} border-primary bg-accent text-primary`}>
        <span className="grid animate-pop place-items-center" style={{ animationDelay: '0.9s' }}>
          <HugeiconsIcon icon={Tick02Icon} className="size-3.5" strokeWidth={3} />
        </span>
      </span>
      <span className="truncate">{m.step_email_done()}</span>
      <span className="h-px min-w-3 flex-1 bg-border" />
      <span className={marker}>{formatNumber(2)}</span>
      <span className="shrink-0 rounded-md bg-primary px-2.5 py-1.5 text-primary-foreground">{m.keys_create()}</span>
      <span className="h-px min-w-3 flex-1 bg-border" />
      <span className={`${marker} bg-stage text-muted-foreground`}>{formatNumber(3)}</span>
      <span className="truncate text-muted-foreground">{m.step_use()}</span>
    </div>
  )
}
