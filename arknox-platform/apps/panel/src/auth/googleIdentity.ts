export type IdentityResponse = { credential?: string }

export type PromptMoment = {
  isDismissedMoment: () => boolean
  getDismissedReason: () => string
}

export type GoogleIdentity = {
  initialize: (options: Record<string, unknown>) => void
  prompt: (listener?: (moment: PromptMoment) => void) => void
  cancel: () => void
}

declare global {
  interface Window {
    google?: { accounts?: { id?: GoogleIdentity } }
  }
}

const SCRIPT = 'https://accounts.google.com/gsi/client'
let loading: Promise<GoogleIdentity> | undefined

/** Google's script, loaded once and only on the pages that offer One Tap. */
export function loadGoogleIdentity(language: string) {
  const ready = window.google?.accounts?.id
  if (ready) return Promise.resolve(ready)
  loading ??= new Promise<GoogleIdentity>((resolve, reject) => {
    const script = document.createElement('script')
    script.src = `${SCRIPT}?hl=${encodeURIComponent(language)}`
    script.async = true
    script.onload = () => {
      const identity = window.google?.accounts?.id
      if (identity) resolve(identity)
      else {
        loading = undefined
        reject(new Error('gsi'))
      }
    }
    script.onerror = () => {
      loading = undefined
      script.remove()
      reject(new Error('gsi'))
    }
    document.head.append(script)
  })
  return loading
}
