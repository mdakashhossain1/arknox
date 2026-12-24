export type Severity = 'high' | 'medium' | 'low'

/** What the server says needs an owner or admin; `kind` tells which of the optional fields are present. */
export type AttentionItem = {
  key: string
  kind: string
  severity: Severity
  dismissible: boolean
  projectPid?: string
  projectName?: string
  instalmentPid?: string
  servicePid?: string
  name?: string
  amount?: number
  available?: number
  needed?: number
  currency?: string
  dueOn?: string
  nextBillOn?: string
  endsOn?: string
}
