import { useNavigate, useParams } from 'react-router'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsList, TabsPanel, TabsTab } from '@/components/ui/tabs'
import { PageHeader } from '../../components/PageHeader'
import { LoadFailure } from '../../components/states'
import { api } from '../../data'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { useLoad } from '../../useLoad'
import { useTabInView } from '../../useTabInView'
import { usePageTitle } from '../../usePageTitle'
import { NotFound } from '../NotFound'
import { Company } from './Company'
import { Email } from './Email'
import { General } from './General'
import { Identity } from './Identity'
import { Payments } from './Payments'
import { SignInMethods } from './SignInMethods'
import { Tax } from './Tax'

const sections = [
  { id: 'general', label: m.settings_general, Panel: General },
  { id: 'company', label: m.settings_company, Panel: Company },
  { id: 'email', label: m.settings_email, Panel: Email },
  { id: 'sign-in', label: m.settings_sign_in, Panel: SignInMethods },
  { id: 'payments', label: m.settings_payments, Panel: null },
  { id: 'identity', label: m.settings_identity, Panel: null },
  { id: 'tax', label: m.settings_tax, Panel: Tax },
]

export function Settings() {
  const { section = 'general' } = useParams()
  const staff = useStaff()

  if (!can(staff.role, 'manage_settings') || !sections.some(({ id }) => id === section)) return <NotFound />

  return <Sections section={section} />
}

function Sections({ section }: { section: string }) {
  const navigate = useNavigate()
  const { data, error, reload } = useLoad(api.settings, 'settings')
  usePageTitle(m.settings_title())
  const tabBar = useTabInView(section)

  return (
    <div className="flex w-full flex-col gap-6">
      <PageHeader title={m.settings_title()} description={m.settings_description()} />
      <Tabs value={section} onValueChange={(next) => void navigate(next === 'general' ? '/settings' : `/settings/${next}`)}>
        <div ref={tabBar} className="overflow-x-auto overflow-y-hidden border-b">
          <TabsList variant="underline">
            {sections.map(({ id, label }) => (
              <TabsTab key={id} value={id}>
                {label()}
              </TabsTab>
            ))}
          </TabsList>
        </div>
        {sections.map(({ id, Panel }) => (
          <TabsPanel key={id} value={id} className="flex flex-col gap-6 pt-4">
            {/* Payments reads the API host's settings itself, not the sample settings. */}
            {!Panel ? (
              id === section && (id === 'identity' ? <Identity /> : <Payments />)
            ) : error ? (
              <LoadFailure error={error} onRetry={reload} />
            ) : data ? (
              <Panel settings={data} reload={reload} />
            ) : (
              <>
                <Skeleton className="h-72 rounded-2xl" />
                <Skeleton className="h-48 rounded-2xl" />
              </>
            )}
          </TabsPanel>
        ))}
      </Tabs>
    </div>
  )
}
