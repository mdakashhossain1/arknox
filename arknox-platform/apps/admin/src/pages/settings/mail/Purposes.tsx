import { MailAtSign01Icon } from '@hugeicons/core-free-icons'
import { Button } from '@/components/ui/button'
import { CardFrame } from '@/components/ui/card'
import { Select, SelectItem, SelectPopup, SelectTrigger, SelectValue } from '@/components/ui/select'
import { FormCard } from '../../../components/FormCard'
import { EmptyState } from '../../../components/states'
import { api, mailPurposes, type MailAssignments, type MailPurpose } from '../../../data'
import { defaultSender, mailProblem, senderFor } from '../../../data/mailRules'
import { m } from '../../../paraglide/messages'
import { useCodeSave } from '../../../useCodeSave'
import { useDraft } from '../../../useDraft'
import type { MailProps } from './shared'

const text = {
  account: { name: m.mail_purpose_account, hint: m.mail_purpose_account_hint },
  billing: { name: m.mail_purpose_billing, hint: m.mail_purpose_billing_hint },
  hosting: { name: m.mail_purpose_hosting, hint: m.mail_purpose_hosting_hint },
  sales: { name: m.mail_purpose_sales, hint: m.mail_purpose_sales_hint },
  general: { name: m.mail_purpose_general, hint: m.mail_purpose_general_hint },
  marketing: { name: m.mail_purpose_marketing, hint: m.mail_purpose_marketing_hint },
}

const unassigned = 'none'

const assignments = (values: Record<MailPurpose, string>): MailAssignments =>
  Object.fromEntries(Object.entries(values).filter(([, pid]) => pid !== unassigned))

export function Purposes({ mail, reload, onOpenTab }: MailProps) {
  const { draft, dirty, set, commit } = useDraft(
    Object.fromEntries(mailPurposes.map((id) => [id, mail.purposes[id] ?? unassigned])) as Record<MailPurpose, string>,
  )
  const [ask, codeDialog] = useCodeSave()
  const chosen = { ...mail, purposes: assignments(draft) }
  const fallback = defaultSender(mail)

  if (!mail.senders.length) {
    return (
      <CardFrame>
        <div className="rounded-[inherit] bg-card">
          <EmptyState icon={MailAtSign01Icon} title={m.mail_no_senders()} description={m.mail_purposes_empty()}>
            <Button variant="outline" onClick={() => onOpenTab('senders')}>
              {m.mail_tab_senders()}
            </Button>
          </EmptyState>
        </div>
      </CardFrame>
    )
  }

  const items = (purpose: MailPurpose) => [
    {
      value: unassigned,
      label: purpose === 'marketing' ? m.mail_not_sent() : m.mail_use_default({ address: fallback?.fromAddress ?? '' }),
    },
    ...mail.senders.map((sender) => ({
      value: sender.pid,
      label: sender.on ? sender.fromAddress : m.mail_option_off({ address: sender.fromAddress }),
    })),
  ]

  const allowed = (purpose: MailPurpose, pid: string) => !mailProblem({ ...mail, purposes: assignments({ ...draft, [purpose]: pid }) })

  const warning = (purpose: MailPurpose) => {
    const sender = senderFor(chosen, purpose)
    if (!sender) return m.mail_warn_none()
    if (!sender.on) return m.mail_warn_off()
  }

  return (
    <>
      <FormCard
        title={m.mail_tab_purposes()}
        description={m.mail_purposes_description()}
        dirty={dirty}
        onSave={() =>
          ask(async (code) => {
            await api.saveMailPurposes(assignments(draft), code)
            commit(draft, draft)
            reload()
          })
        }
      >
        <ul className="divide-y">
          {mailPurposes.map((purpose) => (
            <li key={purpose} className="flex flex-col gap-2 py-4 first:pt-0 last:pb-0 sm:flex-row sm:items-center sm:gap-4">
              <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                <span className="font-medium text-sm">{text[purpose].name()}</span>
                <span id={`mail-${purpose}-hint`} className="text-muted-foreground text-xs">
                  {text[purpose].hint()}
                </span>
                {warning(purpose) && <span className="text-warning-foreground text-xs">{warning(purpose)}</span>}
              </div>
              <Select items={items(purpose)} value={draft[purpose]} onValueChange={(pid) => set({ [purpose]: pid as string })}>
                <SelectTrigger className="min-w-0 sm:w-72" aria-label={text[purpose].name()} aria-describedby={`mail-${purpose}-hint`}>
                  <SelectValue />
                </SelectTrigger>
                <SelectPopup alignItemWithTrigger={false}>
                  {items(purpose).map((item) => (
                    <SelectItem key={item.value} value={item.value} disabled={!allowed(purpose, item.value)}>
                      {item.label}
                    </SelectItem>
                  ))}
                </SelectPopup>
              </Select>
            </li>
          ))}
        </ul>
      </FormCard>
      {codeDialog}
    </>
  )
}
