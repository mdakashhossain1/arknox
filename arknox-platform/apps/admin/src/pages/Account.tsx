import { Key01Icon, SmartPhone01Icon } from '@hugeicons/core-free-icons'
import { useState, type ReactNode } from 'react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { CardPanel } from '@/components/ui/card'
import { Skeleton } from '@/components/ui/skeleton'
import { PasswordField } from '../auth/PasswordField'
import { FormCard } from '../components/FormCard'
import { Icon } from '../components/Icon'
import { PageHeader } from '../components/PageHeader'
import { LoadFailure } from '../components/states'
import { Section } from '../components/Section'
import { TextField } from '../components/TextField'
import { api } from '../data'
import { formatDate, formatNumber } from '../format'
import { roleLabel } from '../labels'
import { m } from '../paraglide/messages'
import { useSession, useStaff } from '../session'
import { useDraft } from '../useDraft'
import { useLoad } from '../useLoad'
import { usePageTitle } from '../usePageTitle'
import { TwoFactorDialog, type TwoFactorTask } from './TwoFactorDialog'

export function Account() {
  const { data, error, reload } = useLoad(api.account, 'account')
  const [task, setTask] = useState<TwoFactorTask>()
  usePageTitle(m.account_title())

  return (
    <div className="flex w-full flex-col gap-6">
      <PageHeader title={m.account_title()} description={m.account_description()} />
      <Profile />
      {error ? (
        <LoadFailure error={error} onRetry={reload} />
      ) : !data ? (
        <>
          <Skeleton className="h-80 rounded-2xl" />
          <Skeleton className="h-48 rounded-2xl" />
        </>
      ) : (
        <>
          <Password key={data.passwordChangedAt} changedAt={data.passwordChangedAt} reload={reload} />
          <Section
            title={m.two_factor_title()}
            description={m.two_factor_required()}
            aside={<Badge variant="success">{m.two_factor_on()}</Badge>}
          >
            <CardPanel>
              <ul className="divide-y rounded-lg border">
                <Method
                  icon={<Icon icon={SmartPhone01Icon} className="size-4.5" />}
                  title={m.authenticator_app()}
                  detail={m.authenticator_since({ date: formatDate(data.authenticatorSince) })}
                >
                  <Button variant="outline" size="sm" onClick={() => setTask('authenticator')}>
                    {m.authenticator_move()}
                  </Button>
                </Method>
                <Method
                  icon={<Icon icon={Key01Icon} className="size-4.5" />}
                  title={m.backup_codes()}
                  detail={m.backup_left({ count: formatNumber(data.backupCodesLeft) })}
                >
                  <Button variant="outline" size="sm" onClick={() => setTask('codes')}>
                    {m.backup_new()}
                  </Button>
                </Method>
              </ul>
            </CardPanel>
          </Section>
        </>
      )}
      <TwoFactorDialog task={task} onClose={() => setTask(undefined)} onDone={reload} />
    </div>
  )
}

function Method({ icon, title, detail, children }: { icon: ReactNode; title: string; detail: string; children: ReactNode }) {
  return (
    <li className="flex flex-wrap items-center gap-3 p-3">
      <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-muted">{icon}</span>
      <span className="flex min-w-0 flex-1 flex-col text-sm">
        <span className="font-medium">{title}</span>
        <span className="text-muted-foreground text-xs">{detail}</span>
      </span>
      {children}
    </li>
  )
}

function Profile() {
  const staff = useStaff()
  const { setSession } = useSession()
  const { draft, dirty, set, commit } = useDraft({ name: staff.name })

  async function save() {
    setSession(await api.updateProfile(draft.name.trim()))
    commit({ name: draft.name.trim() }, draft)
  }

  return (
    <FormCard title={m.profile_title()} description={m.profile_description()} dirty={dirty} onSave={save}>
      <TextField
        name="name"
        label={m.name()}
        dir="auto"
        autoComplete="name"
        required
        maxLength={80}
        value={draft.name}
        onValueChange={(name) => set({ name })}
      />
      <div className="grid items-start gap-5 sm:grid-cols-2">
        <TextField name="email" label={m.email()} hint={m.profile_email_hint()} dir="ltr" readOnly value={staff.email} />
        <TextField name="role" label={m.column_role()} readOnly value={roleLabel[staff.role]()} />
      </div>
    </FormCard>
  )
}

const blank = { current: '', next: '', confirm: '' }

function Password({ changedAt, reload }: { changedAt: string; reload: () => void }) {
  const { draft, dirty, set, commit } = useDraft(blank)

  async function save() {
    await api.changePassword(draft.current, draft.next)
    commit(blank, draft)
    reload()
  }

  return (
    <FormCard
      title={m.password_title()}
      description={m.password_last_changed({ date: formatDate(changedAt) })}
      dirty={dirty}
      submitLabel={m.password_change()}
      done={m.password_updated()}
      onSave={save}
    >
      <PasswordField
        name="current"
        label={m.password_current()}
        autoComplete="current-password"
        value={draft.current}
        onValueChange={(current) => set({ current })}
      />
      <div className="grid items-start gap-5 sm:grid-cols-2">
        <PasswordField
          name="next"
          label={m.new_password()}
          hint={m.password_hint()}
          isNew
          value={draft.next}
          onValueChange={(next) => set({ next })}
        />
        <PasswordField
          name="confirm"
          label={m.password_confirm()}
          isNew
          value={draft.confirm}
          validate={(value) => (value === draft.next ? null : m.password_mismatch())}
          onValueChange={(confirm) => set({ confirm })}
        />
      </div>
    </FormCard>
  )
}
