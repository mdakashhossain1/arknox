import { Calendar03Icon } from '@hugeicons/core-free-icons'
import { Button } from '@/components/ui/button'
import { EmptyState } from '../components/states'
import { m } from '../paraglide/messages'
import { describeRange } from './describeRange'
import type { RangeState } from './useRange'

/** An empty result inside a range: says which days were searched and offers a wider range. */
export function RangeEmpty({ state, what, className }: { state: RangeState; what: string; className?: string }) {
  const { range } = state
  const lastYear = range.preset !== 'last_year' && state.allowed.includes('last_year')
  const allTime = range.preset !== 'all_time' && state.allowed.includes('all_time')

  return (
    <EmptyState icon={Calendar03Icon} title={what} description={m.range_empty_text({ dates: describeRange(range) })} className={className}>
      {(lastYear || allTime) && (
        <div className="flex flex-wrap justify-center gap-2">
          {lastYear && (
            <Button variant="outline" onClick={() => state.setPreset('last_year')}>
              {m.range_show_last_year()}
            </Button>
          )}
          {allTime && (
            <Button variant="outline" onClick={() => state.setPreset('all_time')}>
              {m.range_show_all_time()}
            </Button>
          )}
        </div>
      )}
    </EmptyState>
  )
}
