import { Add01Icon, Key01Icon, LockPasswordIcon, RefreshIcon } from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useEffect, useState } from 'react'
import { useLocation, useNavigate } from 'react-router'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import type { ApiKey } from '../api'
import { formatDateTime } from '../format'
import { m } from '../paraglide/messages'
import { EmptyState } from '../shell/EmptyState'
import { LoadFailure, Message, Page, surface } from '../shell/Page'
import { canManage, usePanel } from '../shell/panel'
import { CreateKeyDialog } from './CreateKeyDialog'
import { ResendVerification } from './ResendVerification'
import { RevokeKeyDialog } from './RevokeKeyDialog'
import { TestCommand } from './TestCommand'

export function Keys() {
  const { user, current, keys, reloadKeys } = usePanel()
  const location = useLocation()
  const navigate = useNavigate()
  const [creating, setCreating] = useState(false)
  const [revoking, setRevoking] = useState<ApiKey>()
  const wantsCreate = !!(location.state as { create?: boolean } | null)?.create
  const manages = !!current && canManage(current)

  if (wantsCreate && manages && user.email_verified && !current.suspended && !creating) setCreating(true)
  useEffect(() => {
    if (wantsCreate) void navigate(location.pathname, { replace: true, state: null })
  }, [wantsCreate, location.pathname, navigate])

  if (!manages) {
    return (
      <Page title={m.menu_api_keys()}>
        <div className={surface}>
          <Message icon={LockPasswordIcon} title={m.keys_managers_only()}>
            <p className="px-6 text-muted-foreground">{m.keys_managers_only_text()}</p>
          </Message>
        </div>
      </Page>
    )
  }

  const data = keys?.data
  const createButton =
    user.email_verified &&
    (current.suspended ? (
      <span title={m.suspended_create_hint()} className="inline-flex">
        <Button size="lg" disabled aria-describedby="create-key-hint">
          <HugeiconsIcon icon={Add01Icon} aria-hidden="true" />
          {m.keys_create()}
        </Button>
        <span id="create-key-hint" className="sr-only">
          {m.suspended_create_hint()}
        </span>
      </span>
    ) : (
      <Button size="lg" data-create-key onClick={() => setCreating(true)}>
        <HugeiconsIcon icon={Add01Icon} aria-hidden="true" />
        {m.keys_create()}
      </Button>
    ))

  return (
    <Page
      title={m.menu_api_keys()}
      description={m.keys_description({ organization: current.name })}
      action={data?.length ? createButton : undefined}
    >
      {!user.email_verified && (
        <div className={`${surface} flex flex-col items-start gap-3 p-5 sm:p-6`}>
          <h2 className="text-lg font-bold">{m.keys_verify_title()}</h2>
          <p className="text-muted-foreground">{m.keys_verify_text()}</p>
          <ResendVerification />
        </div>
      )}
      {keys?.error && <LoadFailure message={keys.error} onRetry={() => void reloadKeys()} />}
      {!data && !keys?.error && (
        <div role="status" aria-label={m.loading()} className={`${surface} flex flex-col gap-4 p-5`}>
          <Skeleton className="h-5 w-2/5 motion-reduce:animate-none" />
          <Skeleton className="h-5 w-full motion-reduce:animate-none" />
          <Skeleton className="h-5 w-3/4 motion-reduce:animate-none" />
        </div>
      )}
      {data?.length === 0 && (
        <div className={surface}>
          <EmptyState icon={Key01Icon} title={m.keys_none()} description={m.keys_empty_text()}>
            {createButton}
          </EmptyState>
        </div>
      )}
      {!!data?.length && <KeyList keys={data} onRevoke={setRevoking} />}
      {!!data?.length && data.every((key) => !key.last_used_at) && (
        <div className={`${surface} flex flex-col gap-3 p-5 sm:p-6`}>
          <h2 className="text-lg font-bold">{m.keys_unused_title()}</h2>
          <p className="text-muted-foreground">{m.keys_unused_text()}</p>
          <TestCommand />
          <Button variant="outline" className="self-start" onClick={() => void reloadKeys()}>
            <HugeiconsIcon icon={RefreshIcon} aria-hidden="true" />
            {m.check_again()}
          </Button>
        </div>
      )}
      <CreateKeyDialog open={creating} onOpenChange={setCreating} />
      <RevokeKeyDialog target={revoking} onDone={() => setRevoking(undefined)} />
    </Page>
  )
}

const columns = 'sm:grid sm:grid-cols-[1.4fr_1fr_1.2fr_auto] sm:items-center sm:gap-4'

function KeyList({ keys, onRevoke }: { keys: ApiKey[]; onRevoke: (key: ApiKey) => void }) {
  return (
    <div className={`${surface} overflow-hidden`}>
      <div aria-hidden="true" className={`hidden border-b bg-muted/30 px-6 py-2.5 text-xs font-semibold tracking-wide text-muted-foreground uppercase ${columns}`}>
        <span>{m.keys_column_name()}</span>
        <span>{m.keys_column_key()}</span>
        <span>{m.keys_column_last_used()}</span>
        <span className="w-18" />
      </div>
      <ul>
        {keys.map((key) => (
          <li
            key={key.pid}
            className={`grid grid-cols-[1fr_auto] items-center gap-x-4 gap-y-1 border-b px-4 py-3.5 transition-colors last:border-b-0 hover:bg-muted/30 sm:px-6 ${columns}`}
          >
            <span className="col-start-1 truncate font-bold sm:col-start-auto">
              <bdi>{key.name}</bdi>
            </span>
            <span className="col-start-1 truncate font-mono text-sm text-muted-foreground sm:col-start-auto">
              <span className="sr-only">{m.keys_column_key()}: </span>
              <bdi dir="ltr">{key.prefix}…</bdi>
            </span>
            <span className="col-start-1 text-sm text-muted-foreground sm:col-start-auto">
              <span className="sm:sr-only">{m.keys_column_last_used()}: </span>
              {key.last_used_at ? formatDateTime(key.last_used_at) : m.keys_never()}
            </span>
            <Button
              variant="destructive-outline"
              size="sm"
              className="col-start-2 row-span-3 row-start-1 w-18 sm:col-start-auto sm:row-auto"
              aria-label={m.keys_revoke_named({ name: key.name })}
              onClick={() => onRevoke(key)}
            >
              {m.keys_revoke()}
            </Button>
          </li>
        ))}
      </ul>
    </div>
  )
}
