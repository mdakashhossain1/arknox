import { today } from './projectMath'
import type { QuoteDocument, QuoteStage, QuoteTotals, TaxLine, TaxMode } from './sales'

export type TaxParty = { country: string; state: string }

export const lineAmount = (line: { quantity: number; rate: number }) => Math.round(line.quantity * line.rate)

export function taxKind(mode: TaxMode, seller: TaxParty, buyer?: TaxParty): Exclude<TaxMode, 'auto'> {
  if (mode !== 'auto') return mode
  if (!buyer) return 'interstate'
  return buyer.country === seller.country && buyer.state === seller.state ? 'local' : 'interstate'
}

export function quoteTotals(document: QuoteDocument, rate: number, seller: TaxParty, buyer?: TaxParty): QuoteTotals {
  const subtotal = document.lines.reduce((sum, line) => sum + lineAmount(line), 0)
  const discount = Math.min(document.discount, subtotal)
  const taxable = subtotal - discount
  const kind = taxKind(document.tax, seller, buyer)
  const tax = kind === 'none' ? 0 : Math.round((taxable * rate) / 10_000)
  const half = Math.floor(tax / 2)
  const taxes: TaxLine[] =
    kind === 'none'
      ? []
      : kind === 'interstate'
        ? [{ kind: 'igst', rate, amount: tax }]
        : [
            { kind: 'cgst', rate: rate / 2, amount: half },
            { kind: 'sgst', rate: rate / 2, amount: tax - half },
          ]
  return { subtotal, discount, taxable, taxes, tax, total: taxable + tax }
}

export function stageAmounts(stages: QuoteStage[], base: number) {
  const amounts = stages.map((stage) => (stage.basis === 'percent' ? Math.round((base * stage.percent) / 100) : stage.amount))
  const last = stages.findLastIndex((stage) => stage.basis === 'percent')
  const complete = stages.every((stage) => stage.basis === 'percent') && stages.reduce((sum, stage) => sum + stage.percent, 0) === 100
  if (complete && last >= 0) amounts[last] = base - amounts.reduce((sum, amount, index) => (index === last ? sum : sum + amount), 0)
  return amounts
}

export function unscheduled(document: QuoteDocument, taxable: number) {
  return taxable - stageAmounts(document.stages, taxable).reduce((sum, amount) => sum + amount, 0)
}

export const addDays = (days: number, from = today()) =>
  new Date(new Date(`${from}T00:00:00Z`).getTime() + days * 86_400_000).toISOString().slice(0, 10)

export const daysUntil = (date: string) => Math.round((Date.parse(date) - Date.parse(today())) / 86_400_000)

export const gstinPattern = /^\d{2}[A-Z]{5}\d{4}[A-Z][1-9A-Z]Z[0-9A-Z]$/
