import type { MailSettings } from './mail'
import { senderFor } from './mailRules'
import { companyApi, upload } from './mockCompany'
import type { ProjectBook } from './mockProjects'
import { minorUnits, today } from './projectMath'
import {
  quotationViews,
  type ClientSummary,
  type Lead,
  type LeadStatus,
  type LeadView,
  type Quotation,
  type QuotationActivity,
  type QuotationStatus,
  type QuotationSummary,
  type QuotationView,
  type QuoteDocument,
  type QuoteLine,
  type QuoteStage,
  type QuoteTotals,
  type QuoteVersion,
  type SalesApi,
  type SalesClient,
} from './sales'
import { addDays, quoteTotals, stageAmounts } from './salesMath'
import { ApiError, type Client, type OrganizationDetail, type OrganizationSummary, type ProjectApi } from './types'

type Context = {
  reply: <T>(value: () => T, read?: boolean) => Promise<T>
  uuid: () => string
  scenario: () => string | null
  checkCode: (code: string) => void
  actor: () => string
  log: (target: string) => void
  organizations: OrganizationDetail[]
  matches: (organization: OrganizationDetail, search: string) => OrganizationSummary['match']
  failedSignIns: Set<string>
  clients: Client[]
  projects: ProjectApi & ProjectBook
  taxRate: () => number
  mail: () => MailSettings
}

type Profile = Omit<SalesClient, 'account' | 'status'> & { createdAt: string }

type Stored = {
  pid: string
  number?: string
  revision: number
  updatedBy: string
  leadPid?: string
  clientPid: string
  versions: QuoteVersion[]
  draft?: QuoteDocument
  withdrawn?: boolean
  link?: { url: string; expiresAt: string }
  opened: { count: number; at?: string }
  activity: QuotationActivity[]
  acceptance?: Quotation['acceptance']
  project?: Quotation['project']
}

type StoredLead = Omit<Lead, 'quotations' | 'client'> & { clientPid?: string }

const day = 86_400_000
const ago = (days: number, hours = 0) => new Date(Date.now() - days * day - hours * 3_600_000).toISOString()

const places = [
  ['IN', '19', 'Kolkata 700001'],
  ['IN', '16', 'Agartala 799001'],
  ['US', '', 'Austin, TX 78701'],
  ['DE', '', '10115 Berlin'],
  ['IN', '27', 'Pune 411001'],
  ['AE', '', 'Dubai'],
] as const

