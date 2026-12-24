import type { TourProgress } from './source'
import { tourSteps, type TourStep } from './steps'

export type TourMode = 'full' | 'mini' | 'replay'

export type TourPlan = { mode: TourMode; steps: TourStep[] }

type Inputs = {
  manages: boolean
  /** Whether the step's target is on the page now. */
  present: (step: TourStep) => boolean
  registry?: TourStep[]
}

const fits = (step: TourStep, { manages, present }: Inputs) => (manages || !step.managersOnly) && present(step)

/** The steps a person has not seen from a release after the one they last saw. */
export function newSteps(progress: TourProgress, manages: boolean, registry = tourSteps) {
  if (progress.seenVersion === 0 && !progress.dismissedAt) return []
  return registry.filter(
    (step) => step.since > progress.seenVersion && !progress.steps.includes(step.id) && (manages || !step.managersOnly),
  )
}

/**
 * What to show after sign-in: the whole tour to a person with no record, one new step to a
 * person who has finished or skipped an older release, nothing otherwise. A step whose target
 * is missing is left out without a word.
 */
export function planTour(progress: TourProgress, inputs: Inputs): TourPlan | undefined {
  const registry = inputs.registry ?? tourSteps
  if (progress.seenVersion === 0 && !progress.dismissedAt) {
    const steps = registry.filter((step) => fits(step, inputs))
    return steps.length ? { mode: 'full', steps } : undefined
  }
  const next = newSteps(progress, inputs.manages, registry).find((step) => fits(step, inputs))
  return next ? { mode: 'mini', steps: [next] } : undefined
}

export function planReplay(inputs: Inputs): TourPlan | undefined {
  const steps = (inputs.registry ?? tourSteps).filter((step) => fits(step, inputs))
  return steps.length ? { mode: 'replay', steps } : undefined
}
