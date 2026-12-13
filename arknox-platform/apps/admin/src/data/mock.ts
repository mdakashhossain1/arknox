import { gateways } from '../gateways'
import {
  ApiError,
  type AdminApi,
  type ApiKey,
  type AuditAction,
  type AuditEvent,
  type Client,
  type Member,
  type OrganizationDetail,
  type OrganizationSummary,
  type Session,
  type Staff,
  type Secret,
  type Settings,
} from './types'
import { balanceApi, balanceBook } from './mockBalance'
import { hostingApi } from './mockHosting'
import { projectsApi } from './mockProjects'

const scenario = () => new URLSearchParams(location.search).get('mock')

let seed = 7
const random = () => (seed = (seed * 48271) % 2147483647) / 2147483647
const between = (min: number, max: number) => min + Math.floor(random() * (max - min + 1))
const pick = <T>(list: readonly T[]) => list[Math.floor(random() * list.length)]!

const hex = (length: number) => Array.from({ length }, () => between(0, 15).toString(16)).join('')
const uuid = () => `${hex(8)}-${hex(4)}-4${hex(3)}-a${hex(3)}-${hex(12)}`

const minute = 60_000
const hour = 60 * minute
const day = 24 * hour
const now = Date.now()
const ago = (ms: number) => new Date(now - ms).toISOString()
const address = () => `${pick(['203.0.113', '198.51.100', '192.0.2'])}.${between(2, 250)}`
const prefix = () =>
  `ak_${Array.from({ length: 7 }, () => pick('ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnpqrstuvwxyz23456789'.split(''))).join('')}`

const companies = [
  ['Asha Studio', 'Asha Rao', 'asha'],
  ['Meher Works', 'Meher Irani', 'meher'],
  ['Northwind Labs', 'Jonas Berg', 'jonas'],
  ['Qamar Trading', 'Layla Haddad', 'layla'],
  ['Kestrel Analytics', 'Tom Okafor', 'tom'],
  ['Sakura Systems', 'Yui Tanaka', 'yui'],
  ['Andes Cloudworks', 'Lucía Fernández', 'lucia'],
  ['Blue Lantern Media', 'Priya Nair', 'priya'],
  ['Ferrum Robotics', 'Marek Nowak', 'marek'],
  ['Palm Grove Clinics', 'Omar Said', 'omar'],
  ['Juniper Freight', 'Grace Mwangi', 'grace'],
  ['Cobalt Learning', 'Étienne Moreau', 'etienne'],
  ['Saffron Kitchens', 'Vikram Sethi', 'vikram'],
  ['Harbor & Pine', 'Sofia Lindqvist', 'sofia'],
  ['Zephyr Payments', 'Daniel Cohen', 'daniel'],
  ['Orchid Health', 'Mei Lin', 'mei'],
  ['Tideline Studio', 'Noah Williams', 'noah'],
  ['Atlas Surveying', 'Fatima Zahra', 'fatima'],
  ['Copper Kettle Co', 'Ivan Petrov', 'ivan'],
  ['Lumen Architects', 'Chiara Romano', 'chiara'],
  ['Banyan Software', 'Arjun Mehta', 'arjun'],
  ['Fjord Logistics', 'Ingrid Solheim', 'ingrid'],
  ['Mosaic Events', 'Hana Kim', 'hana'],
  ['Redwood Legal', 'Marcus Reed', 'marcus'],
] as const

const heads = ['Amber', 'Birch', 'Cedar', 'Delta', 'Ember', 'Falcon', 'Granite', 'Horizon', 'Indigo', 'Jasper', 'Kite', 'Linden'] as const
const tails = ['Labs', 'Studio', 'Systems', 'Works', 'Digital', 'Foods', 'Partners', 'Energy'] as const
const givenNames = ['Aisha', 'Bruno', 'Chen', 'Dalia', 'Emil', 'Farah', 'Gustavo', 'Helin', 'Ibrahim', 'Jia', 'Kamal', 'Lena'] as const
const familyNames = ['Khan', 'Silva', 'Wei', 'Haddad', 'Novak', 'Osei', 'Yilmaz', 'Larsen'] as const

