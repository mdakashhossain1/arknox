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
import { overdueBills } from '../balance/forecast'
import { balanceSource } from '../balance/sample'
import type { AutoPay, Wallet } from '../balance/types'
import { formatMoney } from '../format'
import { hostingSource } from '../hosting/sample'
import type { Site } from '../hosting/types'
import { m } from '../paraglide/messages'
import { projectsSource } from '../projects/sample'
import type { Project } from '../projects/types'
import { usePanel } from '../shell/panel'

type Props = { wallet: Wallet; sites: Site[]; projects: Project[]; onChange: () => void }

type Ask = { kind: keyof AutoPay; now: number; left: number; changed?: boolean }

function due(kind: keyof AutoPay, wallet: Wallet, sites: Site[], projects: Project[]) {
  const overdue = overdueBills(wallet, kind, sites, projects)
  if (!overdue.length) return undefined
  const now = overdue.reduce((total, bill) => total + bill.covered, 0)
  return { kind, now, left: overdue.reduce((total, bill) => total + bill.need, 0) - now }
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
  const money = (value: number) => formatMoney(value, wallet.currency)

  async function set(kind: keyof AutoPay, on: boolean) {
    setBusy(true)
    setFailed(false)
    try {
      await balanceSource.setAutoPay(current!.pid, { ...wallet.autoPay, [kind]: on })
      onChange()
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
    try {
      const orgPid = current!.pid
      const [fresh, freshSites, freshProjects] = await Promise.all([
        balanceSource.wallet(orgPid),
        hostingSource.sites(orgPid),
        projectsSource.projects(orgPid),
      ])
      const found = due(kind, fresh, freshSites, freshProjects)
      if (found && (found.now !== now || found.left !== left)) {
        setAsk({ ...found, changed: true })
        setBusy(false)
        return
      }
    } catch {
      setFailed(true)
      setBusy(false)
      return
    }
    await set(kind, true)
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
      <AlertDialog open={confirming} onOpenChange={setConfirming}>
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
                  <span className="block">{m.balance_confirm_now({ amount: money(ask.now) })}</span>
                  {ask.left > 0 && (
                    <span className="block">{m.balance_confirm_left({ amount: money(ask.left) })}</span>
                  )}
                </AlertDialogDescription>
                {error}
              </AlertDialogHeader>
              <AlertDialogFooter>
                <AlertDialogClose render={<Button variant="ghost" />}>{m.cancel()}</AlertDialogClose>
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
