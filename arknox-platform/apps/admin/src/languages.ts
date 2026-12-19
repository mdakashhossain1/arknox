import { locales } from './paraglide/runtime'

export const languages = locales.map((locale) => ({
  value: locale,
  label: new Intl.DisplayNames([locale], { type: 'language' }).of(locale),
}))

/** The languages a quotation PDF has labels for; the API accepts the same list. */
export const documentLanguages = languages.filter(({ value }) => ['en', 'hi', 'ar'].includes(value))
