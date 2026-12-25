import { Area, AreaChart, CartesianGrid, XAxis, YAxis } from 'recharts'
import { Card, CardDescription, CardHeader, CardPanel, CardTitle } from '@/components/ui/card'
import { ChartContainer, ChartTooltip, ChartTooltipContent, type ChartConfig } from '@/components/ui/chart'
import { cn } from '@/lib/utils'
import type { Overview } from '../data'
import { formatBucket, formatBucketLong, formatNumber } from '../format'
import { m } from '../paraglide/messages'
import { getTextDirection } from '../paraglide/runtime'
import { describeRange } from '../range/describeRange'
import { RangeEmpty } from '../range/RangeEmpty'
import type { RangeState } from '../range/useRange'

type Props = { overview: Overview; state: RangeState; busy?: boolean; className?: string }

export function SignUpsChart({ overview, state, busy, className }: Props) {
  const rtl = getTextDirection() === 'rtl'
  const { signUps, rangeTotals, range } = overview
  const bucket = range.bucket ?? 'day'
  const withYear = !!range.from && range.from.slice(0, 4) !== range.to.slice(0, 4)
  const config = { count: { label: m.stat_sign_ups(), color: 'var(--color-chart-1)' } } satisfies ChartConfig

  return (
    <Card className={className} aria-busy={busy}>
      <CardHeader>
        <CardTitle className="text-base" render={<h2 />}>
          {m.chart_title()}
        </CardTitle>
        <CardDescription>
          <bdi>{m.chart_total({ count: formatNumber(rangeTotals.signUps), dates: describeRange(state.range) })}</bdi>
        </CardDescription>
      </CardHeader>
      {rangeTotals.signUps === 0 ? (
        <RangeEmpty state={state} what={m.chart_empty()} className="py-8 md:py-8" />
      ) : (
        <CardPanel className={cn('ps-3 transition-opacity', busy && 'opacity-60')}>
          <ChartContainer config={config} className="aspect-auto h-64 w-full" dir="ltr">
            <AreaChart data={signUps} margin={{ top: 8, left: 0, right: 8 }} accessibilityLayer>
              <defs>
                <linearGradient id="sign-ups-fill" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="0%" stopColor="var(--color-count)" stopOpacity={0.28} />
                  <stop offset="100%" stopColor="var(--color-count)" stopOpacity={0} />
                </linearGradient>
              </defs>
              <CartesianGrid vertical={false} />
              <XAxis
                dataKey="date"
                reversed={rtl}
                tickLine={false}
                axisLine={false}
                tickMargin={10}
                minTickGap={36}
                tickFormatter={(value: string) => formatBucket(value, bucket, withYear)}
              />
              <YAxis orientation={rtl ? 'right' : 'left'} allowDecimals={false} tickLine={false} axisLine={false} width={32} tickFormatter={formatNumber} />
              <ChartTooltip content={<ChartTooltipContent indicator="line" labelFormatter={(_, items) => formatBucketLong(items[0]?.payload.date, bucket)} />} />
              <Area dataKey="count" type="monotone" stroke="var(--color-count)" strokeWidth={2} fill="url(#sign-ups-fill)" isAnimationActive={false} />
            </AreaChart>
          </ChartContainer>
        </CardPanel>
      )}
    </Card>
  )
}
