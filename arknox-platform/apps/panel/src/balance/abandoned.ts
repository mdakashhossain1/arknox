/** The dialog was closed before the gateway's window opened; nothing is paid. */
export class Abandoned extends Error {}

export function stopIfAbandoned(signal?: AbortSignal) {
  if (signal?.aborted) throw new Abandoned('the dialog was closed')
}
