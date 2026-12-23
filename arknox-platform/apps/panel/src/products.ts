import {
  BrowserIcon,
  Calendar03Icon,
  CloudServerIcon,
  Key01Icon,
  KanbanIcon,
  Mail01Icon,
  Pdf01Icon,
  RepeatIcon,
  ShoppingBag02Icon,
  SmartPhone01Icon,
  Wallet01Icon,
  WhatsappIcon,
  WorkflowSquare03Icon,
} from '@hugeicons/core-free-icons'
import type { IconSvgElement } from '@hugeicons/react'
import { m } from './paraglide/messages'

export type ProductId =
  | 'email'
  | 'whatsapp'
  | 'sms'
  | 'keys'
  | 'automation'
  | 'pdf'
  | 'website'
  | 'booking'
  | 'projects'
  | 'services'
  | 'store'
  | 'hosting'
  | 'balance'

export type Product = { id: ProductId; icon: IconSvgElement; label: () => string }

export const productGroups: { id: string; label: () => string; products: Product[] }[] = [
  {
    id: 'communicate',
    label: m.group_communicate,
    products: [
      { id: 'email', icon: Mail01Icon, label: m.menu_email },
      { id: 'whatsapp', icon: WhatsappIcon, label: m.menu_whatsapp },
      { id: 'sms', icon: SmartPhone01Icon, label: m.menu_sms },
    ],
  },
  {
    id: 'build',
    label: m.group_build,
    products: [
      { id: 'keys', icon: Key01Icon, label: m.menu_api_keys },
      { id: 'automation', icon: WorkflowSquare03Icon, label: m.menu_automation },
      { id: 'pdf', icon: Pdf01Icon, label: m.menu_pdf },
      { id: 'website', icon: BrowserIcon, label: m.menu_website },
    ],
  },
  {
    id: 'run',
    label: m.group_run,
    products: [
      { id: 'booking', icon: Calendar03Icon, label: m.menu_booking },
      { id: 'projects', icon: KanbanIcon, label: m.menu_projects },
      { id: 'services', icon: RepeatIcon, label: m.menu_services },
      { id: 'store', icon: ShoppingBag02Icon, label: m.menu_store },
      { id: 'hosting', icon: CloudServerIcon, label: m.menu_hosting },
      { id: 'balance', icon: Wallet01Icon, label: m.menu_balance },
    ],
  },
]
