import { m } from '../paraglide/messages'

export type TourStep = {
  id: string
  /** The release that added the step; the server keeps the same number for the same id. */
  since: number
  target: string
  /** Where the popover sits beside the target: centred, or at the inline end of it. */
  align: 'center' | 'end'
  managersOnly: boolean
  title: () => string
  body: () => string
  /** Where "Show me" goes in a mini tour; the target is only highlighted when absent. */
  to?: (organization: string) => string
}

export const tourSteps: TourStep[] = [
  {
    id: 'balance',
    since: 1,
    target: '[data-tour="balance"]',
    align: 'center',
    managersOnly: true,
    title: m.tour_balance_title,
    body: m.tour_balance_body,
  },
  {
    id: 'projects',
    since: 1,
    target: '[data-tour="projects"]',
    align: 'center',
    managersOnly: true,
    title: m.tour_projects_title,
    body: m.tour_projects_body,
  },
  {
    id: 'services_store',
    since: 1,
    target: '[data-tour="services"]',
    align: 'center',
    managersOnly: true,
    title: m.tour_services_store_title,
    body: m.tour_services_store_body,
  },
  {
    id: 'notifications',
    since: 1,
    target: '[data-tour="notifications"]',
    align: 'end',
    managersOnly: false,
    title: m.tour_notifications_title,
    body: m.tour_notifications_body,
  },
  {
    id: 'help',
    since: 1,
    target: '[data-tour="help"]',
    align: 'end',
    managersOnly: false,
    title: m.tour_help_title,
    body: m.tour_help_body,
  },
]
