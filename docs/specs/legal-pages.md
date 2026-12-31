# Legal pages

English is authoritative. Hindi and Arabic are faithful machine translations (owner allowed this for legal pages) and every translated page shows "The English version is authoritative" (`legal_translation_note`). A lawyer review is recommended before launch.

## Pages

| Route | File (`apps/web/src/content/legal`) | Notes |
| :--- | :--- | :--- |
| `/privacy` | `privacy.html` | Data from the real models, processors actually used, retention, rights, grievance officer |
| `/terms` | `terms.html` | Services, hosting, domains, store, support, liability, governing law India |
| `/payment-billing-terms` | `payment-billing-terms.html` | Cashfree and Razorpay, currencies, balance, auto-pay, invoices, tax, failed and duplicate payments, disputes |
| `/refund-cancellation-policy` | `refund-cancellation-policy.html` | No refunds; unused paid money stays as balance; legal exceptions |
| `/acceptable-use` | `acceptable-use.html` | |
| `/cookies` | `cookies.html` | Website sets none; panel uses necessary storage only |
| `/data-deletion` | `data-deletion.html` | How to ask, what is deleted and kept, backups |
| `/return`, `/shipping` | `return.html`, `shipping.html` | Rewritten: digital delivery only, point to the refund policy |
| `/project-terms` | unchanged legacy text | Not rewritten; English only |

Translations live in `content/legal/hi/` and `content/legal/ar/` with the same file names; a page without one falls back to English with the "English only" note.

## How it works

- `components/LegalPage.astro` takes a `slug`, picks the locale's file (else English), fills `{{KEYS}}` and localises `/path` links through `data/legal.ts`, builds the contents list from `<h2 id>`, and writes a JSON-LD `WebPage`.
- Version is `legalVersion` in `data/legal.ts`. "Last updated" is the build date, formatted with `Intl`.
- Canonical and hreflang: an English page is canonical to itself with no alternates; a translated page is canonical to itself with hreflang for the languages that exist.
- Owner facts are keys in `legalFacts` (`data/legal.ts`); an empty one prints the "to be published" text. The registered address prints "India" only.
- Contact shown everywhere: `support@arknox.in`, `+91-8787388949`. No home address, personal phone, personal email, GST number or street address appears.

## Sources

`docs/legal/policy-drafts` (v0.1), `compliance-baseline.md`, `data-inventory.md`, `prepaid-balance.md`, `lawyer-brief.md` (owner refund decision, 24 Dec 2026), `balance.md`, `payments-cashfree.md`, `payments-razorpay.md`, `hosting.md`, `client-tour-and-attention-wireframe.md` (3 months free support), the API models in `apps/api/src/models/_entities`, and the old terms and refund pages (replaced).

## Owner must confirm

1. Grievance officer name and role (`legalFacts`); the name is not invented.
2. Registered address (country-level "India" shows until given) and legal name and form.
3. City whose courts have jurisdiction (`courtCity`). Governing law is written as India.
4. Refund wording and these choices I made where the drafts left them open: balance does not expire while the account is active, cannot be transferred, is applied to amounts owed on closure; a legal refund is "normally within 7 working days"; a damaged store file is replaced within 7 days; the liability cap is the amount paid for the project; contact data kept up to 24 months; late interest only if the quotation says so.
5. The email delivery provider is named generically ("SMTP"); name it if you want it listed. SMS is stated as not used.
6. Supabase is named as the database (the older drafts said Neon). Check regions and signed processor agreements.
7. Retention figures for activity records, backups (35 days daily, 12 months monthly) and 8 years for tax records.
8. Features the text relies on: self-service account deletion and export in the panel (text says "where shown" and falls back to email), tax invoices, the checkbox that records acceptance of the refund page before payment, identity verification (only mentioned as a future consent step).

## Not changed here

Footer links, `sitemap.xml.ts` (`englishOnly` list) and `search-index.json.ts` still list only the old six pages. The four new routes (`/payment-billing-terms`, `/acceptable-use`, `/cookies`, `/data-deletion`) are linked from each legal page and need adding to those three files by whoever owns them.
