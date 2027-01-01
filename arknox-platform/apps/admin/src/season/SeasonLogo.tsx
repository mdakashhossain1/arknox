import { useState } from 'react'
import { cn } from '@/lib/utils'
import { todaysLogoLook } from './state'

const urls = import.meta.glob<string>('../assets/seasons/*-logo-*.webp', { eager: true, query: '?url', import: 'default' })
const art = (look: string, width: number) => urls[`../assets/seasons/${look}-logo-${width}.webp`]

/** The logo; on a look day the season's picture replaces it. */
export function SeasonLogo({ className }: { className?: string }) {
  const look = todaysLogoLook()
  const [failed, setFailed] = useState(false)
  const shown = look && !failed && art(look, 256)

  return (
    <span className={cn('relative inline-flex shrink-0', className)}>
      <img src="/logo-orange.svg" alt="" className={cn('size-full', shown && 'invisible')} />
      {shown && look && (
        <img
          src={art(look, 256)}
          srcSet={`${art(look, 128)} 128w, ${art(look, 256)} 256w`}
          sizes="64px"
          alt=""
          aria-hidden="true"
          decoding="async"
          onError={() => setFailed(true)}
          className="pointer-events-none absolute -start-[6.12%] -top-[7.91%] h-auto w-[112.67%] max-w-none"
        />
      )}
    </span>
  )
}
