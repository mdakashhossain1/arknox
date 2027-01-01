import { useState } from 'react'
import { AttentionStrip } from '../attention/AttentionStrip'
import { IdentityNotice } from '../identity/Notice'
import { m } from '../paraglide/messages'
import { usePanel } from '../shell/panel'
import { usePageTitle } from '../usePageTitle'
import { ProductMap } from './ProductMap'
import { TourRunner } from '../tour/TourRunner'
import { StartHere } from './StartHere'

function greeting(hour: number) {
  if (hour >= 5 && hour < 12) return m.greeting_morning
  return hour >= 12 && hour < 17 ? m.greeting_afternoon : m.greeting_evening
}

export function Home() {
  const { user } = usePanel()
  usePageTitle(m.menu_home())
  const [hour] = useState(() => new Date().getHours())
  const [firstName] = user.name.trim().split(/\s+/)

  return (
    <div className="mx-auto flex w-full max-w-400 flex-col gap-9 sm:gap-14">
      <div className="flex flex-col gap-6 sm:gap-9">
        <h1 className="text-[1.75rem] leading-tight font-bold tracking-tight break-words sm:text-[2.125rem]">
          {greeting(hour)({ name: firstName })}
        </h1>
        <AttentionStrip />
        <IdentityNotice />
        <StartHere />
        <TourRunner />
      </div>
      <ProductMap />
    </div>
  )
}
