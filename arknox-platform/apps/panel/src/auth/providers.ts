export const providerIds = ['google', 'github', 'claude', 'chatgpt'] as const

export type ProviderId = (typeof providerIds)[number]

/** Brand names are not translated. */
export const providerNames: Record<ProviderId, string> = {
  google: 'Google',
  github: 'GitHub',
  claude: 'Claude',
  chatgpt: 'ChatGPT',
}

export const isProviderId = (value: string | undefined): value is ProviderId =>
  providerIds.some((id) => id === value)
