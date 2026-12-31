# Policy drafts (v0.1, 24 Dec 2026)

English drafts of the public legal text. Written from `compliance-baseline.md`, `data-inventory.md`, `lawyer-brief.md` and the KYC, delivery and store specs. Not legal advice. Not reviewed by a lawyer. Not wired into `apps/web`.

Conventions:

- `[[NAME]]` is a value the platform fills from settings. Never type a real value into a draft.
- `[[OWNER TO CONFIRM]]` marks a point that needs a decision or a fact before launch.
- English is authoritative. Do not machine-translate. Hindi and Arabic of the consent texts are made by a native reader.
- Each text has a version. The platform records the version id and a SHA-256 of the exact text shown.

## Drafts, where they show, what they need

| File | Shown on | Placeholders | Still undecided |
| :--- | :--- | :--- | :--- |
| `privacy-policy.md` | Website footer; sign-up and checkout links; panel Account > Privacy; Play Store listing | `LEGAL_NAME`, `LEGAL_FORM`, `TRADE_NAME`, `REGISTERED_ADDRESS`, `COMPANY_NUMBER`, `GSTIN`, `OTHER_TAX_IDS`, `PRIVACY_EMAIL`, `SECURITY_EMAIL`, `CONTACT_PHONE`, `GRIEVANCE_OFFICER_NAME/DESIGNATION/EMAIL/PHONE/ADDRESS`, `EU_REPRESENTATIVE`, `UK_REPRESENTATIVE`, `EMAIL_PROVIDER`, `SMS_PROVIDER`, `ID_PROVIDER`, `SUBPROCESSOR_LIST_URL`, `POLICY_VERSION`, `EFFECTIVE_DATE` | Retention for billing, acceptance, audit (full IP), leads, KYC, ID images, project files, logs, backups; real provider regions; DPAs signed; EU/UK representative; provider names; whether the panel self-service for export, correction and deletion is live; Indian lawful-use wording |
| `terms-of-service.md` | Footer; sign-up checkbox; quotation acceptance; checkout | all the above plus `CONTACT_EMAIL`, `SUPPORT_EMAIL`, `PAYMENT_METHODS`, `CREDIT_EXPIRY`, `LIABILITY_CAP`, `GOVERNING_LAW`, `DISPUTE_FORUM` | Governing law; courts or arbitration; liability cap; credit expiry, transfer, closure; late interest; cancellation mid-project pricing; what acceptance of delivery does; what free support covers; portfolio opt-out or opt-in; hosting terms; order of documents; tax wording (CA) |
| `refunds-and-credit.md` | Next to every Pay button; linked from every quotation; footer | `LEGAL_NAME`, `REGISTERED_ADDRESS`, `CONTACT_EMAIL`, `GRIEVANCE_OFFICER_*`, `CREDIT_EXPIRY`, `CREDIT_TRANSFER`, `CREDIT_ON_CLOSURE`, `POLICY_VERSION` | Credit expiry, transfer, closure and GST on credit; legal refund timeline; whether the prepaid balance is a regulated prepaid instrument or e-money |
| `cookie-policy.md` | Footer; panel Account | `PRIVACY_EMAIL`, `POLICY_VERSION`, `EFFECTIVE_DATE` | Re-check at launch that no third-party tool was added; what Cloudflare Turnstile stores and whether it needs consent in EU/UK; whether device cookie and language storage count as necessary |
| `kyc-consent-text.md` | Panel identity check, step 2, before the Aadhaar number step (and before ID upload) | `ID_PROVIDER`, `KYC_RETENTION_PERIOD`, `KYC_IMAGE_RETENTION_PERIOD`, `PRIVACY_EMAIL`, `PRIVACY_URL`, `KYC_CONSENT_VERSION` | Retention; provider and its UIDAI authorisation; whether another route is always offered in India; selfie as biometric data; Hindi and Arabic text |
| `marketing-consent-text.md` | Sign-up (unticked box); Settings > Notifications; footer of marketing mail | `TRADE_NAME`, `LEGAL_NAME`, `REGISTERED_ADDRESS`, `MARKETING_CONSENT_VERSION` | Existing clients start with no consent; SMS and WhatsApp later; birthday mail as a separate choice; record without IP |
| `eu-uk-consumer-withdrawal-waiver.md` | Checkout and quotation acceptance for EU/EEA/UK consumers; confirmation email; delivery step | `CONTACT_EMAIL`, `ORDER_*`, `CUSTOMER_NAME`, `CONTRACT_DATE`, `CANCEL_BY_DATE`, `TERMS_URL`, `REFUNDS_URL`, `PRIVACY_URL`, `TERMS_VERSION`, `REFUNDS_VERSION`, `WAIVER_VERSION` | Other countries with a cooling-off right; how to price work done on staged projects; whether A to D are required; lawyer review of the exact words |

## Facts the platform must fill before any page goes live

Legal name and form (the specs suggest a proprietorship; the old Terms say "company"), trade name, registered address, company number, GSTIN and other tax ids, contact email and phone, privacy email, security email, grievance officer (name, role, email, phone, address), support email, EU and UK representative (if the lawyer says needed), payment methods and currencies, chosen providers (email, SMS, ID check), real hosting regions.

## What the platform must be able to do for the drafts to be true

These are promises the text makes. Each needs a built feature or the text must change.

1. Export, correct and delete data from the panel, with a 48-hour acknowledgement and one-month answer. Not built.
2. Marketing consent records and one-click unsubscribe. Spec only.
3. KYC consent step and the "no full Aadhaar number" rule. Spec only.
4. Delivery after full payment, signed licence, support end date. Spec only.
5. The EU/UK waiver steps, the recorded click-accept and the confirmation email. Not built.
6. The click-accept record for the Terms and the Refunds page before payment. Quotation acceptance exists; the checkbox on payment does not.
7. Tax invoices. Not built.
8. Consent record before a testimonial, name or logo is shown publicly. Not built (the Terms say "unless you tell us not to").
9. A deletion or limit for the full IP in the audit log and acceptance record, or a stated reason to keep it.
10. A named sub-processor list page.

## Review order

1. Owner: answer the `[[OWNER TO CONFIRM]]` items in `terms-of-service.md` and `refunds-and-credit.md` (governing law, liability cap, credit rules).
2. Lawyer (six narrow items in `compliance-baseline.md` section C): refund wording across countries, Aadhaar route, EU/UK waiver, retention periods, governing law and disputes, prepaid balance.
3. CA: tax wording, advances, credit and invoices.
4. Native readers: Hindi and Arabic of the consent texts only. Legal text stays English.
5. Then the frontend builder wires the pages. The old pages in `apps/web/src/content/legal` are replaced, not edited.
