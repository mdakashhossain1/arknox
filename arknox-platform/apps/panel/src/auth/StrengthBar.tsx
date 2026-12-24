import { steps, type Strength } from './strength'

export function StrengthBar({ filled, weak }: Strength) {
  const tone = weak ? 'bg-warning' : 'bg-success'

  return (
    <div
      className="col-span-2 flex w-full gap-1.5"
      data-strength={filled}
      data-weak={weak || undefined}
      aria-hidden="true"
    >
      {steps.map((step, index) => (
        <span key={step} className={`h-1 flex-1 rounded-full transition-colors ${index < filled ? tone : 'bg-border'}`} />
      ))}
    </div>
  )
}
