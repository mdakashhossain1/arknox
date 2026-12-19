import type { MailSettings } from './mail'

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
