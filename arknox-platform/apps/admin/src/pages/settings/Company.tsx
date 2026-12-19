import { Card } from '@/components/ui/card'
import { Skeleton } from '@/components/ui/skeleton'
import { LoadFailure } from '../../components/states'
import { api } from '../../data'
import { useLoad } from '../../useLoad'
import { LegalDetails, Logo } from './company/Details'
import { Registrations } from './company/Registrations'
import { Bank, DefaultTerms, SignatureCard } from './company/Signature'

export function Company() {
  const { data, error, reload } = useLoad(api.company, 'company')

  if (error) {
    return (
      <Card>
        <LoadFailure error={error} onRetry={reload} />
      </Card>
    )
  }
  if (!data) {
    return (
      <div className="flex flex-col gap-6" aria-busy="true">
        <Skeleton className="h-96 rounded-2xl" />
        <Skeleton className="h-64 rounded-2xl" />
      </div>
    )
  }

  return (
    <>
      <LegalDetails details={data.details} reload={reload} />
      <Logo logo={data.logo} reload={reload} />
      <Registrations registrations={data.registrations} reload={reload} />
      <Bank bank={data.bank} reload={reload} />
      <SignatureCard signature={data.signature} reload={reload} />
      <DefaultTerms terms={data.defaultTerms} reload={reload} />
    </>
  )
}
