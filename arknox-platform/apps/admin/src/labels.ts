import type { SiteConnection } from './data/hosting'
import type { AcceptanceMethod, BusinessType, DueKind, LeadSource, LeadStatus, QuotationStatus, QuoteBlock, QuoteUnit, TaxLine, TaxMode } from './data/sales'
import type { IndianState } from './data/regions'
import type { ServiceStatus } from './data/services'
import type { OrderState } from './data/store'
import type { AuditAction, AuditEvent, ErrorCode, StaffRole, PaymentMethod, ProjectStatus } from './data'
import { gateways, type GatewayId } from './gateways'
import type { PermissionId } from './permissions'
import { m } from './paraglide/messages'

export const roleLabel: Record<StaffRole, () => string> = {
  owner: m.role_owner,
  support: m.role_support,
  finance: m.role_finance,
}

export const memberRoleLabel = { owner: m.role_owner, admin: m.role_admin, member: m.role_member }

export const projectStatusLabel: Record<ProjectStatus, () => string> = {
  ongoing: m.project_ongoing,
  on_hold: m.project_on_hold,
  completed: m.project_completed,
}

const gatewayNames = Object.fromEntries(gateways.map((gateway) => [gateway.id, () => gateway.name])) as Record<GatewayId, () => string>

export const paymentMethodLabel: Record<PaymentMethod, () => string> = {
  ...gatewayNames,
  bank_transfer: m.method_bank_transfer,
  upi: m.method_upi,
  card: m.method_card,
  cash: m.method_cash,
  cheque: m.method_cheque,
  other: m.method_other,
  balance: m.method_balance,
}

export const leadSourceLabel: Record<LeadSource, () => string> = {
  website: m.lead_source_website,
  referral: m.lead_source_referral,
  tender: m.lead_source_tender,
  gem: m.lead_source_gem,
  other: m.lead_source_other,
}

export const leadStatusLabel: Record<LeadStatus, () => string> = {
  new: m.lead_status_new,
  talking: m.lead_status_talking,
  quoted: m.lead_status_quoted,
  won: m.lead_status_won,
  lost: m.lead_status_lost,
}

export const quotationStatusLabel: Record<QuotationStatus, () => string> = {
  draft: m.quote_status_draft,
  sent: m.quote_status_sent,
  viewed: m.quote_status_viewed,
  accepted: m.quote_status_accepted,
  expired: m.quote_status_expired,
  withdrawn: m.quote_status_withdrawn,
}

export const unitLabel: Record<QuoteUnit, () => string> = {
  fixed: m.quote_unit_fixed,
  hour: m.quote_unit_hour,
  day: m.quote_unit_day,
  month: m.quote_unit_month,
}

export const dueKindLabel: Record<DueKind, () => string> = {
  acceptance: m.quote_due_acceptance,
  milestone: m.quote_due_milestone,
  date: m.quote_due_date,
}

export const taxModeLabel: Record<TaxMode, () => string> = {
  auto: m.quote_tax_auto,
  local: m.quote_tax_local,
  interstate: m.quote_tax_interstate,
  none: m.quote_tax_none,
}

export const taxLineLabel: Record<TaxLine['kind'], (input: { rate: string }) => string> = {
  cgst: m.tax_cgst,
  sgst: m.tax_sgst,
  igst: m.tax_igst,
}

export const blockLabel: Record<QuoteBlock, () => string> = {
  company: m.quote_block_company,
  certificates: m.quote_block_certificates,
  bank: m.quote_block_bank,
  signature: m.quote_block_signature,
}

export const acceptanceLabel: Record<AcceptanceMethod | 'link', () => string> = {
  purchase_order: m.quote_how_purchase_order,
  signed_copy: m.quote_how_signed_copy,
  email: m.quote_how_email,
  other: m.quote_how_other,
  link: m.quote_how_link,
}

export const businessTypeLabel: Record<BusinessType, () => string> = {
  proprietorship: m.company_type_proprietorship,
  partnership: m.company_type_partnership,
  llp: m.company_type_llp,
  private_limited: m.company_type_private_limited,
  other: m.company_type_other,
}