const generated = Array.from({ length: 96 }, (_, i) => {
  const given = givenNames[(i * 5) % givenNames.length]!
  return [
    `${heads[i % heads.length]} ${tails[(i + Math.floor(i / heads.length)) % tails.length]}`,
    `${given} ${familyNames[(i * 3) % familyNames.length]}`,
    given.toLowerCase(),
  ] as const
})

const roster = ['Ravi', 'Nina', 'Sam', 'Aiko', 'Leo', 'Zara', 'Kofi', 'Elif', 'Mateo', 'Anya'] as const

const joined: number[] = []

const organizations: OrganizationDetail[] = [...companies, ...generated].map(([name, ownerName, handle], index) => {
  const domain = `${name.toLowerCase().replace(/[^a-z]+/g, '')}.example`
  const age = 210 * day * (index / 120) ** 1.15 + between(2, 20) * hour
  const people: Member[] = [
    {
      pid: uuid(),
      name: ownerName,
      email: `${handle}@${domain}`,
      role: 'owner',
      verified: index % 7 !== 3,
      lastSignInAt: ago(between(1, 200) * hour),
    },
    ...Array.from({ length: between(0, 4) }, (_, i): Member => {
      const person = roster[(index + i * 3) % roster.length]!
      const signedIn = random() > 0.2
      return {
        pid: uuid(),
        name: person,
        email: `${person.toLowerCase()}@${domain}`,
        role: i === 0 ? 'admin' : 'member',
        verified: signedIn,
        lastSignInAt: signedIn ? ago(between(2, 600) * hour) : undefined,
      }
    }),
  ]
  joined.push(now - age, ...people.slice(1).map(() => now - random() * age))
  const keys: ApiKey[] = Array.from({ length: index % 9 === 4 ? 0 : between(1, 4) }, (_, i) => {
    const created = between(1, Math.max(2, Math.floor(age / day))) * day
    const revoked = i > 1 && random() > 0.4
    return {
      pid: uuid(),
      name: ['Production', 'Staging', 'CI pipeline', 'Local development'][i]!,
      prefix: prefix(),
      createdAt: ago(Math.min(created, age)),
      lastUsedAt: random() > 0.15 ? ago(between(1, 90) * hour) : undefined,
      revokedAt: revoked ? ago(between(1, 20) * day) : undefined,
    }
  })
  const suspended = index === 1 || index === 14
  return {
    pid: uuid(),
    name,
    owner: { name: ownerName, email: people[0]!.email },
    members: people.length,
    activeKeys: keys.filter((key) => !key.revokedAt).length,
    createdAt: ago(age),
    status: suspended ? 'suspended' : 'active',
    suspension: suspended
      ? { reason: 'Unusual request volume from a leaked key. Waiting for the owner to reply.', by: 'Riya Sharma', at: ago(2 * day) }
      : undefined,
    people,
    keys,
  }
})

const failedSignInOrganizations = new Set([organizations[3]!.pid, organizations[8]!.pid, organizations[12]!.pid])

const team: Staff[] = [
  { pid: uuid(), name: 'Riya Sharma', email: 'riya@arknox.example', role: 'owner', status: 'active', twoFactor: true, lastSignInAt: ago(12 * minute), invitedAt: ago(120 * day) },
  { pid: uuid(), name: 'Sam Carter', email: 'sam@arknox.example', role: 'support', status: 'active', twoFactor: true, lastSignInAt: ago(3 * hour), invitedAt: ago(64 * day) },
  { pid: uuid(), name: 'Nadia Karim', email: 'nadia@arknox.example', role: 'finance', status: 'active', twoFactor: true, lastSignInAt: ago(2 * day), invitedAt: ago(41 * day) },
  { pid: uuid(), name: 'Diego Alvarez', email: 'diego@arknox.example', role: 'support', status: 'disabled', twoFactor: true, lastSignInAt: ago(33 * day), invitedAt: ago(90 * day) },
  { pid: uuid(), name: '', email: 'kenji@arknox.example', role: 'support', status: 'invited', twoFactor: false, invitedAt: ago(5 * hour) },
]
const me = team[0]!

