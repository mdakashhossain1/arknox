import {
  File01Icon,
  FileSearchIcon,
  Globe02Icon,
  HelpCircleIcon,
  LanguageSquareIcon,
  NewsIcon,
  SecurityLockIcon,
  ShoppingBag01Icon,
  UserShield01Icon,
} from '@hugeicons/core-free-icons'
import type { IconSvgElement } from '@hugeicons/react'
import { Badge } from '@/components/ui/badge'
import { Icon } from '../components/Icon'
import { m } from '../paraglide/messages'

type Tone = 'success' | 'warning' | 'info' | 'outline'

function Row({ icon, label, status, tone }: { icon: IconSvgElement; label: string; status: string; tone: Tone }) {
  return (
    <div className="flex items-center justify-between gap-3 rounded-lg border bg-background p-3 text-sm">
      <span className="flex min-w-0 items-center gap-2.5 font-medium">
        <span className="grid size-8 shrink-0 place-items-center rounded-lg bg-primary/10 text-primary dark:bg-primary/15">
          <Icon icon={icon} className="size-4.5" />
        </span>
        <span className="truncate">{label}</span>
      </span>
      <Badge size="sm" variant={tone}>
        {status}
      </Badge>
    </div>
  )
}

export function SamplePreview() {
  return (
    <div className="flex max-w-xl flex-col gap-6">
      <figure className="flex flex-col gap-3" aria-label={m.authside_preview_label()}>
        <div className="overflow-hidden rounded-xl border bg-card shadow-sm">
          <div className="flex items-center gap-3 border-b bg-muted px-4 py-2.5">
            <span className="flex gap-1.5" aria-hidden="true">
              <span className="size-2.5 rounded-full bg-muted-foreground/30" />
              <span className="size-2.5 rounded-full bg-muted-foreground/30" />
              <span className="size-2.5 rounded-full bg-muted-foreground/30" />
            </span>
            <span className="font-medium text-muted-foreground text-xs">{m.authside_site()}</span>
            <Badge size="sm" variant="outline" className="ms-auto">
              {m.authside_sample()}
            </Badge>
          </div>
          <div className="flex flex-col gap-2.5 p-4">
            <Row icon={File01Icon} label={m.authside_pages()} status={m.authside_live()} tone="success" />
            <Row icon={NewsIcon} label={m.authside_blog()} status={m.authside_scheduled()} tone="info" />
            <Row icon={HelpCircleIcon} label={m.authside_faq()} status={m.authside_review()} tone="warning" />
            <Row icon={ShoppingBag01Icon} label={m.authside_store()} status={m.authside_live()} tone="success" />
            <div className="flex items-center justify-between gap-3 rounded-lg border border-dashed bg-background p-3 text-sm">
              <span className="flex items-center gap-2 font-medium">
                <Icon icon={Globe02Icon} className="size-4 text-muted-foreground" />
                {m.authside_languages()}
              </span>
              <span className="flex gap-1.5">
                {['EN', 'हि', 'ع'].map((code) => (
                  <Badge key={code} size="sm" variant="outline" translate="no">
                    {code}
                  </Badge>
                ))}
              </span>
            </div>
          </div>
        </div>
        <figcaption className="text-muted-foreground text-xs">{m.authside_caption()}</figcaption>
      </figure>
      <ul className="grid grid-cols-2 gap-4 text-sm">
        {[
          { icon: SecurityLockIcon, label: m.authside_trust_code() },
          { icon: FileSearchIcon, label: m.authside_trust_log() },
          { icon: UserShield01Icon, label: m.authside_trust_roles() },
          { icon: LanguageSquareIcon, label: m.authside_trust_languages() },
        ].map(({ icon, label }) => (
          <li key={label} className="flex items-center gap-3">
            <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-primary/10 text-primary dark:bg-primary/15">
              <Icon icon={icon} className="size-5" />
            </span>
            <span className="font-medium">{label}</span>
          </li>
        ))}
      </ul>
    </div>
  )
}