export const stateLabel: Record<IndianState, () => string> = {
  '01': m.state_01,
  '02': m.state_02,
  '03': m.state_03,
  '04': m.state_04,
  '05': m.state_05,
  '06': m.state_06,
  '07': m.state_07,
  '08': m.state_08,
  '09': m.state_09,
  '10': m.state_10,
  '11': m.state_11,
  '12': m.state_12,
  '13': m.state_13,
  '14': m.state_14,
  '15': m.state_15,
  '16': m.state_16,
  '17': m.state_17,
  '18': m.state_18,
  '19': m.state_19,
  '20': m.state_20,
  '21': m.state_21,
  '22': m.state_22,
  '23': m.state_23,
  '24': m.state_24,
  '26': m.state_26,
  '27': m.state_27,
  '29': m.state_29,
  '30': m.state_30,
  '31': m.state_31,
  '32': m.state_32,
  '33': m.state_33,
  '34': m.state_34,
  '35': m.state_35,
  '36': m.state_36,
  '37': m.state_37,
  '38': m.state_38,
}

export const connectionLabel: Record<SiteConnection, () => string> = {
  healthy: m.connection_healthy,
  unhealthy: m.connection_unhealthy,
  unreachable: m.connection_unreachable,
}

export const actionLabel: Record<AuditAction, () => string> = {
  store_order_placed: m.action_store_order_placed,
  member_invited: m.action_member_invited,
  invitation_cancelled: m.action_invitation_cancelled,
  member_joined: m.action_member_joined,
  member_role_changed: m.action_member_role_changed,
  member_owner_made: m.action_member_owner_made,
  member_removed: m.action_member_removed,
  member_left: m.action_member_left,
  store_catalog_changed: m.action_store_catalog_changed,
  store_product_created: m.action_store_product_created,
  store_product_updated: m.action_store_product_updated,
  store_product_status_changed: m.action_store_product_status_changed,
  store_order_status_changed: m.action_store_order_status_changed,
  store_file_downloaded: m.action_store_file_downloaded,
  service_created: m.action_service_created,
  service_updated: m.action_service_updated,
  service_status_changed: m.action_service_status_changed,
  service_deleted: m.action_service_deleted,
  service_billed: m.action_service_billed,
  project_created: m.action_project_created,
  project_updated: m.action_project_updated,
  project_status_changed: m.action_project_status_changed,
  amount_changed: m.action_amount_changed,
  instalments_changed: m.action_instalments_changed,
  payment_recorded: m.action_payment_recorded,
  message_resent: m.action_message_resent,
  reminder_sent: m.action_reminder_sent,
  transfer_approved: m.action_transfer_approved,
  transfer_rejected: m.action_transfer_rejected,
  site_added: m.action_site_added,
  site_updated: m.action_site_updated,
  mark_paid_retried: m.action_mark_paid_retried,
  job_retried: m.action_job_retried,
  balance_refunded: m.action_balance_refunded,
  balance_adjusted: m.action_balance_adjusted,
  client_saved: m.action_client_saved,
  lead_created: m.action_lead_created,
  lead_updated: m.action_lead_updated,
  lead_file_changed: m.action_lead_file_changed,
  quotation_issued: m.action_quotation_issued,
  quotation_withdrawn: m.action_quotation_withdrawn,
  quotation_accepted: m.action_quotation_accepted,
  quotation_sent: m.action_quotation_sent,
  quotation_link_changed: m.action_quotation_link_changed,
  auto_pay_changed: m.action_auto_pay_changed,
  transfer_reported: m.action_transfer_reported,
  balance_deducted: m.action_balance_deducted,
  balance_deposited: m.action_balance_deposited,
  gateway_payment_uncredited: m.action_gateway_payment_uncredited,
  gateway_payment_credited: m.action_gateway_payment_credited,
  gateway_payment_refunded: m.action_gateway_payment_refunded,
  gateway_payment_reversed: m.action_gateway_payment_reversed,
  gateway_reversal_taken_back: m.action_gateway_reversal_taken_back,
  gateway_reversal_closed: m.action_gateway_reversal_closed,
  gateway_project_unpaid: m.action_gateway_project_unpaid,
  payment_reversed: m.action_payment_reversed,
  exchange_rate_held: m.action_exchange_rate_held,
  exchange_rate_confirmed: m.action_exchange_rate_confirmed,
  exchange_rate_rejected: m.action_exchange_rate_rejected,
  account_deleted: m.action_account_deleted,
  organization_deleted: m.action_organization_deleted,
  google_linked: m.action_google_linked,
  phone_verified: m.action_phone_verified,
  content_published: m.action_content_published,
  content_unpublished: m.action_content_unpublished,
  content_deleted: m.action_content_deleted,
  activity_archive_created: m.action_activity_archive_created,
  activity_archive_failed: m.action_activity_archive_failed,
  activity_archive_downloaded: m.action_activity_archive_downloaded,
  activity_delete_started: m.action_activity_delete_started,
  activity_delete_completed: m.action_activity_delete_completed,
  activity_delete_failed: m.action_activity_delete_failed,
  activity_retention_changed: m.action_activity_retention_changed,
  sign_in: m.action_sign_in,
  sign_in_failed: m.action_sign_in_failed,
  password_reset: m.action_password_reset,
  password_changed: m.action_password_changed,
  organization_renamed: m.action_organization_renamed,
  key_created: m.action_key_created,
  key_revoked: m.action_key_revoked,
  organization_suspended: m.action_organization_suspended,
  organization_unsuspended: m.action_organization_unsuspended,
  verification_resent: m.action_verification_resent,
  password_reset_sent: m.action_password_reset_sent,
  staff_invited: m.action_staff_invited,
  staff_role_changed: m.action_staff_role_changed,
  staff_two_factor_reset: m.action_staff_two_factor_reset,
  staff_disabled: m.action_staff_disabled,
  staff_enabled: m.action_staff_enabled,
  invite_resent: m.action_invite_resent,
  invite_cancelled: m.action_invite_cancelled,
  settings_updated: m.action_settings_updated,
  test_email_sent: m.action_test_email_sent,
  profile_updated: m.action_profile_updated,
  authenticator_changed: m.action_authenticator_changed,
  backup_codes_replaced: m.action_backup_codes_replaced,
  invite_accepted: m.action_invite_accepted,
  two_factor_enrolled: m.action_two_factor_enrolled,
  backup_code_used: m.action_backup_code_used,
  account_locked: m.action_account_locked,
  lockouts_repeated: m.action_lockouts_repeated,
  sms_daily_limit: m.action_sms_daily_limit,
  code_failed: m.action_code_failed,
}

