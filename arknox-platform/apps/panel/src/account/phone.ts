import { callingCodes } from '../data/callingCodes'
import { asciiDigits } from '../digits'

const byCountry = new Map(callingCodes)

/** National numbers in these countries keep their leading 0 after the calling code. */
const keepsLeadingZero = new Set(['CG', 'CI', 'GA', 'IT', 'SM', 'VA'])

/** E.164 digits, the country's calling code counted; the server checks the same range. */
export const phoneDigits = { min: 8, max: 15 }
const e164 = new RegExp(`^\\+\\d{${phoneDigits.min},${phoneDigits.max}}$`)

export const callingCode = (country: string) => byCountry.get(country)

export type CountryOption = { value: string; label: string; code: string }

/** The countries in the language of the page, sorted by their name there. */
export function countryOptions(locale: string): CountryOption[] {
  let names: Intl.DisplayNames | undefined
  try {
    names = new Intl.DisplayNames([locale], { type: 'region' })
  } catch {
    names = undefined
  }
  const collator = new Intl.Collator(locale)
  return callingCodes
    .map(([value, code]) => {
      let name = value
      try {
        name = names?.of(value) ?? value
      } catch {
        // An engine that does not know a code shows the code itself.
      }
      return { value, code, label: name }
    })
    .sort((a, b) => collator.compare(a.label, b.label))
}

/** Time zones whose country is clear from the zone name; the visitor's place beats a language tag such as `en-GB`. */
const zoneCountries: Record<string, string> = {
  'Asia/Kolkata': 'IN',
  'Asia/Calcutta': 'IN',
  'Asia/Dhaka': 'BD',
  'Asia/Karachi': 'PK',
  'Asia/Colombo': 'LK',
  'Asia/Kathmandu': 'NP',
  'Asia/Dubai': 'AE',
  'Asia/Riyadh': 'SA',
  'Asia/Qatar': 'QA',
  'Asia/Kuwait': 'KW',
  'Asia/Singapore': 'SG',
  'Asia/Jakarta': 'ID',
  'Asia/Manila': 'PH',
  'Asia/Bangkok': 'TH',
  'Asia/Tokyo': 'JP',
  'Asia/Seoul': 'KR',
  'Africa/Cairo': 'EG',
  'Africa/Lagos': 'NG',
  'Africa/Nairobi': 'KE',
  'Africa/Johannesburg': 'ZA',
  'Europe/London': 'GB',
  'Europe/Berlin': 'DE',
  'Europe/Paris': 'FR',
  'Australia/Sydney': 'AU',
  'America/New_York': 'US',
  'America/Chicago': 'US',
  'America/Los_Angeles': 'US',
  'America/Toronto': 'CA',
}

/**
 * The country to start the phone field with: the browser's time zone when it names one, else
 * the region of the browser's language (`IN` for `hi-IN`), else nothing, so no country is
 * assumed for everyone.
 */
export function browserCountry(
  languages: readonly string[] = navigator.languages ?? [],
  zone: string = Intl.DateTimeFormat().resolvedOptions().timeZone,
): string | undefined {
  const fromZone = zoneCountries[zone]
  if (fromZone && byCountry.has(fromZone)) return fromZone
  for (const language of languages) {
    try {
      const region = new Intl.Locale(language).region
      if (region && byCountry.has(region)) return region
    } catch {
      // Skips a malformed language tag.
    }
  }
  return undefined
}

/** The part of a stored number after the country's calling code. */
export function nationalPart(phone: string | null | undefined, country: string | null | undefined) {
  if (!phone) return ''
  const code = country && byCountry.get(country)
  return code && phone.startsWith(`+${code}`) ? phone.slice(code.length + 1) : phone
}

/**
 * The number in E.164 form, `''` when nothing was typed, or `null` when it cannot be one.
 * A number typed with its own `+` must start with the country's code; otherwise the country's code is put in
 * front and a leading trunk 0 is dropped where the country does not keep it.
 */
export function toE164(country: string | undefined, typed: string): string | null {
  const text = asciiDigits(typed).trim()
  let digits = text.replace(/[\s().-]/g, '')
  if (!digits) return ''
  const code = country && byCountry.get(country)
  if (!code) return null
  if (digits.startsWith('+')) return e164.test(digits) && digits.startsWith(`+${code}`) ? digits : null
  if (!/^\d+$/.test(digits)) return null
  if (digits.startsWith('0') && !keepsLeadingZero.has(country)) digits = digits.slice(1)
  const full = `+${code}${digits}`
  return e164.test(full) ? full : null
}
