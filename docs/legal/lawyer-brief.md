# Brief for the company's lawyer

Prepared 24 Dec 2026 by the product team from the code and the specs in `docs/specs`.
Companion file: `data-inventory.md` (every personal data item, where it lives, who sees it,
how long it is kept, where it goes).

**This is a list of facts and questions. It is not legal advice. Nothing here says that
Arknox complies with any law.** Every uncertain point is marked **Assumption**. Law names and
dates are named only so the lawyer knows what we are asking about. The lawyer decides what
applies.

---

## 1. The business in 10 lines

1. Arknox sells and delivers software projects: web, mobile app, SEO, hosting and related services.
2. The seller is a proprietorship. Assumption (from `docs/specs/sales-documents.md`): legal name
   "Akash Hossain, ARKnox", trade name Arknox, registered in Tripura, India. The old Terms page calls it
   "a company registered in India". The owner must confirm the legal form.
3. Registrations noted in the specs: GSTIN (regular, Tripura, state code 16), Udyam (micro, services),
   ISO 9001:2015 certificate, trade mark number 6590479 in class 42 (whether registered or only filed is not stated). Numbers and validity must be confirmed
   from the original certificates.
4. Clients are businesses and individuals, in India first and in every country in time. The platform
   is built to be global from the start: English, Hindi, Arabic, right-to-left, money in minor units with a currency code.
5. Flow: enquiry or tender (GeM and others) becomes a lead, then a quotation (versioned PDF, sent by a secret link), then
   the client accepts by entering a code mailed to them, then a project with an instalment schedule is created.
6. Clients pay by Razorpay (India first; test mode only today) or by bank transfer with a slip. Money first goes into a
   client balance, then pays bills. Receipts are issued. **Tax invoices are not built yet.** Tax rules are open with the CA.
