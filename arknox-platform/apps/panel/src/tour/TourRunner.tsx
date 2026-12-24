import { Cancel01Icon } from '@hugeicons/core-free-icons'
import { driver, type Driver, type DriveStep, type PopoverDOM } from 'driver.js'
import 'driver.js/dist/driver.css'
import { useEffect, useRef } from 'react'
import { useNavigate } from 'react-router'
import { useAttention } from '../attention/context'
import { formatNumber } from '../format'
import { m } from '../paraglide/messages'
import { getTextDirection } from '../paraglide/runtime'
import { canManage, usePanel } from '../shell/panel'
import { useTour } from './context'
import { planReplay, planTour, type TourPlan } from './plan'
import type { TourState } from './context'
import type { TourStep } from './steps'

const startDelayMs = 300

const isPresent = (step: TourStep) => (document.querySelector(step.target)?.getClientRects().length ?? 0) > 0

function closeIcon() {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  svg.setAttribute('viewBox', '0 0 24 24')
  svg.setAttribute('width', '18')
  svg.setAttribute('height', '18')
  svg.setAttribute('fill', 'none')
  svg.setAttribute('aria-hidden', 'true')
  for (const [tag, attributes] of Cancel01Icon) {
    const part = document.createElementNS('http://www.w3.org/2000/svg', tag)
    for (const [name, value] of Object.entries(attributes)) if (name !== 'key') part.setAttribute(name.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`), String(value))
    svg.append(part)
  }
  return svg
}

function ensureButton(parent: HTMLElement, className: string) {
  let button = parent.querySelector<HTMLButtonElement>(`.${className}`)
  if (!button) {
    button = document.createElement('button')
    button.type = 'button'
    button.className = `driver-popover-footer-btn ${className}`
    parent.prepend(button)
  }
  return button
}

/** Draws the tour on Home with Driver.js; the dim layer, the highlight and the focus trap are its, the words and the keys are ours. */
export function TourRunner() {
  const { current } = usePanel()
  const tour = useTour()
  const { status: attention } = useAttention()
  const navigate = useNavigate()
  const running = useRef<Driver>(undefined)
  const latest = useRef(tour)
  useEffect(() => {
    latest.current = tour
  })
  const manages = !!current && canManage(current)
  const org = current?.pid
  const suspended = !!current?.suspended
  const reading = tour.reading.status
  const asked = tour.replayAsked

  useEffect(() => {
    if (!org || running.current?.isActive()) return
    if (!asked && (reading !== 'ready' || attention !== 'ready' || suspended)) return
    const timer = setTimeout(() => {
      const now = latest.current
      const inputs = { manages, present: isPresent }
      let plan: TourPlan | undefined
      if (now.replayAsked) {
        now.takeReplay()
        plan = planReplay(inputs)
      } else if (now.reading.status === 'ready' && now.claimStart()) {
        plan = planTour(now.reading.progress, inputs)
      }
      if (plan) running.current = begin(plan, now, org, navigate)
    }, startDelayMs)
    return () => clearTimeout(timer)
  }, [org, manages, suspended, reading, attention, asked, navigate])

  useEffect(() => () => running.current?.destroy(), [])

  return null
}

function begin(plan: TourPlan, tour: TourState, org: string, navigate: (to: string) => unknown) {
  const { mode, steps } = plan
  const mini = mode === 'mini'
  const keeps = mode !== 'replay'
  const rtl = getTextDirection() === 'rtl'
  const reduced = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false
  const returnTo = document.activeElement instanceof HTMLElement ? document.activeElement : null
  const unsaved: string[] = []
  let over = false

  const flush = async () => {
    while (unsaved.length) {
      if (!(await tour.save({ stepId: unsaved[0] }))) return
      unsaved.shift()
    }
  }

  const leave = (record: () => void) => {
    if (over) return
    over = true
    tour.takeReplay()
    if (keeps) record()
    guide.destroy()
  }

  const skip = () => leave(() => void tour.save(mini ? { stepId: steps[0].id } : { skip: true }))
  const finish = () => {
    leave(() => {
      if (mini) {
        void tour.save({ stepId: steps[0].id })
        const to = steps[0].to?.(org)
        if (to) void navigate(to)
      } else void tour.save({ markAllSeen: true })
    })
  }
  const next = () => {
    const index = guide.getActiveIndex() ?? 0
    if (guide.isLastStep()) return finish()
    if (keeps) {
      unsaved.push(steps[index].id)
      void flush()
    }
    guide.moveNext()
  }
  const back = () => guide.movePrevious()

  const driveSteps: DriveStep[] = steps.map((step) => ({
    element: step.target,
    popover: {
      title: step.title(),
      description: step.body(),
      side: 'bottom',
      align: step.align === 'end' ? (rtl ? 'start' : 'end') : 'center',
    },
  }))

  const render = (popover: PopoverDOM) => {
    const index = guide.getActiveIndex() ?? 0
    const { wrapper, title, description, progress, footer, closeButton, nextButton, previousButton } = popover
    wrapper.setAttribute('role', 'dialog')
    wrapper.setAttribute('aria-modal', 'true')
    wrapper.setAttribute('aria-labelledby', 'tour-title')
    wrapper.setAttribute('aria-describedby', 'tour-body')
    wrapper.dir = rtl ? 'rtl' : 'ltr'
    title.id = 'tour-title'
    description.id = 'tour-body'
    closeButton.replaceChildren(closeIcon())
    closeButton.setAttribute('aria-label', m.close())
    const last = index === steps.length - 1
    nextButton.textContent = mini ? m.tour_mini_show() : last ? m.tour_done() : m.tour_next()
    previousButton.textContent = m.tour_back()
    progress.textContent = mini ? '' : m.tour_step_of({ current: formatNumber(index + 1), total: formatNumber(steps.length) })
    const leaveButton = ensureButton(footer, 'tour-skip')
    leaveButton.textContent = mini ? m.tour_mini_later() : m.tour_skip()
    leaveButton.onclick = skip
    if (mini) previousButton.hidden = true
  }

  const guide = driver({
    steps: driveSteps,
    animate: !reduced,
    smoothScroll: !reduced,
    overlayColor: '#000',
    overlayOpacity: 0.6,
    stagePadding: 8,
    stageRadius: 12,
    popoverOffset: 14,
    popoverClass: 'tour-popover',
    scrollIntoView: { block: 'center', inline: 'nearest' },
    showProgress: !mini,
    showButtons: mini ? ['next', 'close'] : ['next', 'previous', 'close'],
    nextBtnText: m.tour_next(),
    prevBtnText: m.tour_back(),
    doneBtnText: m.tour_done(),
    closeBtnLabel: m.close(),
    allowClose: true,
    allowKeyboardControl: false,
    overlayClickBehavior: 'none',
    disableActiveInteraction: true,
    skipMissingElement: true,
    focus: 'popover',
    onPopoverRender: render,
    onNextClick: next,
    onDoneClick: finish,
    onPrevClick: back,
    onCloseClick: skip,
    onDestroyed: () => {
      window.removeEventListener('keydown', onKey, true)
      if (returnTo?.isConnected) returnTo.focus()
    },
  })

  function onKey(event: KeyboardEvent) {
    if ((event.ctrlKey || event.metaKey) && event.code === 'KeyK') {
      event.preventDefault()
      event.stopPropagation()
      return
    }
    if (event.key === 'Escape') {
      event.preventDefault()
      event.stopPropagation()
      skip()
    } else if (event.key === 'ArrowRight' || event.key === 'ArrowLeft') {
      const forward = (event.key === 'ArrowRight') !== rtl
      if (forward && !guide.isLastStep()) next()
      else if (!forward && !mini && guide.hasPreviousStep()) back()
    }
  }

  window.addEventListener('keydown', onKey, true)
  guide.drive()
  return guide
}
