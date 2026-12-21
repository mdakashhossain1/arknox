import { Fragment, useState } from 'react'
import { Button } from '@/components/ui/button'
import { CardPanel } from '@/components/ui/card'
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field'
import { Switch } from '@/components/ui/switch'
import { FileField } from '../../../components/FileField'
import { FormCard } from '../../../components/FormCard'
import { RichTextEditor } from '../../../components/RichTextEditor'
import { Section } from '../../../components/Section'
import { TextField } from '../../../components/TextField'
import { api, type Company, type Signature } from '../../../data'
import { fileRules } from '../../../files'
import { m } from '../../../paraglide/messages'
import { useCodeSave } from '../../../useCodeSave'
import { useDraft } from '../../../useDraft'
import { BankSheet } from './BankSheet'

export function Bank({ bank, reload }: { bank: Company['bank']; reload: () => void }) {
  const [ask, codeDialog] = useCodeSave()
  const [editing, setEditing] = useState(false)
  const parts = [
    bank.bankName && <bdi className="font-semibold">{bank.bankName}</bdi>,
    bank.accountEnding && m.company_account_ending({ digits: `\u2066${bank.accountEnding}\u2069` }),
    bank.code && <bdi dir="ltr">{bank.code}</bdi>,
  ].filter(Boolean)

  return (
    <Section title={m.company_bank()} description={m.company_bank_description()}>
      <CardPanel className="flex flex-col gap-4 text-sm">
        <div className="flex flex-wrap items-center justify-between gap-3">
          {parts.length ? (
            <p>
              {parts.map((part, index) => (
                <Fragment key={index}>
                  {index > 0 && ', '}
                  {part}
                </Fragment>
              ))}
            </p>
          ) : (
            <p className="text-muted-foreground">{m.company_no_bank()}</p>
          )}
          <Button variant="outline" size="sm" onClick={() => setEditing(true)}>
            {parts.length ? m.edit() : m.company_bank_add()}
          </Button>
        </div>
        {parts.length > 0 && (
          <Field name="bank">
            <FieldLabel>
              <Switch
                checked={bank.show}
                onCheckedChange={(show) =>
                  void ask(async (code) => {
                    await api.saveBankOnDocuments(show, code)
                    reload()
                  })
                }
              />
              {m.company_show_on_documents()}
            </FieldLabel>
          </Field>
        )}
        {parts.length > 0 && (
          <Field name="bank-clients">
            <FieldLabel>
              <Switch
                checked={bank.clients}
                onCheckedChange={(show) =>
                  void ask(async (code) => {
                    await api.saveBankForClients(show, code)
                    reload()
                  })
                }
              />
              {m.company_show_to_clients()}
            </FieldLabel>
            <FieldDescription>{m.company_show_to_clients_hint()}</FieldDescription>
          </Field>
        )}
        <BankSheet open={editing} onOpenChange={setEditing} onSaved={reload} />
        {codeDialog}
      </CardPanel>
    </Section>
  )
}

export function SignatureCard({ signature, reload }: { signature: Signature; reload: () => void }) {
  const { image, ...fields } = signature
  const { draft, set, dirty, commit } = useDraft(fields)
  const [upload, setUpload] = useState<File>()
  const [remove, setRemove] = useState(false)
  const [round, setRound] = useState(0)
  const [ask, codeDialog] = useCodeSave()

  return (
    <>
      <FormCard
        title={m.company_signature()}
        description={m.company_signature_description()}
        dirty={dirty || !!upload || remove}
        onSave={() =>
          ask(async (code) => {
            await api.saveSignature({ ...draft, upload, remove: remove && !upload }, code)
            commit(draft)
            setUpload(undefined)
            setRemove(false)
            setRound((value) => value + 1)
            reload()
          })
        }
      >
        <div className="flex flex-wrap items-center gap-4">
          <div className="grid h-20 w-48 place-items-center overflow-hidden rounded-xl border bg-white p-2">
            {image && !remove ? (
              <img src={image.url} alt={m.company_signature()} className="max-h-full max-w-full" />
            ) : (
              <span className="text-neutral-500 text-xs">{m.company_no_file()}</span>
            )}
          </div>
          {image && (
            <Button variant="outline" size="sm" aria-pressed={remove} onClick={() => setRemove((value) => !value)}>
              {remove ? m.company_keep_signature() : m.remove()}
            </Button>
          )}
        </div>
        <FileField key={round} name="signature" label={m.company_signature_image()} rule={fileRules.image} current={image?.name} onValueChange={setUpload} />
        <TextField name="signer" label={m.name()} dir="auto" required value={draft.name} onValueChange={(name) => set({ name })} />
        <TextField name="role" label={m.company_signer_role()} dir="auto" required value={draft.role} onValueChange={(role) => set({ role })} />
        <Field name="show">
          <FieldLabel>
            <Switch checked={draft.show} onCheckedChange={(show) => set({ show })} />
            {m.company_show_on_documents()}
          </FieldLabel>
        </Field>
      </FormCard>
      {codeDialog}
    </>
  )
}

export function DefaultTerms({ terms, reload }: { terms: string; reload: () => void }) {
  const { draft, set, dirty, commit } = useDraft({ terms })

  return (
    <FormCard
      title={m.company_default_terms()}
      description={m.company_default_terms_description()}
      dirty={dirty}
      onSave={async () => {
        await api.saveDefaultTerms(draft.terms)
        commit(draft)
        reload()
      }}
    >
      <RichTextEditor label={m.quote_terms_text()} value={terms} onValueChange={(value) => set({ terms: value })} />
    </FormCard>
  )
}
