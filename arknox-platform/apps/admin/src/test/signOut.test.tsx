import { cleanup, render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { MemoryRouter } from 'react-router'
import { afterEach, expect, test, vi } from 'vitest'
import { SessionContext } from '../session'
import { useSignOut } from '../shell/useSignOut'

afterEach(() => {
  cleanup()
  sessionStorage.clear()
  vi.unstubAllGlobals()
})

function SignOut() {
  const signOut = useSignOut()
  return <button onClick={() => void signOut()}>out</button>
}

test('signing out forgets the date ranges chosen on the screens', async () => {
  vi.stubGlobal('fetch', async () => new Response('{}', { status: 200 }))
  sessionStorage.setItem('range:billing', 'last_30_days')
  sessionStorage.setItem('other', 'kept')
  const setSession = vi.fn()
  render(
    <SessionContext.Provider value={{ session: { step: 'anonymous' }, setSession }}>
      <MemoryRouter>
        <SignOut />
      </MemoryRouter>
    </SessionContext.Provider>,
  )
  await userEvent.setup().click(screen.getByRole('button', { name: 'out' }))
  await vi.waitFor(() => expect(setSession).toHaveBeenCalledWith({ step: 'anonymous' }))
  expect(sessionStorage.getItem('range:billing')).toBeNull()
  expect(sessionStorage.getItem('other')).toBe('kept')
})
