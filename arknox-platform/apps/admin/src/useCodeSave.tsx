import { useState } from 'react'
import { ActionDialog, type Action } from './components/ActionDialog'
import { m } from './paraglide/messages'

export function useCodeSave() {
  const [action, setAction] = useState<Action>()

  // Returns false so that FormCard leaves the success message to the dialog.
  function ask(run: (code: string) => Promise<void>) {
    setAction({
      title: m.confirm_it_is_you(),
      description: m.confirm_code_description(),
      submitLabel: m.save(),
      reason: false,
      code: true,
      done: m.saved(),
      run: ({ code }) => run(code),
    })
    return Promise.resolve(false)
  }

  const dialog = <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={() => {}} />
  return [ask, dialog] as const
}
