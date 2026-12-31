import { CSPProvider } from '@base-ui/react/csp-provider'
import { DirectionProvider } from '@base-ui/react/direction-provider'
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { ToastProvider } from '@/components/ui/toast'
import './index.css'
import App from './App.tsx'
import { m } from './paraglide/messages'
import { getLocale, getTextDirection } from './paraglide/runtime'
import { reloadOnNewCode } from './reloadOnce'
import { watchTheme } from './theme'

document.documentElement.lang = getLocale()
document.documentElement.dir = getTextDirection()
document.title = m.app_title()
watchTheme()
reloadOnNewCode()

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <DirectionProvider direction={getTextDirection()}>
      <CSPProvider disableStyleElements>
        <ToastProvider>
          <App />
        </ToastProvider>
      </CSPProvider>
    </DirectionProvider>
  </StrictMode>,
)
