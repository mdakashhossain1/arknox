import { Badge } from '@/components/ui/badge'
import { m } from '../paraglide/messages'

export const SampleMarker = () => (
  <Badge variant="warning" size="lg">
    {m.sample_data()}
  </Badge>
)

export const SampleNotice = ({ text = m.sample_data_text() }: { text?: string }) => (
  <p className="flex flex-wrap items-center gap-2 text-sm text-muted-foreground">
    <SampleMarker />
    {text}
  </p>
)
