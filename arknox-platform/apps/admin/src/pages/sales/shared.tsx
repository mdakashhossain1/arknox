import { useState, type ReactNode } from 'react'
import { useNavigate } from 'react-router'
import { Tabs, TabsList, TabsTab } from '@/components/ui/tabs'
import { toastManager } from '@/components/ui/toast'
import { ActionDialog, type Action } from '../../components/ActionDialog'
import { PageHeader } from '../../components/PageHeader'
import { api, type QuotationSummary } from '../../data'
import { formatMoney, formatNumber } from '../../format'
import { errorText } from '../../labels'
import { m } from '../../paraglide/messages'
import { can } from '../../permissions'
import { useStaff } from '../../session'
import { errorCode } from '../../useLoad'
import { NotFound } from '../NotFound'

export function SalesOnly({ children }: { children: ReactNode }) {
  return can(useStaff().role, 'billing') ? children : <NotFound />
}

export function SalesHeader({ tab, children }: { tab: 'leads' | 'quotations'; children: ReactNode }) {
  const navigate = useNavigate()
  return (
    <>
      <PageHeader title={m.nav_sales()} description={m.sales_description()}>
        {children}
      </PageHeader>
      <Tabs value={tab} onValueChange={(next) => void navigate(next === 'leads' ? '/sales' : '/sales/quotations')}>
        <div className="border-b">
          <TabsList variant="underline">
            <TabsTab value="leads">{m.sales_tab_leads()}</TabsTab>
            <TabsTab value="quotations">{m.sales_tab_quotations()}</TabsTab>
          </TabsList>
        </div>
      </Tabs>
    </>
  )
}

export function Money({ amount, currency }: { amount: number; currency: string }) {
  return <bdi className="tabular-nums">{formatMoney(amount, currency)}</bdi>
}

export function QuoteNumber({ number, version }: { number?: string; version: number }) {
  if (!number) return <span className="text-muted-foreground">{m.quote_status_draft()}</span>
  return (
    <bdi dir="ltr" className="whitespace-nowrap tabular-nums">
      {number}
      {version > 1 && <span className="text-muted-foreground"> v{formatNumber(version)}</span>}
    </bdi>
  )
}

export function copyText(text: string, done: string = m.copied()) {
  return navigator.clipboard.writeText(text).then(
    () => void toastManager.add({ type: 'success', title: done }),
    () => void toastManager.add({ type: 'error', title: m.copy_failed() }),
  )
}

export const downloadUnavailable = () => void toastManager.add({ type: 'info', title: m.quote_pdf_unavailable() })

/** Downloads an issued version's PDF; without one, says there is none yet. */
export function downloadPdf(url?: string) {
  if (!url) return downloadUnavailable()
  const link = document.createElement('a')
  link.href = url
  link.rel = 'noopener'
  link.click()
}

export function useQuotationActions(reload: () => void) {
  const navigate = useNavigate()
  const [action, setAction] = useState<Action>()

  async function duplicate(pid: string) {
    try {
      const copy = await api.duplicateQuotation(pid)
      toastManager.add({ type: 'success', title: m.quote_duplicated() })
      void navigate(`/sales/quotations/${copy}/edit`)
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
    }
  }

  const issueAndCopy = (pid: string) =>
    setAction({
      title: m.quote_issue_title(),
      description: m.quote_issue_description(),
      submitLabel: m.quote_issue_copy(),
      reason: false,
      done: m.quote_issued_done(),
      run: async () => {
        await api.issueQuotation(pid)
        const quote = await api.createViewLink(pid)
        if (quote.link) await copyText(quote.link.url, m.quote_link_copied())
        else toastManager.add({ type: 'info', title: m.quote_link_unavailable() })
        reload()
      },
    })

  const copyLink = (pid: string) => api.quotation(pid).then((quote) => (quote.link ? copyText(quote.link.url, m.quote_link_copied()) : undefined))

  const dialog = <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={reload} />

  return { duplicate, issueAndCopy, copyLink: (quote: QuotationSummary) => void copyLink(quote.pid), dialog }
}
