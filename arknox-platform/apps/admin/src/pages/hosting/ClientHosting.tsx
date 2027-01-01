import { Add01Icon, CloudServerIcon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Link, useNavigate } from 'react-router'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { Skeleton } from '@/components/ui/skeleton'
import { Icon } from '../../components/Icon'
import { EmptyState, LoadFailure } from '../../components/states'
import { BillingBadge, ConnectionBadge } from '../../components/status'
import type { Client } from '../../data'
import { hostingApi, summarize } from '../../data/hosting'
import { formatMoney } from '../../format'
import { m } from '../../paraglide/messages'
import { useLoad } from '../../useLoad'
import { SiteDialog } from './SiteDialog'

export function ClientHosting({ client, canEdit }: { client: Client; canEdit: boolean }) {
  const navigate = useNavigate()
  const [adding, setAdding] = useState(false)
  const { data, error, reload } = useLoad(() => hostingApi.hostingSites(client.pid), client.pid)

  const add = canEdit && (
    <Button onClick={() => setAdding(true)}>
      <Icon icon={Add01Icon} />
      {m.hosting_add_site()}
    </Button>
  )

  if (error) {
    return (
      <Card>
        <LoadFailure error={error} onRetry={reload} />
      </Card>
    )
  }
  if (!data) return <Skeleton className="h-40 rounded-2xl" />

  return (
    <>
      {data.length === 0 ? (
        <Card>
          <EmptyState icon={CloudServerIcon} title={m.hosting_empty()} description={m.hosting_empty_hint()}>
            {add}
          </EmptyState>
        </Card>
      ) : (
        <div className="flex flex-col gap-3">
          {add && <div className="flex justify-end">{add}</div>}
          <Card>
            <ul className="divide-y">
              {data.map((site) => {
                const summary = summarize(site)
                return (
                  <li key={site.pid} className="flex flex-wrap items-center justify-between gap-2 px-5 py-3">
                    <Link to={`/hosting/${site.pid}`} className="min-w-0 truncate font-semibold hover:underline">
                      <bdi dir="ltr">{site.host}</bdi>
                    </Link>
                    <span className="flex flex-wrap items-center gap-3 text-sm">
                      <bdi className="tabular-nums">{formatMoney(summary.unpaid, site.currency)}</bdi>
                      <BillingBadge billing={summary.billing} />
                      <ConnectionBadge state={summary.connection} />
                    </span>
                  </li>
                )
              })}
            </ul>
          </Card>
        </div>
      )}
      {adding && <SiteDialog client={client} onClose={() => setAdding(false)} onSaved={(pid) => void navigate(`/hosting/${pid}`)} />}
    </>
  )
}
