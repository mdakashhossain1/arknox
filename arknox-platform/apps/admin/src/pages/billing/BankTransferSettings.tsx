import { useState } from 'react'
import { Link } from 'react-router'
import { CardPanel } from '@/components/ui/card'
import { Label } from '@/components/ui/label'
import { Switch } from '@/components/ui/switch'
import { ActionDialog, type Action } from '../../components/ActionDialog'
import { MethodName } from '../../components/MethodName'
import { Section } from '../../components/Section'
import { api, type BankTransfer } from '../../data'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { useStaff } from '../../session'

/**
 * Whether clients may report a bank transfer for staff to approve. The account itself is edited in
 * Settings > Company; clients see it only while it is shown to them there.
 */
export function BankTransferSettings({ bankTransfer, reload }: { bankTransfer: BankTransfer; reload: () => void }) {
  const { role } = useStaff()
  const owner = can(role, 'manage_settings')
  const [action, setAction] = useState<Action>()
  const filled = !!bankTransfer.accountNumber.trim()
  const ending = bankTransfer.accountNumber.slice(-4)

  function change(on: boolean) {
    setAction({
      title: on ? m.client_transfers_on_title() : m.client_transfers_off_title(),
      description: on ? m.client_transfers_on_text() : m.client_transfers_off_text(),
      submitLabel: on ? m.client_transfers_turn_on() : m.client_transfers_turn_off(),
      destructive: !on,
      reason: false,
      code: true,
      done: m.saved(),
      run: async ({ code }) => {
        await api.saveClientTransfers(on, code)
        reload()
      },
    })
  }

  return (
    <>
      <Section title={<MethodName method="bank_transfer" />} description={m.client_transfers_description()}>
        <CardPanel className="flex flex-col gap-4">
          <p className="text-sm">
            {filled ? (
              <bdi>{m.client_transfers_account({ bank: bankTransfer.bankName || bankTransfer.holder, ending })}</bdi>
            ) : (
              m.client_transfers_no_account()
            )}{' '}
            {owner && (
              <Link to="/settings/company" className="font-medium text-primary hover:underline">
                {m.client_transfers_edit_account()}
              </Link>
            )}
          </p>
          <Label className="flex items-center justify-between gap-4">
            <span className="flex flex-col gap-1">
              {m.client_transfers_switch()}
              <span className="font-normal text-muted-foreground text-sm">{m.client_transfers_switch_hint()}</span>
            </span>
            <Switch checked={bankTransfer.on} disabled={!owner || (!filled && !bankTransfer.on)} onCheckedChange={change} />
          </Label>
          {!owner && <p className="text-muted-foreground text-sm">{m.client_transfers_owner_only()}</p>}
        </CardPanel>
      </Section>
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={() => {}} />
    </>
  )
}
