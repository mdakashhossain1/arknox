import { useState } from 'react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Form } from '@/components/ui/form'
import { Spinner } from '@/components/ui/spinner'
import { api, type Organization } from '../api'
import { FormError } from '../auth/parts'
import { m } from '../paraglide/messages'
import { NameField } from '../shell/NameField'
import { Page, Section } from '../shell/Page'
import { canManage, roleLabel, usePanel } from '../shell/panel'
import { normalizeName, useSubmit } from '../useSubmit'
import { Saved } from './Saved'
import { useRoleLost } from './useRoleLost'

export function OrganizationSettings() {
  const { current } = usePanel()
  if (!current) return null

  return (
    <Page title={m.organization_settings()} description={<bdi>{current.name}</bdi>}>
      <div className="grid gap-7 lg:grid-cols-2">
      <Section title={m.organization_name()} description={m.your_role({ role: roleLabel[current.role]() })}>
        {canManage(current) ? (
          <Rename key={current.pid} organization={current} />
        ) : (
          <>
            <p className="rounded-lg border bg-stage px-3.5 py-2.5 font-semibold wrap-anywhere">
              <bdi>{current.name}</bdi>
            </p>
            <p className="text-sm text-muted-foreground">{m.organization_read_only()}</p>
          </>
        )}
      </Section>
      <Section
        title={
          <>
            {m.billing()}
            <Badge variant="outline">{m.planned()}</Badge>
          </>
        }
        description={m.billing_text()}
      >
        {null}
      </Section>
      </div>
    </Page>
  )
}

function Rename({ organization }: { organization: Organization }) {
  const { organizations, setOrganizations } = usePanel()
  const roleLost = useRoleLost()
  const [name, setName] = useState(organization.name)
  const [saved, setSaved] = useState(false)
  const { busy, error, onSubmit } = useSubmit(
    async (fields) => {
      setSaved(false)
      try {
        const renamed = await api<Organization>(`/organizations/${organization.pid}`, 'PATCH', fields)
        setOrganizations(organizations.map((entry) => (entry.pid === renamed.pid ? renamed : entry)))
        setName(renamed.name)
        setSaved(true)
      } catch (cause) {
        if (!roleLost(cause)) throw cause
      }
    },
    { reset: false },
  )

  return (
    <Form className="flex flex-col gap-4" onSubmit={onSubmit}>
      <FormError error={error} />
      <NameField
        label={m.field_name()}
        value={name}
        readOnly={busy}
        onChange={(event) => {
          setName(event.target.value)
          setSaved(false)
        }}
      />
      <div className="flex flex-wrap items-center gap-3">
        <Button type="submit" disabled={busy || normalizeName(name) === organization.name}>
          {busy && <Spinner aria-hidden="true" />}
          {m.save()}
        </Button>
        <Saved>{saved && m.saved()}</Saved>
      </div>
    </Form>
  )
}
