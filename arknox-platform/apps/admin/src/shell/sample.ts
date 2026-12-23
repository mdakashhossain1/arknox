// Pages that still read sample data from data/mock.ts show the "Sample data" badge. Every other
// page is on the real API (see data/index.ts). Remove an entry here when its page moves over.
const sampleSettings = ['tax']

export function showsSampleData(pathname: string) {
  if (/^\/hosting(\/|$)/.test(pathname)) return true
  const setting = /^\/settings(?:\/([^/]+))?\/?$/.exec(pathname)
  if (setting) return sampleSettings.includes(setting[1] ?? 'general')
  return false
}
