/**
 * An invitation someone opened before signing in. Provider sign-in is a full page visit that
 * ends on Home, so the way back is kept in this tab until the invitation is open again.
 */
const key = 'arknox.invitation'

export const keepInvitation = (token: string) => sessionStorage.setItem(key, token)
export const forgetInvitation = () => sessionStorage.removeItem(key)
export const pendingInvitation = () => sessionStorage.getItem(key)
