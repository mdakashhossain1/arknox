import { screen, waitFor, within } from '@testing-library/react'
import { expect, test, vi } from 'vitest'
import type { McpOverview } from '../data/mcpApi'
import { m } from '../paraglide/messages'
import { open, prepare, serve } from './server'

vi.setConfig({ testTimeout: 15_000 })
prepare()

const TOKEN_PID = 'd0000000-0000-4000-8000-000000000001'
const URL = 'https://api.example.org/api/v1/mcp'

const overview: McpOverview = {
  serverUrl: URL,
  protocolVersion: '2025-11-25',
  liveLimit: 10,
  tokens: [
    {
      pid: TOKEN_PID,
      name: 'Claude for the blog',
      prefix: 'mcp_Ab3dE',
      scope: 'draft',
      status: 'live',
      owner: 'Asha Rao',
      mine: true,
      rateLimit: 60,
      allowedIps: [],
      createdAt: '2027-01-01T10:00:00.000Z',
      expiresAt: '2027-04-01T10:00:00.000Z',
      lastUsedAt: null,
      lastUsedIp: null,
      revokedAt: null,
    },
  ],
  calls: [
    {
      pid: 'd1000000-0000-4000-8000-000000000001',
      at: '2027-01-01T11:00:00.000Z',
      tool: 'create_draft_post',
      outcome: 'ok',
      target: 'post: rust-api',
      ip: null,
      token: { pid: TOKEN_PID, name: 'Claude for the blog' },
    },
    {
      pid: 'd1000000-0000-4000-8000-000000000002',
      at: '2027-01-01T11:05:00.000Z',
      tool: 'publish_post',
      outcome: 'scope_required',
      target: null,
      ip: null,
      token: { pid: TOKEN_PID, name: 'Claude for the blog' },
    },
  ],
}

test('the AI connection tab shows the address, the setup steps, the tokens and what they did', async () => {
  serve('support', { 'GET /mcp/overview': { body: overview } })
  open('/content/ai')

  expect(await screen.findByDisplayValue(URL)).toBeTruthy()
  expect(screen.getByText(m.mcp_setup_claude_2({ url: URL }))).toBeTruthy()
  expect(screen.getByText('Claude for the blog')).toBeTruthy()
  expect(screen.getByText(m.mcp_scope_draft())).toBeTruthy()
  expect(screen.getByText('create_draft_post')).toBeTruthy()
  expect(screen.getByText('scope_required')).toBeTruthy()

  const gemini = screen.getByRole('tab', { name: 'Gemini' })
  gemini.click()
  expect(await screen.findByText(m.mcp_setup_gemini_2({ url: URL }))).toBeTruthy()
})

test('a token is made with a code and shown once', async () => {
  const calls = serve('support', {
    'GET /mcp/overview': { body: overview },
    'POST /mcp/tokens': { body: { ...overview.tokens[0], name: 'Gemini', token: 'mcp_secret-value-0123456789' } },
  })
  const user = open('/content/ai')

  await user.click(await screen.findByRole('button', { name: m.mcp_new_token() }))
  const dialog = await screen.findByRole('dialog')
  const submit = within(dialog).getByRole('button', { name: m.mcp_create_token() })
  expect((submit as HTMLButtonElement).disabled).toBe(true)
  await user.type(within(dialog).getByLabelText(m.mcp_token_name()), 'Gemini')
  await user.click(within(dialog).getAllByLabelText(m.your_code()).at(-1)!)
  await user.keyboard('123456')
  await user.click(submit)

  const shown = await screen.findByDisplayValue('mcp_secret-value-0123456789')
  expect(shown).toBeTruthy()
  expect(calls('POST', '/mcp/tokens')[0]?.body).toEqual({
    name: 'Gemini',
    scope: 'draft',
    expiresInDays: 90,
    rateLimit: 60,
    allowedIps: [],
    code: '123456',
  })
  await user.click(screen.getByRole('button', { name: m.mcp_token_saved() }))
  await waitFor(() => expect(screen.queryByDisplayValue('mcp_secret-value-0123456789')).toBeNull())
})

test('a token is revoked after a confirmation', async () => {
  const calls = serve('support', {
    'GET /mcp/overview': { body: overview },
    [`DELETE /mcp/tokens/${TOKEN_PID}`]: { body: {} },
  })
  const user = open('/content/ai')

  await user.click(await screen.findByRole('button', { name: m.revoke() }))
  const dialog = await screen.findByRole('dialog')
  expect(within(dialog).getByText(m.mcp_revoke_title({ name: 'Claude for the blog' }))).toBeTruthy()
  await user.click(within(dialog).getByRole('button', { name: m.revoke() }))
  await waitFor(() => expect(calls('DELETE', `/mcp/tokens/${TOKEN_PID}`)).toHaveLength(1))
})

test('only an owner may revoke a token made by someone else', async () => {
  const theirs = { ...overview, tokens: [{ ...overview.tokens[0]!, mine: false }] }
  serve('support', { 'GET /mcp/overview': { body: theirs } })
  open('/content/ai')
  await screen.findByText('Claude for the blog')
  expect(screen.queryByRole('button', { name: m.revoke() })).toBeNull()
})

test('finance staff have no AI connection tab', async () => {
  serve('finance', { 'GET /mcp/overview': { body: overview } })
  open('/content/ai')
  await waitFor(() => expect(screen.queryByText(m.mcp_server_title())).toBeNull())
  expect(screen.queryByDisplayValue(URL)).toBeNull()
})
