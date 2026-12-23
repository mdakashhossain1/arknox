/** The zero of the Arabic-Indic and Persian digits. */
const zeros = [0x0660, 0x06f0]

const asciiDigits = (text: string) =>
  text.replace(/[\u0660-\u0669\u06f0-\u06f9]/g, (digit) => {
    const code = digit.charCodeAt(0)
    return String(code - zeros.findLast((zero) => zero <= code)!)
  })

/**
 * The number in `text` when a comma in it is the decimal point: 12.5 for `₹12,50`, NaN when it
 * makes no number (`1.250,50`). Undefined when every comma groups digits. A comma before groups of
 * digits separates thousands (1,000 or 1,00,000), as does any comma with a decimal point after it.
 */
export function commaDecimal(text: string) {
  const number = asciiDigits(text).match(/,?\d[\d.,\u066b\u066c]*/)?.[0] ?? ''
  const plain = number.replace(/[,\u066c](?=\d{2,3}[,\u066c]|\d{3}(?!\d))/g, '')
  if (!plain.includes(',') || /,.*[.\u066b]/.test(plain)) return undefined
  return Number(plain.replace(/[,\u066b]/g, '.'))
}
