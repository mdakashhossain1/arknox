import {
  ArrowRight01Icon,
  Clock01Icon,
  LockPasswordIcon,
  SecurityCheckIcon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useCallback, useState } from 'react'
import { Link } from 'react-router'
import { Button } from '@/components/ui/button'
import { Dialog, DialogDescription, DialogPopup, DialogTitle } from '@/components/ui/dialog'
import identityTrustArt from '../assets/identity-trust.jpg'
import { m } from '../paraglide/messages'
import { useSource } from '../projects/useSource'
import { kycPromptPrefix } from '../session'
import { canManage, usePanel } from '../shell/panel'
import { identitySource } from './source'

const dismissalKey = (userPid: string, orgPid: string) => `${kycPromptPrefix}${userPid}.${orgPid}`

const isDismissed = (key: string) => {
  try {
    return sessionStorage.getItem(key) === '1'
  } catch {
    return false
  }
}

const markDismissed = (key: string) => {
  try {
    sessionStorage.setItem(key, '1')
  } catch {
    // Storage may be blocked; the popup still closes for this view.
  }
}

/**
 * Split-layout reminder popup shown on Home whenever an owner/admin logs in
 * and eKYC is available but not yet completed. Left side shows the trust
 * illustration, right side shows copy, bullets and bottom Continue button.
 * Closing dismisses it for the current login session only.
 */
export function IdentityPrompt() {
  const { user, current } = usePanel()
  const manages = !!current && canManage(current)
  const load = useCallback((pid: string) => identitySource.status(pid), [])
  const { data } = useSource(manages ? current?.pid : undefined, load)
  const [closedFor, setClosedFor] = useState<string>()

  if (!current || !manages || !data?.available || data.proof?.status === 'verified') return null

  const key = dismissalKey(user.pid, current.pid)
  const open = closedFor !== key && !isDismissed(key)
  if (!open) return null

  const dismiss = () => {
    markDismissed(key)
    setClosedFor(key)
  }

  return (
    <Dialog open={open} onOpenChange={(next) => !next && dismiss()}>
      <DialogPopup className="max-w-2xl overflow-hidden p-0">
        <div className="grid sm:grid-cols-[15.5rem_minmax(0,1fr)]">
          <div className="relative flex min-h-40 items-center justify-center overflow-hidden border-b bg-[#f2f5fb] sm:min-h-full sm:border-e sm:border-b-0 dark:bg-muted/30">
            <img
              src={identityTrustArt}
              alt=""
              className="h-44 w-full object-cover sm:h-full dark:brightness-90 dark:opacity-95"
            />
          </div>

          <div className="flex flex-col gap-5 p-5 sm:p-6">
            <div className="flex flex-col gap-1.5 pe-6">
              <DialogTitle className="text-xl font-bold tracking-tight">
                {m.identity_prompt_title()}
              </DialogTitle>
              <DialogDescription className="text-sm leading-relaxed text-muted-foreground">
                {m.identity_notice_text()}
              </DialogDescription>
            </div>

            <ul className="flex flex-col gap-2.5 text-sm text-foreground">
              <li className="flex items-start gap-2.5">
                <span className="mt-0.5 grid size-6 shrink-0 place-items-center rounded-md bg-accent text-primary">
                  <HugeiconsIcon icon={Clock01Icon} className="size-3.5" aria-hidden="true" />
                </span>
                <span className="pt-0.5 text-xs leading-snug sm:text-sm">{m.identity_prompt_fast()}</span>
              </li>
              <li className="flex items-start gap-2.5">
                <span className="mt-0.5 grid size-6 shrink-0 place-items-center rounded-md bg-accent text-primary">
                  <HugeiconsIcon icon={SecurityCheckIcon} className="size-3.5" aria-hidden="true" />
                </span>
                <span className="pt-0.5 text-xs leading-snug sm:text-sm">{m.identity_prompt_methods()}</span>
              </li>
              <li className="flex items-start gap-2.5">
                <span className="mt-0.5 grid size-6 shrink-0 place-items-center rounded-md bg-success/12 text-success-foreground">
                  <HugeiconsIcon icon={LockPasswordIcon} className="size-3.5" aria-hidden="true" />
                </span>
                <span className="pt-0.5 text-xs leading-snug sm:text-sm">{m.identity_privacy_no_files()}</span>
              </li>
            </ul>

            <div className="mt-auto flex flex-col-reverse gap-2 border-t pt-4 sm:flex-row sm:items-center sm:justify-end">
              <Button variant="ghost" size="sm" onClick={dismiss}>
                {m.identity_prompt_later()}
              </Button>
              <Button
                className="font-semibold"
                onClick={dismiss}
                render={<Link to={`/o/${current.pid}/identity`} />}
              >
                {m.identity_prompt_action()}
                <HugeiconsIcon icon={ArrowRight01Icon} className="size-4 rtl:-scale-x-100" aria-hidden="true" />
              </Button>
            </div>
          </div>
        </div>
      </DialogPopup>
    </Dialog>
  )
}
