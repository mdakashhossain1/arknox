import { useState } from 'react'
import { Area, AreaChart, CartesianGrid, XAxis, YAxis } from 'recharts'
import { Card, CardAction, CardDescription, CardHeader, CardPanel, CardTitle } from '@/components/ui/card'
import { ChartContainer, ChartTooltip, ChartTooltipContent, type ChartConfig } from '@/components/ui/chart'
import { Tabs, TabsList, TabsTab } from '@/components/ui/tabs'
import { formatDay, formatNumber } from '../format'
import { m } from '../paraglide/messages'
import { getTextDirection } from '../paraglide/runtime'

const ranges = [7, 30, 90]

export function SignUpsChart({ data, className }: { data: { date: string; count: number }[]; className?: string }) {
  const [days, setDays] = useState(30)
  const rtl = getTextDirection() === 'rtl'
  const shown = data.slice(-days)
  const total = shown.reduce((sum, point) => sum + point.count, 0)
  const config = { count: { label: m.stat_sign_ups(), color: 'var(--color-chart-1)' } } satisfies ChartConfig

  return (
    <Card className={className}>
      <CardHeader className="max-sm:flex max-sm:flex-col max-sm:items-start">
        <CardTitle className="text-base" render={<h2 />}>
          {m.chart_title()}
        </CardTitle>
        <CardDescription>{m.chart_total({ count: formatNumber(total), days: formatNumber(days) })}</CardDescription>
        <CardAction className="max-sm:mt-2">
          <Tabs value={days} onValueChange={setDays}>
            <TabsList aria-label={m.chart_range()}>
              {ranges.map((value) => (
                <TabsTab key={value} value={value}>
                  {m.days_short({ count: formatNumber(value) })}
                </TabsTab>
              ))}
            </TabsList>
          </Tabs>
        </CardAction>
      </CardHeader>
      <CardPanel className="ps-3">
        <ChartContainer config={config} className="aspect-auto h-64 w-full" dir="ltr">
          <AreaChart data={shown} margin={{ top: 8, left: 0, right: 8 }} accessibilityLayer>
            <defs>
              <linearGradient id="sign-ups-fill" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0%" stopColor="var(--color-count)" stopOpacity={0.28} />
                <stop offset="100%" stopColor="var(--color-count)" stopOpacity={0} />
              </linearGradient>
            </defs>
            <CartesianGrid vertical={false} />
            <XAxis dataKey="date" reversed={rtl} tickLine={false} axisLine={false} tickMargin={10} minTickGap={36} tickFormatter={formatDay} />
            <YAxis
              orientation={rtl ? 'right' : 'left'}
              allowDecimals={false}
              tickLine={false}
              axisLine={false}
              width={32}
              tickFormatter={formatNumber}
            />
            <ChartTooltip content={<ChartTooltipContent indicator="line" labelFormatter={(_, items) => formatDay(items[0]?.payload.date)} />} />
            <Area dataKey="count" type="monotone" stroke="var(--color-count)" strokeWidth={2} fill="url(#sign-ups-fill)" isAnimationActive={false} />
          </AreaChart>
        </ChartContainer>
      </CardPanel>
    </Card>
  )
}
