import { share, taxOf, today } from './projectMath'
import type { QuoteDocument, QuoteStage, QuoteTotals, TaxLine, TaxMode } from './sales'

export type TaxParty = { country: string; state: string }

/** A quantity or percentage in hundredths, which is how the server counts them. */
const hundredths = (value: number) => Math.round(value * 100)

/** Whether a number has more than the two decimals the server takes. */
export const tooPrecise = (value: number) => Math.abs(value * 100 - hundredths(value)) > 1e-6

export const lineAmount = (line: { quantity: number; rate: number }) => share(line.rate, hundredths(line.quantity), 100)

export function taxKind(mode: TaxMode, seller: TaxParty, buyer?: TaxParty): Exclude<TaxMode, 'auto'> {
  if (mode !== 'auto') return mode
  // The server's rule (`TaxKind::between`): only two places in the same Indian state split the tax.
  const same = seller.country === 'IN' && buyer?.country === 'IN' && !!seller.state && seller.state.toLowerCase() === buyer.state.toLowerCase()
  return same ? 'local' : 'interstate'
}

export function quoteTotals(document: QuoteDocument, rate: number, seller: TaxParty, buyer?: TaxParty): QuoteTotals {
  const subtotal = document.lines.reduce((sum, line) => sum + lineAmount(line), 0)
  const discount = Math.min(document.discount, subtotal)
  const taxable = subtotal - discount
  const kind = taxKind(document.tax, seller, buyer)
  const tax = kind === 'none' ? 0 : taxOf(taxable, rate)
  const half = Math.floor(tax / 2)
  const taxes: TaxLine[] =
    kind === 'none'
      ? []
      : kind === 'interstate'
        ? [{ kind: 'igst', rate, amount: tax }]
        : [
            { kind: 'cgst', rate: Math.floor(rate / 2), amount: half },
            { kind: 'sgst', rate: rate - Math.floor(rate / 2), amount: tax - half },
          ]
  return { subtotal, discount, taxable, taxes, tax, total: taxable + tax }
}

export function stageAmounts(stages: QuoteStage[], base: number) {
  const amounts = stages.map((stage) => (stage.basis === 'percent' ? share(base, hundredths(stage.percent), 10_000) : stage.amount))
  // Percentages that make 100% exactly: the last stage takes the rounding.
  const complete = stages.every((stage) => stage.basis === 'percent') && stages.reduce((sum, stage) => sum + hundredths(stage.percent), 0) === 10_000
  if (complete) amounts[amounts.length - 1] = base - amounts.slice(0, -1).reduce((sum, amount) => sum + amount, 0)
  return amounts
}

export function unscheduled(document: QuoteDocument, taxable: number) {
  return taxable - stageAmounts(document.stages, taxable).reduce((sum, amount) => sum + amount, 0)
}

export type StageProblem = { date?: true; amount?: 'zero' | 'decimals' }
export type QuoteProblems = { discount: boolean; over: boolean; quantities: Record<string, 'zero' | 'decimals'>; stages: Record<string, StageProblem> }

const numberProblem = (value: number) => (value < 0.01 ? 'zero' : tooPrecise(value) ? 'decimals' : undefined)

/** What the server would refuse in a draft, by the row it is in, so the builder can mark the field. */
export function quoteProblems(document: QuoteDocument, totals: QuoteTotals): QuoteProblems {
  const quantities: QuoteProblems['quantities'] = {}
  for (const line of document.lines) {
    const problem = numberProblem(line.quantity)
    if (problem) quantities[line.pid] = problem
  }
  const stages: QuoteProblems['stages'] = {}
  for (const stage of document.stages) {
    const amount = stage.basis === 'percent' ? numberProblem(stage.percent) : stage.amount > 0 ? undefined : 'zero'
    const date = stage.due === 'date' && !stage.date
    if (amount || date) stages[stage.pid] = { ...(amount && { amount }), ...(date && { date: true }) }
  }
  const amounts = stageAmounts(document.stages, totals.taxable)
  return {
    // The stored discount, since the totals cap it at the subtotal.
    discount: document.discount > 0 && document.discount >= totals.subtotal,
    over: amounts.reduce((sum, amount) => sum + amount, 0) > totals.taxable || amounts.some((amount) => amount < 0),
    quantities,
    stages,
  }
}

export const hasProblems = ({ discount, over, quantities, stages }: QuoteProblems) =>
  discount || over || Object.keys(quantities).length > 0 || Object.keys(stages).length > 0

export const addDays = (days: number, from = today()) =>
  new Date(new Date(`${from}T00:00:00Z`).getTime() + days * 86_400_000).toISOString().slice(0, 10)

export const daysUntil = (date: string, from = today()) => Math.round((Date.parse(date) - Date.parse(from)) / 86_400_000)

export const gstinPattern = /^\d{2}[A-Z]{5}\d{4}[A-Z][1-9A-Z]Z[0-9A-Z]$/
