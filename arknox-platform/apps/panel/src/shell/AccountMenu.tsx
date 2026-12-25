import {
  CustomerSupportIcon,
  HelpCircleIcon,
  Route01Icon,
  LanguageCircleIcon,
  Logout01Icon,
  PauseIcon,
  PlayIcon,
  Sun03Icon,
  UserCircleIcon,
} from '@hugeicons/core-free-icons'
import { HugeiconsIcon } from '@hugeicons/react'
import { useNavigate } from 'react-router'
import { Badge } from '@/components/ui/badge'
import {
  Menu,
  MenuItem,
  MenuLinkItem,
  MenuPopup,
  MenuRadioGroup,
  MenuRadioItem,
  MenuSeparator,
  MenuSub,
  MenuSubPopup,
  MenuSubTrigger,
  MenuTrigger,
} from '@/components/ui/menu'
import { AvatarImage } from '../account/AvatarImage'
import { languages } from '../languages'
import { siteLink } from '../links'
import { m } from '../paraglide/messages'
import { getLocale, setLocale, type Locale } from '../paraglide/runtime'
import { useSeasonSwitch } from '../season/state'
import { setTheme, themeLabel, themes, useTheme, type Theme } from '../theme'
import { useTour } from '../tour/context'
import { usePanel } from './panel'

export function AccountMenu() {
  const { user, signOut, avatarUrl, current } = usePanel()
  const { replay } = useTour()
  const navigate = useNavigate()
  const theme = useTheme()
  const season = useSeasonSwitch()

  return (
    <Menu>
      <MenuTrigger
        aria-label={m.account_menu({ name: user.name })}
        data-tour="help"
        className="grid size-9 cursor-pointer place-items-center rounded-full border border-foreground/70 outline-none transition-shadow hover:ring-4 hover:ring-accent focus-visible:ring-2 focus-visible:ring-ring data-popup-open:ring-4 data-popup-open:ring-accent"
      >
        <AvatarImage name={user.name} url={avatarUrl} className="size-full" />
      </MenuTrigger>
      <MenuPopup align="end" className="w-64">
        <div className="flex min-w-0 flex-col px-2 py-1.5">
          <span className="truncate font-bold">
            <bdi>{user.name}</bdi>
          </span>
          <span className="truncate text-sm text-muted-foreground">
            <bdi dir="ltr">{user.email}</bdi>
          </span>
        </div>
        <MenuSeparator />
        <MenuItem onClick={() => navigate('/account')}>
          <HugeiconsIcon icon={UserCircleIcon} aria-hidden="true" />
          {m.account()}
        </MenuItem>
        <MenuSub>
          <MenuSubTrigger>
            <HugeiconsIcon icon={LanguageCircleIcon} aria-hidden="true" />
            {m.language()}
          </MenuSubTrigger>
          <MenuSubPopup>
            <MenuRadioGroup value={getLocale()} onValueChange={(locale) => setLocale(locale as Locale)}>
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
            <HugeiconsIcon icon={Sun03Icon} aria-hidden="true" />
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
            <HugeiconsIcon icon={season.moving ? PauseIcon : PlayIcon} aria-hidden="true" />
            {season.moving ? m.season_pause() : m.season_play()}
          </MenuItem>
        )}
        <MenuSeparator />
        <MenuLinkItem href={siteLink('contact')} target="_blank" rel="noopener">
          <HugeiconsIcon icon={HelpCircleIcon} aria-hidden="true" />
          {m.footer_help()}
        </MenuLinkItem>
        <MenuItem
          onClick={() => {
            if (current) void navigate(`/o/${current.pid}`)
            replay()
          }}
        >
          <HugeiconsIcon icon={Route01Icon} aria-hidden="true" />
          {m.tour_replay()}
        </MenuItem>
        <MenuItem disabled>
          <HugeiconsIcon icon={CustomerSupportIcon} aria-hidden="true" />
          {m.support()}
          <Badge variant="outline" className="ms-auto">
            {m.planned()}
          </Badge>
        </MenuItem>
        <MenuSeparator />
        <MenuItem onClick={() => void signOut()}>
          <HugeiconsIcon icon={Logout01Icon} className="rtl:-scale-x-100" aria-hidden="true" />
          {m.sign_out()}
        </MenuItem>
      </MenuPopup>
    </Menu>
  )
}
