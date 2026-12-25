import type { BalanceBook } from './mockBalance'
import { hasRate, liveRate } from './rates'
import { charge } from './hosting'
import type { Money } from './balance'
import { ledger, minorUnits, taxOf, today } from './projectMath'
import {
  ApiError,
  type AuditAction,
  type BankTransfer,
  type Client,
  type Instalment,
  type Payment,
  type PaymentInput,
  type PaymentMethod,
  type Project,
  type ProjectApi,
  type ProjectMessage,
  type ProjectStatus,
  type ProjectSummary,
  type Transfer,
} from './types'

type Context = {
  book: BalanceBook
  approvedAmount(claimed: number, received?: number, code?: string): number
  reply<T>(value: () => T, read?: boolean): Promise<T>
  uuid(): string
  now: number
  scenario(): string | null
  clients: Client[]
  checkCode(code: string): void
  taxRate(): number
  actor(): string
  log(entry: { action: AuditAction; target: string; organization?: { pid: string; name: string }; reason?: string; amount?: Money; claimed?: Money }): void
}

type Seed = {
  name: string
  client: number
  status?: ProjectStatus
  currency?: string
  age: number
  amount: number
  changes?: [amount: number, daysAgo: number, reason: string][]
  plan?: [title: string, amount: number, dueInDays: number, paid?: number, method?: PaymentMethod][]
  advance?: number
}

const running: Seed[] = [
  {
    name: 'Shop website',
    client: 0,
    age: 34,
    amount: 50_000,
    changes: [[10_000, 11, 'Two more pages']],
    plan: [
      ['Advance', 20_000, -31, 20_000, 'razorpay'],
      ['Design', 10_000, -15, 10_000, 'bank_transfer'],
      ['Development', 20_000, 23],
    ],
  },
  {
    name: 'Booking app',
    client: 1,
    age: 70,
    amount: 90_000,
    plan: [
      ['Advance', 45_000, -68, 45_000, 'bank_transfer'],
      ['Delivery', 45_000, -9, 45_000, 'cashfree'],
    ],
  },
  {
    name: 'Analytics dashboard',
    client: 4,
    currency: 'USD',
    age: 52,
    amount: 4_800,
    plan: [
      ['Advance', 1_600, -50, 1_600, 'razorpay'],
      ['Data pipeline', 1_600, -6, 600, 'bank_transfer'],
      ['Reports', 1_600, 27],
    ],
  },
  {
    name: 'Clinic intake portal',
    client: 9,
    currency: 'AED',
    age: 41,
    amount: 36_000,
    plan: [
      ['Advance', 12_000, -40, 12_000, 'bank_transfer'],
      ['First release', 12_000, -4],
    ],
  },
  {
    name: 'Course platform',
    client: 11,
    currency: 'EUR',
    age: 18,
    amount: 7_500,
    plan: [['Kick-off', 2_500, 4]],
    advance: 1_000,
  },
  { name: 'Freight tracking API', client: 10, currency: 'GBP', age: 9, amount: 5_200 },
  {
    name: 'Ordering kiosk',
    client: 12,
    age: 27,
    amount: 120_000,
    plan: [
      ['Advance', 40_000, -26, 40_000, 'razorpay'],
      ['Kiosk screens', 40_000, 12],
      ['Launch', 40_000, 42],
    ],
  },
  {
    name: 'Reservation site',
    client: 5,
    currency: 'JPY',
    age: 22,
    amount: 640_000,
    plan: [
      ['Advance', 320_000, -20, 320_000, 'bank_transfer'],
      ['Handover', 320_000, 18],
    ],
  },
  {
    name: 'Property catalogue',
    client: 19,
    currency: 'EUR',
    status: 'on_hold',
    age: 88,
    amount: 3_900,
    plan: [
      ['Advance', 1_300, -86, 1_300, 'card'],
      ['Catalogue', 1_300, -30],
    ],
  },
  { name: 'Member directory', client: 13, currency: 'USD', status: 'on_hold', age: 61, amount: 2_200 },
]

