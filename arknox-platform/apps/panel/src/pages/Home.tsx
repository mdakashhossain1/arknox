import { Add01Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useState } from 'react'
import { Link } from 'react-router'
import { Button } from '@/components/ui/button'
import { AttentionStrip } from '../attention/AttentionStrip'
import { IdentityPrompt } from '../identity/IdentityPrompt'
import { IdentityNotice } from '../identity/Notice'
import { m } from '../paraglide/messages'
import { canManage, usePanel } from '../shell/panel'
import { TourRunner } from '../tour/TourRunner'
import { usePageTitle } from '../usePageTitle'
import { ProductMap } from './ProductMap'
import { StartHere } from './StartHere'

function greeting(hour: number) {
  if (hour >= 5 && hour < 12) return m.greeting_morning
  return hour >= 12 && hour < 17 ? m.greeting_afternoon : m.greeting_evening
}

export function Home() {
  const { user, current, openAllTools } = usePanel()
  usePageTitle(m.menu_home())
  const [hour] = useState(() => new Date().getHours())
  const [firstName] = user.name.trim().split(/\s+/)
  const manages = !!current && canManage(current)

  return (
    <div className="mx-auto flex w-full max-w-7xl flex-col gap-6">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div className="flex min-w-0 flex-col gap-1">
          <h1 className="text-2xl leading-tight font-bold tracking-tight break-words sm:text-[1.75rem]">
            {greeting(hour)({ name: firstName })}
          </h1>
          {current && (
            <p className="text-sm text-muted-foreground sm:text-[0.9375rem]">
              {manages
                ? m.home_overview_subtitle({ organization: current.name })
                : m.home_member_subtitle({ organization: current.name })}
            </p>
          )}
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <Button variant="outline" onClick={openAllTools}>
            {m.home_explore_tools()}
          </Button>
          {current && manages && (
            <Button render={<Link to={`/o/${current.pid}/balance`} />}>
              <HugeiconsIcon icon={Add01Icon} aria-hidden="true" />
              {m.home_add_balance()}
            </Button>
          )}
        </div>
      </div>

      <div className="flex flex-col gap-3">
        <IdentityNotice />
        <AttentionStrip />
      </div>

      <StartHere />
      <TourRunner />
      <ProductMap />
      <IdentityPrompt />
    </div>
  )
}
