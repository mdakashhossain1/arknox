import {
  Add01Icon,
  Building06Icon,
  CloudServerIcon,
  SecurityCheckIcon,
  Home01Icon,
  Invoice01Icon,
  KanbanIcon,
  RepeatIcon,
  ShoppingBag02Icon,
  Key01Icon,
  LockPasswordIcon,
  Logout01Icon,
  Settings01Icon,
  Sun03Icon,
  UserCircleIcon,
  UserGroupIcon,
  Wallet01Icon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon, type IconSvgElement } from '@hugeicons/react'
import { Fragment } from 'react'
import { useNavigate } from 'react-router'
import {
  Command,
  CommandCollection,
  CommandDialog,
  CommandDialogPopup,
  CommandEmpty,
  CommandGroup,
  CommandGroupLabel,
  CommandInput,
  CommandItem,
  CommandList,
  CommandPanel,
  CommandSeparator,
} from '@/components/ui/command'
import { m } from '../paraglide/messages'
import { hostingSource } from '../hosting/source'
import { projectsSource } from '../projects/source'
import { useSource } from '../projects/useSource'
import { setTheme, themeLabel, themes } from '../theme'
import { canManage, managedPid, usePanel } from './panel'

type Entry = { value: string; label: string; icon: IconSvgElement; run: () => void }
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
  const { current, organizations, keys, openNewOrganization, signOut } = usePanel()
  const navigate = useNavigate()
  const projects = useSource(managedPid(current), projectsSource.projects)
  const sites = useSource(managedPid(current), hostingSource.sites)
  const manages = !!current && canManage(current)
  const home = current ? `/o/${current.pid}` : '/'
  const go = (to: string, state?: object) => () => void navigate(to, { state })

  const pages: Entry[] = [{ value: 'home', label: m.menu_home(), icon: Home01Icon, run: go(home) }]
  if (manages) pages.push({ value: 'keys', label: m.menu_api_keys(), icon: Key01Icon, run: go(`${home}/keys`) })
  if (manages) {
    pages.push({ value: 'projects', label: m.menu_projects(), icon: KanbanIcon, run: go(`${home}/projects`) })
    pages.push({ value: 'services', label: m.menu_services(), icon: RepeatIcon, run: go(`${home}/services`) })
    pages.push({ value: 'store', label: m.menu_store(), icon: ShoppingBag02Icon, run: go(`${home}/store`) })
    pages.push({ value: 'hosting', label: m.menu_hosting(), icon: CloudServerIcon, run: go(`${home}/hosting`) })
    pages.push({ value: 'identity', label: m.menu_identity(), icon: SecurityCheckIcon, run: go(`${home}/identity`) })
    pages.push({ value: 'balance', label: m.menu_balance(), icon: Wallet01Icon, run: go(`${home}/balance`) })
    pages.push({ value: 'payments', label: m.menu_payments(), icon: Invoice01Icon, run: go(`${home}/payments`) })
  }
  if (current) {
    pages.push({ value: 'members', label: m.members(), icon: UserGroupIcon, run: go(`${home}/members`) })
    pages.push({ value: 'settings', label: m.organization_settings(), icon: Settings01Icon, run: go(`${home}/settings`) })
  }
  pages.push({ value: 'account', label: m.account(), icon: UserCircleIcon, run: go('/account') })

  const actions: Entry[] = [
    { value: 'new-organization', label: m.organization_new(), icon: Building06Icon, run: openNewOrganization },
    { value: 'password', label: m.password_change(), icon: LockPasswordIcon, run: go('/account', { password: true }) },
    ...themes.map((theme) => ({
      value: `theme-${theme}`,
      label: `${m.theme()}: ${themeLabel[theme]()}`,
      icon: Sun03Icon,
      run: () => setTheme(theme),
    })),
    { value: 'sign-out', label: m.sign_out(), icon: Logout01Icon, run: () => void signOut() },
  ]
  if (manages) {
    actions.unshift({ value: 'create-key', label: m.keys_create_title(), icon: Add01Icon, run: go(`${home}/keys`, { create: true }) })
  }

  const groups: Group[] = [
    { value: m.find_pages(), items: pages },
    { value: m.find_actions(), items: actions },
    {
      value: m.organizations(),
      items: organizations.map((organization) => ({
        value: organization.pid,
        label: organization.name,
        icon: Building06Icon,
        run: go(`/o/${organization.pid}`),
      })),
    },
    {
      value: m.find_projects(),
      items: (projects.data ?? []).map((project) => ({
        value: project.pid,
        label: project.name,
        icon: KanbanIcon,
        run: go(`${home}/projects/${project.pid}`),
      })),
    },
    {
      value: m.find_hosting(),
      items: (sites.data ?? []).map((site) => ({
        value: site.pid,
        label: site.address,
        icon: CloudServerIcon,
        run: go(`${home}/hosting/${site.pid}`),
      })),
    },
    {
      value: m.menu_api_keys(),
      items: (keys?.data ?? []).map((key) => ({ value: key.pid, label: key.name, icon: Key01Icon, run: go(`${home}/keys`) })),
    },
  ].filter((group) => group.items.length)

  return (
    <Command items={groups}>
      <CommandInput placeholder={m.find_placeholder()} aria-label={m.find_placeholder()} />
      <CommandPanel>
        <CommandEmpty>{m.find_empty()}</CommandEmpty>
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
                      <HugeiconsIcon icon={entry.icon} className="size-4.5 shrink-0 opacity-70" aria-hidden="true" />
                      <bdi className="truncate">{entry.label}</bdi>
                    </CommandItem>
                  )}
                </CommandCollection>
              </CommandGroup>
            </Fragment>
          )}
        </CommandList>
      </CommandPanel>
    </Command>
  )
}
