import { Invoice01Icon, UserGroupIcon, Wallet01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useState } from 'react'
import { Link } from 'react-router'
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
      <div className="grid gap-6 lg:grid-cols-2">
      <Section title={m.organization_name()} description={m.your_role({ role: roleLabel[current.role]() })}>
        {canManage(current) ? (
          <Rename key={current.pid} organization={current} />
        ) : (
          <>
            <p className="rounded-lg border bg-muted/40 px-3.5 py-2.5 text-sm font-semibold wrap-anywhere">
              <bdi>{current.name}</bdi>
            </p>
            <p className="text-sm text-muted-foreground">{m.organization_read_only()}</p>
          </>
        )}
      </Section>
      <Section
        title={m.members()}
        description={canManage(current) ? m.members_card_text() : m.members_card_read_only()}
      >
        <Button variant="outline" className="self-start" render={<Link to={`/o/${current.pid}/members`} />}>
          <HugeiconsIcon icon={UserGroupIcon} aria-hidden="true" />
          {m.members_open()}
        </Button>
      </Section>
      {canManage(current) && (
        <Section title={m.billing()} description={m.billing_text()}>
          <div className="flex flex-wrap gap-2">
            <Button variant="outline" render={<Link to={`/o/${current.pid}/balance`} />}>
              <HugeiconsIcon icon={Wallet01Icon} aria-hidden="true" />
              {m.menu_balance()}
            </Button>
            <Button variant="outline" render={<Link to={`/o/${current.pid}/payments`} />}>
              <HugeiconsIcon icon={Invoice01Icon} aria-hidden="true" />
              {m.menu_payments()}
            </Button>
          </div>
        </Section>
      )}
      </div>
    </Page>
  )
}

function Rename({ organization }: { organization: Organization }) {
  const { organizations, setOrganizations, notify } = usePanel()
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
        notify(m.saved(), 'success')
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
