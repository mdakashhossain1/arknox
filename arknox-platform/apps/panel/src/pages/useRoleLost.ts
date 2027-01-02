import { ApiError } from '../api'
import { m } from '../paraglide/messages'
import { usePanel } from '../shell/panel'

/** Whether `cause` says the person's role changed; if so, says it and reads the organizations again. */
export function useRoleLost() {
  const { notify, refreshOrganizations } = usePanel()

  return (cause: unknown) => {
    if (!(cause instanceof ApiError)) return false
    // The form says so itself; the refreshed organization shows the notice on every page.
    if (cause.code === 'organization_suspended') void refreshOrganizations()
    if (cause.code !== 'forbidden') return false
    notify(m.role_lost(), 'warning')
    void refreshOrganizations()
    return true
  }
}
