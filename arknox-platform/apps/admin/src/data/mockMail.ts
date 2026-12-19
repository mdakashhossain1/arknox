import { mailPurposes, type MailApi, type MailSettings } from './mail'
import { mailProblem, senderInUse } from './mailRules'
import { ApiError } from './types'

type Context = {
  state: { mail: MailSettings }
  reply: <T>(value: () => T) => Promise<T>
  checkCode: (code: string) => void
  uuid: () => string
  log: () => void
  logTest: () => void
}

const address = /^[^\s@]+@[^\s@]+\.[^\s@]+$/
const day = 86_400_000

export function sampleMail(uuid: () => string, ago: (milliseconds: number) => string, empty: boolean): MailSettings {
  if (empty) return { connections: [], senders: [], purposes: {} }
  const main = uuid()
  const bulk = uuid()
  const sender = (fromName: string, fromAddress: string, connection = main) => ({
    pid: uuid(),
    fromName,
    fromAddress,
    replyTo: '',
    connection,
    isDefault: false,
    on: true,
  })
  const noReply = { ...sender('Arknox', 'no-reply@arknox.example'), isDefault: true }
  const billing = sender('Arknox Billing', 'billing@arknox.example')
  const info = { ...sender('Arknox', 'info@arknox.example'), replyTo: 'support@arknox.example' }
  const news = { ...sender('Arknox News', 'news@news.arknox.example', bulk), on: false }
  return {
    connections: [
      {
        pid: main,
        name: 'Main server',
        host: 'smtp.mail.example',
        port: 465,
        encryption: 'ssl',
        username: 'no-reply@arknox.example',
        password: { set: true, updatedAt: ago(52 * day) },
        lastSend: { at: ago(day / 8), ok: true },
      },
      {
        pid: bulk,
        name: 'Bulk server',
        host: 'smtp.bulk.example',
        port: 587,
        encryption: 'tls',
        username: 'news@news.arknox.example',
        password: { set: true, updatedAt: ago(9 * day) },
      },
    ],
    senders: [noReply, billing, info, news],
    purposes: { account: noReply.pid, billing: billing.pid, sales: info.pid, general: info.pid, marketing: news.pid },
  }
}

function found<T extends { pid: string }>(items: T[], pid: string) {
  const item = items.find((entry) => entry.pid === pid)
  if (!item) throw new ApiError('not_found')
  return item
}

export function mailApi({ state, reply, checkCode, uuid, log, logTest }: Context): MailApi {
  const change = (code: string, apply: (mail: MailSettings) => void) =>
    reply(() => {
      checkCode(code)
      const next = structuredClone(state.mail)
      apply(next)
      const problem = mailProblem(next)
      if (problem) throw new ApiError(problem)
      state.mail = next
      log()
    })

  return {
    saveMailSender: ({ pid, ...input }, code) =>
      change(code, (mail) => {
        const next = { ...input, fromName: input.fromName.trim(), fromAddress: input.fromAddress.trim(), replyTo: input.replyTo.trim() }
        if (!next.fromName || !address.test(next.fromAddress) || (next.replyTo && !address.test(next.replyTo))) {
          throw new ApiError('invalid_request')
        }
        found(mail.connections, next.connection)
        if (pid) Object.assign(found(mail.senders, pid), next)
        else mail.senders.push({ ...next, pid: uuid(), isDefault: !mail.senders.length })
      }),
    setDefaultMailSender: (pid, code) =>
      change(code, (mail) => {
        found(mail.senders, pid)
        for (const sender of mail.senders) sender.isDefault = sender.pid === pid
      }),
    removeMailSender: (pid, code) =>
      change(code, (mail) => {
        if (senderInUse(mail, found(mail.senders, pid))) throw new ApiError('sender_in_use')
        mail.senders = mail.senders.filter((sender) => sender.pid !== pid)
      }),
    saveMailConnection: ({ pid, password, ...input }, code) =>
      change(code, (mail) => {
        const current = pid ? found(mail.connections, pid) : undefined
        const next = { ...input, name: input.name.trim(), host: input.host.trim(), username: input.username.trim() }
        const portValid = Number.isInteger(next.port) && next.port > 0 && next.port <= 65_535
        const stored = password ? { set: true, updatedAt: new Date().toISOString() } : current?.password
        if (!next.name || !next.host || !next.username || !portValid || !stored) throw new ApiError('invalid_request')
        if (current) Object.assign(current, next, { password: stored, lastSend: undefined })
        else mail.connections.push({ ...next, pid: uuid(), password: stored })
      }),
    removeMailConnection: (pid, code) =>
      change(code, (mail) => {
        found(mail.connections, pid)
        if (mail.senders.some((sender) => sender.connection === pid)) throw new ApiError('connection_in_use')
        mail.connections = mail.connections.filter((connection) => connection.pid !== pid)
      }),
    saveMailPurposes: (assignments, code) =>
      change(code, (mail) => {
        mail.purposes = {}
        for (const purpose of mailPurposes) {
          const pid = assignments[purpose]
          if (pid) mail.purposes[purpose] = found(mail.senders, pid).pid
        }
      }),
    sendTestEmail: (senderPid) =>
      reply(() => {
        const connection = found(state.mail.connections, found(state.mail.senders, senderPid).connection)
        const ok = !connection.host.startsWith('bounce')
        connection.lastSend = { at: new Date().toISOString(), ok }
        if (!ok) throw new ApiError('send_failed')
        logTest()
      }),
  }
}
