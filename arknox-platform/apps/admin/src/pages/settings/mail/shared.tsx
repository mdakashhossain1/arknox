import { PlusSignIcon } from '@hugeicons/core-free-icons'
import { Button } from '@/components/ui/button'
import { Icon } from '../../../components/Icon'
import type { MailEncryption, MailSettings } from '../../../data'
import { m } from '../../../paraglide/messages'

export type MailTab = 'senders' | 'connections' | 'purposes'

export type MailProps = { mail: MailSettings; reload: () => void; onOpenTab: (tab: MailTab) => void }

export const encryptionLabel: Record<MailEncryption, () => string> = {
  ssl: m.mail_encryption_ssl,
  tls: m.mail_encryption_tls,
  none: m.mail_encryption_none,
}

type Props = { title: string; description: string; action: string; disabled?: boolean; onAction: () => void }

export function ListHeading({ title, description, action, disabled, onAction }: Props) {
  return (
    <div className="flex flex-wrap items-end justify-between gap-x-6 gap-y-3">
      <div className="flex min-w-0 flex-col gap-1">
        <h2 className="font-semibold text-base">{title}</h2>
        <p className="max-w-prose text-muted-foreground text-sm">{description}</p>
      </div>
      <Button className="max-sm:w-full" disabled={disabled} onClick={onAction}>
        <Icon icon={PlusSignIcon} />
        {action}
      </Button>
    </div>
  )
}
