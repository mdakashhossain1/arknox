import { ComputerIcon, LanguageSquareIcon, Logout01Icon, Moon02Icon, PauseIcon, PlayIcon, Sun03Icon, UserCircleIcon } from '@hugeicons/core-free-icons'
import { Link } from 'react-router'
import { Button } from '@/components/ui/button'
import {
  Menu,
  MenuGroup,
  MenuGroupLabel,
  MenuItem,
  MenuPopup,
  MenuRadioGroup,
  MenuRadioItem,
  MenuSeparator,
  MenuSub,
  MenuSubPopup,
  MenuSubTrigger,
  MenuTrigger,
} from '@/components/ui/menu'
import { Icon } from '../components/Icon'
import { PersonAvatar } from '../components/PersonAvatar'
import { roleLabel } from '../labels'
import { languages } from '../languages'
import { m } from '../paraglide/messages'
import { getLocale, setLocale, type Locale } from '../paraglide/runtime'
import { useSeasonSwitch } from '../season/state'
import { useStaff } from '../session'
import { setTheme, themeLabel, themes, useTheme, type Theme } from '../theme'
import { useSignOut } from './useSignOut'

const themeIcon = { system: ComputerIcon, light: Sun03Icon, dark: Moon02Icon }

export function UserMenu() {
  const staff = useStaff()
  const theme = useTheme()
  const season = useSeasonSwitch()
  const signOut = useSignOut()

  return (
    <Menu>
      <MenuTrigger render={<Button variant="ghost" size="icon" className="rounded-full" aria-label={m.account_menu({ name: staff.name })} />}>
        <PersonAvatar name={staff.name} className="size-8" />
      </MenuTrigger>
      <MenuPopup align="end" className="w-64">
        <MenuGroup>
          <MenuGroupLabel className="flex flex-col gap-0.5 py-2">
            <span className="font-semibold text-foreground text-sm">{staff.name}</span>
            <bdi dir="ltr" className="font-normal">
              {staff.email}
            </bdi>
            <span className="font-normal">{roleLabel[staff.role]()}</span>
          </MenuGroupLabel>
        </MenuGroup>
        <MenuSeparator />
        <MenuItem render={<Link to="/account" />}>
          <Icon icon={UserCircleIcon} />
          {m.my_account()}
        </MenuItem>
        <MenuSub>
          <MenuSubTrigger>
            <Icon icon={LanguageSquareIcon} />
            {m.language()}
          </MenuSubTrigger>
          <MenuSubPopup>
            <MenuRadioGroup value={getLocale()} onValueChange={(value) => setLocale(value as Locale)}>
              {languages.map(({ value, label }) => (
                <MenuRadioItem key={value} value={value} lang={value}>
                  {label}
                </MenuRadioItem>
              ))}
            </MenuRadioGroup>
          </MenuSubPopup>
        </MenuSub>
        <MenuSub>
          <MenuSubTrigger>
            <Icon icon={themeIcon[theme]} />
            {m.theme()}
          </MenuSubTrigger>
          <MenuSubPopup>
            <MenuRadioGroup value={theme} onValueChange={(value) => setTheme(value as Theme)}>
              {themes.map((value) => (
                <MenuRadioItem key={value} value={value}>
                  {themeLabel[value]()}
                </MenuRadioItem>
              ))}
            </MenuRadioGroup>
          </MenuSubPopup>
        </MenuSub>
        {season && (
          <MenuItem closeOnClick={false} onClick={season.toggle}>
            <Icon icon={season.moving ? PauseIcon : PlayIcon} />
            {season.moving ? m.season_pause() : m.season_play()}
          </MenuItem>
        )}
        <MenuSeparator />
        <MenuItem onClick={() => void signOut()}>
          <Icon icon={Logout01Icon} className="rtl:-scale-x-100" />
          {m.sign_out()}
        </MenuItem>
      </MenuPopup>
    </Menu>
  )
}
