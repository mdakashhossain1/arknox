import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import './index.css'
import App from './App.tsx'
import { m } from './paraglide/messages'
import { getLocale, getTextDirection } from './paraglide/runtime'

// setLocale reloads the page, so this stays correct without tracking changes.
document.documentElement.lang = getLocale()
document.documentElement.dir = getTextDirection()
document.title = m.panel_title()

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App />
  </StrictMode>,
)
