// Pages that still read sample data from data/mock.ts show the "Sample data" badge. Every other
// page is on the real API (see data/index.ts). Remove an entry here when its page moves over.
const sampleSettings = ['general', 'sign-in', 'payments', 'tax']

export function showsSampleData(pathname: string, search: string) {
  if (/^\/hosting(\/|$)/.test(pathname)) return true
  // Hosting payments waiting for approval are still sample; the other billing tabs are real.
  if (/^\/billing\/?$/.test(pathname)) return new URLSearchParams(search).get('tab') === 'approvals'
  const setting = /^\/settings(?:\/([^/]+))?\/?$/.exec(pathname)
  if (setting) return sampleSettings.includes(setting[1] ?? 'general')
  return false
}
