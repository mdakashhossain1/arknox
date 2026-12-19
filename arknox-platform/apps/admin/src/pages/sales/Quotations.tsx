import { Add01Icon } from '@hugeicons/core-free-icons'
import { Link } from 'react-router'
import { Button } from '@/components/ui/button'
import { Icon } from '../../components/Icon'
import { m } from '../../paraglide/messages'
import { usePageTitle } from '../../usePageTitle'
import { QuotationTable } from './QuotationTable'
import { SalesHeader, SalesOnly } from './shared'

export function Quotations() {
  usePageTitle(m.sales_tab_quotations())
  return (
    <SalesOnly>
      <SalesHeader tab="quotations">
        <Button render={<Link to="/sales/quotations/new" />}>
          <Icon icon={Add01Icon} />
          {m.quote_new()}
        </Button>
      </SalesHeader>
      <QuotationTable />
    </SalesOnly>
  )
}
