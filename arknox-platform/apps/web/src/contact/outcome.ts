export type Outcome = 'saved' | 'invalid' | 'limited' | 'failed' | 'rejected';

export const BOT_CHECK_FIELD = 'cf-turnstile-response';

const FIELD_OF_CODE: Record<string, string> = {
  invalid_name: 'name',
  invalid_email: 'email',
  invalid_phone: 'phone',
  invalid_service: 'service',
  invalid_message: 'message',
};

/** Only a network error (status 0) or a server fault sends the visitor on to WhatsApp. */
export function outcomeOf(status: number): Outcome {
  if (status === 201) return 'saved';
  if (status === 429) return 'limited';
  if (status === 400) return 'invalid';
  if (status === 0 || status >= 500) return 'failed';
  return 'rejected';
}

export const fieldOfCode = (code: string | undefined) => (code ? FIELD_OF_CODE[code] : undefined);

/** The seconds a `Retry-After` header asks for, or undefined when it is missing or not a number. */
export function retryAfterSeconds(header: string | null): number | undefined {
  if (header === null || !/^\d{1,7}$/.test(header.trim())) return undefined;
  const seconds = Number(header);
  return seconds > 0 ? seconds : undefined;
}

export function formatWait(seconds: number, locale: string): string {
  const [unit, size] = seconds >= 3600 ? (['hour', 3600] as const) : seconds >= 60 ? (['minute', 60] as const) : (['second', 1] as const);
  return new Intl.NumberFormat(locale, { style: 'unit', unit, unitDisplay: 'long' }).format(Math.ceil(seconds / size));
}