7. After the project is paid, the client downloads the delivered files (the repository's release), accepts delivery, and gets a
   signed licence record. Ownership passes on full payment. Free support lasts 3 months after delivery. Everything
   else is optional and paid.
8. Before the first payment or project start, a client is to prove their identity once (India: Aadhaar OTP through a paid
   provider; other countries: ID document and selfie checked by staff). The aim is evidence in a later scam or dispute.
9. Other lines: a digital product store (downloads), hosting with monthly bills (an unpaid site is stopped after a grace
   period), marketing and festival greetings by email (opt-in only), a public website and an Android app that wraps it.
10. Staff roles are Owner, Finance and Support. There is no support desk or ticket system.

### What is built and what is only planned

| Area | State |
| :--- | :--- |
| Sign-up, sign-in, Google, GitHub, Claude and ChatGPT sign-in, phone verification (no SMS provider), deletion of own account, organizations and members, API keys | Built |
| Billing, balance, receipts, Razorpay (test mode, off by default), bank transfers, refund and dispute handling | Built |
| Leads, quotations, acceptance by code, quotation PDFs | Built |
| Store, downloads, content CMS, website | Built |
| Staff sign-in with two-factor, audit log, activity log and archives | Built |
| Identity verification (KYC) | **Spec only** |
| Project delivery, GitHub copy, licence and public verify page | **Spec only** |
| Marketing consent and festival campaigns, SMS and WhatsApp | **Spec only** |
| Hosting monitor, SEO service | Spec only (hosting paused) |
| Tax invoices, credit notes, agreements | Spec only (waiting for the CA) |

---

## 2. Decisions that need legal input

Each item has: the question, the facts, and our recommended default. The default is what the
product team would build if no answer came. It is a starting point for the lawyer, not a decision.

### Part A. India: personal data (DPDP Act 2023, its Rules, IT Act and SPDI Rules)

**A1. Our role.**
- Question: Is Arknox a data fiduciary for client, lead and staff data, and are Razorpay, the mail provider, the SMS
  provider, hosting and the ID-verification provider processors? When is Arknox a processor (for example, hosting a client's site)?
- Facts: see `data-inventory.md`, section 4 (processors). No processor agreements exist yet. Mail, SMS and ID providers are not chosen.
- Default: Arknox is the fiduciary for its own platform. Sign a data processing agreement with every provider before launch.
- Assumption: the DPDP Rules were notified in late 2025 and commence in phases. The lawyer must say which duties apply on which date.

**A2. Notice and consent at sign-up.**
- Question: What notice and consent are needed at sign-up, for each purpose (account, billing, mail, phone, birthday, identity check, marketing)? Is a line "By continuing you agree to the Terms and Privacy" enough?
- Facts: today the panel shows only that line (`auth_agree`). No record of the version, time or address of acceptance is kept.
  Terms and Privacy are the old Termly text of 1 Nov 2024. The product speaks English, Hindi and Arabic. Legal text is not machine-translated and English stays authoritative.
- Default: a short layered notice per purpose, a separate unticked box for marketing, a consent record (text version, language, time in UTC), no IP unless the lawyer says it is needed.

**A3. Rights and the grievance route.**
- Question: What must we offer for access, correction, deletion, withdrawal of consent, nomination and grievance redress, and in what time? Who is the grievance officer, and what must be published?
- Facts: deletion of own account exists. There is no data export, no request form for access, and no named grievance officer anywhere in the product. A lead or visitor has no account and cannot ask in the product.
  The old privacy page sends requests to a Termly form (`app.termly.io`) and to the private company Gmail address.
- Default: a named grievance officer with email and postal address in the website footer, the privacy policy and the panel Account page; one request mailbox; answer within the period the lawyer sets; a log of requests.

**A4. Retention versus deletion.**
- Question: What may and must be kept after an account is deleted, and for how long: payment, receipts, balance ledger, quotations and acceptance records, audit log, KYC evidence, download logs?
- Facts: deletion keeps payment, balance, quotation and audit records, naming the person only by a public id that points to nothing. The organization name (which can be the person's own name) and billing details stay. The audit log keeps the event "account deleted" and the full IP address, for ever, and its triggers refuse every edit and delete. Receipt numbers must have no gaps. No retention schedule exists. See `data-inventory.md`, section 5.
- Default: keep money and tax records for the period the law and the CA require, set a retention schedule per record type, cut the full IP in the audit log to a network part after a set time (needs the lawyer's view because the log is meant to be permanent), tell the client on the deletion page exactly what stays and why.

**A5. Full IP addresses.**
- Question: Is it proportionate to keep full IP addresses in the audit log, in quotation acceptance and in the download log? For how long?
- Facts: three places keep the full address (`audit_logs.ip`, `quotations.accepted_ip`, `store_downloads.ip`). The newer activity log keeps only the network part (IPv4 /24, IPv6 /48). Server and edge logs probably keep full addresses too (Assumption).
- Default: keep the full IP only for the acceptance record (contract evidence). Shorten it elsewhere.

**A6. Children.**
- Question: Does the product need an age gate or parental consent flow?
- Facts: no age is asked at sign-up. Date of birth is optional. The identity check rejects under-18. The old privacy page says services are for 18 and over.
- Default: state in the terms that the service is for adults and businesses; reject under-18 at the identity check; no tracking or marketing of minors.

**A7. Breach duty.**
- Question: What are our duties to notify the Data Protection Board, affected people and CERT-In, and in what time? What belongs in a breach plan?
- Facts: no incident plan, register, contact tree or notice template exists. The old site served KYC files on public URLs and the old repository still holds 12 KYC files and an old database dump (`docs/specs/kyc-legacy-rules.md`). Whether that is a reportable past incident is a question for the lawyer.
- Default: write a one-page breach plan with an owner, a register and a template; secure or delete the old files and dump after the lawyer says what is required.
- Assumption: CERT-In directions of 2022 require reporting within a short window and keeping logs. The lawyer must confirm both.

**A8. SPDI Rules and "sensitive" data.**
- Question: Do the IT Act s.43A and the SPDI Rules still apply next to the DPDP Act? Which data we hold counts as sensitive (passwords, financial information, biometric information, date of birth with a government ID)?
- Facts: the old privacy page says "We do not process sensitive personal information." The platform keeps password hashes, payment records, and (when KYC is built) government-ID data and a selfie.
- Default: treat KYC data as the most protected class (encrypted at rest, Owner and Finance only, every view logged).

**A9. Cross-border transfer and localisation.**
- Question: May client and identity data be processed outside India? Is a transfer notice needed? Does any rule require storage in India?
- Facts: database and API are planned in Mumbai (not verified deployed). Files are in Cloudflare R2 with no fixed country. Cloudflare's edge is global. Mail, SMS and ID providers are unknown. The old Terms say "hosted in India, United States, Japan, Indonesia and Singapore", which is a template text. See `data-inventory.md`, section 10.
- Default: API and database in India; choose providers that state their region; list the countries in the privacy policy only after they are confirmed.

**A10. Staff access.**
- Question: What internal rules and staff agreements are needed for staff who can open client data?
- Facts: every staff open of a client is written to the activity log (Owner only reads it). Support sees less than Finance and Owner.
- Default: confidentiality terms and an access policy; only Owner and Finance see identity evidence.

### Part B. Identity verification and Aadhaar (seed: section 16 of `docs/specs/kyc-verification.md`, extended)

Facts that apply to the whole part:
- Not built. The Aadhaar number is not stored by default. The OTP is never stored.
- Stored in the recommended design: verified name, date of birth, last 4 digits, a keyed hash for duplicates, provider transaction id, signature state, a SHA-256 of the signed payload, city, state and postcode, the consent record. Photo and gender are dropped.
- The owner asked to keep the full number. The spec builds that as a switch (Option B, "vault"), OFF until the owner records the lawyer's written approval.
- The provider is not chosen. The owner named `apitxt.com`. Its claims (UIDAI KUA licence, signed JSON, data in India, masked logs) are **unverified**. Section 15 of the spec lists what the owner must verify with the provider.

**B1. Aadhaar Act and UIDAI rules.**
- Question: May a private company collect an Aadhaar number, or run Aadhaar OTP authentication through a vendor, for the purpose of identifying a client for a payment or fraud dispute? Or must we use an alternative (offline verification, Virtual ID, DigiLocker, PAN)? What does a KUA or sub-KUA relationship mean for us, and does Arknox need its own registration?
- Facts: see above. The legacy site accepted an uploaded Aadhaar, Voter ID, driving licence or passport as one file.
- Default: do not go live with Aadhaar OTP until the lawyer confirms in writing and the provider's authorisation is checked with UIDAI directly. Until then, document plus selfie by staff.
- Assumption: the Aadhaar Act restricts what private entities may do with the number and its authentication. The lawyer must state the current rule.

**B2. Number in transit.**
- Question: May Arknox's server receive the Aadhaar number, or must it go straight from the browser to the provider?
- Facts: the spec assumes the server receives it in memory only, never in a log, queue, mail or error report.
- Default: server passes it through memory only. Switch to a provider-hosted page if the lawyer says so.

**B3. What may we store.**
- Question: Which of these may we store: masked number (last 4), a keyed hash of the number (for duplicate detection), name, date of birth, photo, address, the signed provider payload?
- Facts: see above. A keyed hash uses a secret outside the database.
- Default: Option A (minimum). If the lawyer says even a keyed hash counts as storing the number, compare last 4, date of birth and normalised name instead.

**B4. Consent wording.**
- Question: What consent text does UIDAI, the provider, and the DPDP Act require? Is one checkbox enough? Must the text name the purpose, the provider, the retention and the withdrawal route?
- Facts: step 2 of the client flow shows a versioned text in the client's language and one checkbox. Record: text version, language, time in UTC, network part of the IP, person pid.
- Default: the lawyer drafts English; Hindi and Arabic follow and are read by a native reader. The Aadhaar part comes from the provider and the lawyer.

**B5. Keeping the full Aadhaar number (Option B).**
- Question: Is it lawful at all? If yes: what vault, key management, access control, logging, retention, reporting and consent text are required? What happens on a deletion request?
- Facts: Option B design: separate vault table, own key in a key service, Owner only with a fresh authenticator code each time, short display, every view logged, second consent checkbox. The setting cannot be enabled without `lawyerApproval` (name and date).
- Default: keep OFF. Recommended not to enable before B1 to B4 are answered in writing.

**B6. Retention and deletion of identity evidence.**
- Question: How long may or must we keep it for payment disputes and tax? May we keep it after the client deletes the account? What must we tell the client before they confirm deletion?
- Facts: `kycEvidenceKeepYears` and `kycDocumentKeepYears` are unset. Placeholders in the spec are 7 years (provider cases) and 3 years (manual documents). No purge runs while unset. Today's account deletion code does not know about KYC.
- Default: the lawyer sets the years. Until then nothing is purged and the deletion page names this.

**B7. Evidence in court.**
- Question: Are the stored fields plus the provider's transaction id enough to prove who the client was? What form must a signed provider record take to be admitted? Do we need the provider to re-issue a certificate for a transaction id?
- Facts: see Part E.
- Default: keep the minimum fields and a hash of the signed payload; ask the provider (contract) to retain and re-issue the transaction for a stated number of years.

**B8. Company clients.**
- Question: What proof of authority must we hold when a company is the client but only a person can be verified?
- Facts: the representative is verified as an individual, ticks "I am authorised to bind this company", a staff member reviews, the optional GST number is stored as typed.
- Default: the statement plus staff review; ask for a board resolution or authorisation letter only on doubt.

**B9. Other countries.**
- Question: For each country, are identity checks required, allowed or forbidden for this purpose, and what consent do they need (Phase 3)? Does a selfie compared by eye count as biometric data anywhere?
- Facts: every country outside India starts on document plus selfie, reviewed by a person. See list in section 3.
- Default: manual route everywhere; an Owner can switch a country to "not required".

**B10. Old KYC data.**
- Question: What must we do about the old KYC files and the old dump? Are people owed notice?
- Facts: 12 files exist in the old repository and were served on public URLs. They are not imported into the new platform. The old system had no consent text and no retention rule.
- Default: not imported. A separate decision on deleting or moving them after the lawyer answers.

**B11. Provider contract and DPA.**
- Question: What must the contract with the ID-verification provider say (authorisation, liability, data use, sub-processors, location, breach notice, retention, re-issue, exit, charges for failed calls)?
- Facts: spec section 15 lists nine things to verify.
- Default: no go-live without the signed contract and a DPA.

### Part C. Contracts, consumer rules, refunds, limitation and courts

**C1. Refund conflict.**
- Question: Which refund terms are right, and are they valid?
- Facts: the Terms say "All sales are final and no refund will be issued." The Refund and Cancellation page says cancellation within 7 days and before substantial work, partial refund by work done, refund for a service that does not meet the agreed requirements, refunds processed within 7 days. The platform can take money back (refund, dispute) only through staff decisions; there is no automatic refund timeline.
- Default: one policy that matches what staff can do, written in a way that fits software projects (staged payments, work done, delivery acceptance).

**C2. Consumer and e-commerce rules.**
- Question: Do the Consumer Protection Act 2019 and the Consumer Protection (E-Commerce) Rules 2020 apply to the store and to project sales? What must we publish (seller details, grievance officer, return and refund terms, price display)? Are "no refund" and one-sided clauses valid? Does it matter that most clients are businesses?
- Facts: Arknox sells its own services and digital products. It is not a marketplace. The store has per-product download limits (default 5 downloads within 30 days). Return and Shipping pages describe physical goods and courier delivery (Assumption: they are leftovers and not linked from the footer).
- Default: remove or replace the Return and Shipping pages; state digital delivery terms.

**C3. Foreign clients.**
- Question: Do mandatory consumer or business rules of the client's country override our terms? Which countries need a local clause?
- Facts: clients may be anywhere. Prices and payments can be in many currencies; today only INR through Razorpay is planned.
- Default: governing law India, clear scope statement; the lawyer lists countries that need changes.

**C4. Jurisdiction, limitation and disputes.**
- Question: Which court or arbitration clause is best (seat, language, rules)? How should we state limitation of liability, indemnity and the time limit to claim? What record-keeping period matches the limitation period for a money claim?
- Facts: the Terms give Indian courts exclusive jurisdiction but let Arknox sue where the client lives. Project Terms say `[Your Jurisdiction]`. The owner wants the ability to claim payment from a client who disappears.
- Default: Indian law; one clause for courts or arbitration; records kept at least for the limitation period (the lawyer states it).

**C5. Intellectual property and licence.**
- Question: Is "ownership passes on full payment" enough, and what exactly does the client receive (source, assets, third-party and open-source parts)? What stays with Arknox (portfolio right, tools, reusable code)? What if the client pays late or disputes?
- Facts: the old Project Terms say upon full payment the client owns the code, design and content; Arknox keeps the right to show the app in its portfolio unless the client forbids. The new licence record is signed (Ed25519) and checkable by a public code. It never switches the client's product off. A licence becomes active only on full payment. An early-download grant never activates it. The public page never shows the client's name unless the Owner turns that on.
- Default: licence terms written by the lawyer; a clause list for third-party parts; portfolio right with an opt-out.

**C6. Delivery, acceptance and support.**
- Question: What does "accept delivery" mean legally? What does free support cover and exclude? Can support be declined while a payment is disputed?
- Facts: "Accept delivery" records who, which version and when, and gates nothing (default). Free support is 3 months from delivery; everything else is optional and paid. There is no ticket system; a "Report a problem" message exists.
- Default: acceptance is a record, not a waiver; support policy limited to defects in the delivered scope.

**C7. Hosting suspension.**
- Question: May we stop a client's hosted site after a grace period for non-payment? What notice and terms are needed?
- Facts: the monitor locks an unpaid site after the 5th of the month by default. Reminders come from us by email and panel notice.
- Default: written hosting terms with notice, grace days and restoration.

**C8. Acceptable use.**
- Question: What are the rules for clients' use of the panel, API keys, uploads, the store and hosting, and what can we do on breach (suspend, terminate)?
- Facts: staff can suspend an organization (Owner only).

**C9. Legal form.**
- Question: Does being a proprietorship change what the contracts and policies must say (named party, signing authority, liability)?

### Part D. Tax and invoicing

**D1. GST on domestic and export of services.**
- Question: Correct treatment, wording and documents for (a) clients in India, same state (CGST and SGST), (b) other states (IGST), (c) clients abroad (export of service, zero-rated with LUT or IGST refund), (d) Indian government and tender clients (TDS).
- Facts: the system sets a sample 18% rate until the CA decides. Tax lines on documents are marked as a sample. Receipts say "not a tax invoice". Quotations show CGST and SGST for same-state clients and IGST otherwise (including abroad, until the CA answers). The SAC in the sample is 998314.
- Default: nothing is final until the CA confirms. The lawyer and CA agree on one set of rules.

**D2. Tax documents and numbering.**
- Question: Formats, wording and numbering for proforma and tax invoices, receipts, credit notes and receipt vouchers for advances. Gapless numbering per series. Does a quotation need statutory wording? E-invoicing applicability.
- Facts: receipts are gapless. Documents once issued are never edited; corrections are credit notes (design). Quotation numbers run Q-0001 and do not restart each year.

**D3. Balance (wallet) and advances.**
- Question: Does the client balance (money added first, then used against bills) raise issues with RBI payment rules, GST on advances, or foreign exchange rules? Is holding foreign deposits allowed?
- Facts: the balance is usable only for Arknox bills (`balance.md` notes the CA must confirm). Refunds come back to the gateway by staff decision.
- Default: keep the balance for Arknox bills only.

**D4. Foreign currency receipts.**
- Question: What rules apply to receiving foreign currency payments (gateway, bank, proof of realisation)? Which payment processor is allowed for international clients?
- Facts: only Razorpay for INR is planned. An international gateway is a later decision.

**D5. Record keeping for tax.**
- Question: How long must invoices, receipts and payment records be kept? This sets part of the retention schedule.

### Part E. Electronic signatures and evidence

**E1. Click-accept of a quotation.**
- Question: Is acceptance by "code mailed to the client's address, typed name and designation, an Accept box, time and IP" a valid, provable acceptance? What wording and extra records make it stronger?
- Facts (from `sales-backend.md`): the client opens a secret link, asks for a 6-digit code sent to the address the quotation was last emailed to, enters the code, types a name (2 to 100 characters) and a designation, ticks "I accept this quotation and its terms". We store the version, time, name, designation, method, full IP and the code check (code stored only as a keyed hash). A mail confirmation goes to the client and to the company. Terms are shown in the document's language; English is authoritative. Staff can also record an acceptance with a reference or proof file.
- Default: keep as is; add a clause that a click and a code count as signature (the Terms already have an "electronic communications and signatures" section, Assumption on adequacy).

**E2. Admissibility.**
- Question: What certificate or process is needed so these electronic records are accepted in an Indian court (IT Act s.65B, or its replacement under the Bharatiya Sakshya Adhiniyam 2023)? Who may sign a certificate, and what must be exportable?
- Assumption: the Bharatiya Sakshya Adhiniyam 2023 replaced the Indian Evidence Act and carries a similar certificate rule for electronic records. The lawyer must confirm the section and the form.
- Default: keep logs and tamper-proof records (append-only audit log, hashes of archives); build an export of an evidence bundle if the lawyer asks.

**E3. Signed provider response and signed licence.**
- Question: Is a provider's signed identity response, and our own Ed25519-signed licence record, good evidence? Does a qualified or digital signature (IT Act) add value?
- Facts: the provider's signature method is unknown until a sandbox test. Our licence key sits in a managed key service and cannot be exported. The public page says what verification can and cannot prove.

**E4. Delivery acceptance and download proof.**
- Question: Is the first-download record and the client's "I accept this delivery" enough to prove delivery?
- Facts: layer 1 keeps `delivery_first_download` and `delivery_accepted` for ever.

### Part F. Marketing consent

**F1. Email.**
- Question: What consent do we need to send festival greetings and news? How do we treat existing clients? What must every mail carry?
- Facts: nothing is sent today except account, billing, quotation, receipt and birthday mail. The birthday wish is sent by default to clients who gave a birthday (an opt-out switch). It is not marketing consent. The spec: opt-in only, unticked box, separate from terms, consent record, one-click unsubscribe, honest sender, company address in the footer, suppression list kept, no open tracking, aggregate click counts only.
- Default: as in the spec. Existing clients are not mailed until they opt in. The lawyer decides whether the birthday mail needs consent.

**F2. SMS (TRAI and DLT).**
- Question: What registration (sender ID, templates, consent) is needed for transactional and promotional SMS in India? What for other countries?
- Facts: SMS today is only for phone codes. No provider is chosen. Config allows India only by default.
- Default: no promotional SMS until registered and approved.

**F3. WhatsApp.**
- Question: What are the rules for messaging on WhatsApp (official Business Platform only, templates, opt-in, opt-out), and for the contact form that opens WhatsApp?
- Facts: the website contact form builds a `wa.me` link with the visitor's name, email, phone, services and message. WhatsApp marketing is a later phase.
- Default: official platform only, separate opt-in.

**F4. Phone number use.**
- Question: May the phone given for account use be used for any other purpose?
- Default: no. A separate opt-in per channel and purpose.

### Part G. Other countries (list: which do we need advice on, and when)

For each, the question is: which law applies to us when a client or visitor is there, what must the privacy notice, consent, cookie, marketing and breach text say, and do we need a local representative, a registration or a transfer mechanism?

| Place | Rule to ask about |
| :--- | :--- |
| EU and EEA | GDPR, ePrivacy (marketing and cookies), representative, transfer tools |
| United Kingdom | UK GDPR, PECR |
| United States | State privacy laws (including California CCPA and CPRA), CAN-SPAM, TCPA for SMS, state rules on biometric data |
| Canada | PIPEDA and provincial laws, CASL |
| United Arab Emirates | Federal data protection law and free-zone rules |
| Saudi Arabia | PDPL |
| Singapore | PDPA |
| Australia | Privacy Act 1988 (and New Zealand Privacy Act 2020, named in the old policy) |
| Others (Qatar, Malaysia, Brazil, Mexico, Africa) | Ask only when a client in that country appears |

Facts: the old privacy page names US states, Canada and Australia and New Zealand from a template. The platform has not been designed for a representative or a local registration.
Default: recommend the lawyer picks the first three countries by expected clients and gives a short checklist for each; all others are handled by the global minimum (opt-in, deletion, export, notice).

### Part H. Website, claims and the Android app

**H1. Disclaimers and claims.**
- Question: What disclaimers does the public site need (prices, sample tax, no guarantee of results, SEO outcomes, certificates, trade mark, "established and professional")? May we show ISO, Udyam, GST and trade mark claims, and client testimonials and logos?
- Facts: the certificate page shows ISO, Udyam and GST. The ISO certificate in the specs ran 2024-09-26 to 2027-09-25, with surveillance audits due 2025-09-25 and 2026-09-25 (Assumption: status of those audits is not shown in the repo). Testimonials and portfolio list names and photos with no recorded permission. Store prices on the website include a sample tax.
- Default: show only what the owner can prove today; record written permission for every testimonial and client name.

**H2. Android app.**
- Question: What privacy policy and Play data-safety answers are needed for the WebView app (`com.arknox.in`)?
- Facts: it wraps `arknox.in`; permissions are internet, network state, Wi-Fi state, write storage.

**H3. Cookies.**
- Question: Is a cookie policy or banner required when the website sets no cookies and the panel sets only sign-in, device and preference items?
- Facts: see `data-inventory.md`, section 3. The old privacy page describes tracking and advertising that the new site does not have.

---

## 3. Documents the lawyer must draft or review

"Draft" means we have nothing usable. "Review" means we have a text and it needs changes. The old pages are the Termly text of 1 Nov 2024 and a template of project terms.

| # | Document | Draft or review | Where it appears in the product | Facts the lawyer needs |
| :-- | :--- | :--- | :--- | :--- |
| 1 | Privacy policy | Draft (replace old text) | Website footer `/privacy` and `/<lang>/`; panel sign-up and footer; Play Store listing; mail footers | `data-inventory.md` in full; processors and regions; retention schedule; rights flows; grievance officer; ID-check and marketing sections |
| 2 | Terms of service | Review, probably redraft | Website `/terms`; panel sign-up; quotation page `/q` | Business in section 1; payment methods; currencies; jurisdiction; refund policy link; accounts, API keys, balance, store, hosting |
| 3 | Acceptable use policy | Draft | Linked from Terms; shown at API key creation, uploads and hosting | What clients may upload and do; suspension powers |
| 4 | Refund and cancellation policy | Review and fix conflict | Website `/refund-cancellation-policy`; quotation terms box; balance top-up screen; store checkout | Staged payments; work-done refund; gateway refund and dispute process; balance; digital store limits |
| 5 | Cookie and local storage notice | Draft | Website footer; panel footer | `data-inventory.md`, section 3 (cookies, local storage, Turnstile) |
| 6 | Data processing agreement (our own template) | Draft | Offered to business clients on request; used when we process a client's data (hosting, delivery) | What we process for clients; sub-processors; breach notice time; return and deletion |
| 7 | Project and service agreement and quotation terms | Draft (replace template with placeholders) | Website `/project-terms`; terms box in the quotation PDF; acceptance page `/q`; delivery tab | Scope and change control; instalment schedule; delivery acceptance; IP assignment on full payment; third-party and open-source parts; portfolio right; confidentiality; termination; liability; governing law |
| 8 | Licence terms | Draft | Delivery tab (Phase 2); certificate; public verify page `/verify/<code>` | Licence is a signed record; no phone-home; revocation and suspension; what the public page shows and does not |
| 9 | Support policy (3 months free) | Draft | Delivery tab "Free support until"; panel strip; handover mail; quotation | What support covers; what is paid; start date is delivery; support can be declined on disputed payment (recommended) |
| 10 | KYC consent text (English; Hindi and Arabic follow) | Draft | Panel identity step 2 (versioned) | Purpose; fields kept; provider named; retention; withdrawal; Aadhaar-specific wording from provider and UIDAI rules; separate checkbox for any vault storage |
| 11 | Marketing consent text | Draft | Sign-up unticked box; Account > Mail preferences; mail footers | Channels; topics; withdrawal; no IP stored; consent history kept |
| 12 | Grievance officer details and complaint process | Draft | Website footer; privacy policy; terms; panel Account | Name, role, postal address, email, phone, response time |
| 13 | Security and breach policy (internal) with public summary | Draft | Internal; public security page; notice templates | `data-inventory.md`, section 9; hosting, access, encryption, keys |
| 14 | Data retention schedule | Draft | Internal; summary in privacy policy; settings in admin (KYC years, activity log) | `data-inventory.md`, section 5; tax and limitation periods |
| 15 | DPA with the ID-verification provider | Review (the provider's own paper) | Contract file; named in KYC consent | Spec section 15 checklist; UIDAI authorisation evidence |
| 16 | DPAs with other processors (SMTP, SMS, Cloudflare, Google, Neon, Razorpay) | Review | Contract file | `data-inventory.md`, section 4 |
| 17 | Website disclaimer | Draft | Website footer and certificate, portfolio, testimonial and store pages | Claims in section 2, H1 |
| 18 | Hosting terms (suspension, grace, restoration) | Draft | Hosting screens and bills | Monthly bill; grace to the 5th; automatic lock |
| 19 | Digital store terms (licence of files, download limits) | Draft | Store product page and checkout | 5 downloads in 30 days by default; file types; no resale |
| 20 | Return and Shipping policies | Delete or replace | Website `/return`, `/shipping` | They describe physical goods; not linked from the footer (Assumption) |
| 21 | Quotation acceptance wording and delivery acceptance wording | Review | `/q` acceptance box (`I accept this quotation and its terms`); delivery tab | Part E |
| 22 | NDA and staff confidentiality terms | Review | Sales flow ("NDA when asked"); staff onboarding | Staff see client data |
| 23 | Google Play privacy policy and data-safety answers | Draft | Play listing | Part H2 |
| 24 | Sub-processor list (public) | Draft | Privacy policy annex | `data-inventory.md`, section 4 |

---

## 4. What the owner must bring

1. Company registration details: legal form, legal name, registration or proprietorship proof, date, registered address, PAN, and who can sign.
2. GST certificate and the CA's written answers on rates, export, LUT, advances and invoice formats.
3. Udyam, ISO 9001 certificate with the latest surveillance audit result, and the trade mark filing proof.
4. The name, role and contact of the grievance officer (Arknox must nominate one).
5. Registered address and the address to print on documents. The old pages show a Tripura address and the private company Gmail address; the footer shows `support@arknox.in`; the old Shipping page shows `support@arknox.com`. Choose one set.
6. Bank terms: account used for transfers, any rules from the bank or Razorpay (merchant agreement, settlement, chargeback terms).
7. Existing contracts: client agreements already signed, NDAs, tender and GeM terms, vendor contracts (hosting, mail, domain).
8. The old site's policy pages (Privacy, Terms, Refund and Cancellation, Project Terms, Return, Shipping) and who generated them. They are in `arknox-legacy-code/code/application/views` and `apps/web/src/content/legal`.
9. The ID provider's contract, DPA, privacy policy, sandbox sample response (test number only) and proof of its UIDAI authorisation.
10. The list of providers chosen for mail and SMS, and the Cloud and Neon regions actually in use.
11. Any previous complaint, dispute, refund request or chargeback.
12. The business reasons for the Aadhaar request (scam cases, amounts at risk, what the owner wants to do with the number).
13. Written permission already held from testimonial authors and clients named in the portfolio.
14. Staff list and what each can see, and any employment or contractor agreements.

---

## 5. What the existing public pages say now, and what the platform cannot honour yet

The website carries these pages under `apps/web/src/content/legal`. They are copies of the legacy site's pages
(`arknox-legacy-code/code/application/views`). The text is the same. The Privacy and Terms pages were generated
with Termly and are marked "Last updated November 01, 2024". The footer links to Privacy, Terms, Project Terms and
Refund & Cancellation.

### 5.1 Privacy policy

| Claim (quoted) | Problem |
| :--- | :--- |
| "We do not process sensitive personal information." | KYC (spec) would hold date of birth, a government ID record and a selfie. Payment records and password hashes already exist. |
| "Do we collect any information from third parties? ... public databases, marketing partners, social media platforms ... for purposes of targeted advertising and event promotion." | The platform does no targeted advertising and uses no data brokers. The text over-claims. |
| "register ... using your third-party social media account details (like your Facebook or X logins)" | Only Google, GitHub, Claude and ChatGPT sign-in exist (not Facebook or X). |
| "We also permit third parties and service providers to use online tracking technologies on our Services for analytics and advertising" | The website sets no cookies and loads no third-party scripts (as found in the code). |
| "All payment data is handled and stored by PhonePay and Razorpay." Also "debit/credit card numbers" in the list we collect. | No PhonePe integration exists. We do not receive card numbers; Razorpay does. The payment sentence and the data list contradict each other. |
| "No purpose in this notice will require us keeping your personal information for longer than the period of time in which users have an account with us." | Payment, ledger, quotation, acceptance and audit records stay after deletion. KYC evidence is planned to stay. |
| US section: every category of personal information collected, including Identifiers (name, address, IP address, email), Biometric and Sensitive, is marked "NO". "We have not disclosed, sold, or shared any personal information to third parties for a business or commercial purpose in the preceding twelve (12) months." | The platform collects identifiers. Processors receive data. The table contradicts the first section of the same page. |
| "We do not knowingly collect, solicit data from, or market to children under 18 years of age." | Consistent with KYC's under-18 rejection. No age gate exists. |
| "To request to review, update, or delete your personal information, please fill out and submit a data subject access request." (link to `app.termly.io`) | The platform has no such flow. The form is a third party's. |
| Contact the private company Gmail address and a postal address in Tripura. | No named grievance officer; no mention of the DPDP Act, the Data Protection Board of India, the Aadhaar Act or KYC. |
| "We do not currently respond to DNT browser signals." | No tracking to respond to. |
| Services "hosted in India, United States, Japan, Indonesia and Singapore" (in the Terms, section 16). | Plan is Mumbai. Real regions are unverified. |

### 5.2 Terms and Conditions

| Claim (quoted) | Problem |
| :--- | :--- |
| "a company registered in India" | Assumption: the seller is a proprietorship. |
| "All sales are final and no refund will be issued." (section 8) | Conflicts with the Refund and Cancellation page. Validity is a question for the lawyer. |
| "We accept the following forms of payment: Visa, Mastercard, Discover, PayPal, UPI." "All payments shall be in Indian Rupee." | Platform supports Razorpay (test mode only) and bank transfer. No PayPal, no Discover. Currencies are meant to be many. |
| "courts of India shall have exclusive jurisdiction", and Arknox may also sue where the client lives. | One-sided; lawyer to review. |
| Section 26 says we do "regular routine backups" and the user waives claims for data loss. | No backup process is defined in the platform. |
| Section 28 (SMS): reply "STOP". | No SMS provider; no stop handling. |
| Section 6 mentions shipping fees and "Sales tax". | Digital delivery only. |
| Section 27: electronic communications and signatures. | Useful for E1. Wording to be reviewed. |

### 5.3 Refund and Cancellation Policy

| Claim (quoted) | Problem |
| :--- | :--- |
| "Cancellations ... only be considered if the request is made within 7 days of purchasing the service and before substantial work on the project has commenced." | Platform has no cancellation step. Staff handle it by hand. |
| "Approved refunds will be processed within 7 days of confirmation." | Refunds depend on the gateway and staff decisions. No timer or automation. |
| "contact our customer service" | No support desk or ticket system exists. |
| "If the service does not match the project expectations ... contact ... within 7 days of delivery." | Delivery acceptance is built to record this (spec), not to enforce a time limit. |

### 5.4 Project Terms

A template with unfilled placeholders: `[Amount]%`, `[number] rounds of revisions`, `[X] years`, `[Your Jurisdiction]`, and a signature line.
Ownership clause: "Upon full payment, the Client will own the intellectual property rights". The platform's licence activates on full payment, which matches. The client indemnity and the one-sided limit of liability need review.

### 5.5 Return Policy and Shipping Policy

They describe physical goods ("original packaging", "courier companies or Speed Post", "COVID-19"). The platform sells digital goods only.
The Shipping page gives `support@arknox.com` and a phone number. No such shipping service exists.

### 5.6 What the platform cannot yet honour

1. A request flow for access, export and correction, and a named grievance officer.
2. Deletion of everything: payment, ledger, audit and quotation records stay; the audit log is permanent.
3. A refund timeline, or any automatic refund.
4. Backups described in the Terms.
5. A stated retention period for any data.
6. Marketing consent records and unsubscribe (spec only).
7. KYC consent and Aadhaar rules (spec only). No page says KYC exists.
8. Payment methods listed in the Terms.
9. Stop handling for SMS.

---

## 6. Honest limits

- No policy removes every chance of a dispute. A policy only sets out what each side agreed to and what we do.
- The three things that matter most when a dispute comes: **evidence**, **clear consent**, and **following our own policy**.
  - Evidence: a record of who agreed to what, when, to which version (acceptance record, consent record, receipts, delivery proof).
  - Clear consent: a short, plain notice at the moment of collection, in the person's language, with a record of the wording shown.
  - Following our own policy: do what the page says. Pages that over-promise (no sensitive data, no tracking, refunds within 7 days, backups) are a risk on their own.
- An identity check shows who a person said they were at one moment. It does not stop a scam.
- A signed licence and a click-accept record help in court only if the lawyer confirms how they are to be produced.
- Nothing in this brief or in the product has been reviewed by a lawyer.
- Dates and law names above are named only to direct the lawyer. They may be out of date or incomplete.

---

## 7. The ten most important items

1. Name the grievance officer and the contact route (A3, document 12).
2. Confirm in writing whether Aadhaar OTP through a provider is lawful for Arknox, and the provider's UIDAI authorisation (B1, B11).
3. Decide, in writing, whether the full Aadhaar number may ever be stored (B5). Default stays OFF.
4. Approve the consent text for sign-up, identity check and marketing (A2, B4, F1).
5. Replace the old Privacy and Terms pages; they say things the platform does not do (section 5).
6. Settle one refund and cancellation policy and remove the "all sales are final" line (C1).
7. Set the retention schedule, including what stays after account deletion and the permanent audit log with full IPs (A4, A5, B6).
8. Write the project agreement, licence terms and the 3-month free support policy (C5, C6, documents 7 to 9).
9. Get the CA and lawyer to agree GST, export, advances, the client balance and tax invoice wording (Part D).
10. Choose providers (mail, SMS, ID check) and sign processor agreements; confirm regions and a breach plan (A1, A7, A9).

## Owner decision on refunds (24 Dec 2026)

The owner has decided: **no refunds.** Once a client has connected and paid, the money is not returned. The client may use it for another project or service instead (the platform already keeps a client balance). The earlier idea of giving refunds later is dropped for now.

Facts for the lawyer:
- The website currently has two contradicting pages: Terms section 8 says "All sales are final and no refund will be issued", while the Refund and Cancellation Policy page allows cancellation within 7 days before substantial work, partial refunds for work not done, and refunds when the service does not meet the agreed quality. These pages must be replaced by one policy that matches the owner's decision.
- Payments are taken in stages (instalments), through a payment gateway and by bank transfer.
- A payment-gateway refund or a card dispute that comes from the payment provider is a separate case and does not change the client balance automatically.

Questions for the lawyer (Assumption: the rule is allowed; to be confirmed):
1. Is a strict no-refund rule enforceable for India and for each other country we sell to, including consumer-protection and e-commerce rules, and what wording makes it clear and fair?
2. What must stay refundable by law regardless of our policy (for example a service never started, duplicate or wrongly taken payments, fraud, statutory cooling-off periods in some countries)?
3. How should we word "credit toward another project or service": expiry or no expiry, transfer to another person or company, what happens on account closure, tax treatment (GST on advances and on credit notes) with the CA?
4. Does the payment gateway or the card networks' rules require a refund policy statement, and how do chargebacks interact with a no-refund clause?
5. What consent and acceptance record do we need so the client has clearly accepted the rule before paying (quotation acceptance, terms version, checkbox, evidence)?
