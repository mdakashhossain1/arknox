export type Strength = { filled: number; weak: boolean }

/** Password lengths at which one more of the bar's five parts fills. */
export const steps = [1, 6, 10, 14, 18]

/** One word or none, with any digits and marks before or after it: `password123`, `20262026`. */
const oneWord = /^[^\p{L}]*[\p{L}\p{M}]*[^\p{L}]*$/u

/**
 * A hint while typing: length counts, but a single word with digits, or a password holding
 * the person's name or address, stays at the middle. The server has the last word.
 */
export function passwordStrength(password: string, known: string[]): Strength {
  const text = password.toLowerCase()
  const parts = known.flatMap((value) => value.toLowerCase().split('@')[0]!.split(/[^\p{L}\p{M}\p{N}]+/u))
  const easy = oneWord.test(password) || parts.some((part) => part.length > 3 && text.includes(part))
  const filled = steps.filter((step) => password.length >= step).length
  return { filled: easy ? Math.min(filled, 3) : filled, weak: easy || password.length < 10 }
}
