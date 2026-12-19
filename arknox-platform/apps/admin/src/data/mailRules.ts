import { mailPurposes, type MailPurpose, type MailSender, type MailSettings } from './mail'

export const defaultSender = (mail: MailSettings) => mail.senders.find((sender) => sender.isDefault)

export function senderFor(mail: MailSettings, purpose: MailPurpose) {
  const assigned = mail.purposes[purpose]
  if (assigned) return mail.senders.find((sender) => sender.pid === assigned)
  return purpose === 'marketing' ? undefined : defaultSender(mail)
}

export const carriesAccountMail = (mail: MailSettings, sender: MailSender) => senderFor(mail, 'account')?.pid === sender.pid

export const senderInUse = (mail: MailSettings, sender: MailSender) =>
  sender.isDefault || mailPurposes.some((purpose) => mail.purposes[purpose] === sender.pid)

const domain = (sender: MailSender) => sender.fromAddress.split('@')[1]?.toLowerCase()

function marketingIsShared(mail: MailSettings) {
  const news = senderFor(mail, 'marketing')
  if (!news) return false
  const others = [defaultSender(mail), ...mailPurposes.filter((id) => id !== 'marketing').map((id) => senderFor(mail, id))]
  return others.some(
    (other) => other && (other.pid === news.pid || other.connection === news.connection || domain(other) === domain(news)),
  )
}

export function mailProblem(mail: MailSettings) {
  if (mail.senders.length && mail.senders.filter((sender) => sender.isDefault).length !== 1) return 'invalid_request'
  if (defaultSender(mail)?.on === false || senderFor(mail, 'account')?.on === false) return 'sender_must_stay_on'
  if (marketingIsShared(mail)) return 'marketing_not_separate'
}