const staffActor = (person: Staff) => ({ pid: person.pid, name: person.name || person.email, kind: 'staff' as const })
const customerActor = (person: Member) => ({ pid: person.pid, name: person.name, kind: 'customer' as const })
const ref = (organization: OrganizationDetail) => ({ pid: organization.pid, name: organization.name })

const events: AuditEvent[] = []
function record(event: Omit<AuditEvent, 'pid' | 'at'> & { at?: string }) {
  events.unshift({ pid: uuid(), at: new Date().toISOString(), ...event })
}

for (let i = 0; i < 140; i++) {
  const organization = pick(organizations)
  const person = pick(organization.people)
  const action = pick<AuditAction>([
    'sign_in', 'sign_in', 'sign_in', 'sign_in', 'key_created', 'key_created', 'sign_in_failed', 'password_changed',
    'password_reset', 'organization_renamed', 'key_revoked',
  ])
  events.push({
    pid: uuid(),
    at: ago(i * 2.7 * hour + between(1, 90) * minute),
    actor: customerActor(person),
    action,
    organization: action.startsWith('sign_in') || action.startsWith('password') ? undefined : ref(organization),
    target: action.startsWith('key') ? (organization.keys[0]?.prefix ?? prefix()) : undefined,
    ip: i > 120 ? undefined : address(),
  })
}

const staffEvent = (at: number, person: Staff, action: AuditAction, rest: Partial<AuditEvent>) =>
  events.push({ pid: uuid(), at: ago(at), actor: staffActor(person), action, ip: '203.0.113.7', ...rest })

staffEvent(18 * minute, me, 'key_revoked', { organization: ref(organizations[0]!), target: organizations[0]!.keys[0]?.prefix, reason: 'The key was posted in a public repository.' })
staffEvent(2 * hour, team[1]!, 'verification_resent', { organization: ref(organizations[3]!), target: organizations[3]!.owner.email, reason: 'Support request: the first email never arrived.' })
staffEvent(5 * hour, me, 'staff_invited', { target: 'kenji@arknox.example', reason: 'Joining the support rota.' })
staffEvent(26 * hour, team[1]!, 'password_reset_sent', { organization: ref(organizations[7]!), target: organizations[7]!.owner.email, reason: 'Owner asked for a reset after losing the password manager.' })
staffEvent(2 * day, me, 'organization_suspended', { organization: ref(organizations[1]!), reason: organizations[1]!.suspension!.reason })
staffEvent(6 * day, me, 'organization_suspended', { organization: ref(organizations[14]!), reason: 'Chargeback dispute under review.' })
staffEvent(33 * day, me, 'staff_disabled', { target: 'diego@arknox.example', reason: 'Left the team.' })
events.sort((a, b) => b.at.localeCompare(a.at))

const dateOf = (time: number) => new Date(time).toISOString().slice(0, 10)
const signUps = Array.from({ length: 90 }, (_, i) => {
  const date = dateOf(now - (89 - i) * day)
  return { date, count: joined.filter((time) => dateOf(time) === date).length }
})

const settings: Settings = {
  maintenance: { on: false, title: 'We will be back shortly', message: '<p>Arknox is being updated. Please try again in a few minutes.</p>' },
  links: [
    { pid: uuid(), platform: 'linkedin', url: 'https://www.linkedin.com/company/arknox-example', active: true },
    { pid: uuid(), platform: 'x', url: 'https://x.com/arknox_example', active: true },
    { pid: uuid(), platform: 'youtube', url: 'https://www.youtube.com/@arknox-example', active: false },
  ],
  mail: {
    host: 'smtp.mail.example',
    port: 587,
    encryption: 'tls',
    username: 'mailer@arknox.example',
    password: { set: true, updatedAt: ago(52 * day) },
    fromName: 'Arknox',
    fromAddress: 'no-reply@arknox.example',
  },
  google: { on: false, clientId: '', clientSecret: { set: false } },
  botCheck: { required: true, siteKey: '0x4AAAAAAA-sample-site-key', secretKey: { set: true, updatedAt: ago(18 * day) } },
  taxRate: 1800,
  gateways: gateways.map((definition) => ({
    id: definition.id,
    on: definition.id === 'razorpay',
    mode: definition.id === 'razorpay' ? ('live' as const) : ('test' as const),
    international: definition.id === 'razorpay',
    secrets: Object.fromEntries(
      definition.fields.map((field) => [field.key, definition.id === 'razorpay' ? { set: true, updatedAt: ago(40 * day) } : { set: false }]),
    ),
  })),
  gatewayOrder: { domestic: gateways.map((item) => item.id), international: gateways.map((item) => item.id) },
}

