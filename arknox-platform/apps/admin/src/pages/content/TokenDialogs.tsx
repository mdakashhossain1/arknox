import { Copy01Icon, InformationCircleIcon } from '@hugeicons/core-free-icons'
import { useState } from 'react'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Button } from '@/components/ui/button'
import { Dialog, DialogClose, DialogDescription, DialogFooter, DialogHeader, DialogPanel, DialogPopup, DialogTitle } from '@/components/ui/dialog'
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field'
import { Input } from '@/components/ui/input'
import { Textarea } from '@/components/ui/textarea'
import { CodeInput } from '../../components/CodeInput'
import { Column, FormDialog } from '../../components/FormDialog'
import { Icon } from '../../components/Icon'
import { SelectField } from '../../components/SelectField'
import { TextField } from '../../components/TextField'
import { copyText } from '../../copyText'
import { mcpApi, mcpScopes, type McpScope, type McpToken } from '../../data/mcpApi'
import { m } from '../../paraglide/messages'

export const scopeLabel: Record<McpScope, () => string> = {
  read: m.mcp_scope_read,
  draft: m.mcp_scope_draft,
  publish: m.mcp_scope_publish,
}

const scopeHint: Record<McpScope, () => string> = {
  read: m.mcp_scope_read_hint,
  draft: m.mcp_scope_draft_hint,
  publish: m.mcp_scope_publish_hint,
}

type Created = McpToken & { token: string }

export function NewTokenDialog({ onCreated, onClose }: { onCreated: (token: Created) => void; onClose: () => void }) {
  const [name, setName] = useState('')
  const [scope, setScope] = useState<McpScope>('draft')
  const [days, setDays] = useState('90')
  const [rate, setRate] = useState('60')
  const [addresses, setAddresses] = useState('')
  const [code, setCode] = useState('')

  return (
    <FormDialog
      title={m.mcp_new_token()}
      description={m.mcp_new_token_description()}
      submitLabel={m.mcp_create_token()}
      done={m.mcp_token_created()}
      blocked={!name.trim() || code.length < 6}
      onClose={onClose}
      onSubmit={async () => {
        const created = await mcpApi.create({
          name: name.trim(),
          scope,
          expiresInDays: Number(days),
          rateLimit: Number(rate),
          allowedIps: addresses.split(/[\s,]+/).filter(Boolean),
          code,
        })
        onCreated(created)
      }}
    >
      <Column>
        <TextField name="name" label={m.mcp_token_name()} hint={m.mcp_token_name_hint()} value={name} onValueChange={setName} maxLength={80} required />
        <SelectField
          name="scope"
          label={m.mcp_scope()}
          value={scope}
          onValueChange={setScope}
          items={mcpScopes.map((value) => ({ value, label: scopeLabel[value]() }))}
        />
        <p className="text-muted-foreground text-sm">{scopeHint[scope]()}</p>
        <div className="grid grid-cols-2 gap-4">
          <TextField name="days" label={m.mcp_expires_days()} type="number" inputMode="numeric" min={1} max={365} value={days} onValueChange={setDays} required />
          <TextField name="rate" label={m.mcp_rate_limit()} type="number" inputMode="numeric" min={1} max={600} value={rate} onValueChange={setRate} required />
        </div>
        <Field name="addresses">
          <FieldLabel>{m.mcp_allowed_ips()}</FieldLabel>
          <Textarea dir="ltr" rows={2} value={addresses} onChange={(event) => setAddresses(event.target.value)} />
          <FieldDescription>{m.mcp_allowed_ips_hint()}</FieldDescription>
        </Field>
        <CodeInput label={m.your_code()} value={code} onChange={setCode} />
      </Column>
    </FormDialog>
  )
}

export function TokenShownDialog({ token, onClose }: { token?: Created; onClose: () => void }) {
  const [shown, setShown] = useState(token)
  if (token && token !== shown) setShown(token)

  return (
    <Dialog open={!!token} onOpenChange={(open) => !open && onClose()}>
      <DialogPopup className="max-w-md">
        {shown && (
          <>
            <DialogHeader>
              <DialogTitle>{m.mcp_token_shown_title()}</DialogTitle>
              <DialogDescription>{m.mcp_token_shown_description({ name: shown.name })}</DialogDescription>
            </DialogHeader>
            <DialogPanel className="flex flex-col gap-4">
              <Alert variant="warning">
                <Icon icon={InformationCircleIcon} />
                <AlertDescription>{m.mcp_token_shown_once()}</AlertDescription>
              </Alert>
              <Field name="token">
                <FieldLabel>{m.mcp_token_label()}</FieldLabel>
                <div className="flex items-center gap-2">
                  <Input readOnly dir="ltr" value={shown.token} className="font-mono" onFocus={(event) => event.target.select()} />
                  <Button variant="outline" onClick={() => void copyText(shown.token)}>
                    <Icon icon={Copy01Icon} />
                    {m.copy()}
                  </Button>
                </div>
              </Field>
            </DialogPanel>
            <DialogFooter>
              <DialogClose render={<Button />}>{m.mcp_token_saved()}</DialogClose>
            </DialogFooter>
          </>
        )}
      </DialogPopup>
    </Dialog>
  )
}
