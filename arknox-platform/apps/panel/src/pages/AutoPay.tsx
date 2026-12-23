import { useId, useState } from 'react'
import {
  AlertDialog,
  AlertDialogClose,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogPopup,
  AlertDialogTitle,
} from '@/components/ui/alert-dialog'
import { Button } from '@/components/ui/button'
import { Spinner } from '@/components/ui/spinner'
import { Switch } from '@/components/ui/switch'
import { byCurrency, overdueBills } from '../balance/forecast'
import { balanceSource } from '../balance/source'
import type { AutoPay, Money, Wallet } from '../balance/types'
import { formatList, formatMoney } from '../format'
import type { Site } from '../hosting/types'
import { m } from '../paraglide/messages'
import { projectsSource } from '../projects/source'
import type { Project } from '../projects/types'
import { usePanel } from '../shell/panel'

type Props = {
  wallet: Wallet
  sites: Site[]
  projects: Project[]
  /** `saved` is the wallet with the new switches. */
  onChange: (saved: Wallet) => void
}

type Ask = { kind: keyof AutoPay; now: Money[]; left: Money[]; changed?: boolean }

const positive = (items: Money[]) => byCurrency(items).filter((item) => item.amount > 0)
const same = (a: Money[], b: Money[]) => JSON.stringify(a) === JSON.stringify(b)
const amounts = (items: Money[]) => formatList(items.map(({ amount, currency }) => formatMoney(amount, currency)))

/** What the server will pay at once, per currency, and what stays owed. */
function due(kind: keyof AutoPay, wallet: Wallet, sites: Site[], projects: Project[]) {
  const overdue = overdueBills(wallet, kind, sites, projects, wallet.billingDay)
  if (!overdue.length) return undefined
  const now = positive(overdue.map(({ covered, currency }) => ({ currency, amount: covered })))
  const left = positive(overdue.map(({ need, covered, currency }) => ({ currency, amount: need - covered })))
  return { kind, now, left }
}

export function AutoPaySwitches({ wallet, sites, projects, onChange }: Props) {
  const { current } = usePanel()
  const [ask, setAsk] = useState<Ask>()
  const [confirming, setConfirming] = useState(false)
  const [busy, setBusy] = useState(false)
  const [failed, setFailed] = useState(false)
  const id = useId()
  const rows = [
    ['hosting', m.menu_hosting(), m.balance_auto_hosting()],
    ['projects', m.menu_projects(), m.balance_auto_projects()],
  ] as const

  async function set(kind: keyof AutoPay, on: boolean, switches = wallet.autoPay) {
    setBusy(true)
    setFailed(false)
    try {
      onChange(await balanceSource.setAutoPay(current!.pid, { ...switches, [kind]: on }))
      setConfirming(false)
    } catch {
      setFailed(true)
    } finally {
      setBusy(false)
    }
  }

  function toggle(kind: keyof AutoPay, on: boolean) {
    const found = on ? due(kind, wallet, sites, projects) : undefined
    if (!found) return void set(kind, on)
    setAsk(found)
    setConfirming(true)
  }

  async function confirm({ kind, now, left }: Ask) {
    setBusy(true)
    setFailed(false)
    let switches: AutoPay
    try {
      const orgPid = current!.pid
      const [fresh, freshProjects] = await Promise.all([balanceSource.wallet(orgPid), projectsSource.projects(orgPid)])
      switches = fresh.autoPay
      const found = due(kind, fresh, sites, freshProjects)
      if (found && (!same(found.now, now) || !same(found.left, left))) {
        setAsk({ ...found, changed: true })
        setBusy(false)
        return
      }
    } catch {
      setFailed(true)
      setBusy(false)
      return
    }
    await set(kind, true, switches)
  }

  const error = failed && (
    <p role="alert" className="text-sm text-destructive-foreground">
      {m.error_generic()}
    </p>
  )

  return (
    <div role="group" aria-labelledby={`${id}-title`} className="flex flex-col gap-3">
      <h2 id={`${id}-title`} className="text-lg font-bold">
        {m.balance_auto()}
      </h2>
      {rows.map(([key, label, text]) => (
        <label key={key} className="flex min-h-11 cursor-pointer items-center justify-between gap-4">
          <span className="flex min-w-0 flex-col">
            <span id={`${id}-${key}`} className="font-semibold">
              {label}
            </span>
            <span className="text-sm text-muted-foreground">{text}</span>
          </span>
          <Switch
            checked={wallet.autoPay[key]}
            disabled={busy}
            aria-labelledby={`${id}-${key}`}
            onCheckedChange={(checked) => toggle(key, checked)}
          />
        </label>
      ))}
      {!confirming && error}
      {/* While the server is asked, closing would look like a cancel that does not cancel. */}
      <AlertDialog open={confirming} onOpenChange={(open) => !busy && setConfirming(open)}>
        <AlertDialogPopup>
          {ask && (
            <>
              <AlertDialogHeader>
                <AlertDialogTitle>
                  {ask.kind === 'hosting' ? m.balance_confirm_hosting() : m.balance_confirm_projects()}
                </AlertDialogTitle>
                {ask.changed && (
                  <p role="alert" className="text-sm font-semibold text-warning-foreground">
                    {m.balance_confirm_changed()}
                  </p>
                )}
                <AlertDialogDescription>
                  {ask.now.length > 0 && (
                    <span className="block">{m.balance_confirm_now({ amount: amounts(ask.now) })}</span>
                  )}
                  {ask.left.length > 0 && (
                    <span className="block">{m.balance_confirm_left({ amount: amounts(ask.left) })}</span>
                  )}
                </AlertDialogDescription>
                {error}
              </AlertDialogHeader>
              <AlertDialogFooter>
                <AlertDialogClose render={<Button variant="ghost" />} disabled={busy}>
                  {m.cancel()}
                </AlertDialogClose>
                <Button disabled={busy} onClick={() => void confirm(ask)}>
                  {busy && <Spinner aria-hidden="true" />}
                  {m.balance_confirm_on()}
                </Button>
              </AlertDialogFooter>
            </>
          )}
        </AlertDialogPopup>
      </AlertDialog>
    </div>
  )
}
