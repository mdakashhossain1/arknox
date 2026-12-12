import { ApiError } from '../api'
import { m } from '../paraglide/messages'
import { usePanel } from '../shell/panel'

export function useRoleLost() {
  const { notify, refreshOrganizations } = usePanel()

  return (cause: unknown) => {
    if (!(cause instanceof ApiError && cause.status === 403)) return false
    notify(m.role_lost())
    void refreshOrganizations()
    return true
  }
}
