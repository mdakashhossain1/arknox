/** The form field Turnstile fills; it travels to the API as a header, never in the body. */
export const BOT_CHECK_FIELD = 'cf-turnstile-response'

/**
 * Splits the check's token off a form's fields. Answers the remaining fields and the header to
 * send with them.
 */
export function withBotCheck(fields: Record<string, string>): [Record<string, string>, Record<string, string> | undefined] {
  const { [BOT_CHECK_FIELD]: token, ...rest } = fields
  return [rest, token ? { [BOT_CHECK_FIELD]: token } : undefined]
}
