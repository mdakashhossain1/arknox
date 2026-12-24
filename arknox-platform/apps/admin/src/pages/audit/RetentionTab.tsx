import { Shield01Icon } from '@hugeicons/core-free-icons'
import { Link } from 'react-router'
import { Button } from '@/components/ui/button'
import { Card, CardDescription, CardHeader, CardPanel, CardTitle } from '@/components/ui/card'
import { Icon } from '../../components/Icon'
import { m } from '../../paraglide/messages'
import { Banners } from './Banners'
import { MonthsCard } from './MonthsCard'
import { RulesCard } from './RulesCard'

export function RetentionTab() {
  return (
    <div className="flex flex-col gap-6">
      <Banners />
      <MonthsCard />
      <RulesCard />
      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2 text-base" render={<h2 />}>
            <Icon icon={Shield01Icon} className="size-4.5" />
            {m.log_trail_title()}
          </CardTitle>
          <CardDescription>{m.log_trail_text()}</CardDescription>
        </CardHeader>
        <CardPanel>
          <Button variant="outline" render={<Link to="/audit" />}>
            {m.log_trail_open()}
          </Button>
        </CardPanel>
      </Card>
    </div>
  )
}
