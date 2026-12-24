import {
  Alert02Icon,
  Archive02Icon,
  CheckmarkCircle02Icon,
  Clock01Icon,
  Database01Icon,
  Delete02Icon,
  EyeIcon,
  FileDownloadIcon,
  Globe02Icon,
  Invoice01Icon,
  LockPasswordIcon,
  Login01Icon,
  UnavailableIcon,
  UserBlock01Icon,
} from '@hugeicons/core-free-icons'
import type { IconSvgElement } from '@hugeicons/react'
import type { ActivityDevice, ActivityEventName, ActivityMarkName, MonthStatus } from '../../data'
import { m } from '../../paraglide/messages'

export const eventLabel: Record<ActivityEventName, () => string> = {
  bank_details_viewed: m.log_event_bank_details_viewed,
  data_exported: m.log_event_data_exported,
  receipt_downloaded: m.log_event_receipt_downloaded,
  file_downloaded: m.log_event_file_downloaded,
  client_data_viewed: m.log_event_client_data_viewed,
  sign_in_new_device: m.log_event_sign_in_new_device,
  sign_in_new_country: m.log_event_sign_in_new_country,
  sign_in_failed_repeated: m.log_event_sign_in_failed_repeated,
  code_failed_repeated: m.log_event_code_failed_repeated,
  access_denied_repeated: m.log_event_access_denied_repeated,
}

export const eventIcon: Record<ActivityEventName, IconSvgElement> = {
  bank_details_viewed: EyeIcon,
  data_exported: FileDownloadIcon,
  receipt_downloaded: Invoice01Icon,
  file_downloaded: FileDownloadIcon,
  client_data_viewed: EyeIcon,
  sign_in_new_device: Login01Icon,
  sign_in_new_country: Globe02Icon,
  sign_in_failed_repeated: LockPasswordIcon,
  code_failed_repeated: LockPasswordIcon,
  access_denied_repeated: UserBlock01Icon,
}

/** Events that point to somebody trying what they may not, shown with a warning tone. */
export const riskEvents: ActivityEventName[] = ['sign_in_failed_repeated', 'code_failed_repeated', 'access_denied_repeated']

export const statusLabel: Record<MonthStatus, () => string> = {
  none: m.log_status_none,
  running: m.log_status_running,
  copy_only: m.log_status_copy_only,
  ready: m.log_status_ready,
  failed: m.log_status_failed,
  deleting: m.log_status_deleting,
  delete_incomplete: m.log_status_delete_incomplete,
  deleted: m.log_status_deleted,
}

export const statusIcon: Record<MonthStatus, IconSvgElement> = {
  none: Clock01Icon,
  running: Clock01Icon,
  copy_only: Archive02Icon,
  ready: CheckmarkCircle02Icon,
  failed: Alert02Icon,
  deleting: Delete02Icon,
  delete_incomplete: Alert02Icon,
  deleted: UnavailableIcon,
}

export const statusTone: Record<MonthStatus, 'secondary' | 'info' | 'success' | 'error' | 'warning' | 'outline'> = {
  none: 'secondary',
  running: 'info',
  copy_only: 'info',
  ready: 'success',
  failed: 'error',
  deleting: 'info',
  delete_incomplete: 'warning',
  deleted: 'outline',
}

export const markLabel: Record<ActivityMarkName, (input: { month: string }) => string> = {
  archived: m.log_mark_archived,
  running: m.log_mark_running,
  failed: m.log_mark_failed,
  deleted: m.log_mark_deleted,
  delete_incomplete: m.log_mark_delete_incomplete,
  nothing: m.log_mark_nothing,
}

export const markIcon: Record<ActivityMarkName, IconSvgElement> = {
  archived: Archive02Icon,
  running: Clock01Icon,
  failed: Alert02Icon,
  deleted: Delete02Icon,
  delete_incomplete: Alert02Icon,
  nothing: Database01Icon,
}

const browsers: Record<string, string> = {
  edge: 'Edge',
  opera: 'Opera',
  samsung: 'Samsung Internet',
  firefox: 'Firefox',
  chrome: 'Chrome',
  safari: 'Safari',
}

const systems: Record<string, string> = {
  ios: 'iOS',
  android: 'Android',
  windows: 'Windows',
  chromeos: 'ChromeOS',
  macos: 'macOS',
  linux: 'Linux',
}

/** The device mark as words: product names stay as they are, anything unknown is "Other". */
export function deviceText(device?: ActivityDevice) {
  if (!device) return undefined
  const browser = browsers[device.browser]
  const system = systems[device.system]
  if (browser && system) return m.log_device_line({ browser, system })
  return browser ?? system ?? m.log_device_other()
}

/** A UTC month such as `2026-06`, kept left to right inside a right-to-left sentence. */
export const monthLabel = (month: string) => `\u2066${month}\u2069`
