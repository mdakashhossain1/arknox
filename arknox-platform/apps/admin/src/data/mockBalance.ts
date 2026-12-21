import type { AutoPay, BalanceApi, BalanceDeposit, BalanceEntry, BalanceLine, Money } from './balance'
import { minorUnits } from './projectMath'
import { hasRate } from './rates'
import { ApiError, type AuditAction, type Client } from './types'

type Posting = Omit<BalanceEntry, 'pid' | 'at'> & { at?: string }
export type DueBill = { on: string; kind: keyof AutoPay; pay(): void }

export type BalanceBook = ReturnType<typeof balanceBook>

export function balanceBook(uuid: () => string) {
  const entries: (BalanceEntry & { client: string })[] = []
  const switches = new Map<string, AutoPay>()
  const sources: ((client: string) => DueBill[])[] = []
  const of = (client: string) => entries.filter((entry) => entry.client === client).sort((a, b) => a.at.localeCompare(b.at))

  function lines(client: string): BalanceLine[] {
    const running: Record<string, number> = {}
    return of(client)
      .map((entry) => ({ ...entry, after: (running[entry.currency] = (running[entry.currency] ?? 0) + entry.amount) }))
      .reverse()
  }

  function held(client: string): Money[] {
    const totals = new Map<string, number>()
    for (const entry of of(client)) totals.set(entry.currency, (totals.get(entry.currency) ?? 0) + entry.amount)
    return [...totals].map(([currency, amount]) => ({ currency, amount }))
  }

  function settle(client: string) {
    const auto = switches.get(client) ?? { hosting: true, projects: true }
    sources
      .flatMap((source) => source(client))
      .filter((bill) => auto[bill.kind])
      .sort((a, b) => a.on.localeCompare(b.on))
      .forEach((bill) => bill.pay())
  }

  return {
    lines,
    settle,
    held,
    autoPay: (client: string): AutoPay => switches.get(client) ?? { hosting: true, projects: true },
    setAutoPay: (client: string, value: AutoPay) => void switches.set(client, value),
    post: (client: string, entry: Posting) => void entries.push({ at: new Date().toISOString(), ...entry, pid: uuid(), client }),
    addBills: (source: (client: string) => DueBill[]) => void sources.push(source),
  }
}

type Context = {
  book: BalanceBook
  reply<T>(value: () => T, read?: boolean): Promise<T>
  uuid(): string
  now: number
  scenario(): string | null
  clients: Client[]
  actor(): string
  checkCode(code: string): void
  approvedAmount(claimed: number, received?: number, code?: string): number
  log(entry: { action: AuditAction; target: string; organization?: { pid: string; name: string }; reason?: string; amount?: Money; claimed?: Money }): void
}

export function balanceApi(context: Context): BalanceApi {
  const { book, reply, uuid, now, scenario, clients } = context
  const stamp = (daysAgo: number) => new Date(now - daysAgo * 86_400_000).toISOString()
  const empty = () => scenario() === 'empty'

  const deposit = (client: Client, currency: string, amount: number, reference: string, daysAgo: number): BalanceDeposit => ({
    pid: uuid(),
    client,
    currency,
    amount: amount * minorUnits(currency),
    reference,
    submittedAt: stamp(daysAgo),
    status: 'pending',
  })

  const deposits: BalanceDeposit[] = [
    deposit(clients[0]!, 'INR', 5_000, 'UTR 66302918', 0.2),
    {
      ...deposit(clients[1]!, 'EUR', 250, 'SEPA 889031', 9),
      status: 'rejected',
      reason: 'The amount did not reach our account.',
      decidedBy: context.actor(),
      decidedAt: stamp(8),
    },
  ]

  function client(pid: string) {
    const found = clients.find((item) => item.pid === pid)
    if (!found) throw new ApiError('not_found')
    return found
  }

  function log(owner: Client, action: AuditAction, details: { reason?: string; amount?: Money; claimed?: Money }) {
    context.log({ action, target: owner.name, organization: owner.customer ? { pid: owner.pid, name: owner.name } : undefined, ...details })
  }

  return {
    balances: () =>
      reply(
        () =>
          empty()
            ? []
            : clients
                .map((item) => ({ client: item, balances: book.held(item.pid), lastAt: book.lines(item.pid)[0]?.at ?? '' }))
                .filter((item) => item.lastAt)
                .sort((a, b) => b.lastAt.localeCompare(a.lastAt)),
        true,
      ),

    clientBalance: (pid) =>
      reply(
        () => ({
          client: clients.find((item) => item.pid === pid),
          balances: empty() ? [] : book.held(pid),
          autoPay: book.autoPay(pid),
          entries: empty() ? [] : book.lines(pid),
        }),
        true,
      ),

    balanceDeposits: () => reply(() => (empty() ? [] : structuredClone(deposits)), true),

    decideDeposit: (pid, decision, reason, received, code) =>
      reply(() => {
        const item = deposits.find((entry) => entry.pid === pid)
        if (!item) throw new ApiError('not_found')
        if (item.status !== 'pending') throw new ApiError('not_pending')
        // Money only for the balance needs a code, as on the server.
        if (decision === 'approved') context.checkCode(code ?? '')
        const amount = decision === 'approved' ? context.approvedAmount(item.amount, received, code) : undefined
        if (amount) book.post(item.client.pid, { kind: 'deposit', currency: item.currency, amount, subject: item.reference, by: context.actor() })
        Object.assign(item, { status: decision, received: amount, reason, decidedBy: context.actor(), decidedAt: new Date().toISOString() })
        log(item.client, decision === 'approved' ? 'transfer_approved' : 'transfer_rejected', {
          reason,
          amount: amount ? { currency: item.currency, amount } : undefined,
          claimed: { currency: item.currency, amount: item.amount },
        })
        book.settle(item.client.pid)
      }),

    changeBalance: (pid, { kind, currency, amount, reason, code }) =>
      reply(() => {
        const owner = client(pid)
        context.checkCode(code)
        if (!Number.isInteger(amount) || amount === 0 || (kind === 'refund' && amount < 0)) throw new ApiError('invalid_amount')
        const signed = kind === 'refund' ? -amount : amount
        const available = book.held(pid).find((item) => item.currency === currency)?.amount ?? 0
        if (available + signed < 0) throw new ApiError('insufficient_balance')
        if (signed > 0 && !hasRate(currency) && !book.held(pid).some((item) => item.currency === currency)) throw new ApiError('rate_unavailable')
        book.post(pid, { kind, currency, amount: signed, reason, by: context.actor() })
        log(owner, kind === 'refund' ? 'balance_refunded' : 'balance_adjusted', { reason, amount: { currency, amount: signed } })
        if (signed > 0) book.settle(pid)
      }),
  }
}
