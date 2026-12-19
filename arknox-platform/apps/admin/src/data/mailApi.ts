import type { MailApi, MailSettings } from './mail'
import { request } from './staffApi'

const base = '/settings/email'
const done = async (call: Promise<unknown>) => void (await call)
const at = (kind: 'senders' | 'connections', pid: string) => `${base}/${kind}/${encodeURIComponent(pid)}`

export const mailApi: MailApi = {
  mailSettings: () => request<MailSettings>('GET', base),
  saveMailSender: ({ pid, ...input }, code) =>
    done(pid ? request('PATCH', at('senders', pid), { ...input, code }) : request('POST', `${base}/senders`, { ...input, code })),
  setDefaultMailSender: (pid, code) => done(request('POST', `${at('senders', pid)}/default`, { code })),
  removeMailSender: (pid, code) => done(request('POST', `${at('senders', pid)}/delete`, { code })),
  saveMailConnection: ({ pid, ...input }, code) =>
    done(pid ? request('PATCH', at('connections', pid), { ...input, code }) : request('POST', `${base}/connections`, { ...input, code })),
  removeMailConnection: (pid, code) => done(request('POST', `${at('connections', pid)}/delete`, { code })),
  saveMailPurposes: (purposes, code) => done(request('PUT', `${base}/purposes`, { purposes, code })),
  sendTestEmail: (senderPid) => done(request('POST', `${at('senders', senderPid)}/test`)),
}
