/** The zero of the Arabic-Indic, Persian and Devanagari digits. */
const zeros = [0x0660, 0x06f0, 0x0966]

/** Digits typed on an Arabic, Persian or Hindi keyboard as the ASCII digits the server reads. */
export const asciiDigits = (text: string) =>
  text.replace(/[\u0660-\u0669\u06f0-\u06f9\u0966-\u096f]/g, (digit) => {
    const code = digit.charCodeAt(0)
    return String(code - zeros.findLast((zero) => zero <= code)!)
  })

/** Props that let a mailed or texted code be typed in any of those digits. */
export const codeDigits = {
  validationType: 'none',
  inputMode: 'numeric',
  normalizeValue: (text: string) => asciiDigits(text).replace(/\D/g, ''),
} as const

/**
 * What an amount field keeps of the typed text: ASCII digits and the marks people write in
 * numbers. The marks stay as typed; `amountValue` reads them.
 */
export const amountText = (text: string) => asciiDigits(text).replace(/[^\d.,\u066b\u066c]/g, '')

/**
 * The number an amount field holds, or NaN. A comma before groups of digits separates
 * thousands (1,000 or 1,00,000); any other comma is a decimal point (1,50).
 */
export const amountValue = (text: string) =>
  Number(text.replace(/[,\u066c](?=\d{2,3}[,\u066c]|\d{3}(?!\d))/g, '').replace(/[,\u066b]/g, '.'))
