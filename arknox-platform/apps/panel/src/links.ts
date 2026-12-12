import { getLocale } from './paraglide/runtime'

// Same value as `site` in apps/web/astro.config.mjs; a test keeps the two in step.
export const defaultSiteUrl = 'https://arknox.in'

export function siteLink(page: 'privacy' | 'terms' | 'contact', locale: string = getLocale()) {
  const site = (import.meta.env.VITE_SITE_URL || defaultSiteUrl).replace(/\/$/, '')
  return `${site}${locale === 'en' ? '' : `/${locale}`}/${page}`
}
