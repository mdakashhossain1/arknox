// Which seasonal look the home page wears, from the visitor's own date and time zone.
// The zone says the country well enough and nothing is sent anywhere. The language does not:
// an Arabic or English reader may well be in India.

/** Every look that can be shown. Only some have dates (`lookFor`); the others show when asked for with `?look=`. */
export const looks = ['new-year', 'winter', 'diwali', 'holi', 'eid', 'summer', 'monsoon', 'autumn', 'spring', 'national-day'] as const;
export type Look = (typeof looks)[number];

/** Month and day as one number: 1231 is 31 December. */
const dayOf = (date: Date) => (date.getMonth() + 1) * 100 + date.getDate();

/** From `start` to `end`, both included; a range may run over the new year. */
const within = (day: number, start: number, end: number) => (start <= end ? day >= start && day <= end : day >= start || day <= end);

const india = /^Asia\/(Kolkata|Calcutta)$/;

type Winter = { zones: RegExp; start: number; end: number };

// A zone that is not listed gets no winter: the Gulf and the tropics have no snow season.
const winters: Winter[] = [
  { zones: india, start: 1201, end: 209 },
  { zones: /^(Europe\/|Asia\/(Tokyo|Seoul|Shanghai|Kathmandu|Katmandu)$)/, start: 1201, end: 229 },
  { zones: /^America\/(New_York|Detroit|Chicago|Denver|Boise|Los_Angeles|Anchorage|Toronto|Winnipeg|Edmonton|Vancouver|Halifax|St_Johns|Regina|Indiana|Kentucky|Louisville)/, start: 1201, end: 229 },
  { zones: /^(Australia\/(Sydney|Melbourne|Hobart|Canberra|Adelaide)|Pacific\/Auckland)$/, start: 601, end: 831 },
];

/** A festival comes before the season; no match is the plain site. */
export function lookFor(date: Date, timeZone: string): Look | undefined {
  const day = dayOf(date);
  if (within(day, 1231, 102)) return 'new-year';
  if (india.test(timeZone) && (within(day, 125, 126) || within(day, 814, 815))) return 'national-day';
  if (winters.some((winter) => winter.zones.test(timeZone) && within(day, winter.start, winter.end))) return 'winter';
  return undefined;
}

/** The logo wears the same looks as the hero; a look asked for in the address wins over today's. */
export const logoLooks = looks;
export type LogoLook = Look;

export const logoLookFor = (asked: string | null, dated: Look | undefined): LogoLook | undefined => looks.find((look) => look === asked) ?? dated;
