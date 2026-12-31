import { Add01Icon, AiBrain01Icon, Copy01Icon, Delete02Icon, Key01Icon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { CardPanel } from '@/components/ui/card'
import { Input } from '@/components/ui/input'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsList, TabsPanel, TabsTab } from '@/components/ui/tabs'
import { ActionDialog, type Action } from '../../components/ActionDialog'
import { Icon } from '../../components/Icon'
import { Section } from '../../components/Section'
import { EmptyState, LoadFailure } from '../../components/states'
import { copyText } from '../../copyText'
import { mcpApi, type McpCall, type McpStatus, type McpToken } from '../../data/mcpApi'
import { formatDateTime } from '../../format'
import { m } from '../../paraglide/messages'
import { useStaff } from '../../session'
import { useLoad } from '../../useLoad'
import { NewTokenDialog, scopeLabel, TokenShownDialog } from './TokenDialogs'

const clients = ['claude', 'gemini', 'chatgpt'] as const
type Client = (typeof clients)[number]

const clientName: Record<Client, string> = { claude: 'Claude', gemini: 'Gemini', chatgpt: 'ChatGPT' }

const steps: Record<Client, ((values: { url: string }) => string)[]> = {
  claude: [m.mcp_setup_claude_1, m.mcp_setup_claude_2, m.mcp_setup_claude_3],
  gemini: [m.mcp_setup_gemini_1, m.mcp_setup_gemini_2, m.mcp_setup_gemini_3],
  chatgpt: [m.mcp_setup_chatgpt_1, m.mcp_setup_chatgpt_2, m.mcp_setup_chatgpt_3],
}

const snippet = (client: Client, url: string) =>
  client === 'claude'
    ? `claude mcp add --transport http arknox-content ${url} \\\n  --header "Authorization: Bearer YOUR_TOKEN"`
    : client === 'gemini'
      ? `{\n  "mcpServers": {\n    "arknox-content": {\n      "httpUrl": "${url}",\n      "headers": { "Authorization": "Bearer YOUR_TOKEN" }\n    }\n  }\n}`
      : `${m.mcp_setup_chatgpt_header()}\nAuthorization: Bearer YOUR_TOKEN`

const statusLabel: Record<McpStatus, { variant: 'success' | 'secondary' | 'error'; label: () => string }> = {
  live: { variant: 'success', label: m.mcp_status_live },
  expired: { variant: 'secondary', label: m.mcp_status_expired },
  revoked: { variant: 'error', label: m.mcp_status_revoked },
}