const account = { passwordChangedAt: ago(73 * day), authenticatorSince: ago(120 * day) }

const replaced = (current: Secret, value?: string): Secret => (value ? { set: true, updatedAt: new Date().toISOString() } : current)

const changed = (section: string) => record({ actor: staffActor(me), action: 'settings_updated', target: section, ip: '203.0.113.7' })

function newCodes() {
  const letters = 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789'.split('')
  const block = () => Array.from({ length: 4 }, () => pick(letters)).join('')
  return Array.from({ length: 10 }, () => `${block()}-${block()}`)
}

const sessionKey = 'arknox.admin.mock-session'
const idleLimit = 30 * minute
let codeFailures = 0
let backupCodesLeft = 10

function readSession(): Session {
  const step = sessionStorage.getItem(sessionKey)
  if (step === 'ready') return { step, staff: me, expiresAt: Date.now() + idleLimit }
  return { step: step === 'code' || step === 'setup' ? step : 'anonymous' }
}

function writeSession(step: Session['step']) {
  sessionStorage.setItem(sessionKey, step)
  return readSession()
}

async function reply<T>(value: () => T, read = false): Promise<T> {
  const mode = scenario()
  await new Promise((resolve) => setTimeout(resolve, mode === 'slow' ? 60_000 : 280))
  if (mode === 'error') throw new ApiError('network')
  const result = value()
  return read ? structuredClone(result) : result
}

const find = (pid: string) => {
  const organization = organizations.find((item) => item.pid === pid)
  if (!organization) throw new ApiError('not_found')
  return organization
}

const summary = ({ people, keys, suspension: _suspension, ...rest }: OrganizationDetail): OrganizationSummary => ({
  ...rest,
  members: people.length,
  activeKeys: keys.filter((key) => !key.revokedAt).length,
})

function findMember(pid: string) {
  for (const organization of organizations) {
    const person = organization.people.find((item) => item.pid === pid)
    if (person) return { organization, person }
  }
  throw new ApiError('not_found')
}

function needCode(code: string) {
  if (!/^\d{6}$/.test(code)) throw new ApiError('invalid_code')
}

function approvedAmount(claimed: number, received?: number, code = '') {
  if (received === undefined || !Number.isInteger(received) || received <= 0) throw new ApiError('invalid_amount')
  if (received > claimed) {
    if (me.role !== 'owner') throw new ApiError('owner_only')
    needCode(code)
  }
  return received
}

const clients: Client[] = organizations
  .filter((organization) => organization.status === 'active')
  .map((organization) => ({ pid: organization.pid, name: organization.name, email: organization.owner.email, customer: true }))

const book = balanceBook(uuid)

