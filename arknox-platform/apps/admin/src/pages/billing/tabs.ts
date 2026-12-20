// Bank transfer has no server side yet, so its settings tab stays hidden. Pages that link to a
// billing tab check this list, so no link lands on a tab that is not shown.
export const billingTabs = ['due', 'approvals', 'balances', 'history'] as const
export type BillingTab = (typeof billingTabs)[number]

export const billingTabShown = (tab: string): tab is BillingTab => (billingTabs as readonly string[]).includes(tab)