const finished = [
  'Brand website',
  'Invoice tool',
  'Event landing page',
  'Support widget',
  'Inventory sync',
  'Mobile redesign',
  'Payroll export',
  'Newsletter system',
  'Image optimiser',
  'Staff roster',
  'Donation page',
  'Audit report viewer',
  'Partner portal',
  'Search upgrade',
].map((name, index): Seed => {
  const amount = 18_000 + ((index * 7) % 11) * 6_000
  return {
    name,
    client: (index * 3 + 2) % 24,
    status: 'completed',
    age: 120 + index * 19,
    amount,
    plan: [
      ['Advance', amount / 2, -(110 + index * 19), amount / 2, 'bank_transfer'],
      ['Delivery', amount / 2, -(70 + index * 19), amount / 2, index % 2 ? 'cashfree' : 'razorpay'],
    ],
  }
})

export type ProjectBook = {
  summariesFor(clientPid: string): ProjectSummary[]
  list(): Project[]
}

export function projectsApi(context: Context): ProjectApi & ProjectBook {
  const reminders = { on: false, everyDays: 3, daysBefore: 3 }
  const { reply, uuid, now, scenario, clients } = context
  const day = 86_400_000
  const stamp = (daysAgo: number) => new Date(now - daysAgo * day).toISOString()
  const dateIn = (days: number) => new Date(now + days * day).toISOString().slice(0, 10)
  /** As the server does: overdue when due before today. Recomputed on every read of the sample. */
  const late = (due?: string) => !!due && due < today()
  const served = (project: Project): Project => ({
    ...project,
    instalments: project.instalments.map((item) => ({ ...item, overdue: late(item.due) })),
  })

  let receipt = 1040

  function notify(project: Project, kind: ProjectMessage['kind'], at = new Date().toISOString()) {
    for (const channel of ['notification', 'email'] as const) {
      project.messages.unshift({ pid: uuid(), at, channel, kind, to: project.client.email, status: 'delivered' })
    }
  }

  const rateOf = (project: Project, gross: number, charged: { amount: number; currency: string }) =>
    gross / minorUnits(project.currency) / (charged.amount / minorUnits(charged.currency))

  function receive(project: Project, input: Omit<PaymentInput, 'instalmentPid'>, by: string, tax = taxOf(input.amount, project.taxRate)) {
    const payment: Payment = {
      pid: uuid(),
      number: `PAY-${++receipt}`,
      date: input.date,
      amount: input.amount,
      tax,
      taxRate: project.taxRate,
      method: input.method,
      reference: input.reference || undefined,
      by,
    }
    if (input.charged) payment.charged = { ...input.charged, rate: rateOf(project, payment.amount + payment.tax, input.charged) }
    project.payments.push(payment)
    return payment
  }

  const projects: Project[] = [...running, ...finished].map((seed) => {
    const currency = seed.currency ?? 'INR'
    const unit = minorUnits(currency)
    const project: Project = {
      pid: uuid(),
      name: seed.name,
      client: clients[seed.client % clients.length]!,
      billingDay: today(),
      currency,
      status: seed.status ?? 'ongoing',
      description: '',
      createdAt: stamp(seed.age),
      createdBy: context.actor(),
      agreedAmount: seed.amount * unit,
      taxRate: context.taxRate(),
      changes: [],
      instalments: [],
      payments: [],
      applications: [],
      messages: [],
    }
    for (const [amount, daysAgo, reason] of seed.changes ?? []) {
      project.changes.push({ pid: uuid(), at: stamp(daysAgo), by: context.actor(), delta: amount * unit, reason })
      notify(project, 'amount_changed', stamp(daysAgo))
    }
    for (const [title, amount, dueInDays, paid, method] of seed.plan ?? []) {
      const due = dateIn(dueInDays)
      const instalment = { pid: uuid(), title, amount: amount * unit, due, overdue: late(due) }
      project.instalments.push(instalment)
      if (!paid) continue
      const date = dateIn(Math.min(dueInDays, -1))
      const payment = receive(project, { amount: paid * unit, date, method: method ?? 'bank_transfer' }, context.actor())
      project.applications.push({ paymentPid: payment.pid, instalmentPid: instalment.pid, amount: paid * unit })
      notify(project, 'payment_received', `${date}T10:30:00.000Z`)
    }
    if (seed.advance) {
      const extra = seed.advance * unit
      context.book.post(project.client.pid, { at: stamp(3), kind: 'extra', currency, amount: extra + taxOf(extra, project.taxRate), subject: project.name })
    }
    return project
  })

  const funded = projects.find((project) => project.client === clients[3] && project.payments.length > 0) ?? projects.find((project) => project.client === clients[2] && project.payments.length > 0)!
  const spent = funded.payments.at(-1)!
  const gross = spent.amount + spent.tax
  const unit = minorUnits(funded.currency)
  Object.assign(spent, { method: 'balance', reference: undefined, by: '', charged: undefined })
  const owner = funded.client.pid
  context.book.post(owner, { at: `${spent.date}T08:00:00.000Z`, kind: 'deposit', currency: funded.currency, amount: gross + 250 * unit, subject: 'WIRE 50318' })
  context.book.post(owner, { at: `${spent.date}T09:00:00.000Z`, kind: 'project', currency: funded.currency, amount: -gross, subject: funded.name })
  context.book.post(owner, { at: stamp(2), kind: 'refund', currency: funded.currency, amount: -50 * unit, reason: 'Returned at the client\u2019s request.', by: context.actor() })

  const abroad = projects[1]!.payments[1]!
  const charged = { amount: Math.round((abroad.amount + abroad.tax) / 83.4), currency: 'USD' }
  abroad.charged = { ...charged, rate: rateOf(projects[1]!, abroad.amount + abroad.tax, charged) }

  const bankTransfer: BankTransfer = {
    on: true,
    holder: 'Arknox (sample)',
    bankName: 'Sample Bank',
    accountNumber: '0000 1234 5678',
    ifsc: 'SAMP0000123',
    upiId: '',
    swift: '',
    instructions: 'Please quote the quotation number.',
  }

  const projectRef = (project: Project) => ({
    projectPid: project.pid,
    project: project.name,
    client: project.client.name,
    currency: project.currency,
  })

  function submitted(index: number, title: string, daysAgo: number, reference: string, share = 1): Transfer {
    const project = projects[index]!
    const line = ledger(project).lines.find((item) => item.title === title)!
    const amount = Math.round(line.remaining * share)
    return {
      ...projectRef(project),
      pid: uuid(),
      instalmentPid: line.pid,
      instalment: line.title,
      amount,
      tax: taxOf(amount, project.taxRate),
      reference,
      submittedAt: stamp(daysAgo),
      status: 'pending',
    }
  }

  const transfers: Transfer[] = [
    submitted(0, 'Development', 0.2, 'NEFT 448120937'),
    submitted(3, 'First release', 1.1, 'TT-88213-AE'),
    submitted(2, 'Data pipeline', 2.3, 'WIRE 5530912', 0.5),
    { ...submitted(6, 'Kiosk screens', 9, 'UTR 77120045'), status: 'rejected', decidedBy: context.actor(), decidedAt: stamp(8), reason: 'The amount did not reach our account.' },
  ]

  const failed = projects[0]!.messages.find((message) => message.channel === 'email')
  if (failed) failed.status = 'failed'

  const find = (pid: string) => {
    const project = projects.find((item) => item.pid === pid)
    if (!project) throw new ApiError('not_found')
    return project
  }

  const openLine = (project: Project, pid: string) => {
    const line = ledger(project).lines.find((item) => item.pid === pid)
    if (!line) throw new ApiError('not_found')
    if (line.remaining <= 0) throw new ApiError('already_paid')
    return line
  }

  const positive = (amount: number) => {
    if (!Number.isInteger(amount) || amount <= 0) throw new ApiError('invalid_amount')
  }

  function log(project: Project, action: AuditAction, details?: { reason?: string; amount?: Money; claimed?: Money }) {
    const organization = project.client.customer ? { pid: project.client.pid, name: project.client.name } : undefined
    context.log({ action, target: project.name, organization, ...details })
  }

  const summarize = (project: Project): ProjectSummary => {
    const { total, paid, pending, overdue, next } = ledger(served(project))
    const { pid, name, currency, status } = project
    return { pid, name, currency, status, client: project.client.name, total, paid, pending, overdue, nextDue: next?.due }
  }

  const withTax = (project: Project, amount: number) => amount + taxOf(amount, project.taxRate)

  function preTax(project: Project, received: number) {
    const amount = Math.floor((received * 10_000) / (10_000 + project.taxRate))
    return withTax(project, amount + 1) <= received ? amount + 1 : amount
  }

  function apply(project: Project, line: Instalment | undefined, owed: number, received: number, { title = 'unscheduled', ...input }: Omit<PaymentInput, 'instalmentPid'>, by: string) {
    const covered = Math.min(received, withTax(project, owed))
    const amount = covered === withTax(project, owed) ? owed : preTax(project, covered)
    if (amount <= 0) return { extra: received, payment: undefined }
    const instalment = line ?? { pid: uuid(), title, amount, due: input.date, overdue: late(input.date) }
    if (!line) project.instalments.push(instalment)
    const payment = receive(project, { ...input, amount }, by, covered - amount)
    if (payment.charged) payment.charged.rate = rateOf(project, received, payment.charged)
    project.applications.push({ paymentPid: payment.pid, instalmentPid: instalment.pid, amount })
    return { extra: received - covered, payment }
  }

  function pay(project: Project, { instalmentPid, ...input }: PaymentInput, received = withTax(project, input.amount)) {
    positive(received)
    if (input.charged) positive(input.charged.amount)
    if (input.date > today()) throw new ApiError('invalid_date')
    const books = ledger(project)
    const line = instalmentPid ? books.lines.find((item) => item.pid === instalmentPid) : undefined
    if (instalmentPid && !line) throw new ApiError('not_found')
    const { extra, payment } = apply(project, line, line ? Math.max(0, line.remaining) : books.unscheduled, received, input, context.actor())
    if (payment) notify(project, 'payment_received')
    log(project, 'payment_recorded', { amount: { currency: project.currency, amount: received } })
    const back = input.charged
      ? { currency: input.charged.currency, amount: Math.floor((input.charged.amount * extra) / received) }
      : { currency: project.currency, amount: extra }
    if (back.amount > 0) {
      if (payment) payment.extra = back
      context.book.post(project.client.pid, { kind: 'extra', ...back, subject: project.name, by: context.actor() })
      context.book.settle(project.client.pid)
    }
  }

  const reserved = (instalmentPid: string) =>
    transfers.filter((transfer) => transfer.instalmentPid === instalmentPid && transfer.status === 'pending').reduce((total, transfer) => total + transfer.amount, 0)

  function payFromBalance(project: Project, pid: string) {
    const client = project.client.pid
    for (const { currency, amount } of context.book.held(client)) {
      const line = ledger(project).lines.find((item) => item.pid === pid)!
      const owed = line.remaining - reserved(pid)
      if (amount <= 0 || owed <= 0) continue
      let used = Math.min(amount, withTax(project, owed))
      let received = used
      let charged: PaymentInput['charged']
      if (currency !== project.currency) {
        if (project.currency !== 'USD' || !hasRate(currency)) continue
        const rate = liveRate(currency)
        const { total } = charge(owed, currency, rate, project.taxRate)
        used = Math.min(amount, total)
        received = used === total ? withTax(project, owed) : Math.min(withTax(project, owed) - 1, Math.floor((used / minorUnits(currency) / rate) * minorUnits('USD') + 1e-6))
        charged = { amount: used, currency }
      }
      if (!apply(project, line, owed, received, { amount: owed, date: today(), method: 'balance', charged }, '').payment) continue
      context.book.post(client, { kind: 'project', currency, amount: -used, subject: project.name })
      notify(project, 'payment_received')
    }
  }

  context.book.addBills((client) =>
    projects
      .filter((project) => project.client.pid === client && project.status !== 'on_hold')
      .flatMap((project) =>
        ledger(project)
          .lines.filter((line) => line.due && line.due <= today())
          .filter((line) => line.remaining > reserved(line.pid))
          .map((line) => ({ on: line.due!, kind: 'projects' as const, pay: () => payFromBalance(project, line.pid) })),
      ),
  )

  return {
    billing: () =>
      reply(() => {
        const list = scenario() === 'empty' ? [] : projects
        return {
          due: list
            .filter((project) => project.status === 'ongoing')
            .flatMap((project) =>
              ledger(project)
                .lines.filter((line) => line.remaining > 0 && line.due)
                .map((line) => ({
                  ...projectRef(project),
                  instalmentPid: line.pid,
                  title: line.title,
                  due: line.due!,
                  remaining: line.remaining,
                  overdue: line.state === 'overdue',
                })),
            )
            .sort((a, b) => a.due.localeCompare(b.due)),
          transfers: scenario() === 'empty' ? [] : transfers,
          history: list
            .flatMap((project) => project.payments.map((payment) => ({ ...projectRef(project), payment })))
            .sort((a, b) => b.payment.date.localeCompare(a.payment.date)),
          bankTransfer,
        }
      }, true),

    decideTransfer: (pid, decision, reason, received, code) =>
      reply(() => {
        const transfer = transfers.find((item) => item.pid === pid)
        if (!transfer) throw new ApiError('not_found')
        if (transfer.status !== 'pending') throw new ApiError('not_pending')
        const project = find(transfer.projectPid)
        const claimed = transfer.amount + transfer.tax
        const amount = decision === 'approved' ? context.approvedAmount(claimed, received, code) : undefined
        if (amount) {
          const { instalmentPid, reference, submittedAt } = transfer
          pay(project, { amount: transfer.amount, date: submittedAt.slice(0, 10), method: 'bank_transfer', reference, instalmentPid }, amount)
        }
        Object.assign(transfer, { status: decision, received: amount, reason, decidedBy: context.actor(), decidedAt: new Date().toISOString() })
        log(project, decision === 'approved' ? 'transfer_approved' : 'transfer_rejected', {
          reason,
          amount: amount ? { currency: project.currency, amount } : undefined,
          claimed: { currency: project.currency, amount: claimed },
        })
        context.book.settle(project.client.pid)
      }),

    saveClientTransfers: (on, code) =>
      reply(() => {
        context.checkCode(code)
        bankTransfer.on = on
        context.log({ action: 'settings_updated', target: on ? 'bank transfers_on' : 'bank transfers_off' })
      }),

    transferFile: (pid) =>
      reply(() => {
        if (!transfers.some((item) => item.pid === pid)) throw new ApiError('not_found')
        return URL.createObjectURL(new Blob(['Sample file'], { type: 'text/plain' }))
      }),

    saveBankTransfer: (input, code) =>
      reply(() => {
        context.checkCode(code)
        Object.assign(bankTransfer, input)
        context.log({ action: 'settings_updated', target: 'bank transfer' })
      }),

    summariesFor: (clientPid) => (scenario() === 'empty' ? [] : projects.filter((project) => project.client.pid === clientPid).map(summarize)),
    list: () => projects,

    projects: (query) =>
      reply(() => {
        const all = scenario() === 'empty' ? [] : projects.map(summarize)
        const counts = { ongoing: 0, on_hold: 0, completed: 0 }
        for (const project of all) counts[project.status]++
        const search = query.search.trim().toLowerCase()
        const rows = all.filter(
          (project) =>
            project.status === query.status &&
            (!search || project.name.toLowerCase().includes(search) || project.client.toLowerCase().includes(search)),
        )
        rows.sort((a, b) => {
          const [x, y] = [a[query.sort], b[query.sort]]
          if (x === undefined || y === undefined) return Number(x === undefined) - Number(y === undefined)
          const order = typeof x === 'number' ? x - (y as number) : x.localeCompare(y as string)
          return query.descending ? -order : order
        })
        const start = (query.page - 1) * query.pageSize
        return { items: rows.slice(start, start + query.pageSize), total: rows.length, counts }
      }, true),

    project: (pid) => reply(() => served(find(pid)), true),

    clients: () => reply(() => clients, true),

    createProject: (input) =>
      reply(() => {
        positive(input.amount)
        const planned = input.instalments?.reduce((total, item) => total + item.amount, 0) ?? 0
        const advance = input.advance?.amount ?? 0
        if (input.advance) positive(advance)
        if (advance + planned > input.amount) throw new ApiError('over_unscheduled')
        let client: Client | undefined
        if ('pid' in input.client) {
          const { pid } = input.client
          client = clients.find((item) => item.pid === pid)
        } else {
          client = { pid: uuid(), ...input.client, customer: false }
          clients.push(client)
        }
        if (!client) throw new ApiError('not_found')
        const project: Project = {
          pid: uuid(),
          name: input.name,
          client,
          billingDay: today(),
          currency: input.currency,
          status: 'ongoing',
          description: '',
          createdAt: new Date().toISOString(),
          createdBy: context.actor(),
          agreedAmount: input.amount,
          taxRate: input.taxRate ?? context.taxRate(),
          quotation: input.quotation,
          changes: [],
          instalments: [],
          payments: [],
          applications: [],
          messages: [],
        }
        if (input.advance) {
          const instalment = { pid: uuid(), title: input.advance.title, amount: advance, due: today(), overdue: false }
          project.instalments.push(instalment)
          const payment = receive(project, { amount: advance, date: today(), method: input.advance.method }, context.actor())
          project.applications.push({ paymentPid: payment.pid, instalmentPid: instalment.pid, amount: advance })
          notify(project, 'payment_received')
        }
        for (const item of input.instalments ?? []) {
          positive(item.amount)
          project.instalments.push({ pid: uuid(), ...item, overdue: late(item.due) })
        }
        projects.unshift(project)
        log(project, 'project_created')
        context.book.settle(project.client.pid)
        return project.pid
      }),

    setProjectStatus: (pid, status) =>
      reply(() => {
        const project = find(pid)
        project.status = status
        log(project, 'project_status_changed')
        context.book.settle(project.client.pid)
      }),

    saveProjectDetails: (pid, input) =>
      reply(() => {
        const project = find(pid)
        Object.assign(project, input)
        log(project, 'project_updated')
      }),

    changeAmount: (pid, delta, reason) =>
      reply(() => {
        const project = find(pid)
        const { total, paid, scheduled } = ledger(project)
        if (!Number.isInteger(delta) || delta === 0 || total + delta <= 0) throw new ApiError('invalid_amount')
        if (total + delta < paid) throw new ApiError('below_paid')
        if (total + delta < scheduled) throw new ApiError('below_scheduled')
        project.changes.push({ pid: uuid(), at: new Date().toISOString(), by: context.actor(), delta, reason })
        notify(project, 'amount_changed')
        log(project, 'amount_changed', { reason })
      }),

    saveInstalment: (pid, { pid: instalmentPid, ...input }) =>
      reply(() => {
        const project = find(pid)
        positive(input.amount)
        const { unscheduled } = ledger(project)
        if (instalmentPid) {
          const line = openLine(project, instalmentPid)
          if (input.amount < line.paid) throw new ApiError('below_paid')
          if (input.amount - line.amount > unscheduled) throw new ApiError('over_unscheduled')
          Object.assign(project.instalments.find((item) => item.pid === instalmentPid)!, input, { overdue: late(input.due) })
        } else {
          if (input.amount > unscheduled) throw new ApiError('over_unscheduled')
          project.instalments.push({ pid: uuid(), ...input, overdue: late(input.due) })
        }
        log(project, 'instalments_changed')
        context.book.settle(project.client.pid)
      }),

    splitInstalment: (pid, instalmentPid, part) =>
      reply(() => {
        const project = find(pid)
        positive(part.amount)
        const line = openLine(project, instalmentPid)
        const left = line.amount - part.amount
        if (left <= 0 || left < line.paid) throw new ApiError('below_paid')
        project.instalments.find((item) => item.pid === instalmentPid)!.amount = left
        project.instalments.push({ pid: uuid(), ...part, overdue: late(part.due) })
        log(project, 'instalments_changed')
        context.book.settle(project.client.pid)
      }),

    removeInstalment: (pid, instalmentPid) =>
      reply(() => {
        const project = find(pid)
        if (openLine(project, instalmentPid).paid > 0) throw new ApiError('below_paid')
        if (reserved(instalmentPid) > 0) throw new ApiError('transfer_pending')
        project.instalments = project.instalments.filter((item) => item.pid !== instalmentPid)
        log(project, 'instalments_changed')
        context.book.settle(project.client.pid)
      }),

    reversePayment: (pid, paymentPid, { reason }) =>
      reply(() => {
        const project = find(pid)
        const payment = project.payments.find((item) => item.pid === paymentPid)
        if (!payment) throw new ApiError('not_found')
        if (payment.reverses || payment.reversedBy) throw new ApiError('already_reversed')
        const reversal = receive(project, { amount: -payment.amount, date: today(), method: payment.method }, context.actor(), -payment.tax)
        Object.assign(reversal, { reverses: payment.pid, reason })
        payment.reversedBy = reversal.pid
        for (const item of project.applications.filter((row) => row.paymentPid === payment.pid)) {
          project.applications.push({ ...item, paymentPid: reversal.pid, amount: -item.amount })
          const line = project.instalments.find((row) => row.pid === item.instalmentPid)
          if (line) line.held = true
        }
        notify(project, 'payment_reversed')
        log(project, 'payment_reversed', { reason })
      }),

    releaseInstalment: (pid, instalmentPid) =>
      reply(() => {
        const project = find(pid)
        project.instalments = project.instalments.map((item) => (item.pid === instalmentPid ? { ...item, held: false } : item))
      }),

    recordPayment: (pid, input) => reply(() => pay(find(pid), input)),

    remindInstalment: (pid, instalmentPid) =>
      reply(() => {
        const project = find(pid)
        openLine(project, instalmentPid)
        notify(project, 'reminder')
        log(project, 'reminder_sent')
      }),

    resendMessage: (pid, messagePid) =>
      reply(() => {
        const project = find(pid)
        const message = project.messages.find((item) => item.pid === messagePid)
        if (!message) throw new ApiError('not_found')
        message.status = 'delivered'
        message.at = new Date().toISOString()
        log(project, 'message_resent')
      }),

    receiptPdf: (pid, paymentPid) =>
      reply(() => {
        if (!find(pid).payments.some((payment) => payment.pid === paymentPid)) throw new ApiError('not_found')
        return URL.createObjectURL(new Blob(['Sample receipt'], { type: 'text/plain' }))
      }),

    reminderSettings: () => reply(() => ({ ...reminders })),

    saveReminderSettings: (settings) =>
      reply(() => {
        if (settings.everyDays < 1 || settings.everyDays > 60 || settings.daysBefore < 0 || settings.daysBefore > 30) {
          throw new ApiError('invalid_request')
        }
        Object.assign(reminders, settings)
        context.log({ action: 'settings_updated', target: 'reminders' })
      }),
  }
}