export function AiConnection() {
  const staff = useStaff()
  const { data, error, reload } = useLoad(mcpApi.overview, 'mcp')
  const [creating, setCreating] = useState(false)
  const [created, setCreated] = useState<Parameters<typeof TokenShownDialog>[0]['token']>()
  const [action, setAction] = useState<Action>()

  if (error) return <LoadFailure error={error} onRetry={reload} />
  if (!data) return <Skeleton className="h-96 rounded-2xl" />

  const revoke = (token: McpToken) =>
    setAction({
      title: m.mcp_revoke_title({ name: token.name }),
      description: m.mcp_revoke_description(),
      submitLabel: m.revoke(),
      destructive: true,
      reason: false,
      done: m.mcp_token_revoked(),
      run: async () => {
        await mcpApi.revoke(token.pid)
        reload()
      },
    })

  return (
    <>
      <Section title={m.mcp_server_title()} description={m.mcp_server_description()}>
        <CardPanel className="flex items-center gap-2">
          <Input readOnly dir="ltr" value={data.serverUrl} aria-label={m.mcp_server_title()} className="font-mono" onFocus={(event) => event.target.select()} />
          <Button variant="outline" onClick={() => void copyText(data.serverUrl)}>
            <Icon icon={Copy01Icon} />
            {m.copy()}
          </Button>
        </CardPanel>
      </Section>

      <Section title={m.mcp_setup_title()} description={m.mcp_setup_description()}>
        <CardPanel>
          <Tabs defaultValue="claude">
            <TabsList>
              {clients.map((client) => (
                <TabsTab key={client} value={client}>
                  {clientName[client]}
                </TabsTab>
              ))}
            </TabsList>
            {clients.map((client) => (
              <TabsPanel key={client} value={client} className="flex flex-col gap-3 pt-4">
                <ol className="flex list-decimal flex-col gap-2 ps-5 text-sm">
                  {steps[client].map((step, index) => (
                    <li key={index}>{step({ url: data.serverUrl })}</li>
                  ))}
                </ol>
                <pre dir="ltr" className="overflow-x-auto rounded-lg border bg-muted p-3 text-start text-xs">
                  {snippet(client, data.serverUrl)}
                </pre>
                <p className="text-muted-foreground text-xs">{m.mcp_setup_note()}</p>
              </TabsPanel>
            ))}
          </Tabs>
        </CardPanel>
      </Section>

      <Section
        title={m.mcp_tokens_title()}
        description={m.mcp_tokens_description({ limit: String(data.liveLimit) })}
        aside={
          <Button onClick={() => setCreating(true)}>
            <Icon icon={Add01Icon} />
            {m.mcp_new_token()}
          </Button>
        }
      >
        <CardPanel>
          {data.tokens.length === 0 ? (
            <EmptyState icon={Key01Icon} title={m.mcp_tokens_empty()} description={m.mcp_tokens_empty_text()} className="py-6 md:py-6" />
          ) : (
            <ul className="divide-y rounded-lg border">
              {data.tokens.map((token) => (
                <TokenRow key={token.pid} token={token} canRevoke={token.status !== 'revoked' && (token.mine || staff.role === 'owner')} onRevoke={() => revoke(token)} />
              ))}
            </ul>
          )}
        </CardPanel>
      </Section>

      <Section title={m.mcp_activity_title()} description={m.mcp_activity_description()}>
        <CardPanel>
          {data.calls.length === 0 ? (
            <EmptyState icon={AiBrain01Icon} title={m.mcp_activity_empty()} description={m.mcp_activity_empty_text()} className="py-6 md:py-6" />
          ) : (
            <ul className="divide-y rounded-lg border">
              {data.calls.map((call) => (
                <CallRow key={call.pid} call={call} />
              ))}
            </ul>
          )}
        </CardPanel>
      </Section>

      {creating && (
        <NewTokenDialog
          onClose={() => setCreating(false)}
          onCreated={(token) => {
            setCreated(token)
            reload()
          }}
        />
      )}
      <TokenShownDialog token={created} onClose={() => setCreated(undefined)} />
      <ActionDialog action={action} onClose={() => setAction(undefined)} onDone={reload} />
    </>
  )
}

function TokenRow({ token, canRevoke, onRevoke }: { token: McpToken; canRevoke: boolean; onRevoke: () => void }) {
  const status = statusLabel[token.status]
  return (
    <li className="flex flex-wrap items-center gap-3 p-3">
      <div className="flex min-w-0 flex-1 flex-col gap-1 text-sm">
        <span className="flex flex-wrap items-center gap-2 font-medium">
          {token.name}
          <Badge variant="outline">{scopeLabel[token.scope]()}</Badge>
          <Badge variant={status.variant}>{status.label()}</Badge>
        </span>
        <span className="text-muted-foreground text-xs">
          <bdi dir="ltr" className="font-mono">
            {token.prefix}…
          </bdi>
          {' · '}
          {m.mcp_token_meta({
            owner: token.owner,
            expires: formatDateTime(token.expiresAt),
            used: token.lastUsedAt ? formatDateTime(token.lastUsedAt) : m.mcp_never_used(),
            limit: String(token.rateLimit),
          })}
        </span>
      </div>
      {canRevoke && (
        <Button variant="ghost" size="sm" onClick={onRevoke}>
          <Icon icon={Delete02Icon} />
          {m.revoke()}
        </Button>
      )}
    </li>
  )
}

function CallRow({ call }: { call: McpCall }) {
  return (
    <li className="flex flex-wrap items-center gap-x-3 gap-y-1 p-3 text-sm">
      <Badge variant={call.outcome === 'ok' ? 'success' : 'warning'}>{call.outcome === 'ok' ? m.mcp_outcome_ok() : call.outcome}</Badge>
      <bdi dir="ltr" className="font-mono text-xs">
        {call.tool}
      </bdi>
      {call.target && <span className="min-w-0 truncate text-muted-foreground text-xs">{call.target}</span>}
      <span className="ms-auto text-muted-foreground text-xs">
        {call.token.name} · {formatDateTime(call.at)}
      </span>
    </li>
  )
}
