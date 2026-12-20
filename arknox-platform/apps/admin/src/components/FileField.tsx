import { Upload01Icon } from '@hugeicons/core-free-icons'
import { useId, useRef, useState } from 'react'
import { Button } from '@/components/ui/button'
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field'
import { Progress } from '@/components/ui/progress'
import { acceptOf, fileProblem, fileRuleHint, type FileRule } from '../files'
import { m } from '../paraglide/messages'
import { Icon } from './Icon'

type Props = {
  name: string
  label: string
  rule: FileRule
  onValueChange: (file: File | undefined) => void
  progress?: number
  current?: string
  className?: string
}

/**
 * A file picker with a translated button. The browser's own file input shows its button text
 * in the browser's language, so the input is kept out of sight and the button opens it.
 */
export function FileField({ name, label, rule, onValueChange, progress, current, className }: Props) {
  const id = useId()
  const input = useRef<HTMLInputElement>(null)
  const [problem, setProblem] = useState<string>()
  const [chosen, setChosen] = useState<string>()
  return (
    <Field name={name} invalid={!!problem} className={className}>
      <FieldLabel id={`${id}-label`}>{label}</FieldLabel>
      <div className="flex w-full min-w-0 items-center gap-3">
        <Button
          type="button"
          variant="outline"
          size="sm"
          id={`${id}-button`}
          aria-labelledby={`${id}-label ${id}-button`}
          aria-describedby={`${id}-chosen ${id}-hint${problem ? ` ${id}-problem` : ''}`}
          aria-invalid={problem ? true : undefined}
          onClick={() => input.current?.click()}
        >
          <Icon icon={Upload01Icon} />
          {m.file_choose()}
        </Button>
        <bdi id={`${id}-chosen`} className="min-w-0 flex-1 truncate text-muted-foreground text-sm">
          {chosen ?? m.file_none_chosen()}
        </bdi>
      </div>
      <input
        ref={input}
        type="file"
        name={name}
        className="sr-only"
        tabIndex={-1}
        aria-hidden="true"
        accept={acceptOf(rule)}
        onChange={(event) => {
          const file = event.target.files?.[0]
          const found = file && fileProblem(file, rule)
          setProblem(found)
          setChosen(found ? undefined : file?.name)
          onValueChange(found ? undefined : file)
          if (found) event.target.value = ''
        }}
      />
      {progress !== undefined && <Progress value={progress} aria-label={m.file_uploading()} />}
      {problem && (
        <p id={`${id}-problem`} role="alert" className="text-destructive-foreground text-xs">
          {problem}
        </p>
      )}
      <FieldDescription id={`${id}-hint`}>
        {current && <bdi className="block">{m.file_current({ name: current })}</bdi>}
        {fileRuleHint(rule)}
      </FieldDescription>
    </Field>
  )
}
