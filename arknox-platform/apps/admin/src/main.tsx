import { DirectionProvider } from '@base-ui/react/direction-provider'
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { ToastProvider } from '@/components/ui/toast'
import './index.css'
import App from './App.tsx'
import { m } from './paraglide/messages'
import { getLocale, getTextDirection } from './paraglide/runtime'
import { watchTheme } from './theme'

document.documentElement.lang = getLocale()
document.documentElement.dir = getTextDirection()
document.title = m.app_title()
watchTheme()

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <DirectionProvider direction={getTextDirection()}>
      <ToastProvider>
        <App />
      </ToastProvider>
    </DirectionProvider>
  </StrictMode>,
)