export const permissionLabel: Record<PermissionId, () => string> = {
  view_customers: m.permission_view_customers,
  support_actions: m.permission_support_actions,
  suspend: m.permission_suspend,
  manage_staff: m.permission_manage_staff,
  manage_settings: m.permission_manage_settings,
  audit: m.permission_audit,
  billing: m.permission_billing,
  adjust_balance: m.permission_adjust_balance,
  manage_content: m.permission_manage_content,
  view_activity: m.permission_view_activity,
  manage_logs: m.permission_manage_logs,
}

// Server tasks arrive as staff with no name.
export const actorName = ({ name, kind }: AuditEvent['actor']) => name || (kind === 'staff' ? m.actor_server() : '')

export const serviceStatusLabel: Record<ServiceStatus, () => string> = {
  active: m.service_status_active,
  paused: m.service_status_paused,
  ended: m.service_status_ended,
}

export const orderStateLabel: Record<OrderState, () => string> = {
  awaiting_payment: m.store_state_awaiting_payment,
  paid: m.store_state_paid,
  cancelled: m.store_state_cancelled,
  refunded: m.store_state_refunded,
}

/** What an `incomplete` quotation lacks, by the API's keys. */
export const missingLabel: Record<string, () => string> = {
  title: m.quote_missing_title,
  items: m.quote_missing_item,
  valid_until: m.quote_missing_validity,
  stages: m.quote_missing_stages,
  client_name: m.quote_missing_client_name,
  client_address: m.quote_missing_address,
  client_country: m.quote_missing_country,
  client_region: m.quote_missing_region,
  client_email: m.quote_missing_email,
  company: m.quote_missing_company,
}

