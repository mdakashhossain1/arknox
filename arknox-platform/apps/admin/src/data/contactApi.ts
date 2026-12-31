import { request } from './staffApi'
import type { ContactApi, ContactMessage, ContactPage } from './types'

export const contactApi: ContactApi = {
  contactMessages: ({ status, page }) => {
    const params = new URLSearchParams({ page: String(page) })
    if (status) params.set('status', status)
    return request<ContactPage>('GET', `/contact-messages?${params}`)
  },
  contactMessage: (pid) => request<ContactMessage>('GET', `/contact-messages/${encodeURIComponent(pid)}`),
  handleContactMessage: (pid) => request<ContactMessage>('POST', `/contact-messages/${encodeURIComponent(pid)}/handle`),
}
