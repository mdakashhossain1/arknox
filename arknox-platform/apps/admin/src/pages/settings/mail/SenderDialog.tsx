import { useState } from 'react'
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field'
import { Switch } from '@/components/ui/switch'
import { Column, FormDialog } from '../../../components/FormDialog'
import { SelectField } from '../../../components/SelectField'
import { TextField } from '../../../components/TextField'
import { api, type MailSender, type MailSenderInput, type MailSettings } from '../../../data'
import { carriesAccountMail } from '../../../data/mailRules'
import { m } from '../../../paraglide/messages'
import { useCodeSave } from '../../../useCodeSave'

type Props = { mail: MailSettings; sender?: MailSender; onClose: () => void; onSaved: () => void }

export function SenderDialog({ mail, sender, onClose, onSaved }: Props) {
  const [input, setInput] = useState<MailSenderInput>(() => ({
    pid: sender?.pid,
    fromName: sender?.fromName ?? '',
    fromAddress: sender?.fromAddress ?? '',
    replyTo: sender?.replyTo ?? '',
    connection: sender?.connection ?? mail.connections[0]!.pid,
    on: sender?.on ?? true,
  }))
  const set = (changes: Partial<MailSenderInput>) => setInput((current) => ({ ...current, ...changes }))
  const [ask, codeDialog] = useCodeSave()
  const locked = sender ? sender.isDefault || carriesAccountMail(mail, sender) : !mail.senders.length

  return (
    <FormDialog
      wide
      title={sender ? m.mail_sender_edit() : m.mail_sender_add()}
      submitLabel={m.save()}
      done={m.saved()}
      onClose={onClose}
      extra={codeDialog}
      onSubmit={() =>
        ask(async (code) => {
          await api.saveMailSender(input, code)
          onSaved()
          onClose()
        })
      }
    >
      <Column>
        <TextField name="fromName" label={m.mail_from_name()} dir="auto" required value={input.fromName} onValueChange={(fromName) => set({ fromName })} />
        <TextField
          name="fromAddress"
          label={m.mail_from_address()}
          type="email"
          dir="ltr"
          required
          value={input.fromAddress}
          onValueChange={(fromAddress) => set({ fromAddress })}
        />
      </Column>
      <Column>
        <TextField
          name="replyTo"
          label={m.mail_reply_to()}
          hint={m.mail_reply_to_hint()}
          type="email"
          dir="ltr"
          value={input.replyTo}
          onValueChange={(replyTo) => set({ replyTo })}
        />
        <SelectField
          name="connection"
          label={m.mail_connection()}
          value={input.connection}
          onValueChange={(connection) => set({ connection })}
          items={mail.connections.map((item) => ({ value: item.pid, label: item.name }))}
        />
      </Column>
      <Field name="on" className="col-span-full">
        <FieldLabel>
          <Switch checked={input.on} disabled={locked} onCheckedChange={(on) => set({ on })} />
          {m.mail_sender_on()}
        </FieldLabel>
        {locked && <FieldDescription>{m.mail_sender_locked()}</FieldDescription>}
      </Field>
    </FormDialog>
  )
}