export function salesApi(context: Context): SalesApi {
  const { reply, uuid, scenario, projects } = context
  const empty = () => scenario() === 'empty'
  const viewLink = (token: string, expiresAt: string) => ({ url: `${location.protocol}//${location.hostname}:5173/q#${token}`, expiresAt })

  const profiles: Profile[] = context.organizations.map((organization, index) => {
    const [country, state, city] = places[index % places.length]!
    return {
      pid: organization.pid,
      legalName: organization.name,
      contactName: organization.owner.name,
      email: organization.owner.email,
      phone: '',
      country,
      state,
      taxId: '',
      address: index % 5 === 4 ? '' : `${index + 12} Sample Street, ${city}`,
      createdAt: organization.createdAt,
    }
  })

  const without: [name: string, contact: string, country: string, state: string, address: string, age: number][] = [
    ['Marigold Exports', 'Sunita Ghosh', 'IN', '19', '4 Example Lane, Siliguri', 9],
    ['Tripura Craft Collective', 'Bijoy Debnath', 'IN', '16', '7 Example Road, Udaipur, Tripura', 21],
    ['Paper Boat Tours', 'Anil Menon', 'IN', '32', '', 2],
    ['Nordlys Design', 'Sigrid Vold', 'NO', '', 'Example gate 3, Bergen', 40],
    ['Cedar and Stone', 'Rami Aziz', 'AE', '', 'Example Tower, Sharjah', 55],
  ]
  for (const [legalName, contactName, country, state, address, age] of without) {
    const domain = legalName.toLowerCase().replace(/[^a-z]+/g, '')
    const profile: Profile = {
      pid: uuid(),
      legalName,
      contactName,
      email: `hello@${domain}.example`,
      phone: '',
      country,
      state,
      taxId: '',
      address,
      createdAt: ago(age),
    }
    profiles.push(profile)
    context.clients.push({ pid: profile.pid, name: legalName, email: profile.email, customer: false })
  }

  const companies = companyApi({
    reply,
    uuid,
    scenario,
    checkCode: context.checkCode,
    log: context.log,
    bank: async () => (await projects.billing()).bankTransfer,
  })
  const seller = () => companies.current().details

  const organizationOf = (pid: string) => context.organizations.find((item) => item.pid === pid)

  const view = ({ createdAt: _createdAt, ...profile }: Profile): SalesClient => {
    const organization = organizationOf(profile.pid)
    return { ...profile, account: !!organization, status: organization?.status }
  }

  const profileOf = (pid: string) => {
    const profile = profiles.find((item) => item.pid === pid)
    if (!profile) throw new ApiError('not_found')
    return profile
  }

  const byName = (name: string) => profiles.find((item) => item.legalName === name)!

  const ensureProjectClient = (pid: string) => {
    if (context.clients.some((item) => item.pid === pid)) return
    const profile = profileOf(pid)
    context.clients.push({ pid, name: profile.legalName, email: profile.email, customer: !!organizationOf(pid) })
  }

  const totalsOf = (document: QuoteDocument): QuoteTotals => {
    const buyer = profiles.find((item) => item.pid === document.clientPid)
    return quoteTotals(document, context.taxRate(), seller(), buyer)
  }

  const latest = (quote: Stored) => quote.versions.at(-1)
  const documentOf = (quote: Stored) => latest(quote)?.document ?? quote.draft!
  const totals = (quote: Stored) => latest(quote)?.totals ?? totalsOf(quote.draft!)

  function statusOf(quote: Stored): QuotationStatus {
    if (quote.acceptance) return 'accepted'
    if (quote.withdrawn) return 'withdrawn'
    const version = latest(quote)
    if (!version) return 'draft'
    if ((quote.link?.expiresAt ?? version.document.validUntil) < today()) return 'expired'
    return quote.opened.count ? 'viewed' : 'sent'
  }

  const viewOf = (status: QuotationStatus): QuotationView =>
    status === 'draft' ? 'draft' : status === 'accepted' ? 'accepted' : status === 'sent' || status === 'viewed' ? 'sent' : 'closed'

  const summaryOf = (quote: Stored): QuotationSummary => {
    const document = documentOf(quote)
    return {
      pid: quote.pid,
      number: quote.number,
      version: quote.versions.length || 1,
      client: profiles.find((item) => item.pid === quote.clientPid)?.legalName ?? '',
      clientPid: quote.clientPid,
      title: document.title,
      total: totals(quote).total,
      currency: document.currency,
      status: statusOf(quote),
      validUntil: quote.link?.expiresAt ?? document.validUntil,
    }
  }

  const full = (quote: Stored): Quotation => ({
    pid: quote.pid,
    number: quote.number,
    status: statusOf(quote),
    revision: quote.revision,
    leadPid: quote.leadPid,
    client: view(profileOf(quote.clientPid)),
    versions: quote.versions,
    draft: quote.draft,
    totals: totals(quote),
    link: quote.link,
    opened: quote.opened,
    activity: quote.activity,
    acceptance: quote.acceptance,
    project: quote.project,
  })

  const quotes: Stored[] = []
  let sequence = 0
  const nextNumber = () => `Q-${String(++sequence).padStart(4, '0')}`

  const find = (pid: string) => {
    const quote = quotes.find((item) => item.pid === pid)
    if (!quote) throw new ApiError('not_found')
    return quote
  }

  const note = (quote: Stored, kind: QuotationActivity['kind'], rest: Partial<QuotationActivity> = {}) =>
    quote.activity.unshift({ pid: uuid(), at: new Date().toISOString(), kind, by: context.actor(), ...rest })

  const touch = (quote: Stored) => {
    quote.revision++
    quote.updatedBy = context.actor()
  }

  const leads: StoredLead[] = []

  const findLead = (pid: string) => {
    const lead = leads.find((item) => item.pid === pid)
    if (!lead) throw new ApiError('not_found')
    return lead
  }

  const advanceLead = (leadPid: string | undefined, status: 'quoted' | 'won') => {
    const lead = leads.find((item) => item.pid === leadPid)
    if (!lead || lead.status === 'won') return
    lead.status = status
    lead.updatedAt = new Date().toISOString()
  }

  const editable = (quote: Stored) => {
    if (quote.acceptance) throw new ApiError('already_accepted')
  }

  function issue(quote: Stored) {
    if (!quote.draft) return
    if (!quote.number) {
      quote.number = nextNumber()
      note(quote, 'numbered')
    }
    const document = quote.draft
    quote.versions.push({
      version: quote.versions.length + 1,
      issuedAt: new Date().toISOString(),
      document,
      totals: totalsOf(document),
    })
    quote.draft = undefined
    quote.withdrawn = false
    quote.link = quote.link ? { ...quote.link, expiresAt: document.validUntil } : viewLink(uuid().replaceAll('-', ''), document.validUntil)
    advanceLead(quote.leadPid, 'quoted')
  }

  const line = (name: string, quantity: number, unit: QuoteLine['unit'], rate: number, currency: string, details = ''): QuoteLine => ({
    pid: uuid(),
    name,
    sac: '998314',
    quantity,
    unit,
    rate: rate * minorUnits(currency),
    details,
  })

  const stage = (title: string, percent: number, due: QuoteStage['due'], date?: string): QuoteStage => ({
    pid: uuid(),
    title,
    basis: 'percent',
    percent,
    amount: 0,
    due,
    date,
  })

  const sample = (clientPid: string, title: string, currency: string, validDays: number, lines: QuoteLine[]): QuoteDocument => ({
    clientPid,
    title,
    currency,
    validUntil: addDays(validDays),
    language: 'en',
    lines,
    discount: 0,
    tax: 'auto',
    stages: [stage('Advance', 30, 'acceptance'), stage('Design', 40, 'milestone'), stage('Delivery', 30, 'date', addDays(validDays + 30))],
    sections: [
      {
        pid: uuid(),
        heading: 'About this work',
        body: `<p>${title}: design, build and launch, followed by a short period of fixes at no extra charge.</p>`,
      },
    ],
    terms: companies.current().defaultTerms,
    show: { company: true, certificates: true, bank: true, signature: true },
  })

  type Seed = {
    client: string
    title: string
    currency: string
    amounts: number[]
    validDays: number
    issued?: number
    opened?: number
    withdrawn?: boolean
    failed?: boolean
    token?: string
  }

  function seed({ client, title, currency, amounts, validDays, issued = 1, opened = 0, withdrawn, failed, token }: Seed, age: number) {
    const profile = byName(client)
    const document = sample(
      profile.pid,
      title,
      currency,
      validDays,
      amounts.map((amount, index) =>
        index === 0 ? line(title, 1, 'fixed', amount, currency, '<p>Up to ten pages, mobile first.</p>') : line('Maintenance', 4, 'month', amount, currency),
      ),
    )
    const quote: Stored = { pid: uuid(), revision: 1, updatedBy: context.actor(), clientPid: profile.pid, versions: [], draft: document, opened: { count: 0 }, activity: [] }
    if (issued) {
      for (let version = 1; version <= issued; version++) {
        const earlier = version < issued
        quote.draft = earlier ? { ...document, lines: document.lines.map((item) => ({ ...item, rate: Math.round(item.rate * 0.93) })) } : document
        issue(quote)
        quote.versions.at(-1)!.issuedAt = ago(age + (issued - version) * 3)
      }
      quote.activity = [
        { pid: uuid(), at: ago(age), kind: 'sent', version: issued, to: profile.email, delivery: failed ? 'failed' : 'sent', by: context.actor() },
        { pid: uuid(), at: ago(age + issued), kind: 'numbered', by: context.actor() },
      ]
      if (opened) {
        quote.opened = { count: opened, at: ago(Math.max(0, age - 1), 2) }
        quote.activity.unshift({ pid: uuid(), at: quote.opened.at!, kind: 'opened' })
      }
      if (token) quote.link = viewLink(token, document.validUntil)
      if (withdrawn) {
        quote.withdrawn = true
        quote.link = undefined
        quote.activity.unshift({ pid: uuid(), at: ago(Math.max(0, age - 2)), kind: 'withdrawn', by: context.actor() })
      }
    }
    quotes.unshift(quote)
    return quote
  }

  const seeds: Seed[] = [
    { client: 'Juniper Freight', title: 'Tracking portal', currency: 'USD', amounts: [4_200], validDays: -40 },
    { client: 'Saffron Kitchens', title: 'Ordering app', currency: 'INR', amounts: [185_000], validDays: -22 },
    { client: 'Orchid Health', title: 'Appointment system', currency: 'INR', amounts: [96_000, 4_000], validDays: -6 },
    { client: 'Tideline Studio', title: 'Brand site', currency: 'USD', amounts: [1_800], validDays: 12, withdrawn: true },
    { client: 'Atlas Surveying', title: 'Field data tool', currency: 'EUR', amounts: [2_600], validDays: -3 },
    { client: 'Northwind Labs', title: 'Analytics dashboard', currency: 'USD', amounts: [3_500], validDays: 3 },
    { client: 'Marigold Exports', title: 'Catalogue website', currency: 'INR', amounts: [45_000], validDays: 18, failed: true },
    { client: 'Nordlys Design', title: 'Portfolio relaunch', currency: 'EUR', amounts: [2_100, 150], validDays: 25, opened: 1 },
    { client: 'Asha Studio', title: 'Shop website', currency: 'INR', amounts: [40_000, 5_000], validDays: 15, issued: 2, opened: 3, token: 'sample-quotation-0012-open' },
  ]
  const issuedSeeds = seeds.map((item, index) => seed(item, seeds.length - index))
  issuedSeeds.forEach((quote, index) => (quote.number = `Q-${String(index + (index === issuedSeeds.length - 1 ? 4 : 1)).padStart(4, '0')}`))

  const taken = new Set<string>()
  for (const project of projects.list()) {
    if (taken.size === 3) break
    const profile = profiles.find((item) => item.pid === project.client.pid)
    if (!profile || taken.has(profile.pid)) continue
    taken.add(profile.pid)
    const quote = seed({ client: profile.legalName, title: project.name, currency: project.currency, amounts: [project.agreedAmount / minorUnits(project.currency)], validDays: 5 }, 30 + taken.size)
    quote.number = `Q-${String(8 + taken.size).padStart(4, '0')}`
    quote.acceptance = { at: ago(28 + taken.size).slice(0, 10), version: 1, by: context.actor(), how: 'purchase_order', reference: `PO-${120 + taken.size}` }
    quote.project = { pid: project.pid, name: project.name }
    quote.activity.unshift({ pid: uuid(), at: ago(28 + taken.size), kind: 'accepted', by: context.actor() })
    project.quotation = { pid: quote.pid, number: quote.number }
  }
  sequence = 13

  const leadSeeds: [title: string, client: string | undefined, contact: string, source: Lead['source'], status: LeadStatus, value: number, currency: string, age: number][] = [
    ['School ERP', 'Meher Works', 'Meher Irani', 'tender', 'talking', 240_000, 'INR', 2],
    ['Shop website', 'Asha Studio', 'Asha Rao', 'referral', 'quoted', 60_000, 'INR', 5],
    ['Booking site', undefined, 'Paul Varghese', 'website', 'new', 35_000, 'INR', 0],
    ['Municipal grievance portal', undefined, 'R. Chakraborty', 'gem', 'new', 410_000, 'INR', 1],
    ['Analytics dashboard', 'Northwind Labs', 'Jonas Berg', 'website', 'quoted', 3_500, 'USD', 7],
    ['Catalogue website', 'Marigold Exports', 'Sunita Ghosh', 'referral', 'quoted', 45_000, 'INR', 9],
    ['Mobile app estimate', undefined, 'Helen Marsh', 'other', 'talking', 5_000, 'GBP', 12],
    ['Field data tool', 'Atlas Surveying', 'Fatima Zahra', 'website', 'won', 2_600, 'EUR', 20],
    ['Clinic website', 'Palm Grove Clinics', 'Omar Said', 'referral', 'won', 90_000, 'INR', 33],
    ['Hosting move', 'Ferrum Robotics', 'Marek Nowak', 'other', 'won', 18_000, 'INR', 45],
    ['Event microsite', 'Mosaic Events', 'Hana Kim', 'website', 'lost', 22_000, 'INR', 25],
    ['Library system', undefined, 'District office', 'tender', 'lost', 300_000, 'INR', 60],
  ]
  for (const [title, client, contactName, source, status, value, currency, age] of leadSeeds) {
    const profile = client ? byName(client) : undefined
    const slug = contactName.toLowerCase().replace(/[^a-z]+/g, '.').replace(/^\.|\.$/g, '')
    leads.push({
      pid: uuid(),
      title,
      source,
      status,
      tenderNumber: source === 'tender' ? 'SAMPLE/TEN/2026/041' : source === 'gem' ? 'GEM/2026/B/0000000' : '',
      contactName,
      email: profile?.email ?? `${slug}@enquiry.example`,
      phone: '',
      country: profile?.country ?? 'IN',
      value: value * minorUnits(currency),
      currency,
      clientPid: profile?.pid,
      lostReason: status === 'lost' ? 'Went with a ready-made product.' : undefined,
      requirements: title === 'School ERP' ? '<h3>What they need</h3><ul><li>Admissions, fees and attendance</li><li>Parent sign-in on mobile</li></ul>' : '',
      files:
        title === 'School ERP'
          ? [{ pid: uuid(), name: 'scope.pdf', size: 1_258_291, addedAt: ago(1), url: URL.createObjectURL(new Blob(['Sample file'])) }]
          : [],
      updatedAt: ago(age, 1),
    })
    if (status === 'quoted') {
      const quote = quotes.find((item) => item.clientPid === profile!.pid)
      if (quote) quote.leadPid = leads.at(-1)!.pid
    }
  }

  const draftFor = (client: string, title: string, currency: string, lines: QuoteLine[], leadTitle?: string) =>
    quotes.unshift({
      pid: uuid(),
      revision: 1,
      updatedBy: context.actor(),
      leadPid: leads.find((item) => item.title === leadTitle)?.pid,
      clientPid: byName(client).pid,
      versions: [],
      draft: sample(byName(client).pid, title, currency, 15, lines),
      opened: { count: 0 },
      activity: [],
    })
  draftFor('Meher Works', 'School ERP', 'USD', [line('School ERP', 1, 'fixed', 3_200, 'USD')], 'School ERP')
  draftFor('Paper Boat Tours', 'Tour booking site', 'INR', [line('Booking website', 1, 'fixed', 55_000, 'INR')])

  const leadView = (lead: StoredLead): Lead => {
    const { clientPid, ...rest } = lead
    const profile = profiles.find((item) => item.pid === clientPid)
    return {
      ...rest,
      client: profile && { pid: profile.pid, name: profile.legalName },
      quotations: quotes.filter((quote) => quote.leadPid === lead.pid).map(summaryOf),
    }
  }

  const viewOfLead = (status: LeadStatus): LeadView => (status === 'won' || status === 'lost' ? status : 'open')
  const paged = <T>(rows: T[], page: number, pageSize: number) => rows.slice((page - 1) * pageSize, page * pageSize)

  function summaryOfClient(profile: Profile): ClientSummary {
    const owed = new Map<string, number>()
    const own = projects.summariesFor(profile.pid)
    for (const project of own) if (project.pending > 0) owed.set(project.currency, (owed.get(project.currency) ?? 0) + project.pending)
    return { ...view(profile), projects: own.length, owed: [...owed].map(([currency, amount]) => ({ currency, amount })) }
  }

  const emailTaken = (email: string, pid?: string) =>
    profiles.find((item) => item.pid !== pid && item.email.toLowerCase() === email.trim().toLowerCase())

  return {
    ...companies.api,

    salesDefaults: () =>
      reply(() => {
        const sender = senderFor(context.mail(), 'sales')
        const { details, defaultTerms } = companies.current()
        return {
          taxRate: context.taxRate(),
          seller: { country: details.country, state: details.state },
          terms: defaultTerms,
          companyName: details.tradeName,
          today: today(),
          sender: sender?.on ? { fromName: sender.fromName, fromAddress: sender.fromAddress } : undefined,
        }
      }, true),

    leads: (query) =>
      reply(() => {
        const all = empty() ? [] : leads
        const counts = { open: 0, won: 0, lost: 0 }
        for (const lead of all) counts[viewOfLead(lead.status)]++
        const search = query.search.trim().toLowerCase()
        const rows = all
          .map((lead) => ({
            ...lead,
            contact: profiles.find((item) => item.pid === lead.clientPid)?.legalName ?? lead.contactName,
          }))
          .filter(
            (lead) =>
              viewOfLead(lead.status) === query.view &&
              (!query.source || lead.source === query.source) &&
              (!search || `${lead.title} ${lead.contact} ${lead.contactName} ${lead.email}`.toLowerCase().includes(search)),
          )
          .sort((a, b) => b.updatedAt.localeCompare(a.updatedAt))
        return { items: paged(rows, query.page, query.pageSize), total: rows.length, totalUnfiltered: all.length, counts }
      }, true),

    lead: (pid) => reply(() => leadView(findLead(pid)), true),

    saveLead: ({ pid, ...input }) =>
      reply(() => {
        if (pid) {
          Object.assign(findLead(pid), input, { updatedAt: new Date().toISOString() })
          return pid
        }
        const lead: StoredLead = { ...input, pid: uuid(), status: 'new', requirements: '', files: [], updatedAt: new Date().toISOString() }
        leads.unshift(lead)
        return lead.pid
      }),

    setLeadStatus: (pid, status, reason) =>
      reply(() => {
        const lead = findLead(pid)
        lead.status = status
        lead.lostReason = status === 'lost' ? reason : undefined
        lead.updatedAt = new Date().toISOString()
      }),

    saveRequirements: (pid, requirements) =>
      reply(() => {
        Object.assign(findLead(pid), { requirements, updatedAt: new Date().toISOString() })
      }),

    addLeadFile: async (pid, file, onProgress) => {
      const stored = await upload(file, onProgress, scenario())
      findLead(pid).files.push({ ...stored, pid: uuid(), addedAt: new Date().toISOString() })
    },

    removeLeadFile: (pid, filePid) =>
      reply(() => {
        const lead = findLead(pid)
        lead.files = lead.files.filter((file) => file.pid !== filePid)
      }),

    salesClients: (query) =>
      reply(() => {
        const search = query.search.trim().toLowerCase()
        const rows = (empty() ? [] : profiles).flatMap((profile): { profile: Profile; match?: ClientSummary['match'] }[] => {
          const organization = organizationOf(profile.pid)
          if (query.account && (query.account === 'yes') !== !!organization) return []
          if (query.status && organization?.status !== query.status) return []
          if (query.attention === 'failed_sign_ins' && !context.failedSignIns.has(profile.pid)) return []
          if (query.attention === 'unverified' && organization?.people[0]?.verified !== false) return []
          if (!search || `${profile.legalName} ${profile.contactName} ${profile.email}`.toLowerCase().includes(search)) return [{ profile, match: undefined }]
          const match = organization && context.matches(organization, search)
          return match ? [{ profile, match }] : []
        })
        rows.sort((a, b) => {
          const order =
            query.sort === 'name'
              ? a.profile.legalName.localeCompare(b.profile.legalName)
              : a.profile.createdAt.localeCompare(b.profile.createdAt)
          return query.descending ? -order : order
        })
        return {
          items: paged(rows, query.page, query.pageSize).map(({ profile, match }) => ({ ...summaryOfClient(profile), match })),
          total: rows.length,
          totalUnfiltered: empty() ? 0 : profiles.length,
        }
      }, true),

    clientOptions: () => reply(() => profiles.map(view).sort((a, b) => a.legalName.localeCompare(b.legalName)), true),

    salesClient: (pid) => reply(() => view(profileOf(pid)), true),

    findClient: (email) =>
      reply(() => {
        const profile = emailTaken(email)
        return profile ? view(profile) : null
      }, true),

    saveSalesClient: ({ pid, ...input }) =>
      reply(() => {
        const taken = emailTaken(input.email, pid)
        if (taken) throw new ApiError('email_in_use', taken.pid)
        if (pid) {
          Object.assign(profileOf(pid), input)
          return pid
        }
        const profile = { ...input, pid: uuid(), createdAt: new Date().toISOString() }
        profiles.push(profile)
        context.clients.push({ pid: profile.pid, name: input.legalName, email: input.email, customer: false })
        return profile.pid
      }),

    clientProjects: (pid) => reply(() => projects.summariesFor(pid), true),

    quotations: (query) =>
      reply(() => {
        const search = query.search.trim().toLowerCase()
        const all = (empty() ? [] : quotes.map(summaryOf)).filter((item) => !query.clientPid || item.clientPid === query.clientPid)
        const counts = Object.fromEntries(quotationViews.map((id) => [id, 0])) as Record<QuotationView, number>
        for (const item of all) counts[viewOf(item.status)]++
        const rows = all.filter(
          (item) =>
            (query.clientPid || viewOf(item.status) === query.view) &&
            (!search || `${item.number ?? ''} ${item.client} ${item.title}`.toLowerCase().includes(search)),
        )
        return { items: paged(rows, query.page, query.pageSize), total: rows.length, totalUnfiltered: all.length, counts }
      }, true),

    quotation: (pid) => reply(() => full(find(pid)), true),

    saveQuotation: ({ pid, revision, leadPid, document }) =>
      reply(() => {
        profileOf(document.clientPid)
        let quote: Stored
        if (pid) {
          quote = find(pid)
          editable(quote)
          if (scenario() === 'stale' || quote.revision !== revision) throw new ApiError('stale', quote.updatedBy)
          touch(quote)
          quote.draft = structuredClone(document)
          if (!quote.versions.length) quote.clientPid = document.clientPid
        } else {
          quote = { pid: uuid(), revision: 1, updatedBy: context.actor(), leadPid, clientPid: document.clientPid, versions: [], draft: structuredClone(document), opened: { count: 0 }, activity: [] }
          quotes.unshift(quote)
        }
        return structuredClone(full(quote))
      }),

    duplicateQuotation: (pid) =>
      reply(() => {
        const source = find(pid)
        const copy: Stored = {
          pid: uuid(),
          revision: 1,
          updatedBy: context.actor(),
          leadPid: source.leadPid,
          clientPid: source.clientPid,
          versions: [],
          draft: { ...structuredClone(source.draft ?? documentOf(source)), validUntil: addDays(15) },
          opened: { count: 0 },
          activity: [],
        }
        quotes.unshift(copy)
        return copy.pid
      }),

    newVersion: (pid) =>
      reply(() => {
        const quote = find(pid)
        editable(quote)
        if (quote.draft) return
        const document = structuredClone(documentOf(quote))
        if (document.validUntil < today()) document.validUntil = addDays(15)
        quote.draft = document
        touch(quote)
      }),

    issueQuotation: (pid) =>
      reply(() => {
        const quote = find(pid)
        editable(quote)
        issue(quote)
        touch(quote)
        return structuredClone(full(quote))
      }),

    sendQuotation: (pid, input) =>
      reply(() => {
        const quote = find(pid)
        editable(quote)
        if (!senderFor(context.mail(), 'sales')?.on) throw new ApiError('no_sender')
        if (scenario() === 'send') throw new ApiError('send_failed')
        if (quote.draft) {
          quote.draft = { ...quote.draft, validUntil: input.validUntil }
          issue(quote)
        }
        const token = quote.link?.url.split('/').at(-1) ?? uuid().replaceAll('-', '')
        quote.link = viewLink(token, input.validUntil)
        quote.withdrawn = false
        note(quote, 'sent', { to: input.to, delivery: 'sent', version: quote.versions.length })
        touch(quote)
      }),

    resendQuotation: (pid, activityPid) =>
      reply(() => {
        const quote = find(pid)
        const item = quote.activity.find((entry) => entry.pid === activityPid)
        if (!item) throw new ApiError('not_found')
        item.delivery = 'sent'
        item.at = new Date().toISOString()
      }),

    revokeViewLink: (pid) =>
      reply(() => {
        const quote = find(pid)
        quote.link = undefined
        note(quote, 'link_revoked')
        touch(quote)
      }),

    createViewLink: (pid) =>
      reply(() => {
        const quote = find(pid)
        editable(quote)
        quote.link = viewLink(uuid().replaceAll('-', ''), documentOf(quote).validUntil)
        note(quote, 'link_created')
        touch(quote)
        return structuredClone(full(quote))
      }),

    withdrawQuotation: (pid) =>
      reply(() => {
        const quote = find(pid)
        editable(quote)
        quote.withdrawn = true
        quote.link = undefined
        quote.draft = undefined
        note(quote, 'withdrawn')
        touch(quote)
      }),

    buildPreview: async (pid) => {
      find(pid)
      await new Promise((resolve) => setTimeout(resolve, scenario() === 'slow' ? 60_000 : 900))
      if (scenario() === 'pdf') throw new ApiError('build_failed', uuid().slice(0, 8).toUpperCase())
      return ''
    },

    recordAcceptance: async (pid, input) => {
      const quote = find(pid)
      editable(quote)
      const version = latest(quote)
      if (!version) throw new ApiError('not_found')
      if (!input.proof && !input.reference.trim()) throw new ApiError('proof_required')
      const { document } = version
      const amounts = stageAmounts(document.stages, version.totals.taxable)
      const instalments = document.stages
        .map((item, index) => ({
          title: item.title,
          amount: amounts[index]!,
          due: item.due === 'acceptance' ? input.date : item.due === 'date' ? item.date : undefined,
        }))
        .filter((item) => item.amount > 0)
      ensureProjectClient(quote.clientPid)
      const projectPid = await projects.createProject(
        {
        client: { pid: quote.clientPid },
        name: input.projectName.trim(),
        currency: document.currency,
        amount: version.totals.taxable,
        instalments,
        taxRate: version.totals.taxable ? Math.round((version.totals.tax * 10_000) / version.totals.taxable) : 0,
        quotation: { pid: quote.pid, number: quote.number! },
        },
        crypto.randomUUID(),
      )
      quote.acceptance = {
        at: input.date,
        version: version.version,
        by: context.actor(),
        how: input.how,
        reference: input.reference.trim() || undefined,
        proof: input.proof?.name,
        note: input.note.trim() || undefined,
      }
      quote.project = { pid: projectPid, name: input.projectName.trim() }
      quote.draft = undefined
      note(quote, 'accepted')
      touch(quote)
      advanceLead(quote.leadPid, 'won')
      return projectPid
    },
  }
}
