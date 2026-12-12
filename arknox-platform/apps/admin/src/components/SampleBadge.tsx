import { TestTube01Icon } from '@hugeicons/core-free-icons'
import { Badge } from '@/components/ui/badge'
import { Tooltip, TooltipPopup, TooltipTrigger } from '@/components/ui/tooltip'
import { m } from '../paraglide/messages'
import { Icon } from './Icon'

export function SampleBadge() {
  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <Badge size="lg" variant="warning" render={<button type="button" />}>
            <Icon icon={TestTube01Icon} />
            <span className="max-sm:sr-only">{m.sample_data()}</span>
          </Badge>
        }
      />
      <TooltipPopup>{m.sample_data_hint()}</TooltipPopup>
    </Tooltip>
  )
}
