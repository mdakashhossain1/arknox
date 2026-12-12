import { useNavigate } from 'react-router'
import { api } from '../data'
import { useSession } from '../session'

export function useSignOut() {
  const { setSession } = useSession()
  const navigate = useNavigate()
  return async () => {
    await api.signOut()
    await navigate('/sign-in')
    setSession({ step: 'anonymous' })
  }
}
