// Pages that link to a billing tab check this list, so no link lands on a tab that is not shown.
// Settings holds client bank transfers and payment reminders.
export const billingTabs = ['due', 'approvals', 'balances', 'history', 'settings'] as const
export type BillingTab = (typeof billingTabs)[number]

export const billingTabShown = (tab: string): tab is BillingTab => (billingTabs as readonly string[]).includes(tab)
