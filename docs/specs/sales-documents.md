# From enquiry to delivery: quotations, documents and mail design

Requested by the user on 2026-12-13: one place for a professional software company's whole
flow, usable for large clients, GeM and tenders, national and international.

Status:

- Mail layout and invoices: approved on 2026-12-13.
- Quotations and the sales flow: approved on 2026-12-13, with the style of the packages file.
  Built in December 2026, from the lead to the client's acceptance (`sales-backend.md`).

## Company facts (from the certificates in `apps/web/public/assets/certificates`)

| Fact | Value |
| :--- | :--- |
| Legal name, trade name | Akash Hossain, ARKnox (proprietorship) |
| GSTIN | (GSTIN, private) (Tripura, state code 16), regular, from 2024-08-05 |
| Udyam | UDYAM-TR-02-0007126, micro, services, NIC 62099 |
| ISO 9001:2015 | E20240913795, 2024-09-26 to 2027-09-25, subject to surveillance audits due 2025-09-25 and 2026-09-25 |

These are settings, never constants in code or templates: each registration and certificate has
its number, dates, file and a show-on-documents switch, edited in one place. The user decided on
2026-12-13 to treat ISO 9001 as held and show it; they will supply a new certificate in 2027.

The company is presented as established and professional through its process and documents,
with no invented figures (project counts, team size, rankings).

## Flow

| Stage | In Arknox | Document |
| :--- | :--- | :--- |
| Enquiry | Lead with source (website, referral, tender, GeM) | |
| Requirements | Notes and files on the lead | NDA when asked, scope document |
| Offer | Quotation, versioned | Proposal and quotation (tenders: technical and financial apart) |
| Agreement | Accepted by the client or recorded by staff with proof | Purchase or work order, agreement or statement of work |
| Start | Project created from the accepted quotation | Proforma invoice for the advance |
| Work | Milestones, approvals, change requests | Extra quotation for a change |
| Delivery | Client sign-off, handover | Acceptance note |
| Close | Final payment | Tax invoice, completion certificate |
| After | Warranty, then maintenance or hosting | Renewal invoice |

Completion certificates and purchase orders are kept, because tenders ask for them as proof of
past work.

## Quotations

- Staff fill a form (client, items, tax, payment schedule, validity, terms). The form fills the
  company's LaTeX template; the server compiles it to PDF.
- Actions: preview, email to the client, download (to send by WhatsApp), copy a view link.
- The view link needs no account: random token, expiry, revocable, view and accept only.
- Accepting creates the project with its amount and payment schedule filled in. A client who
  later registers and verifies the same email sees it (billing decision 3).
- A sent version never changes; an edit makes a new version. Numbers run in order and are
  never reused.
- LaTeX engine: Tectonic (Rust, MIT) inside the API image with packages bundled. Shell escape
  off, no file access outside a temporary folder, time and size limits. Form values are
  escaped. Editing template source is for the Owner only.
- Hindi and Arabic output must be proven with a sample before launch.

## Invoices and mail

- One mail layout for every message: logo, heading, short text, a details box, one button,
  footer with reason and company address. Recipient's language, plain-text part, readable in
  dark mode and on a phone. Built with MJML (`mrml`).
- Documents: proforma invoice, tax invoice, receipt, credit note. An issued document is never
  edited. Same PDF engine as quotations.
- GST fields: GSTIN of both sides, place of supply, SAC, CGST and SGST inside Tripura, IGST
  otherwise. The CA confirms the formats, the numbering, export wording and receipt vouchers
  for advances.

## Order

1. Mail layout (with the email work).
2. Leads, clients and quotations, with accept to project.
3. Invoices and receipts.
4. Agreements, sign-off, completion certificates.
5. Tender desk: document vault with expiry reminders, and a list of bids with their dates.
   Bids themselves are submitted on GeM and the tender portals.

## The user's own documents

In `C:\Users\ARKNOX\Desktop\QrMaker_CodeCanyon\gem_bids` (outside the repo, not committed):

- `latex/ARKnox_SEO_AWS_Packages.tex` and `latex/ARKnox_Company_Profile.tex`: the house LaTeX
  style (logo and title box, grid tables, terms box, page numbers). Quotation templates start
  from the packages file.
- `FINAL_Bid_8260386/`: technical proposal, company profile and price schedule, the set a
  tender needs.
- `certificates/`: GST, Udyam, ISO 9001 and trade mark 6590479 (class 42).

The profile gives `support@arknox.in` and +91 87873 88949 as contacts. There is no support desk
in Arknox, so this is a plain sender or reply-to address (`email.md`).
