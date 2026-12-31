import { Alert02Icon, Cancel01Icon, InformationCircleIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useCallback, useEffect, useRef, useState } from 'react'
import { Outlet, useLocation, useMatch } from 'react-router'
import { Alert, AlertAction, AlertDescription } from '@/components/ui/alert'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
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
import { canManage, PanelContext, type Keys, type Panel } from './panel'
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
  // Said on the page where it happened, and gone once the person moves on.
  const [notice, setNotice] = useState<{ text: string; at: string }>()
  const notify = useCallback((text: string) => setNotice({ text, at: window.location.pathname }), [])
  const [finding, setFinding] = useState(false)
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

  useEffect(() => setNotice((last) => (last?.at === pathname ? last : undefined)), [pathname])

  const current =
    organizations?.find((organization) => organization.pid === (inAddress ?? localStorage.getItem(lastKey))) ??
    organizations?.[0]
  const pid = current?.pid
  const manages = !!current && canManage(current)

  useEffect(() => {
    if (pid) localStorage.setItem(lastKey, pid)
  }, [pid])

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
  // A replaced photo's URL is released once the new one is showing, and the last on leaving.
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
    signOut: (everywhere) => signOut(everywhere).catch((cause) => notify(errorText(cause))),
    organizations,
    setOrganizations,
    refreshOrganizations,
    current,
    keys: keys && keys.org === pid && manages ? keys : undefined,
    reloadKeys,
    openFind: () => (leaveGuard.current ? leaveGuard.current() : setFinding(true)),
    guardFind,
    openNewOrganization: () => setCreating(true),
    notify,
  }

  return (
    <div className="isolate flex min-h-svh flex-col bg-stage">
      <SeasonLook />
      <a
        href="#content"
        className="sr-only rounded-lg bg-window px-4 py-2 font-semibold focus:not-sr-only focus:absolute focus:start-3 focus:top-3 focus:z-20"
      >
        {m.skip_to_content()}
      </a>
      {panel ? (
        <PanelContext value={panel}>
          <AttentionProvider>
            <TourProvider>
              <TopBar />
              <AttentionLine />
              <main id="content" tabIndex={-1} className="flex flex-1 flex-col px-4 pt-6 pb-16 outline-none sm:px-6 sm:pt-12 lg:px-10">
                {current?.suspended && (
                  <Alert variant="warning" role="status" className="mx-auto mb-6 w-full max-w-400 bg-window">
                    <HugeiconsIcon icon={Alert02Icon} aria-hidden="true" />
                    <AlertDescription className="text-foreground">{m.suspended_notice()}</AlertDescription>
                  </Alert>
                )}
                {notice?.at === pathname && (
                  <Alert className="mx-auto mb-6 w-full max-w-400 bg-window">
                    <HugeiconsIcon icon={InformationCircleIcon} aria-hidden="true" />
                    <AlertDescription className="text-foreground">{notice.text}</AlertDescription>
                    <AlertAction className="max-sm:col-start-3 max-sm:row-start-1 max-sm:row-end-3 max-sm:mt-0 max-sm:self-center">
                      <Button variant="ghost" size="icon-sm" aria-label={m.close()} onClick={() => setNotice(undefined)}>
                        <HugeiconsIcon icon={Cancel01Icon} aria-hidden="true" />
                      </Button>
                    </AlertAction>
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
  )
}

export function ShellSkeleton() {
  return (
    <div role="status" aria-label={m.loading()} className="flex flex-col">
      <div className="flex h-14 items-center justify-between border-b bg-window px-4 sm:h-20 sm:px-6">
        <Skeleton className="h-7 w-44 motion-reduce:animate-none" />
        <Skeleton className="size-9 rounded-full motion-reduce:animate-none" />
      </div>
      <div className="mx-auto flex w-full max-w-420 flex-col gap-6 px-4 pt-6 sm:px-6 sm:pt-12 lg:px-10">
        <Skeleton className="h-10 w-72 max-w-full motion-reduce:animate-none" />
        <Skeleton className="h-38 w-full rounded-xl motion-reduce:animate-none" />
        <div className="grid grid-cols-2 gap-4 md:grid-cols-4">
          {[0, 1, 2, 3].map((tile) => (
            <Skeleton key={tile} className="h-22 rounded-xl motion-reduce:animate-none" />
          ))}
        </div>
      </div>
    </div>
  )
}
