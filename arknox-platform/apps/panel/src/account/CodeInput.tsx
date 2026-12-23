import { useId } from 'react'
import { Label } from '@/components/ui/label'
import { OTPField, OTPFieldInput, OTPFieldSeparator } from '@/components/ui/otp-field'
import { codeDigits } from '../digits'
import { formatNumber } from '../format'
import { m } from '../paraglide/messages'

type Props = {
  label: string
  value: string
  onChange: (value: string) => void
  /** Shown under the field and read with it. */
  error?: string
  disabled?: boolean
  /** The id of text that says where the code went, read with the field. */
  describedBy?: string
}

/** Six digits from a mail or a text message, always left to right. */
export function CodeInput({ label, value, onChange, error, disabled, describedBy }: Props) {
  const id = useId()
  const described = error ? `${id}-error` : describedBy

  return (
    <div className="flex flex-col gap-2">
      <Label id={`${id}-label`} htmlFor={`${id}-code`}>
        {label}
      </Label>
      {/* The OTP field ignores aria-label on its first input, so digit 1 is named through a hidden span. */}
      <span id={`${id}-digit-1`} className="sr-only">
        {m.digit_of({ digit: formatNumber(1) })}
      </span>
      <OTPField
        id={`${id}-code`}
        className="gap-1.5"
        length={6}
        {...codeDigits}
        value={value}
        onValueChange={onChange}
        disabled={disabled}
        dir="ltr"
        size="lg"
      >
        {Array.from({ length: 6 }, (_, index) => (
          <span key={index} className="contents">
            {index === 3 && <OTPFieldSeparator />}
            <OTPFieldInput
              aria-invalid={error ? true : undefined}
              aria-describedby={described}
              aria-label={index ? m.digit_of({ digit: formatNumber(index + 1) }) : undefined}
              aria-labelledby={index ? undefined : `${id}-label ${id}-digit-1`}
            />
          </span>
        ))}
      </OTPField>
      {error && (
        <p id={`${id}-error`} className="text-destructive-foreground text-xs" role="alert">
          {error}
        </p>
      )}
    </div>
  )
}
