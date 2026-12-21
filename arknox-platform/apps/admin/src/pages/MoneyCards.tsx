import { ArrowRight01Icon, Invoice01Icon, Money03Icon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Link } from 'react-router'
import { Bar, BarChart, CartesianGrid, XAxis, YAxis } from 'recharts'
import { Button } from '@/components/ui/button'
import { Card, CardAction, CardDescription, CardFooter, CardHeader, CardPanel, CardTitle } from '@/components/ui/card'
import { ChartContainer, ChartTooltip, ChartTooltipContent, type ChartConfig } from '@/components/ui/chart'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsList, TabsTab } from '@/components/ui/tabs'
import { Icon } from '../components/Icon'
import { EmptyState, LoadFailure } from '../components/states'
import { api, type ErrorCode, type Revenue } from '../data'
import { formatMoney, formatNumber } from '../format'
import { m } from '../paraglide/messages'
import { getLocale, getTextDirection } from '../paraglide/runtime'
import { useLoad } from '../useLoad'

const ranges = [6, 12] as const
type Range = (typeof ranges)[number]

/** `YYYY-MM` read as that month in UTC. */
const monthDate = (month: string) => Date.UTC(Number(month.slice(0, 4)), Number(month.slice(5, 7)) - 1, 1)
const formatShortMonth = (month: string) => new Intl.DateTimeFormat(getLocale(), { month: 'short', timeZone: 'UTC' }).format(monthDate(month))
const formatLongMonth = (month: string) =>
  new Intl.DateTimeFormat(getLocale(), { month: 'long', year: 'numeric', timeZone: 'UTC' }).format(monthDate(month))

/**
 * Payments received and money still to collect, for staff who may see billing. Twelve months
 * load once; the 6 months view is the last half of them.
 */
export function MoneyCards() {
  const { data, error, reload } = useLoad(() => api.revenue(12), 'overview-revenue')

  return (
    <div className="grid gap-6 xl:grid-cols-3">
      <RevenueCard data={data} error={error} onRetry={reload} className="min-w-0 xl:col-span-2" />
      <ToCollectCard data={data} error={error} onRetry={reload} className="min-w-0" />
    </div>
  )
}

type CardProps = { data?: Revenue; error?: ErrorCode; onRetry: () => void; className?: string }

