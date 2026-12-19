import { useState } from 'react'
import { Column, FormDialog } from '../../../components/FormDialog'
import { SecretField } from '../../../components/SecretField'
import { SelectField } from '../../../components/SelectField'
import { TextField } from '../../../components/TextField'
import { api, mailEncryptions, type MailConnection, type MailConnectionInput } from '../../../data'
import { m } from '../../../paraglide/messages'
import { useCodeSave } from '../../../useCodeSave'
import { encryptionLabel } from './shared'

type Props = { connection?: MailConnection; onClose: () => void; onSaved: () => void }

export function ConnectionDialog({ connection, onClose, onSaved }: Props) {
  const [input, setInput] = useState<MailConnectionInput>(() => ({
    pid: connection?.pid,
    name: connection?.name ?? '',
    host: connection?.host ?? '',
    port: connection?.port ?? 465,
    encryption: connection?.encryption ?? 'ssl',
    username: connection?.username ?? '',
  }))
  const set = (changes: Partial<MailConnectionInput>) => setInput((current) => ({ ...current, ...changes }))
  const [ask, codeDialog] = useCodeSave()
  const password = connection?.password ?? { set: false }
  // The server asks for the password again before it would go to another server or login.
  const moved =
    !!connection &&
    (input.host.trim().toLowerCase() !== connection.host ||
      input.port !== connection.port ||
      input.username.trim() !== connection.username ||
      input.encryption !== connection.encryption)
  const needsPassword = !password.set || moved

  return (
    <FormDialog
      wide
      title={connection ? m.mail_connection_edit() : m.mail_connection_add()}
      submitLabel={m.save()}
      done={m.saved()}
      onClose={onClose}
      extra={codeDialog}
      onSubmit={() =>
        ask(async (code) => {
          await api.saveMailConnection(input, code)
          onSaved()
          onClose()
        })
      }
    >
      <Column>
        <TextField name="name" label={m.name()} dir="auto" required value={input.name} onValueChange={(name) => set({ name })} />
        <TextField name="host" label={m.mail_host()} dir="ltr" required value={input.host} onValueChange={(host) => set({ host })} />
        <div className="grid grid-cols-[6rem_1fr] items-start gap-3">
          <TextField
            name="port"
            label={m.mail_port()}
            type="number"
            min={1}
            max={65535}
            dir="ltr"
            required
            value={input.port ? String(input.port) : ''}
            onValueChange={(port) => set({ port: Number(port) })}
          />
          <SelectField
            name="encryption"
            label={m.mail_encryption()}
            className="min-w-0"
            value={input.encryption}
            onValueChange={(encryption) => set({ encryption })}
            items={mailEncryptions.map((value) => ({ value, label: encryptionLabel[value]() }))}
          />
        </div>
      </Column>
      <Column>
        <TextField
          name="username"
          label={m.mail_username()}
          dir="ltr"
          autoComplete="off"
          required
          value={input.username}
          onValueChange={(username) => set({ username })}
        />
        <SecretField
          name="password"
          label={m.mail_password()}
          secret={moved ? { set: false } : password}
          value={input.password}
          required={needsPassword}
          onValueChange={(next) => set({ password: next })}
        />
      </Column>
    </FormDialog>
  )
}
