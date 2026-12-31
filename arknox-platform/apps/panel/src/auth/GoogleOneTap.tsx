import { useEffect, useRef, useState } from 'react'
import { useNavigate } from 'react-router'
import { api, ApiError, type User } from '../api'
import { getLocale } from '../paraglide/runtime'
import { usePlatform } from '../platform/status'
import { loadGoogleIdentity, type IdentityResponse } from './googleIdentity'
import { FormError } from './parts'
import { problemText } from './problems'

const DISMISSED = 'arknox:google-one-tap-dismissed'

type Answer =
  | { result: 'signed_in'; user: User }
  | { result: 'link_required' }
  | { result: 'no_account' }

const wasDismissed = () => {
  try {
    return sessionStorage.getItem(DISMISSED) === '1'
  } catch {
    return false
  }
}

const rememberDismissed = () => {
  try {
    sessionStorage.setItem(DISMISSED, '1')
  } catch {
    // Without storage the prompt may come back on the next page; nothing else depends on it.
  }
}

/**
 * Google One Tap on the sign-in and sign-up pages, only while the platform has Google on. The
 * existing "Continue with Google" button stays; if Google's script is blocked, nothing changes.
 */
export function GoogleOneTap({
  intent,
  onSignedIn,
}: {
  intent: 'sign_in' | 'sign_up'
  onSignedIn: (user: User) => void
}) {
  const clientId = usePlatform()?.google_one_tap?.client_id
  const navigate = useNavigate()
  const [error, setError] = useState('')
  const signedIn = useRef(onSignedIn)
  useEffect(() => {
    signedIn.current = onSignedIn
  }, [onSignedIn])

  useEffect(() => {
    if (!clientId || wasDismissed()) return
    let gone = false
    let started = false

    async function finish(response: IdentityResponse) {
      if (!response.credential || gone) return
      try {
        const answer = await api<Answer>('/auth/google/one-tap', 'POST', {
          credential: response.credential,
          intent,
          lang: getLocale(),
        })
        if (gone) return
        if (answer.result === 'signed_in') signedIn.current(answer.user)
        else if (answer.result === 'link_required') void navigate('/login/google', { replace: true })
        else void navigate('/register?google=no_account', { replace: true })
      } catch (cause) {
        if (!gone) setError(cause instanceof ApiError && cause.code ? problemText('google', cause.code) : '')
      }
    }

    void (async () => {
      try {
        const [identity, { nonce }] = await Promise.all([
          loadGoogleIdentity(getLocale()),
          api<{ nonce: string }>('/auth/google/one-tap/nonce', 'POST'),
        ])
        if (gone) return
        identity.initialize({
          client_id: clientId,
          callback: finish,
          nonce,
          auto_select: false,
          cancel_on_tap_outside: true,
          itp_support: true,
          context: intent === 'sign_up' ? 'signup' : 'signin',
        })
        started = true
        identity.prompt((moment) => {
          if (moment.isDismissedMoment() && moment.getDismissedReason() === 'credential_returned') return
          if (moment.isDismissedMoment()) rememberDismissed()
        })
      } catch {
        // Google or the nonce is out of reach: the other ways to sign in are all still there.
      }
    })()

    return () => {
      gone = true
      if (started) window.google?.accounts?.id?.cancel()
    }
  }, [clientId, intent, navigate])

  return error ? <FormError error={error} /> : null
}
