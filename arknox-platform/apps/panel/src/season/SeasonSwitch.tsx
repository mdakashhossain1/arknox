import { PauseIcon, PlayIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { m } from '../paraglide/messages'
import { useSeasonSwitch } from './state'

export function SeasonSwitch() {
  const season = useSeasonSwitch()
  if (!season) return null
  const label = season.moving ? m.season_pause() : m.season_play()
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      onClick={season.toggle}
      className="inline-grid size-8 cursor-pointer place-items-center rounded-md outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring"
    >
      <HugeiconsIcon icon={season.moving ? PauseIcon : PlayIcon} className="size-4" aria-hidden="true" />
    </button>
  )
}
