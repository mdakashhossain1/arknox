import { ComputerIcon, SmartPhone01Icon, UserBlock01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useState } from 'react'
import { useNavigate } from 'react-router'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import { formatDateTime, formatList } from '../format'
import { m } from '../paraglide/messages'
import { LoadFailure, Message, Section } from '../shell/Page'
import { SignOutEverywhere } from './SignOutEverywhere'
import { deviceText, isPhone, placeText, type SignIns } from './signIns'

export const signInsId = 'recent-sign-ins'

const FIRST = 5

type Props = { signIns: SignIns; onRetry: () => void }

/** The sign-in before this one, with a link to the whole list; nothing when there is none yet. */
export function LastSignIn({ signIns }: Pick<Props, 'signIns'>) {
  if (signIns.kind !== 'ready') return null
  const last = signIns.items[1]
  if (!last) return null
  return (
    <p className="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm text-muted-foreground">
      <span>
        {m.last_sign_in({
          when: formatDateTime(last.at),
          details: formatList([deviceText(last.device), placeText(last.country)]),
        })}
      </span>
      <a href={`#${signInsId}`} className="font-semibold text-primary hover:underline">
        {m.last_sign_in_link()}
      </a>
    </p>
  )
}

export function SignInsSection({ signIns, onRetry }: Props) {
  const navigate = useNavigate()
  const [shown, setShown] = useState(FIRST)

  return (
    <div id={signInsId} className="scroll-mt-20 lg:col-span-2 xl:col-span-3">
      <Section title={m.recent_sign_ins()} description={m.recent_sign_ins_text()}>
        {signIns.kind === 'loading' ? (
          <div className="flex flex-col gap-3" aria-busy="true">
            {[0, 1, 2].map((row) => (
              <Skeleton key={row} className="h-12 rounded-lg" />
            ))}
          </div>
        ) : signIns.kind === 'failed' ? (
          <LoadFailure message={signIns.error} onRetry={onRetry} />
        ) : signIns.items.length === 0 ? (
          <Message icon={UserBlock01Icon} title={m.signins_empty()}>
            <p className="text-muted-foreground">{m.signins_empty_hint()}</p>
          </Message>
        ) : (
          <ul className="flex flex-col divide-y rounded-lg border" aria-label={m.recent_sign_ins()}>
            {signIns.items.slice(0, shown).map((item, index) => (
              <li key={`${item.at}-${index}`} className="flex items-center gap-3 p-3 sm:px-4">
                <HugeiconsIcon icon={isPhone(item.device) ? SmartPhone01Icon : ComputerIcon} className="size-5 shrink-0 text-muted-foreground" aria-hidden="true" />
                <span className="flex min-w-0 flex-1 flex-col">
                  <span className="font-semibold wrap-anywhere">{deviceText(item.device)}</span>
                  <span className="text-sm text-muted-foreground wrap-anywhere">{placeText(item.country)}</span>
                </span>
                <time dateTime={item.at} className="shrink-0 text-end text-sm text-muted-foreground tabular-nums">
                  {formatDateTime(item.at)}
                </time>
              </li>
            ))}
          </ul>
        )}
        <div className="flex flex-wrap gap-3">
          {signIns.kind === 'ready' && signIns.items.length > shown && (
            <Button variant="outline" onClick={() => setShown((count) => count + FIRST * 2)}>
              {m.signins_show_more()}
            </Button>
          )}
          <Button variant="outline" onClick={() => void navigate('/account', { state: { password: true } })}>
            {m.signins_change_password()}
          </Button>
          <SignOutEverywhere />
        </div>
      </Section>
    </div>
  )
}
