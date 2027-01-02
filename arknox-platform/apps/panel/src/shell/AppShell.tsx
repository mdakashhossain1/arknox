import { Alert02Icon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useCallback, useEffect, useRef, useState } from 'react'
import { Outlet, useLocation, useMatch } from 'react-router'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import { AnchoredToastProvider, toastManager, ToastProvider } from '@/components/ui/toast'
import { loadAvatar } from '../account/avatar'
import { AttentionLine } from '../attention/AttentionLine'
import { AttentionProvider } from '../attention/AttentionProvider'
import { TourProvider } from '../tour/TourProvider'
import { api, ApiError, errorText, type ApiKey, type Organization, type User } from '../api'
import { m } from '../paraglide/messages'
import { getLocale } from '../paraglide/runtime'
import { SeasonLook } from '../season/SeasonLook'
import { lastOrganizationKey } from '../session'
import { Find } from './Find'
import { NewOrganization } from './NewOrganization'
import { LoadFailure } from './Page'
import { canManage, PanelContext, type Keys, type NotifyType, type Panel } from './panel'
import { TopBar } from './TopBar'

const lastKey = lastOrganizationKey

type Props = {
  user: User
  setUser: (user: User) => void
  signOut: (everywhere?: boolean) => Promise<void>
}

export function AppShell({ user, setUser, signOut }: Props) {
  const [organizations, setOrganizations] = useState<Organization[]>()
  const [failure, setFailure] = useState('')
  const [keys, setKeys] = useState<Keys>()
  const notify = useCallback((text: string, type: NotifyType = 'info') => {
    toastManager.add({ title: text, type })
  }, [])
  const [finding, setFinding] = useState(false)
  const [allToolsOpen, setAllToolsOpen] = useState(false)
  const [creating, setCreating] = useState(false)
  const [avatarUrl, setAvatarUrl] = useState<string | null>(null)
  const [avatarRound, setAvatarRound] = useState(0)
  const latestKeys = useRef(0)
  const leaveGuard = useRef<(() => void) | null>(null)
  const { pathname } = useLocation()
  const inAddress = useMatch('/o/:org/*')?.params.org

  const refreshOrganizations = useCallback(
    () =>
      api<Organization[]>('/organizations').then(
        (list) => {
          setOrganizations(list)
          setFailure('')
        },
        (cause) => setFailure(errorText(cause)),
      ),
    [],
  )
  useEffect(() => void refreshOrganizations(), [refreshOrganizations])

  const current =
    organizations?.find((organization) => organization.pid === (inAddress ?? localStorage.getItem(lastKey))) ??
    organizations?.[0]
  const pid = current?.pid
  const manages = !!current && canManage(current)

  useEffect(() => {
    if (pid) localStorage.setItem(lastKey, pid)
  }, [pid])

  useEffect(() => {
    setAllToolsOpen(false)
  }, [pathname])

  const reloadKeys = useCallback(async () => {
    if (!pid || !manages) return
    const request = ++latestKeys.current
    try {
      const data = await api<ApiKey[]>(`/organizations/${pid}/api-keys`)
      if (request === latestKeys.current) setKeys({ org: pid, data })
    } catch (cause) {
      if (request !== latestKeys.current) return
      if (cause instanceof ApiError && cause.status === 403) await refreshOrganizations()
      setKeys((last) => ({ org: pid, data: last?.org === pid ? last.data : undefined, error: errorText(cause) }))
    }
  }, [pid, manages, refreshOrganizations])
  useEffect(() => void reloadKeys(), [reloadKeys, pathname])

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && !event.altKey && event.code === 'KeyK') {
        event.preventDefault()
        setAllToolsOpen(false)
        if (leaveGuard.current) leaveGuard.current()
        else setFinding((open) => !open)
      }
    }
    window.addEventListener('keydown', onKeyDown)
    return () => window.removeEventListener('keydown', onKeyDown)
  }, [])

  const guardFind = useCallback((ask: (() => void) | null) => {
    leaveGuard.current = ask
  }, [])

  // Account mail follows the language the person uses the panel in. A failed update is
  // tried again on the next visit; nothing on screen depends on it.
  useEffect(() => {
    const language = getLocale()
    if (user.language === language) return
    void api<User>('/auth/language', 'PUT', { language }).then(setUser, () => {})
  }, [user.language, setUser])

  useEffect(() => {
    if (user.email_verified) return
    const recheck = () => void api<User>('/auth/current').then(setUser, () => {})
    window.addEventListener('focus', recheck)
    return () => window.removeEventListener('focus', recheck)
  }, [user.email_verified, setUser])

  // The photo comes through the signed-in session into an object URL, so it never has an
  // address of its own that could be shared or cached.
  const hasAvatar = !!user.has_avatar
  useEffect(() => {
    if (!hasAvatar) {
      setAvatarUrl(null)
      return
    }
    let stale = false
    void loadAvatar().then(
      (loaded) => {
        if (stale) {
          if (loaded) URL.revokeObjectURL(loaded)
        } else setAvatarUrl(loaded)
      },
      () => {},
    )
    return () => {
      stale = true
    }
  }, [hasAvatar, user.pid, avatarRound])
  useEffect(
    () => () => {
      if (avatarUrl) URL.revokeObjectURL(avatarUrl)
    },
    [avatarUrl],
  )

  const panel: Panel | undefined = organizations && {
    user,
    setUser,
    avatarUrl,
    reloadAvatar: () => setAvatarRound((round) => round + 1),
    signOut: (everywhere) => signOut(everywhere).catch((cause) => notify(errorText(cause), 'error')),
    organizations,
    setOrganizations,
    refreshOrganizations,
    current,
    keys: keys && keys.org === pid && manages ? keys : undefined,
    reloadKeys,
    openFind: () => {
      setAllToolsOpen(false)
      if (leaveGuard.current) leaveGuard.current()
      else setFinding(true)
    },
    guardFind,
    openAllTools: () => setAllToolsOpen(true),
    openNewOrganization: () => setCreating(true),
    notify,
  }

  return (
    <ToastProvider position="bottom-right">
      <AnchoredToastProvider>
        <div className="isolate flex min-h-svh flex-col bg-stage">
          <SeasonLook />
          <a
            href="#content"
            className="sr-only rounded-lg bg-background px-4 py-2 font-semibold focus:not-sr-only focus:absolute focus:start-3 focus:top-3 focus:z-50"
          >
            {m.skip_to_content()}
          </a>
          {panel ? (
            <PanelContext value={panel}>
              <AttentionProvider>
                <TourProvider>
                  <TopBar allToolsOpen={allToolsOpen} setAllToolsOpen={setAllToolsOpen} />
                  <AttentionLine />
                  <main id="content" tabIndex={-1} className="flex flex-1 flex-col px-4 pt-6 pb-16 outline-none sm:px-6 sm:pt-8 lg:px-8">
                    {current?.suspended && (
                      <Alert variant="warning" role="status" className="mx-auto mb-6 w-full max-w-7xl bg-card">
                        <HugeiconsIcon icon={Alert02Icon} aria-hidden="true" />
                        <AlertDescription className="text-foreground">{m.suspended_notice()}</AlertDescription>
                      </Alert>
                    )}
                    <div key={pathname} className="flex animate-enter flex-col motion-reduce:animate-none">
                      <Outlet />
                    </div>
                  </main>
                  <Find open={finding} onOpenChange={setFinding} />
                  <NewOrganization open={creating} onOpenChange={setCreating} />
                </TourProvider>
              </AttentionProvider>
            </PanelContext>
          ) : failure ? (
            <main id="content" className="flex flex-1 flex-col justify-center px-4">
              <LoadFailure
                message={failure}
                onRetry={() => {
                  setFailure('')
                  void refreshOrganizations()
                }}
              />
              <Button variant="ghost" className="mx-auto mt-2" onClick={() => void signOut().catch((cause) => setFailure(errorText(cause)))}>
                {m.sign_out()}
              </Button>
            </main>
          ) : (
            <ShellSkeleton />
          )}
        </div>
      </AnchoredToastProvider>
    </ToastProvider>
  )
}

export function ShellSkeleton() {
  return (
    <div role="status" aria-label={m.loading()} className="flex flex-col">
      <div className="flex h-14 items-center justify-between border-b bg-background px-4 sm:px-6 lg:px-8">
        <Skeleton className="h-6 w-48 motion-reduce:animate-none" />
        <Skeleton className="size-8 rounded-full motion-reduce:animate-none" />
      </div>
      <div className="mx-auto flex w-full max-w-7xl flex-col gap-6 px-4 pt-6 sm:px-6 sm:pt-8 lg:px-8">
        <Skeleton className="h-9 w-72 max-w-full motion-reduce:animate-none" />
        <Skeleton className="h-28 w-full rounded-xl motion-reduce:animate-none" />
        <div className="grid grid-cols-2 gap-4 md:grid-cols-4">
          {[0, 1, 2, 3].map((tile) => (
            <Skeleton key={tile} className="h-24 rounded-xl motion-reduce:animate-none" />
          ))}
        </div>
      </div>
    </div>
  )
}
