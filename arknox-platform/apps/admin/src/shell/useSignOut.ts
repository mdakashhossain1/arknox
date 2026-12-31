import { useNavigate } from 'react-router'
import { toastManager } from '@/components/ui/toast'
import { api } from '../data'
import { errorText } from '../labels'
import { clearRangeMemory } from '../range/useRange'
import { useSession } from '../session'
import { errorCode } from '../useLoad'

export function useSignOut() {
  const { setSession } = useSession()
  const navigate = useNavigate()
  return async () => {
    try {
      await api.signOut()
    } catch (error) {
      toastManager.add({ type: 'error', title: errorText[errorCode(error)]() })
      return
    }
    clearRangeMemory()
    await navigate('/sign-in')
    setSession({ step: 'anonymous' })
  }
}
