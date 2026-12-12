import type { ReactNode } from 'react'
import { Button } from '@/components/ui/button'
import { CardFooter, CardPanel } from '@/components/ui/card'
import { Form } from '@/components/ui/form'
import { toastManager } from '@/components/ui/toast'
import { AuthError } from '../auth/AuthLayout'
import { useSubmit } from '../auth/useSubmit'
import { m } from '../paraglide/messages'
import { Section } from './Section'

type Props = {
  title: ReactNode
  description: string
  dirty: boolean
  submitLabel?: string
  done?: string
  onSave: () => Promise<boolean | void>
  children: ReactNode
}

export function FormCard({ title, description, dirty, submitLabel, done, onSave, children }: Props) {
  const { busy, error, submit } = useSubmit(async () => {
    if ((await onSave()) !== false) toastManager.add({ type: 'success', title: done ?? m.saved() })
  })

  return (
    <Section title={title} description={description}>
      <Form className="contents" onSubmit={submit}>
        <CardPanel className="flex flex-col gap-5">
          <AuthError error={error} />
          {children}
        </CardPanel>
        <CardFooter className="justify-end border-t pt-4">
          <Button type="submit" className="max-sm:w-full" loading={busy} disabled={!dirty}>
            {submitLabel ?? m.save()}
          </Button>
        </CardFooter>
      </Form>
    </Section>
  )
}
