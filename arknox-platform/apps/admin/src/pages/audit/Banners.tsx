import { Alert02Icon } from '@hugeicons/core-free-icons'
import { Link } from 'react-router'
import { Alert, AlertAction, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Button } from '@/components/ui/button'
import { Icon } from '../../components/Icon'
import { formatNumber } from '../../format'
import { m } from '../../paraglide/messages'
import { useAuditData } from './auditData'
import { attentionOf } from './months'

type Banner = { key: string; tone: 'error' | 'warning'; title: string; text: string; action: string; to: string }

/** What is wrong with the activity log, most serious first and at most three, never dismissible. */
function useBanners(only?: 'not_recording'): Banner[] {
  const { months, health, now } = useAuditData()
  const list: Banner[] = []
  const lost = health?.writeFailures ?? 0
  if (lost > 0) {
    list.push({
      key: 'not_recording',
      tone: 'error',
      title: m.log_banner_not_recording_title(),
      text: m.log_banner_not_recording_text({ count: formatNumber(lost) }),
      action: m.log_banner_open_operations(),
      to: '/operations',
    })
  }
  if (only || !months.data) return list
  const { failed, overdue, incomplete } = attentionOf(months.data, now)
  const to = (found: typeof failed) => `/audit/retention?month=${found[0]?.month ?? ''}`
  if (failed.length) {
    list.push({ key: 'failed', tone: 'error', title: m.log_banner_failed_title(), text: m.log_banner_failed_text({ count: formatNumber(failed.length) }), action: m.log_banner_show_months(), to: to(failed) })
  }
  if (incomplete.length) {
    list.push({ key: 'incomplete', tone: 'error', title: m.log_banner_incomplete_title(), text: m.log_banner_incomplete_text({ count: formatNumber(incomplete.length) }), action: m.log_banner_show_months(), to: to(incomplete) })
  }
  if (overdue.length) {
    list.push({ key: 'overdue', tone: 'warning', title: m.log_banner_overdue_title(), text: m.log_banner_overdue_text({ count: formatNumber(overdue.length) }), action: m.log_banner_show_months(), to: to(overdue) })
  }
  return list.slice(0, 3)
}

export function Banners({ only }: { only?: 'not_recording' }) {
  const banners = useBanners(only)
  if (!banners.length) return null
  return (
    <div className="flex flex-col gap-2">
      {banners.map((banner) => (
        <Alert key={banner.key} variant={banner.tone}>
          <Icon icon={Alert02Icon} />
          <AlertTitle>{banner.title}</AlertTitle>
          <AlertDescription>{banner.text}</AlertDescription>
          <AlertAction>
            <Button variant="outline" size="sm" render={<Link to={banner.to} />}>
              {banner.action}
            </Button>
          </AlertAction>
        </Alert>
      ))}
    </div>
  )
}
