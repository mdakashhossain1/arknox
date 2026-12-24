import { m } from './paraglide/messages'

/** The server takes a reason of 3 to 500 characters, spaces around it left out. */
export const reasonLimit = 500

export const reasonGiven = (value: string) => value.trim().length >= 3

/** For a required field's `validate`: a reason of only spaces, or one too short. An empty one is the field's own error. */
export const reasonProblem = (value: unknown) => (!value || reasonGiven(String(value)) ? null : m.reason_required())
export const reasonToSend = (value: string) => value.trim().replace(/[^\S\r\n]+/g, ' ')
