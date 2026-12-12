const steps = [1, 6, 10, 14, 18]

export function StrengthBar({ length }: { length: number }) {
  const filled = steps.filter((step) => length >= step).length
  const tone = length >= 10 ? 'bg-success' : 'bg-warning'

  return (
    <div className="col-span-2 flex w-full gap-1.5" data-strength={filled} aria-hidden="true">
      {steps.map((step, index) => (
        <span key={step} className={`h-1 flex-1 rounded-full transition-colors ${index < filled ? tone : 'bg-border'}`} />
      ))}
    </div>
  )
}
