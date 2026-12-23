import { toastManager } from '@/components/ui/toast'
import { m } from './paraglide/messages'

export async function copyText(text: string, done: string = m.copied()) {
  try {
    // Missing outside https and localhost, where reading it throws.
    await navigator.clipboard.writeText(text)
    toastManager.add({ type: 'success', title: done })
  } catch {
    toastManager.add({ type: 'error', title: m.copy_failed() })
  }
}
