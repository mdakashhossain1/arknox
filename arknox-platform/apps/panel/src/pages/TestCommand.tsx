import { m } from '../paraglide/messages'
import { CopyButton } from './CopyButton'

export function TestCommand({ apiKey = 'YOUR_API_KEY' }: { apiKey?: string }) {
  const command = `curl -H "Authorization: Bearer ${apiKey}" ${window.location.origin}/api/v1/whoami`

  return (
    <div className="flex min-w-0 flex-wrap items-start gap-2 rounded-lg border bg-muted/40 p-2 ps-3">
      <code dir="ltr" className="min-w-0 flex-1 self-center font-mono text-sm break-all select-all">
        {command}
      </code>
      <CopyButton value={command} label={m.copy_command()} />
    </div>
  )
}
