import { useId } from 'react'
import { Label } from '@/components/ui/label'
import { OTPField, OTPFieldInput, OTPFieldSeparator } from '@/components/ui/otp-field'
import { m } from '../paraglide/messages'

type Props = {
  label: string
  value: string
  onChange: (value: string) => void
  onComplete?: (value: string) => void
  invalid?: boolean
  autoFocus?: boolean
  hideLabel?: boolean
}

export function CodeInput({ label, value, onChange, onComplete, invalid, autoFocus, hideLabel }: Props) {
  const id = useId()
  return (
    <div className="flex flex-col gap-2">
      <Label htmlFor={id} className={hideLabel ? 'sr-only' : undefined}>
        {label}
      </Label>
      <OTPField id={id} length={6} value={value} onValueChange={onChange} onValueComplete={onComplete} dir="ltr" size="lg">
        {Array.from({ length: 6 }, (_, index) => (
          <span key={index} className="contents">
            {index === 3 && <OTPFieldSeparator />}
            <OTPFieldInput
              autoFocus={autoFocus && index === 0}
              aria-invalid={invalid || undefined}
              aria-label={m.digit_of({ digit: String(index + 1) })}
            />
          </span>
        ))}
      </OTPField>
    </div>
  )
}
