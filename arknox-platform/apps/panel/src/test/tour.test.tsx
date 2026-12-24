import { cleanup, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import App from '../App'
import { m } from '../paraglide/messages'
import { planReplay, planTour } from '../tour/plan'
import type { TourProgress } from '../tour/source'
import { tourSteps, type TourStep } from '../tour/steps'
import { serve } from './billing'

const fresh: TourProgress = { seenVersion: 0, steps: [] }
const finished: TourProgress = { seenVersion: 1, steps: ['balance', 'projects', 'services_store', 'notifications', 'help'] }

type Answers = NonNullable<Parameters<typeof serve>[1]>['answers']

function open(progress: TourProgress | number, role = 'owner', answers: Answers = {}, path = '/o/o1') {
  const reading = typeof progress === 'number' ? { status: progress, body: {} } : { status: 200, body: progress }
  const served = serve(role, {
    answers: {
      'GET /auth/current/tour': reading,
      'PUT /auth/current/tour': { status: 200, body: finished },
      ...answers,
    },
  })
  window.history.pushState(null, '', path)
  const user = userEvent.setup()
  render(<App />)
  return { ...served, user }
}

const saves = (calls: { method: string; path: string; body?: unknown }[]) =>
  calls.filter((call) => call.method === 'PUT' && call.path === '/auth/current/tour').map((call) => call.body)

const tourDialog = () => screen.findByRole('dialog', { name: m.tour_balance_title() }, { timeout: 4000 })

beforeEach(() => {
  localStorage.clear()
  vi.spyOn(Element.prototype, 'getClientRects').mockReturnValue([{}] as unknown as DOMRectList)
  Element.prototype.scrollIntoView = vi.fn()
})
afterEach(() => {
  cleanup()
  document.querySelectorAll('.driver-popover, .driver-overlay, .driver-live-region').forEach((node) => node.remove())
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

test('the tour starts for a person with no record and saves each step as they move on', async () => {
  const { user, calls } = open(fresh)
  const first = await tourDialog()
  expect(within(first).getByText(m.tour_step_of({ current: '1', total: '5' }))).toBeTruthy()
  expect(first.contains(document.activeElement)).toBe(true)

  await user.click(within(first).getByRole('button', { name: m.tour_next() }))
  expect(await screen.findByRole('dialog', { name: m.tour_projects_title() })).toBeTruthy()
  await waitFor(() => expect(saves(calls)).toEqual([{ stepId: 'balance' }]))

  await user.keyboard('{ArrowRight}')
  expect(await screen.findByRole('dialog', { name: m.tour_services_store_title() })).toBeTruthy()
  await user.keyboard('{ArrowLeft}')
  expect(await screen.findByRole('dialog', { name: m.tour_projects_title() })).toBeTruthy()
})

test('finishing the last step marks the whole tour seen', async () => {
  const { user, calls } = open(fresh)
  await tourDialog()
  for (let step = 0; step < 4; step++) await user.keyboard('{ArrowRight}')
  await user.click(await screen.findByRole('button', { name: m.tour_done() }))
  await waitFor(() => expect(saves(calls).at(-1)).toEqual({ markAllSeen: true }))
  expect(screen.queryByRole('dialog')).toBeNull()
})

test('skipping counts as done, and Escape skips too', async () => {
  const { user, calls } = open(fresh)
  await tourDialog()
  await user.click(screen.getByRole('button', { name: m.tour_skip() }))
  await waitFor(() => expect(saves(calls)).toEqual([{ skip: true }]))
  expect(screen.queryByRole('dialog')).toBeNull()

  cleanup()
  const second = open(fresh)
  await tourDialog()
  await second.user.keyboard('{Escape}')
  await waitFor(() => expect(saves(second.calls)).toEqual([{ skip: true }]))
})

test('a person who has seen the tour, or skipped it, is not shown it again', async () => {
  open(finished)
  expect(await screen.findByRole('heading', { name: /Asha$/ })).toBeTruthy()
  await new Promise((done) => setTimeout(done, 700))
  expect(screen.queryByRole('dialog')).toBeNull()

  cleanup()
  open({ seenVersion: 1, steps: [], dismissedAt: '2026-12-01T00:00:00Z' })
  expect(await screen.findByRole('heading', { name: /Asha$/ })).toBeTruthy()
  await new Promise((done) => setTimeout(done, 700))
  expect(screen.queryByRole('dialog')).toBeNull()
})

test('the tour never starts when reading the record failed', async () => {
  const { calls } = open(500)
  expect(await screen.findByRole('heading', { name: /Asha$/ })).toBeTruthy()
  await new Promise((done) => setTimeout(done, 700))
  expect(screen.queryByRole('dialog')).toBeNull()
  expect(saves(calls)).toEqual([])
})

test('a failed save does not stop the tour and is tried again on the next step', async () => {
  let attempts = 0
  const { user, calls } = open(fresh)
  const fetchSoFar = globalThis.fetch
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    if (init?.method === 'PUT' && url.endsWith('/auth/current/tour') && attempts++ === 0) return new Response('{}', { status: 500 })
    return fetchSoFar(url, init)
  })
  await tourDialog()
  await user.click(screen.getByRole('button', { name: m.tour_next() }))
  expect(await screen.findByRole('dialog', { name: m.tour_projects_title() })).toBeTruthy()
  await user.click(screen.getByRole('button', { name: m.tour_next() }))
  expect(await screen.findByRole('dialog', { name: m.tour_services_store_title() })).toBeTruthy()
  await waitFor(() => expect(saves(calls)).toEqual([{ stepId: 'balance' }, { stepId: 'projects' }]))
  expect(attempts).toBe(3)
})

test('a member sees the shorter tour without the money steps', async () => {
  open(fresh, 'member')
  const dialog = await screen.findByRole('dialog', { name: m.tour_notifications_title() }, { timeout: 4000 })
  expect(within(dialog).getByText(m.tour_step_of({ current: '1', total: '2' }))).toBeTruthy()
  expect(screen.queryByText(m.tour_balance_title())).toBeNull()
})

test('Take the tour in the account menu replays it for a person who finished, without changing the record', async () => {
  const { user, calls } = open(finished)
  await user.click(await screen.findByRole('button', { name: m.account_menu({ name: 'Asha Sharma' }) }))
  await user.click(await screen.findByRole('menuitem', { name: m.tour_replay() }))
  const first = await tourDialog()
  await user.click(within(first).getByRole('button', { name: m.tour_next() }))
  await user.click(await screen.findByRole('button', { name: m.tour_skip() }))
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
  expect(saves(calls)).toEqual([])
})

test('a step from a later release is offered once on its own, without a counter', () => {
  const later: TourStep = { ...tourSteps[0], id: 'reports', since: 2 }
  const registry = [...tourSteps, later]
  const inputs = { manages: true, present: () => true, registry }

  expect(planTour(finished, inputs)).toMatchObject({ mode: 'mini', steps: [{ id: 'reports' }] })
  expect(planTour({ ...finished, seenVersion: 2 }, inputs)).toBeUndefined()
  expect(planTour(fresh, inputs)?.steps).toHaveLength(6)
  expect(planReplay(inputs)?.steps).toHaveLength(6)
})

test('a step whose target is missing is left out and the rest are counted again', () => {
  const plan = planTour(fresh, { manages: true, present: (step) => step.id !== 'projects' })
  expect(plan?.steps.map((step) => step.id)).toEqual(['balance', 'services_store', 'notifications', 'help'])
  expect(planTour(fresh, { manages: false, present: () => true })?.steps.map((step) => step.id)).toEqual(['notifications', 'help'])
  expect(planTour(fresh, { manages: true, present: () => false })).toBeUndefined()
})

test('the tour keeps StartHere below it', async () => {
  open(fresh)
  await tourDialog()
  expect(screen.getByRole('link', { name: m.keys_create() })).toBeTruthy()
})