export const errorText: Record<ErrorCode, () => string> = {
  activity_unavailable: m.error_activity_unavailable,
  month_busy: m.error_month_busy,
  too_recent: m.error_too_recent,
  nothing_to_delete: m.error_nothing_to_delete,
  nothing_to_archive: m.error_nothing_to_archive,
  archive_not_ready: m.error_archive_not_ready,
  archive_unreadable: m.error_archive_unreadable,
  invalid_slug: m.error_invalid_slug,
  slug_taken: m.error_slug_taken,
  invalid_summary: m.error_invalid_summary,
  invalid_description: m.error_invalid_description,
  no_files: m.error_no_files,
  mixed_currency: m.error_mixed_currency,
  already_owned: m.error_already_owned,
  order_open: m.error_order_open,
  order_closed: m.error_order_closed,
  not_paid: m.error_not_paid,
  download_expired: m.error_download_expired,
  download_limit: m.error_download_limit,
  organization_suspended: m.error_organization_suspended,
  invalid_date: m.error_invalid_date,
  service_ended: m.error_service_ended,
  service_billed: m.error_service_billed,
  already_paid: m.error_already_paid,
  not_payable: m.error_not_payable,
  rate_unavailable: m.error_rate_unavailable,
  token_required: m.hosting_token_again,
  transfer_pending: m.error_transfer_pending,
  reference_required: m.error_reference_required,
  insufficient_balance: m.error_insufficient_balance,
  owner_only: m.error_owner_only,
  below_paid: m.error_below_paid,
  below_scheduled: m.error_below_scheduled,
  over_pending: m.error_over_pending,
  over_unscheduled: m.error_over_unscheduled,
  invalid_amount: m.error_invalid_amount,
  not_pending: m.error_not_pending,
  keys_missing: m.error_keys_missing,
  invalid_credentials: m.error_invalid_credentials,
  too_many_attempts: m.error_too_many_attempts,
  invalid_code: m.error_invalid_code,
  invite_expired: m.error_invite_expired,
  already_invited: m.error_already_invited,
  email_failed: m.error_email_failed,
  weak_password: m.error_weak_password,
  invalid_name: m.error_invalid_name,
  invalid_request: m.error_invalid_request,
  image_required: m.error_image_required,
  group_not_empty: m.error_group_not_empty,
  last_owner: m.error_last_owner,
  not_yourself: m.error_not_yourself,
  already_revoked: m.error_already_revoked,
  wrong_password: m.error_wrong_password,
  same_password: m.error_same_password,
  send_failed: m.error_send_failed,
  sender_in_use: m.error_sender_in_use,
  connection_in_use: m.error_connection_in_use,
  sender_must_stay_on: m.error_sender_must_stay_on,
  marketing_not_separate: m.error_marketing_not_separate,
  password_required: m.error_password_required,
  already_removed: m.error_already_removed,
  stale: m.error_stale,
  email_in_use: m.error_email_in_use,
  build_failed: m.error_build_failed,
  no_sender: m.error_no_sender,
  already_accepted: m.error_already_accepted,
  proof_required: m.error_proof_required,
  over_schedule: m.error_over_schedule,
  client_exists: m.error_email_in_use,
  email_unverified: m.error_email_unverified,
  invalid_tax_id: m.error_invalid_tax_id,
  invalid_email: m.error_invalid_email,
  invalid_currency: m.error_invalid_currency,
  file_type: m.error_file_type,
  file_too_large: m.error_file_too_large,
  file_limit: m.error_file_limit,
  lost_reason_required: m.error_lost_reason_required,
  locked: m.error_locked,
  reference_used: m.error_reference_used,
  idempotency_mismatch: m.error_idempotency_mismatch,
  already_reversed: m.error_already_reversed,
  already_decided: m.error_already_decided,
  changed: m.error_changed,
  not_failed: m.error_not_failed,
  partly_refunded: m.error_partly_refunded,
  payment_refunded: m.error_payment_refunded,
  invalid_refund: m.error_invalid_refund,
  no_recipient: m.error_no_recipient,
  version_changed: m.error_version_changed,
  store_order_bill: m.error_store_order_bill,
  service_project: m.error_service_project,
  incomplete: m.error_incomplete,
  unsupported_characters: m.error_unsupported_characters,
  not_available: m.error_not_available,
  not_found: m.error_not_found,
  network: m.error_network,
}
