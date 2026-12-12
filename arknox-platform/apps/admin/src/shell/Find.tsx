import { Building06Icon, Logout01Icon, Moon02Icon, Sun03Icon, UserAdd01Icon, UserShield01Icon } from '@hugeicons/core-free-icons'
import type { IconSvgElement } from '@hugeicons/react'
import { Fragment, useState } from 'react'
import { useNavigate } from 'react-router'
import {
  Command,
  CommandCollection,
  CommandDialog,
  CommandDialogPopup,
  CommandEmpty,
  CommandFooter,
  CommandGroup,
  CommandGroupLabel,
  CommandInput,
  CommandItem,
  CommandList,
  CommandPanel,
  CommandSeparator,
} from '@/components/ui/command'
import { Kbd, KbdGroup } from '@/components/ui/kbd'
import { Icon } from '../components/Icon'
import { api } from '../data'
import { m } from '../paraglide/messages'
import { can } from '../permissions'
import { useStaff } from '../session'
import { setTheme } from '../theme'
import { useLoad } from '../useLoad'
import { pages } from './nav'
import { useSignOut } from './useSignOut'

type Entry = { value: string; label: string; detail?: string; icon: IconSvgElement; run: () => void }
type Group = { value: string; items: Entry[] }

export function Find({ open, onOpenChange }: { open: boolean; onOpenChange: (open: boolean) => void }) {
  return (
    <CommandDialog open={open} onOpenChange={onOpenChange}>
      <CommandDialogPopup aria-label={m.find()}>
        <Results onDone={() => onOpenChange(false)} />
      </CommandDialogPopup>
    </CommandDialog>
  )
}

function Results({ onDone }: { onDone: () => void }) {
  const [query, setQuery] = useState('')
  const staff = useStaff()
  const navigate = useNavigate()
  const signOut = useSignOut()
  const found = useLoad(
    () => api.organizations({ search: query, sort: 'createdAt', descending: true, page: 1, pageSize: 5 }),
    query,
  )
  const matches = (entry: Entry) => entry.label.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase())
  const go = (to: string) => () => void navigate(to)

  const customers: Entry[] = (found.data?.items ?? []).map((organization) => ({
    value: organization.pid,
    label: organization.name,
    detail: organization.match?.value ?? organization.owner.email,
    icon: Building06Icon,
    run: go(`/customers/${organization.pid}`),
  }))
  const navigation: Entry[] = pages(staff.role)
    .map((page) => ({ value: page.to, label: page.label(), icon: page.icon, run: go(page.to) }))
    .filter(matches)
  const actions: Entry[] = [
    ...(can(staff.role, 'manage_staff')
      ? [
          { value: 'invite', label: m.invite_staff(), icon: UserAdd01Icon, run: go('/staff?invite=1') },
          { value: 'roles', label: m.roles_title(), icon: UserShield01Icon, run: go('/staff/roles') },
        ]
      : []),
    { value: 'light', label: `${m.theme()}: ${m.theme_light()}`, icon: Sun03Icon, run: () => setTheme('light') },
    { value: 'dark', label: `${m.theme()}: ${m.theme_dark()}`, icon: Moon02Icon, run: () => setTheme('dark') },
    { value: 'sign-out', label: m.sign_out(), icon: Logout01Icon, run: () => void signOut() },
  ].filter(matches)

  const groups: Group[] = [
    { value: m.nav_customers(), items: customers },
    { value: m.find_pages(), items: navigation },
    { value: m.find_actions(), items: actions },
  ].filter((group) => group.items.length)

  return (
    <Command items={groups} filter={null} value={query} onValueChange={setQuery}>
      <CommandInput placeholder={m.find_placeholder()} aria-label={m.find_placeholder()} />
      <CommandPanel>
        <CommandEmpty>{found.loading ? m.loading() : m.find_empty()}</CommandEmpty>
        <CommandList>
          {(group: Group, index: number) => (
            <Fragment key={group.value}>
              {index > 0 && <CommandSeparator />}
              <CommandGroup items={group.items}>
                <CommandGroupLabel>{group.value}</CommandGroupLabel>
                <CommandCollection>
                  {(entry: Entry) => (
                    <CommandItem
                      key={entry.value}
                      value={entry}
                      className="gap-2.5"
                      onClick={() => {
                        onDone()
                        entry.run()
                      }}
                    >
                      <Icon icon={entry.icon} className="size-4.5 shrink-0 opacity-70" />
                      <span className="min-w-0 flex-1 truncate">
                        <bdi>{entry.label}</bdi>
                      </span>
                      {entry.detail && (
                        <bdi dir="ltr" className="truncate text-muted-foreground text-xs">
                          {entry.detail}
                        </bdi>
                      )}
                    </CommandItem>
                  )}
                </CommandCollection>
              </CommandGroup>
            </Fragment>
          )}
        </CommandList>
      </CommandPanel>
      <CommandFooter className="max-sm:hidden">
        <span className="flex items-center gap-2">
          <KbdGroup>
            <Kbd>↑</Kbd>
            <Kbd>↓</Kbd>
          </KbdGroup>
          {m.find_move()}
        </span>
        <span className="flex items-center gap-2">
          <Kbd>Enter</Kbd>
          {m.find_open()}
        </span>
        <span className="flex items-center gap-2">
          <Kbd>Esc</Kbd>
          {m.close()}
        </span>
      </CommandFooter>
    </Command>
  )
}
