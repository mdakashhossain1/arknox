import { m } from './paraglide/messages'
import { getLocale, locales, setLocale, type Locale } from './paraglide/runtime'

export function LanguageSelect() {
  return (
    <div className="language">
      <select aria-label={m.language()} value={getLocale()} onChange={(event) => setLocale(event.target.value as Locale)}>
        {locales.map((locale) => (
          <option key={locale} value={locale} lang={locale}>
            {new Intl.DisplayNames([locale], { type: 'language' }).of(locale)}
          </option>
        ))}
      </select>
    </div>
  )
}
