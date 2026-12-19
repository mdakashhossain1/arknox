import { useState } from 'react'
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field'
import { Input } from '@/components/ui/input'
import { Progress } from '@/components/ui/progress'
import { acceptOf, fileProblem, fileRuleHint, type FileRule } from '../files'
import { m } from '../paraglide/messages'

type Props = {
  name: string
  label: string
  rule: FileRule
  onValueChange: (file: File | undefined) => void
  progress?: number
  current?: string
  className?: string
}

export function FileField({ name, label, rule, onValueChange, progress, current, className }: Props) {
  const [problem, setProblem] = useState<string>()
  return (
    <Field name={name} invalid={!!problem} className={className}>
      <FieldLabel>{label}</FieldLabel>
      <Input
        type="file"
        nativeInput
        accept={acceptOf(rule)}
        aria-invalid={!!problem || undefined}
        onChange={(event) => {
          const file = event.target.files?.[0]
          const found = file && fileProblem(file, rule)
          setProblem(found)
          onValueChange(found ? undefined : file)
          if (found) event.target.value = ''
        }}
      />
      {progress !== undefined && <Progress value={progress} aria-label={m.file_uploading()} />}
      {problem && (
        <p role="alert" className="text-destructive-foreground text-xs">
          {problem}
        </p>
      )}
      <FieldDescription>
        {current && <bdi className="block">{m.file_current({ name: current })}</bdi>}
        {fileRuleHint(rule)}
      </FieldDescription>
    </Field>
  )
}
