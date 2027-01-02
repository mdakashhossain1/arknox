import { lazy, Suspense, useCallback, useEffect, useRef, useState, type ReactNode } from 'react'
import { createBrowserRouter, Navigate, Outlet, Route, Routes, useLocation, useNavigate, useParams } from 'react-router'
import { RouterProvider } from 'react-router/dom'
import { Button } from '@/components/ui/button'
import { Spinner } from '@/components/ui/spinner'
import { api, ApiError, errorText, sessionEndedEvent, type User } from './api'
import { AuthShell } from './auth/AuthShell'
import { ForgotPassword } from './auth/ForgotPassword'
import { Join } from './auth/Join'
import { ProviderLink } from './auth/OAuth'
import { FormError, primaryButton } from './auth/parts'
import { pendingInvitation } from './auth/pendingInvitation'
import { Register } from './auth/Register'
import { ResetPassword } from './auth/ResetPassword'
import { SignIn } from './auth/SignIn'
import { VerifyEmail } from './auth/VerifyEmail'
import { Account } from './pages/Account'
import { Home } from './pages/Home'
import { Balance } from './pages/Balance'
import { Payments } from './pages/Payments'
import { Hosting } from './pages/Hosting'
import { HostingSite } from './pages/HostingSite'
import { Identity } from './pages/Identity'
import { Keys } from './pages/Keys'
import { Members } from './pages/Members'
import { OrganizationSettings } from './pages/OrganizationSettings'
import { Project } from './pages/Project'
import { Projects } from './pages/Projects'
import { Services } from './pages/Services'
import { Store, StoreAdd } from './pages/Store'
import { StoreOrderPage, StoreOrders } from './pages/StoreOrders'
import { StoreProductPage } from './pages/StoreProduct'
import { m } from './paraglide/messages'
import { forgetSession } from './session'
import { AppShell, ShellSkeleton } from './shell/AppShell'
import { Crash } from './shell/Crash'
import { NotFound } from './shell/Page'
import { canManage, usePanel } from './shell/panel'
import { PlatformGate } from './platform/PlatformGate'

const QuotePage = lazy(() => import('./quote/QuotePage').then((module) => ({ default: module.QuotePage })))

const ReceiptCheck = lazy(() => import('./verify/ReceiptCheck').then((module) => ({ default: module.ReceiptCheck })))

type Session = { user: User | null; left?: boolean } | { failure: unknown } | undefined

export default function App() {
  const [router] = useState(() =>
    createBrowserRouter([
      {
        path: '/q',
        element: (
          <Suspense fallback={<div className="grid min-h-svh place-items-center"><Spinner className="size-8" /></div>}>
            <QuotePage />
          </Suspense>
        ),
        errorElement: <Crash />,
      },
      {
        path: '/verify/receipt/:payment',
        element: (
          <Suspense fallback={<div className="grid min-h-svh place-items-center"><Spinner className="size-8" /></div>}>
            <ReceiptCheck />
          </Suspense>
        ),
        errorElement: <Crash />,
      },
      { path: '*', element: <Screens />, errorElement: <Crash /> },
    ]),
  )
  return (
    <PlatformGate>
      <RouterProvider router={router} />
    </PlatformGate>
  )
}

