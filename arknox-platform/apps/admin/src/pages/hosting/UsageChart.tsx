import { Bar, BarChart, CartesianGrid, Cell, XAxis, YAxis } from 'recharts'
import { ChartContainer, ChartTooltip, ChartTooltipContent } from '@/components/ui/chart'
import type { HostingSite } from '../../data/hosting'
import { formatDay, formatNumber } from '../../format'
import { m } from '../../paraglide/messages'

const palette = ['var(--color-chart-1)', 'var(--color-chart-2)', 'var(--color-chart-3)', 'var(--color-chart-4)', 'var(--color-chart-5)']

export function UsageChart({ daily }: { daily: HostingSite['daily'] }) {
  const rtl = document.documentElement.dir === 'rtl'

  return (
    <ChartContainer config={{ requestCount: { label: m.hosting_requests(), color: 'var(--primary)' } }} className="aspect-auto h-64 w-full" dir="ltr">
      <BarChart data={daily} margin={{ top: 8, left: 0, right: 8 }} accessibilityLayer>
        <CartesianGrid vertical={false} />
        <XAxis dataKey="date" reversed={rtl} tickLine={false} axisLine={false} tickMargin={10} minTickGap={36} tickFormatter={formatDay} />
        <YAxis orientation={rtl ? 'right' : 'left'} tickLine={false} axisLine={false} width={48} tickFormatter={formatNumber} />
        <ChartTooltip content={<ChartTooltipContent labelFormatter={(_, items) => formatDay(items[0]?.payload.date)} />} />
        <Bar dataKey="requestCount" fill="var(--color-requestCount)" radius={4} isAnimationActive={false}>
          {daily.map((day, index) => (
            <Cell key={day.date} fill={palette[Math.floor(index / 7) % palette.length]} />
          ))}
        </Bar>
      </BarChart>
    </ChartContainer>
  )
}
