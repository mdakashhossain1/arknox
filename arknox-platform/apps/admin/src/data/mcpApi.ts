import { request } from './staffApi'

// The AI connection (MCP) for website content: see docs/specs/mcp-content.md.

export const mcpScopes = ['read', 'draft', 'publish'] as const
export type McpScope = (typeof mcpScopes)[number]
export type McpStatus = 'live' | 'expired' | 'revoked'

export type McpToken = {
  pid: string
  name: string
  prefix: string
  scope: McpScope
  status: McpStatus
  owner: string
  mine: boolean
  rateLimit: number
  allowedIps: string[]
  createdAt: string
  expiresAt: string
  lastUsedAt: string | null
  lastUsedIp: string | null
  revokedAt: string | null
}

export type McpCall = {
  pid: string
  at: string
  tool: string
  outcome: string
  target: string | null
  ip: string | null
  token: { pid: string; name: string }
}

export type McpOverview = {
  serverUrl: string
  protocolVersion: string
  liveLimit: number
  tokens: McpToken[]
  calls: McpCall[]
}

export type McpTokenInput = {
  name: string
  scope: McpScope
  expiresInDays: number
  rateLimit: number
  allowedIps: string[]
  code: string
}

export const mcpApi = {
  overview: () => request<McpOverview>('GET', '/mcp/overview'),
  create: (input: McpTokenInput) => request<McpToken & { token: string }>('POST', '/mcp/tokens', input),
  revoke: (pid: string) => request<object>('DELETE', `/mcp/tokens/${encodeURIComponent(pid)}`),
}
