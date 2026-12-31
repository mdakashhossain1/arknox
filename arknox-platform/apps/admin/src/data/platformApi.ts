import { mockApi } from './mock'
import { request } from './staffApi'
import type { AdminApi, BotCheck, SignInProvider, SignInProviderId, Maintenance, Settings, SocialLink } from './types'

const done = async (call: Promise<unknown>) => void (await call)

type PlatformSettings = Pick<Settings, 'maintenance' | 'links' | 'botCheck' | 'google' | 'github' | 'claude' | 'chatgpt' | 'billing'>

// Settings > General and Sign-in methods are real; mail comes from its own API, and payments
// and tax are still sample data, read from the mock beside them.
export const platformApi: Pick<AdminApi, 'settings' | 'saveMaintenance' | 'saveSocialLink' | 'removeSocialLink' | 'saveBotCheck' | 'saveSignIn' | 'saveFiscalYear'> = {
  settings: async () => {
    const [sample, platform] = await Promise.all([mockApi.settings(), request<PlatformSettings>('GET', '/settings/platform')])
    return { ...sample, ...platform }
  },
  saveMaintenance: (input: Maintenance) => done(request('PUT', '/settings/maintenance', input)),
  saveSocialLink: ({ pid, ...input }: Omit<SocialLink, 'pid'> & { pid?: string }) =>
    done(pid ? request('PUT', `/settings/social-links/${encodeURIComponent(pid)}`, input) : request('POST', '/settings/social-links', input)),
  removeSocialLink: (pid) => done(request('DELETE', `/settings/social-links/${encodeURIComponent(pid)}`)),
  saveBotCheck: (input: Omit<BotCheck, 'secretKey' | 'configured'> & { secretKey?: string }, code: string) =>
    done(request('PUT', '/settings/bot-check', { ...input, code })),
  saveSignIn: (provider: SignInProviderId, input: Pick<SignInProvider, 'on' | 'clientId'> & { clientSecret?: string }, code: string) =>
    done(request('PUT', `/settings/${provider}`, { ...input, code })),
  saveFiscalYear: (month, code) => done(request('PUT', '/settings/fiscal-year', { month, code })),
}