export function RevenueCard({ data, error, onRetry, className }: CardProps) {
  const [range, setRange] = useState<Range>(6)
  const [picked, setPicked] = useState<string>()
  const rtl = getTextDirection() === 'rtl'
  const series = data?.currencies.find((item) => item.currency === picked) ?? data?.currencies[0]
  const shown = series?.months.slice(-range) ?? []
  const config = { net: { label: m.revenue_net(), color: 'var(--color-chart-1)' } } satisfies ChartConfig

  return (
    <Card className={className}>
      <CardHeader className="max-sm:flex max-sm:flex-col max-sm:items-start">
        <CardTitle className="flex items-center gap-2 text-base" render={<h2 />}>
          <Icon icon={Money03Icon} className="size-4.5 text-muted-foreground" />
          {m.revenue_title()}
        </CardTitle>
        <CardDescription>{m.revenue_description()}</CardDescription>
        {series && (
          <CardAction className="flex flex-wrap gap-2 max-sm:mt-2">
            {data!.currencies.length > 1 && (
              <Tabs value={series.currency} onValueChange={(value) => setPicked(value as string)}>
                <TabsList aria-label={m.revenue_currency()}>
                  {data!.currencies.map((item) => (
                    <TabsTab key={item.currency} value={item.currency}>
                      <bdi dir="ltr">{item.currency}</bdi>
                    </TabsTab>
                  ))}
                </TabsList>
              </Tabs>
            )}
            <Tabs value={range} onValueChange={(value) => setRange(value as Range)}>
              <TabsList aria-label={m.chart_range()}>
                {ranges.map((value) => (
                  <TabsTab key={value} value={value}>
                    {m.revenue_months_short({ count: formatNumber(value) })}
                  </TabsTab>
                ))}
              </TabsList>
            </Tabs>
          </CardAction>
        )}
      </CardHeader>
      {error ? (
        <LoadFailure error={error} onRetry={onRetry} className="py-8 md:py-8" />
      ) : !data ? (
        <CardPanel aria-busy="true" aria-label={m.loading()} className="flex flex-col gap-4">
          <Skeleton className="h-5 w-64 max-w-full" />
          <Skeleton className="h-56 w-full" />
        </CardPanel>
      ) : !series ? (
        <EmptyState icon={Money03Icon} title={m.revenue_empty()} className="py-8 md:py-8" />
      ) : (
        <>
          <CardPanel className="flex flex-col gap-4 ps-3">
            <p className="ps-3 text-sm">
              <span className="font-semibold">
                {m.revenue_this_month({ amount: `\u2068${formatMoney(series.thisMonth, series.currency)}\u2069` })}
              </span>
              <span className="text-muted-foreground">
                {' · '}
                {m.revenue_last_month({ amount: `\u2068${formatMoney(series.lastMonth, series.currency)}\u2069` })}
              </span>
            </p>
            <ChartContainer config={config} className="aspect-auto h-56 w-full" dir="ltr">
              <BarChart data={shown} margin={{ top: 8, left: 0, right: 8 }} accessibilityLayer>
                <CartesianGrid vertical={false} />
                <XAxis dataKey="month" reversed={rtl} tickLine={false} axisLine={false} tickMargin={10} tickFormatter={formatShortMonth} />
                <YAxis
                  orientation={rtl ? 'right' : 'left'}
                  tickLine={false}
                  axisLine={false}
                  width={64}
                  tickFormatter={(value: number) => formatMoney(value, series.currency, { notation: 'compact', maximumFractionDigits: 1 })}
                />
                <ChartTooltip
                  content={
                    <ChartTooltipContent
                      labelFormatter={(_, items) => formatLongMonth(items[0]?.payload.month)}
                      formatter={(value) => (
                        <span className="font-medium tabular-nums">{formatMoney(Number(value), series.currency)}</span>
                      )}
                    />
                  }
                />
                <Bar dataKey="net" fill="var(--color-net)" radius={4} isAnimationActive={false} />
              </BarChart>
            </ChartContainer>
          </CardPanel>
          <CardFooter className="justify-end">
            <Button variant="ghost" size="sm" render={<Link to="/billing?tab=history" />}>
              {m.revenue_history_link()}
              <Icon icon={ArrowRight01Icon} className="rtl:rotate-180" />
            </Button>
          </CardFooter>
        </>
      )}
    </Card>
  )
}

export function ToCollectCard({ data, error, onRetry, className }: CardProps) {
  return (
    <Card className={className}>
      <CardHeader>
        <CardTitle className="flex items-center gap-2 text-base" render={<h2 />}>
          <Icon icon={Invoice01Icon} className="size-4.5 text-muted-foreground" />
          {m.collect_title()}
        </CardTitle>
        <CardDescription>{m.collect_description()}</CardDescription>
      </CardHeader>
      {error ? (
        <LoadFailure error={error} onRetry={onRetry} className="py-8 md:py-8" />
      ) : !data ? (
        <CardPanel aria-busy="true" aria-label={m.loading()} className="flex flex-col gap-3">
          <Skeleton className="h-16 w-full" />
          <Skeleton className="h-16 w-full" />
        </CardPanel>
      ) : !data.due.length ? (
        <EmptyState icon={Invoice01Icon} title={m.collect_empty()} className="py-8 md:py-8" />
      ) : (
        <>
          <CardPanel>
            <ul className="flex flex-col gap-2">
              {data.due.map((item) => (
                <li key={item.currency} className="flex items-start gap-3 rounded-lg border p-3">
                  <bdi dir="ltr" className="w-10 shrink-0 pt-0.5 font-medium text-muted-foreground text-xs">
                    {item.currency}
                  </bdi>
                  <span className="flex min-w-0 flex-1 flex-col gap-0.5">
                    <span className="font-semibold tabular-nums">
                      {m.collect_due({ amount: `\u2068${formatMoney(item.due, item.currency)}\u2069` })}
                    </span>
                    {item.overdue > 0 && (
                      <span className="text-destructive-foreground text-sm tabular-nums">
                        {m.collect_late({ amount: `\u2068${formatMoney(item.overdue, item.currency)}\u2069` })}
                      </span>
                    )}
                  </span>
                </li>
              ))}
            </ul>
          </CardPanel>
          <CardFooter className="justify-end">
            <Button variant="ghost" size="sm" render={<Link to="/billing?tab=due" />}>
              {m.collect_link()}
              <Icon icon={ArrowRight01Icon} className="rtl:rotate-180" />
            </Button>
          </CardFooter>
        </>
      )}
    </Card>
  )
}