export const mockApi: AdminApi = {
  ...hostingApi({
    book,
    approvedAmount,
    reply,
    uuid,
    now,
    scenario,
    clients,
    taxRate: () => settings.taxRate,
    actor: () => me.name,
    log: (entry) => record({ actor: staffActor(me), ip: '203.0.113.7', ...entry }),
  }),
  ...balanceApi({
    book,
    approvedAmount,
    reply,
    checkCode: needCode,
    uuid,
    now,
    scenario,
    clients,
    actor: () => me.name,
    log: (entry) => record({ actor: staffActor(me), ip: '203.0.113.7', ...entry }),
  }),
  ...projectsApi({
    book,
    approvedAmount,
    reply,
    checkCode: needCode,
    uuid,
    now,
    scenario,
    clients,
    taxRate: () => settings.taxRate,
    actor: () => me.name,
    log: (entry) => record({ actor: staffActor(me), ip: '203.0.113.7', ...entry }),
  }),
  saveGateway: (id, { secrets, ...input }) =>
    reply(() => {
      const gateway = settings.gateways.find((item) => item.id === id)!
      const fields = gateways.find((item) => item.id === id)!.fields
      const next = {
        ...gateway,
        ...input,
        secrets: Object.fromEntries(fields.map(({ key }) => [key, replaced(gateway.secrets[key] ?? { set: false }, secrets[key])])),
      }
      if (next.on && !fields.every(({ key }) => next.secrets[key]?.set)) throw new ApiError('keys_missing')
      Object.assign(gateway, next)
      changed(id)
    }),
  saveGatewayOrder: (region, order) =>
    reply(() => {
      settings.gatewayOrder[region] = [...order]
      changed('gateway order')
    }),
  saveTaxRate: (rate) =>
    reply(() => {
      if (!Number.isInteger(rate) || rate < 0 || rate > 10_000) throw new ApiError('invalid_amount')
      settings.taxRate = rate
      changed('tax')
    }),

  session: async () => readSession(),

  signIn: () =>
    reply(() => {
      if (scenario() === 'invalid') throw new ApiError('invalid_credentials')
      if (scenario() === 'locked') throw new ApiError('too_many_attempts')
      return writeSession('code')
    }),
  invite: (token) =>
    reply(() => {
      if (token === 'expired') throw new ApiError('invite_expired')
      return { email: 'kenji@arknox.example' }
    }),
  acceptInvite: () => reply(() => writeSession('setup')),
  twoFactorSecret: () =>
    reply(() => ({
      secret: 'JBSWY3DPEHPK3PXP',
      uri: 'otpauth://totp/Arknox%20Admin:kenji%40arknox.example?secret=JBSWY3DPEHPK3PXP&issuer=Arknox%20Admin',
    })),
  confirmTwoFactor: (code) =>
    reply(() => {
      needCode(code)
      if (readSession().step === 'ready') {
        account.authenticatorSince = new Date().toISOString()
        backupCodesLeft = 10
        record({ actor: staffActor(me), action: 'authenticator_changed', ip: '203.0.113.7' })
      }
      return { backupCodes: newCodes() }
    }),

  settings: () => reply(() => (scenario() === 'empty' ? { ...settings, links: [] } : settings), true),
  saveMaintenance: (input) =>
    reply(() => {
      settings.maintenance = { ...input }
      changed('maintenance')
    }),
  saveSocialLink: ({ pid, ...input }) =>
    reply(() => {
      const link = settings.links.find((item) => item.pid === pid)
      if (link) Object.assign(link, input)
      else settings.links.push({ pid: uuid(), ...input })
      changed('social links')
    }),
  removeSocialLink: (pid) =>
    reply(() => {
      settings.links = settings.links.filter((item) => item.pid !== pid)
      changed('social links')
    }),
  saveMail: ({ password, ...input }) =>
    reply(() => {
      settings.mail = { ...input, password: replaced(settings.mail.password, password) }
      changed('email')
    }),
  sendTestEmail: (to) =>
    reply(() => {
      if (to.startsWith('bounce')) throw new ApiError('send_failed')
      record({ actor: staffActor(me), action: 'test_email_sent', target: to, ip: '203.0.113.7' })
    }),
  saveGoogle: ({ clientSecret, ...input }) =>
    reply(() => {
      settings.google = { ...input, clientSecret: replaced(settings.google.clientSecret, clientSecret) }
      changed('Google sign-in')
    }),
  saveBotCheck: ({ secretKey, ...input }) =>
    reply(() => {
      settings.botCheck = { ...input, secretKey: replaced(settings.botCheck.secretKey, secretKey) }
      changed('bot check')
    }),

  account: () => reply(() => ({ ...account, backupCodesLeft })),
  updateProfile: (name) =>
    reply(() => {
      me.name = name
      record({ actor: staffActor(me), action: 'profile_updated', ip: '203.0.113.7' })
      return readSession()
    }),
  changePassword: (current, next) =>
    reply(() => {
      if (scenario() === 'invalid') throw new ApiError('wrong_password')
      if (current === next) throw new ApiError('same_password')
      account.passwordChangedAt = new Date().toISOString()
      record({ actor: staffActor(me), action: 'password_changed', ip: '203.0.113.7' })
    }),
  checkOwnCode: (code) => reply(() => needCode(code)),
  replaceBackupCodes: (code) =>
    reply(() => {
      needCode(code)
      backupCodesLeft = 10
      record({ actor: staffActor(me), action: 'backup_codes_replaced', ip: '203.0.113.7' })
      return { backupCodes: newCodes() }
    }),
  finishTwoFactor: () => reply(() => writeSession('ready')),
  verifyCode: (code) =>
    reply(() => {
      const backup = /^[A-Z0-9]{4}-?[A-Z0-9]{4}$/i.test(code) && !/^\d{6}$/.test(code)
      if (codeFailures >= 5) throw new ApiError('too_many_attempts')
      if (!backup && !/^\d{6}$/.test(code)) {
        codeFailures++
        throw new ApiError('invalid_code')
      }
      codeFailures = 0
      return { session: writeSession('ready'), backupCodesLeft: backup ? --backupCodesLeft : undefined }
    }),
  extendSession: async () => readSession(),
  signOut: async () => {
    sessionStorage.removeItem(sessionKey)
  },

  overview: () =>
    reply(() => {
      const empty = scenario() === 'empty'
      const since = ago(day)
      const lastDay = events.filter((event) => event.at >= since)
      return {
        totals: {
          users: joined.length,
          organizations: organizations.length,
          activeKeys: organizations.reduce((sum, item) => sum + item.keys.filter((key) => !key.revokedAt).length, 0),
        },
        lastDay: {
          signUps: joined.filter((time) => time >= now - day).length,
          keysCreated: lastDay.filter((event) => event.action === 'key_created').length,
          keysRevoked: lastDay.filter((event) => event.action === 'key_revoked').length,
        },
        signUps,
        attention: empty
          ? { failedSignIns: 0, unverified: 0, suspended: 0 }
          : {
              failedSignIns: failedSignInOrganizations.size,
              unverified: organizations.filter((item) => !item.people[0]!.verified).length,
              suspended: organizations.filter((item) => item.status === 'suspended').length,
            },
        recent: empty ? [] : events.filter((event) => event.actor.kind === 'staff').slice(0, 6),
      }
    }, true),

  organizations: (query) =>
    reply(() => {
      const all = scenario() === 'empty' ? [] : organizations
      const search = query.search.trim().toLowerCase()
      const rows = all.flatMap((organization): OrganizationSummary[] => {
        if (query.status && organization.status !== query.status) return []
        if (query.attention === 'failed_sign_ins' && !failedSignInOrganizations.has(organization.pid)) return []
        if (query.attention === 'unverified' && organization.people[0]!.verified) return []
        const row = summary(organization)
        if (!search || row.name.toLowerCase().includes(search)) return [row]
        const email = organization.people.find((person) => person.email.toLowerCase().includes(search))?.email
        if (email) return [{ ...row, match: { kind: 'email', value: email } }]
        const key = organization.keys.find((item) => item.prefix.toLowerCase().includes(search))
        return key ? [{ ...row, match: { kind: 'prefix', value: key.prefix } }] : []
      })
      rows.sort((a, b) => {
        const [x, y] = [a[query.sort], b[query.sort]]
        const order = typeof x === 'number' ? x - (y as number) : x.localeCompare(y as string)
        return query.descending ? -order : order
      })
      const start = (query.page - 1) * query.pageSize
      return { items: rows.slice(start, start + query.pageSize), total: rows.length, totalUnfiltered: all.length }
    }, true),

  organization: (pid) =>
    reply(() => {
      const organization = find(pid)
      return { ...organization, ...summary(organization) }
    }, true),

  organizationActivity: (pid, scope) =>
    reply(() => {
      const people = new Set(find(pid).people.map((person) => person.pid))
      return events
        .filter((event) =>
          scope === 'sign_ins'
            ? people.has(event.actor.pid) && event.action.startsWith('sign_in')
            : event.organization?.pid === pid,
        )
        .slice(0, 20)
    }, true),

  suspend: (pid, reason) =>
    reply(() => {
      const organization = find(pid)
      organization.status = 'suspended'
      organization.suspension = { reason, by: me.name, at: new Date().toISOString() }
      record({ actor: staffActor(me), action: 'organization_suspended', organization: ref(organization), reason, ip: '203.0.113.7' })
    }),
  unsuspend: (pid, reason) =>
    reply(() => {
      const organization = find(pid)
      organization.status = 'active'
      organization.suspension = undefined
      record({ actor: staffActor(me), action: 'organization_unsuspended', organization: ref(organization), reason, ip: '203.0.113.7' })
    }),
  revokeKey: (organizationPid, keyPid, reason) =>
    reply(() => {
      const organization = find(organizationPid)
      const key = organization.keys.find((item) => item.pid === keyPid)
      if (!key || key.revokedAt) throw new ApiError('already_revoked')
      key.revokedAt = new Date().toISOString()
      record({ actor: staffActor(me), action: 'key_revoked', organization: ref(organization), target: key.prefix, reason, ip: '203.0.113.7' })
    }),
  resendVerification: (pid) =>
    reply(() => {
      const { organization, person } = findMember(pid)
      record({ actor: staffActor(me), action: 'verification_resent', organization: ref(organization), target: person.email, ip: '203.0.113.7' })
    }),
  sendPasswordReset: (pid) =>
    reply(() => {
      const { organization, person } = findMember(pid)
      record({ actor: staffActor(me), action: 'password_reset_sent', organization: ref(organization), target: person.email, ip: '203.0.113.7' })
    }),

  staff: () => reply(() => (scenario() === 'empty' ? [me] : team), true),
  inviteStaff: (email, role, code) =>
    reply(() => {
      needCode(code)
      if (team.some((person) => person.email.toLowerCase() === email.toLowerCase())) throw new ApiError('already_invited')
      team.push({ pid: uuid(), name: '', email, role, status: 'invited', twoFactor: false, invitedAt: new Date().toISOString() })
      record({ actor: staffActor(me), action: 'staff_invited', target: email, ip: '203.0.113.7' })
      if (email.startsWith('bounce')) throw new ApiError('email_failed')
    }),
  changeStaff: (pid, change, reason, code) =>
    reply(() => {
      needCode(code)
      const index = team.findIndex((person) => person.pid === pid)
      const person = team[index]
      if (!person) throw new ApiError('not_found')
      const actions = {
        role: 'staff_role_changed',
        reset_two_factor: 'staff_two_factor_reset',
        disable: 'staff_disabled',
        enable: 'staff_enabled',
        resend_invite: 'invite_resent',
        cancel_invite: 'invite_cancelled',
      } as const
      if (change.kind === 'role') person.role = change.role
      if (change.kind === 'reset_two_factor') person.twoFactor = false
      if (change.kind === 'disable') person.status = 'disabled'
      if (change.kind === 'enable') person.status = 'active'
      if (change.kind === 'resend_invite') person.invitedAt = new Date().toISOString()
      if (change.kind === 'cancel_invite') team.splice(index, 1)
      record({ actor: staffActor(me), action: actions[change.kind], target: person.email, reason, ip: '203.0.113.7' })
    }),

  audit: (query) =>
    reply(() => {
      const search = query.organization?.trim().toLowerCase()
      const rows = (scenario() === 'empty' ? [] : events).filter(
        (event) =>
          (!query.actor ||
            (query.actor === 'staff' || query.actor === 'customer'
              ? event.actor.kind === query.actor
              : event.actor.pid === query.actor)) &&
          (!query.action || event.action === query.action) &&
          (!search || !!event.organization?.name.toLowerCase().includes(search)) &&
          (!query.from || event.at >= query.from) &&
          (!query.to || event.at <= query.to),
      )
      const start = Number(query.cursor ?? 0)
      const end = start + 20
      return { items: rows.slice(start, end), next: end < rows.length ? String(end) : undefined }
    }, true),
}

clients.forEach((client) => book.settle(client.pid))
