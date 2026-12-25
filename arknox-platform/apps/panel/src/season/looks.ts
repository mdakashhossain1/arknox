// Which seasonal look a person sees, from their own date and time zone. The zone says the
// country well enough and nothing is sent anywhere. The language does not: an Arabic or
// English reader may well be in India. Kept in step with apps/web/src/season/looks.ts.

export const looks = ['winter', 'new-year'] as const
export type Look = (typeof looks)[number]

/** Month and day as one number: 1231 is 31 December. */
const dayOf = (date: Date) => (date.getMonth() + 1) * 100 + date.getDate()

/** From `start` to `end`, both included; a range may run over the new year. */
const within = (day: number, start: number, end: number) => (start <= end ? day >= start && day <= end : day >= start || day <= end)

type Winter = { zones: RegExp; start: number; end: number }

// A zone that is not listed gets no winter: the Gulf and the tropics have no snow season.
const winters: Winter[] = [
  { zones: /^Asia\/(Kolkata|Calcutta)$/, start: 1201, end: 209 },
  { zones: /^(Europe\/|Asia\/(Tokyo|Seoul|Shanghai|Kathmandu|Katmandu)$)/, start: 1201, end: 229 },
  { zones: /^America\/(New_York|Detroit|Chicago|Denver|Boise|Los_Angeles|Anchorage|Toronto|Winnipeg|Edmonton|Vancouver|Halifax|St_Johns|Regina|Indiana|Kentucky|Louisville)/, start: 1201, end: 229 },
  { zones: /^(Australia\/(Sydney|Melbourne|Hobart|Canberra|Adelaide)|Pacific\/Auckland)$/, start: 601, end: 831 },
]

/** A festival comes before the season; no match is the plain app. */
export function lookFor(date: Date, timeZone: string): Look | undefined {
  const day = dayOf(date)
  if (within(day, 1231, 102)) return 'new-year'
  if (winters.some((winter) => winter.zones.test(timeZone) && within(day, winter.start, winter.end))) return 'winter'
  return undefined
}

/** The doodle logo has its own list: summer has no dates yet, so it shows only when asked for with `?look=summer`. */
export const logoLooks = ['winter', 'new-year', 'summer'] as const
export type LogoLook = (typeof logoLooks)[number]

export const logoLookFor = (asked: string | null, dated: Look | undefined): LogoLook | undefined => logoLooks.find((look) => look === asked) ?? dated
