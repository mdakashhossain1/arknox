import { useState } from 'react'
import { CardPanel } from '@/components/ui/card'
import { toastManager } from '@/components/ui/toast'
import { Field, FieldLabel } from '@/components/ui/field'
import { Textarea } from '@/components/ui/textarea'
import { CountryField } from '../../../components/CountryField'
import { FileField } from '../../../components/FileField'
import { FormCard } from '../../../components/FormCard'
import { Column } from '../../../components/FormDialog'
import { Section } from '../../../components/Section'
import { SelectField } from '../../../components/SelectField'
import { StateField } from '../../../components/StateField'
import { TextField } from '../../../components/TextField'
import { api, businessTypes, type CompanyDetails, type StoredFile } from '../../../data'
import { fileRules } from '../../../files'
import { businessTypeLabel, errorText } from '../../../labels'
import { m } from '../../../paraglide/messages'
import { useCodeSave } from '../../../useCodeSave'
import { useDraft } from '../../../useDraft'
import { errorCode } from '../../../useLoad'

export function LegalDetails({ details, reload }: { details: CompanyDetails; reload: () => void }) {
  const { draft, set, dirty, commit } = useDraft(details)
  const [ask, codeDialog] = useCodeSave()

  return (
    <>
      <FormCard
        title={m.company_legal()}
        description={m.company_legal_description()}
        dirty={dirty}
        onSave={() =>
          ask(async (code) => {
            await api.saveCompanyDetails(draft, code)
            commit(draft, draft)
            reload()
          })
        }
      >
        <div className="@container">
          <div className="grid items-start gap-5 @lg:grid-cols-2">
            <Column>
              <TextField name="legalName" label={m.client_legal_name()} dir="auto" required value={draft.legalName} onValueChange={(legalName) => set({ legalName })} />
              <TextField name="tradeName" label={m.company_trade_name()} dir="auto" required value={draft.tradeName} onValueChange={(tradeName) => set({ tradeName })} />
              <SelectField
                name="businessType"
                label={m.company_business_type()}
                value={draft.businessType}
                onValueChange={(businessType) => set({ businessType })}
                items={businessTypes.map((value) => ({ value, label: businessTypeLabel[value]() }))}
              />
              <TextField name="website" label={m.company_website()} type="url" dir="ltr" value={draft.website} onValueChange={(website) => set({ website })} />
              <TextField name="email" label={m.email()} type="email" dir="ltr" required value={draft.email} onValueChange={(email) => set({ email })} />
              <TextField name="phone" label={m.phone()} type="tel" dir="ltr" value={draft.phone} onValueChange={(phone) => set({ phone })} />
            </Column>
            <Column>
              <Field name="address">
                <FieldLabel>{m.address()}</FieldLabel>
                <Textarea required dir="auto" rows={3} value={draft.address} onChange={(event) => set({ address: event.target.value })} />
              </Field>
              <TextField name="city" label={m.company_city()} dir="auto" required value={draft.city} onValueChange={(city) => set({ city })} />
              <CountryField name="country" label={m.country()} value={draft.country} onValueChange={(country) => set({ country, state: '' })} />
              <StateField country={draft.country} value={draft.state} onValueChange={(state) => set({ state })} />
              <TextField name="postalCode" label={m.company_postal_code()} dir="ltr" value={draft.postalCode} onValueChange={(postalCode) => set({ postalCode })} />
            </Column>
          </div>
        </div>
      </FormCard>
      {codeDialog}
    </>
  )
}

export function Logo({ logo, reload }: { logo?: StoredFile; reload: () => void }) {
  const [progress, setProgress] = useState<number>()

  async function save(file: File) {
    try {
      await api.saveLogo(file, setProgress)
      toastManager.add({ type: 'success', title: m.saved() })
      reload()
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    }
    setProgress(undefined)
  }

  return (
    <Section title={m.company_logo()} description={m.company_logo_description()}>
      <CardPanel className="flex flex-wrap items-center gap-5">
        <div className="grid size-24 shrink-0 place-items-center overflow-hidden rounded-xl border bg-white p-2">
          {logo ? <img src={logo.url} alt={m.company_logo()} className="max-h-full max-w-full" /> : <span className="text-center text-neutral-500 text-xs">{m.company_no_file()}</span>}
        </div>
        <FileField
          className="min-w-56 flex-1"
          name="logo"
          label={logo ? m.company_replace_logo() : m.company_upload_logo()}
          rule={fileRules.image}
          current={logo?.name}
          progress={progress}
          onValueChange={(file) => file && void save(file)}
        />
      </CardPanel>
    </Section>
  )
}
