import { lazy, Suspense, useCallback, useEffect, useState } from 'react'
import { BrowserRouter, Navigate, Outlet, Route, Routes, useLocation } from 'react-router'
import { Spinner } from '@/components/ui/spinner'
import { LoadFailure } from './components/states'
import { Invite } from './auth/Invite'
import { SignIn } from './auth/SignIn'
import { TwoFactor } from './auth/TwoFactor'
import { api, onSessionLost, type ErrorCode, type Session } from './data'
import { NotFound } from './pages/NotFound'
import { SessionContext, useSession } from './session'
import { Shell } from './shell/Shell'
import { errorCode } from './useLoad'

const Account = lazy(() => import('./pages/Account').then((module) => ({ default: module.Account })))
const Audit = lazy(() => import('./pages/Audit').then((module) => ({ default: module.Audit })))
const ClientBalancePage = lazy(() => import('./pages/billing/ClientBalancePage').then((module) => ({ default: module.ClientBalancePage })))
const Billing = lazy(() => import('./pages/billing/Billing').then((module) => ({ default: module.Billing })))
const CustomerDetail = lazy(() => import('./pages/CustomerDetail').then((module) => ({ default: module.CustomerDetail })))
const Customers = lazy(() => import('./pages/Customers').then((module) => ({ default: module.Customers })))
const Home = lazy(() => import('./pages/Home').then((module) => ({ default: module.Home })))
const Hosting = lazy(() => import('./pages/hosting/Hosting').then((module) => ({ default: module.Hosting })))
const SiteDetail = lazy(() => import('./pages/hosting/SiteDetail').then((module) => ({ default: module.SiteDetail })))
const ProjectDetail = lazy(() => import('./pages/projects/ProjectDetail').then((module) => ({ default: module.ProjectDetail })))
const Projects = lazy(() => import('./pages/projects/Projects').then((module) => ({ default: module.Projects })))
const Roles = lazy(() => import('./pages/Roles').then((module) => ({ default: module.Roles })))
const Settings = lazy(() => import('./pages/settings/Settings').then((module) => ({ default: module.Settings })))
const Staff = lazy(() => import('./pages/Staff').then((module) => ({ default: module.Staff })))
const TwoFactorSetup = lazy(() => import('./auth/TwoFactorSetup').then((module) => ({ default: module.TwoFactorSetup })))

const stepPath = { anonymous: '/sign-in', code: '/two-factor', setup: '/two-factor/setup' }

function Protected() {
  const { session } = useSession()
  const location = useLocation()
  if (session.step === 'ready') return <Outlet />
  return <Navigate to={stepPath[session.step]} state={{ from: location.pathname + location.search }} replace />
}

export default function App() {
  const [session, setSession] = useState<Session>()

  const [failure, setFailure] = useState<ErrorCode>()

  const load = useCallback(() => {
    api.session().then(setSession, (error) => setFailure(errorCode(error)))
  }, [])

  useEffect(() => {
    load()
    return onSessionLost(load)
  }, [load])

  if (!session) {
    return (
      <div className="grid min-h-svh place-items-center">
        {failure ? (
          <LoadFailure
            error={failure}
            onRetry={() => {
              setFailure(undefined)
              load()
            }}
          />
        ) : (
          <Spinner className="size-6" />
        )}
      </div>
    )
  }

  return (
    <SessionContext.Provider value={{ session, setSession }}>
      <BrowserRouter>
        <Routes>
          <Route path="/sign-in" element={<SignIn />} />
          <Route path="/invite" element={<Invite />} />
          <Route path="/two-factor" element={<TwoFactor />} />
          <Route
            path="/two-factor/setup"
            element={
              <Suspense fallback={null}>
                <TwoFactorSetup />
              </Suspense>
            }
          />
          <Route element={<Protected />}>
            <Route element={<Shell />}>
              <Route index element={<Home />} />
              <Route path="customers" element={<Customers />} />
              <Route path="customers/:pid" element={<CustomerDetail />} />
              <Route path="projects" element={<Projects />} />
              <Route path="projects/:pid" element={<ProjectDetail />} />
              <Route path="billing" element={<Billing />} />
              <Route path="billing/balances/:pid" element={<ClientBalancePage />} />
              <Route path="hosting" element={<Hosting />} />
              <Route path="hosting/:pid" element={<SiteDetail />} />
              <Route path="staff" element={<Staff />} />
              <Route path="staff/roles" element={<Roles />} />
              <Route path="staff/:pid" element={<Staff />} />
              <Route path="audit" element={<Audit />} />
              <Route path="settings" element={<Settings />} />
              <Route path="settings/:section" element={<Settings />} />
              <Route path="account" element={<Account />} />
              <Route path="*" element={<NotFound />} />
            </Route>
          </Route>
        </Routes>
      </BrowserRouter>
    </SessionContext.Provider>
  )
}