function Screens() {
  const [session, setSession] = useState<Session>()
  const location = useLocation()
  const navigate = useNavigate()

  const load = useCallback(() => {
    api<User>('/auth/current').then(
      (user) => setSession({ user }),
      (failure) => {
        if (failure instanceof ApiError && failure.status === 401) {
          forgetSession()
          setSession({ user: null })
        } else setSession({ failure })
      },
    )
  }, [])
  useEffect(load, [load])
  useEffect(() => {
    const onPageShow = (event: PageTransitionEvent) => {
      if (!event.persisted) return
      setSession(undefined)
      load()
    }
    window.addEventListener('pageshow', onPageShow)
    return () => window.removeEventListener('pageshow', onPageShow)
  }, [load])

  useEffect(() => {
    const onSessionEnded = () => {
      forgetSession()
      setSession((last) => (last && 'user' in last && last.user ? { user: null } : last))
    }
    window.addEventListener(sessionEndedEvent, onSessionEnded)
    return () => window.removeEventListener(sessionEndedEvent, onSessionEnded)
  }, [])

  const setUser = (user: User) => setSession({ user })

  const seen = useRef<string | null | undefined>(undefined)
  const signedIn = session && 'user' in session ? (session.user?.pid ?? null) : undefined
  useEffect(() => {
    if (signedIn === undefined) return
    if (seen.current !== undefined && seen.current !== signedIn) forgetSession()
    seen.current = signedIn
  }, [signedIn])

  /** Signs out without leaving the page, as an invitation for another address asks. */
  async function leaveSession() {
    await api('/auth/logout', 'POST')
    forgetSession()
    setSession({ user: null })
  }

  async function signOut(everywhere?: boolean) {
    await api(everywhere ? '/auth/logout-all' : '/auth/logout', 'POST')
    forgetSession()
    setSession({ user: null, left: true })
    void navigate('/login', { replace: true })
  }

  function withSession(render: (user: User | null, left?: boolean) => ReactNode, pending: ReactNode) {
    if (!session) return pending
    if ('failure' in session) {
      return (
        <div className="mx-auto flex min-h-svh w-full max-w-sm flex-col justify-center gap-4 px-4 py-16">
          <FormError error={errorText(session.failure)} />
          <Button
            className={primaryButton}
            onClick={() => {
              setSession(undefined)
              load()
            }}
          >
            {m.retry()}
          </Button>
        </div>
      )
    }
    return render(session.user, session.left)
  }

  const spinner = (
    <div className="grid flex-1 place-items-center py-16">
      <Spinner className="size-8 text-muted-foreground" />
    </div>
  )
  const from = (location.state as { from?: string } | null)?.from
  const guest = (screen: ReactNode) =>
    withSession((user) => (user ? <Navigate to={from ?? '/'} replace /> : screen), spinner)

  return (
    <Routes>
      <Route
        element={withSession(
          (user, left) =>
            user ? (
              <AppShell user={user} setUser={setUser} signOut={signOut} />
            ) : (
              <Navigate to="/login" replace state={left ? null : { from: location.pathname }} />
            ),
          <ShellSkeleton />,
        )}
      >
        <Route index element={<FirstHome />} />
        <Route path="/o/:org" element={<InOrganization />}>
          <Route index element={<Home />} />
          <Route path="keys" element={<Keys />} />
          <Route element={<ManagersOnly />}>
            <Route path="projects" element={<Projects />} />
            <Route path="projects/:project" element={<Project />} />
            <Route path="services" element={<Services />} />
            <Route path="store" element={<Store />} />
            <Route path="store/orders" element={<StoreOrders />} />
            <Route path="store/orders/:order" element={<StoreOrderPage />} />
            <Route path="store/:slug" element={<StoreProductPage />} />
            <Route path="hosting" element={<Hosting />} />
            <Route path="hosting/:site" element={<HostingSite />} />
            <Route path="identity" element={<Identity />} />
            <Route path="balance" element={<Balance />} />
            <Route path="payments" element={<Payments />} />
          </Route>
          <Route path="members" element={<Members />} />
          <Route path="settings" element={<OrganizationSettings />} />
        </Route>
        <Route path="/store/add/:slug" element={<StoreAdd />} />
        <Route path="/account" element={<Account />} />
        <Route path="*" element={<NotFound />} />
      </Route>
      <Route
        element={
          <AuthShell>
            <Outlet />
          </AuthShell>
        }
      >
        <Route path="/login" element={guest(<SignIn onSignedIn={setUser} />)} />
        <Route path="/login/:provider" element={guest(<ProviderLink onSignedIn={setUser} />)} />
        <Route path="/register" element={guest(<Register onSignedIn={setUser} />)} />
        <Route path="/forgot-password" element={<ForgotPassword />} />
        <Route path="/reset-password" element={<ResetPassword />} />
        <Route path="/verify-email" element={<VerifyEmail />} />
        <Route
          path="/join"
          element={withSession(
            (user) => <Join user={user} onSignedIn={setUser} onSignOut={leaveSession} />,
            spinner,
          )}
        />
      </Route>
    </Routes>
  )
}

function FirstHome() {
  const { current, openNewOrganization } = usePanel()
  const invitation = pendingInvitation()
  if (invitation) return <Navigate to={`/join#${invitation}`} replace />
  if (current) return <Navigate to={`/o/${current.pid}`} replace />

  return (
    <div className="mx-auto flex flex-col items-center gap-4 py-8">
      <p className="font-bold">{m.organization_none()}</p>
      <Button onClick={openNewOrganization}>{m.organization_new()}</Button>
    </div>
  )
}

function ManagersOnly() {
  const { current } = usePanel()
  return current && canManage(current) ? <Outlet /> : <NotFound />
}

function InOrganization() {
  const { organizations } = usePanel()
  const { org } = useParams()
  return organizations.some((organization) => organization.pid === org) ? <Outlet /> : <Navigate to="/" replace />
}
