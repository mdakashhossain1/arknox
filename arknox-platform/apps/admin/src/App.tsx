import { lazy, Suspense, useCallback, useEffect, useRef, useState } from 'react'
import { createBrowserRouter, Navigate, Outlet, Route, Routes, useLocation } from 'react-router'
import { RouterProvider } from 'react-router/dom'
import { Spinner } from '@/components/ui/spinner'
import { LoadFailure } from './components/states'
import { Invite } from './auth/Invite'
import { SignIn } from './auth/SignIn'
import { TwoFactor } from './auth/TwoFactor'
import { Crash } from './pages/Crash'
import { api, onSessionLost, type ErrorCode, type Session } from './data'
import { NotFound } from './pages/NotFound'
import { clearRangeMemory } from './range/useRange'
import { SessionContext, useSession } from './session'
import { Shell } from './shell/Shell'
import { errorCode } from './useLoad'

const Account = lazy(() => import('./pages/Account').then((module) => ({ default: module.Account })))
const Audit = lazy(() => import('./pages/Audit').then((module) => ({ default: module.Audit })))
const Operations = lazy(() => import('./pages/Operations').then((module) => ({ default: module.Operations })))
const ClientBalancePage = lazy(() => import('./pages/billing/ClientBalancePage').then((module) => ({ default: module.ClientBalancePage })))
const Billing = lazy(() => import('./pages/billing/Billing').then((module) => ({ default: module.Billing })))
const ClientDetail = lazy(() => import('./pages/clients/ClientDetail').then((module) => ({ default: module.ClientDetail })))
const Content = lazy(() => import('./pages/content/Content').then((module) => ({ default: module.Content })))
const PostEditor = lazy(() => import('./pages/content/PostEditor').then((module) => ({ default: module.PostEditor })))
const Clients = lazy(() => import('./pages/clients/Clients').then((module) => ({ default: module.Clients })))
const Builder = lazy(() => import('./pages/sales/Builder').then((module) => ({ default: module.Builder })))
const LeadPage = lazy(() => import('./pages/sales/LeadPage').then((module) => ({ default: module.LeadPage })))
const Messages = lazy(() => import('./pages/Messages').then((module) => ({ default: module.Messages })))
const Leads = lazy(() => import('./pages/sales/Leads').then((module) => ({ default: module.Leads })))
const QuotationPage = lazy(() => import('./pages/sales/QuotationPage').then((module) => ({ default: module.QuotationPage })))
const Quotations = lazy(() => import('./pages/sales/Quotations').then((module) => ({ default: module.Quotations })))
const Home = lazy(() => import('./pages/Home').then((module) => ({ default: module.Home })))
const Hosting = lazy(() => import('./pages/hosting/Hosting').then((module) => ({ default: module.Hosting })))
const SiteDetail = lazy(() => import('./pages/hosting/SiteDetail').then((module) => ({ default: module.SiteDetail })))
const ProjectDetail = lazy(() => import('./pages/projects/ProjectDetail').then((module) => ({ default: module.ProjectDetail })))
const Projects = lazy(() => import('./pages/projects/Projects').then((module) => ({ default: module.Projects })))
const Services = lazy(() => import('./pages/services/Services').then((module) => ({ default: module.Services })))
const ServiceDetail = lazy(() => import('./pages/services/ServiceDetail').then((module) => ({ default: module.ServiceDetail })))
const Store = lazy(() => import('./pages/store/Store').then((module) => ({ default: module.Store })))
const ProductEditor = lazy(() => import('./pages/store/ProductEditor').then((module) => ({ default: module.ProductEditor })))
const OrderDetail = lazy(() => import('./pages/store/OrderDetail').then((module) => ({ default: module.OrderDetail })))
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
  const [router] = useState(() => createBrowserRouter([{ path: '*', element: <Screens />, errorElement: <Crash /> }]))

  const [failure, setFailure] = useState<ErrorCode>()

  const load = useCallback(() => {
    api.session().then(setSession, (error) => setFailure(errorCode(error)))
  }, [])

  useEffect(() => {
    load()
    return onSessionLost(load)
  }, [load])

  const seen = useRef<string | undefined>(undefined)
  const staffPid = session?.step === 'ready' ? session.staff.pid : undefined
  useEffect(() => {
    if (seen.current && seen.current !== staffPid) clearRangeMemory()
    seen.current = staffPid
  }, [staffPid])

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
      <RouterProvider router={router} />
    </SessionContext.Provider>
  )
}

function Screens() {
  return (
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
          <Route path="clients" element={<Clients />} />
          <Route path="clients/:pid" element={<ClientDetail />} />
          <Route path="sales" element={<Leads />} />
          <Route path="sales/leads/:pid" element={<LeadPage />} />
          <Route path="sales/quotations" element={<Quotations />} />
          <Route path="sales/quotations/new" element={<Builder />} />
          <Route path="sales/quotations/:pid" element={<QuotationPage />} />
          <Route path="sales/quotations/:pid/edit" element={<Builder />} />
          <Route path="messages" element={<Messages />} />
          <Route path="projects" element={<Projects />} />
          <Route path="projects/:pid" element={<ProjectDetail />} />
          <Route path="services" element={<Services />} />
          <Route path="services/:pid" element={<ServiceDetail />} />
          <Route path="store" element={<Store />} />
          <Route path="store/products/:pid" element={<ProductEditor />} />
          <Route path="store/orders/:pid" element={<OrderDetail />} />
          <Route path="billing" element={<Billing />} />
          <Route path="billing/balances/:pid" element={<ClientBalancePage />} />
          <Route path="hosting" element={<Hosting />} />
          <Route path="hosting/:pid" element={<SiteDetail />} />
          <Route path="staff" element={<Staff />} />
          <Route path="staff/roles" element={<Roles />} />
          <Route path="staff/:pid" element={<Staff />} />
          <Route path="audit/*" element={<Audit />} />
          <Route path="operations" element={<Operations />} />
          <Route path="content" element={<Content />} />
          <Route path="content/posts/new" element={<PostEditor />} />
          <Route path="content/posts/:pid" element={<PostEditor />} />
          <Route path="content/:section" element={<Content />} />
          <Route path="settings" element={<Settings />} />
          <Route path="settings/:section" element={<Settings />} />
          <Route path="account" element={<Account />} />
          <Route path="*" element={<NotFound />} />
        </Route>
      </Route>
    </Routes>
  )
}
