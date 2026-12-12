import { locales } from './paraglide/runtime'

export const languages = locales.map((locale) => ({
  value: locale,
  label: new Intl.DisplayNames([locale], { type: 'language' }).of(locale),
}))
