import { useEffect, useState } from 'react'
import { api, type User } from './api'
import { AuthScreen } from './AuthScreen'
import { Dashboard } from './Dashboard'
import { LanguageSelect } from './LanguageSelect'
import { ResetPassword } from './ResetPassword'

export default function App() {
  return (
    <>
      <LanguageSelect />
      <Screen />
    </>
  )
}

function Screen() {
  const [user, setUser] = useState<User | null>()

  useEffect(() => {
    api<User>('/auth/current').then(setUser, () => setUser(null))
  }, [])

  if (window.location.pathname === '/reset-password') return <ResetPassword />
  if (user === undefined) return null
  return user ? (
    <Dashboard user={user} onSignedOut={() => setUser(null)} />
  ) : (
    <AuthScreen onSignedIn={setUser} />
  )
}
