# Client identity verification (KYC)

## Owner summary (read this first)

1. A client proves who they are once, as a person. The proof is reused for every later
   project, company and re-order. They are not asked again and again.
2. It is asked only when a project needs it: after the quotation is accepted, before the first
   payment or before work starts. Not at sign up. It takes about 2 minutes on a phone.
3. India: the client enters the Aadhaar number, gets an OTP from UIDAI, and a paid provider
   sends back the verified name, date of birth and more. Arknox pays the provider per check.
4. Other countries: each country has a method in a settings table (a national or provider
   method where one is good, otherwise ID document plus selfie checked by our staff).
5. If the provider fails, or the client has no mobile linked, the client uploads an ID and a
   selfie instead. A person at Arknox checks it, within about 1 business day.
6. What we keep: name, date of birth, masked number (last 4), the provider's reference and
   signed answer, when it happened and the consent the client gave. Staff see the proof, and
   every look is logged. Support sees only the status.
7. Your request to keep the full Aadhaar number is not dropped and not built silently. Section
   8A designs it as a switch that stays OFF until a lawyer approves in writing. The default
   keeps the signed provider answer, which already proves most of what a court would ask.
8. A check is run again only for a reason: long validity ended, a much bigger project, a changed
   legal name, a company project, a provider warning, or staff ask.
9. Cost is controlled: prepaid credit, a low-credit alert, a daily cap, limits on OTP requests,
   and Arknox pays when the provider fails. The client is never charged.
10. The old KYC files are not copied into the new platform. Every client starts fresh.
11. The provider's claims are unverified, and several points are legal questions. Section 15
    is your checklist for the provider; section 16 is the list for the lawyer.
12. You decide the open questions in section 20. Each has a recommended default.

Flow spec, 24 Dec 2026. Written by the design agent from the owner's direction of the same
day. Status: draft. No code, no wireframe yet. Items marked **Suggestion** wait for the owner
to accept or refuse. Items marked **Assumption** are the designer's guess and must be checked
or confirmed before build. Anything the owner did not decide has a default in section 18 and
is not final.

Inputs read: `docs/product.md`, the root `CLAUDE.md`, `kyc-legacy-rules.md` (legacy findings;
"L1.3" means its section 1.3, "U5" its unknown 5), `activity-log.md` (layers 1 to 3),
`project-delivery.md` (tone and structure), `apps/api/src/files.rs` (private files),
`apps/api/src/phone_verification.rs` (OTP limits, daily cap, once-a-day staff notice).
The vendor page named by the owner (apitxt.com/aadhaar-api) was not opened for this spec.
Everything said about the provider comes from the owner's description and is **unverified**
(section 15).

This is not legal advice. Every legal point is a question for a lawyer or CA (section 16).

## 1. Why, and what the old system never had

The old KYC was one uploaded file plus four profile fields (L1). It verified nothing, had no
reviewer, no status, no expiry and no consent. It was asked on one long form (L3.1), and a
client could not fix a wrong upload. A "Verified" label appeared at upload time, which was
untrue (L4 #7). Files sat on public URLs (L4 #1).

The owner's purpose now, in their words paraphrased: the old process was far too long for
clients starting projects, but KYC is still needed so that in a later scam or dispute Arknox
can show who the client was, claim the payment, and use it in court.

So the new flow has two jobs that pull against each other:

1. Be short for the client: about two minutes, on a phone, no document photos in the normal
   case.
2. Leave strong evidence for Arknox: who, when, by which provider, with what consent, and a
   record that can be shown later without keeping data we should not keep.

The design answer: one provider call per check (Aadhaar OTP through a paid ID-verification
API), saved step by step, tied to the project, with a manual-document fallback that goes to
staff review.

## 2. Who uses it

| Person | Job they come to do | What they can do |
| :--- | :--- | :--- |
| Client Owner or Admin of an organization | Get the project started without friction; prove they are who they say | Start, finish, resume and retry their own check; see their status; see the name and date of birth that were verified |
| Client member | Nothing here. Members never see projects or money | Nothing; routes answer `not_found` |
| Company client's representative | Be the named person who signs for the company | Same as an individual, plus say they are authorised for the company |
| Staff, Finance and Owner | Decide the cases that need a person; read the evidence in a dispute | Open evidence (every view logged), accept, reject, ask for another document |
| Staff, Support | Answer "why is my project waiting?" | See the status and the next step only. Never a name, date of birth, file or score |
| Owner | Keep cost, provider and retention under control | Settings, provider choice, credit, waivers, deleting evidence, with a fresh authenticator code where marked |
| The server | Call the provider, count cost, expire, remind, purge | Jobs in section 12 |

### Roles and permissions

Added to the one permission table shared by the API and `permissions.ts`. A role without the
permission gets `not_found`.

| Permission | Allows | Owner | Finance | Support |
| :--- | :--- | :--- | :--- | :--- |
| `view_kyc_status` | See the status chip and next step for a client or project | yes | yes | yes |
| `view_kyc_evidence` | Open verified fields and documents (each open is logged) | yes | yes | no |
| `decide_kyc` | Accept, reject, ask for more on a case in review | yes | yes | no |
| `view_kyc_credit` | See the provider credit balance and usage | yes | yes | no |
| Owner only, inside routes | Settings, provider switch, top-up record, waive for a project, delete evidence, download a manual document | yes | no | no |

Client rules, checked on every request: signed in, Owner or Admin of the organization, the case
belongs to that organization and to this person. A person can only verify themselves, never
another user. A pid in a URL is never trusted.

## 3. When KYC is required

The owner decided: India only at first, not at sign up, required once a project is created,
as short guided steps, and project work starts after it (`projects-billing.md:75-78`).
Unknown U1 asked whether the block covers payment too.

**Suggestion S1, the rule.** One gate, checked on the server, at whichever comes first:

1. the project is activated (work may start), or
2. the first payment on that project is taken.

Before that, everything else stays open: the client can accept the quotation, the project
exists as "awaiting identity", they can read it, and they can see the guided steps. Reason:
the evidence must exist before money moves and before work is done (that is the point of the
owner's direction), yet a client who has just said yes should not hit a wall at the quotation.
The shortest path is: quotation accepted, project created, "Verify your identity (2 minutes)",
then "Pay" on the same page.

Compared with the alternatives:

| Option | Effect | Verdict |
| :--- | :--- | :--- |
| At sign up | Old complaint; clients who only browse pay the provider for nothing | No (owner decided) |
| At project creation, hard block | Client cannot even see the project; staff-created projects stall | No |
| Before first payment or activation (S1) | Evidence exists before money and work; one gate | Recommended |
| Only above an amount threshold | Small projects skip KYC; cheaper | Setting, off by default: `kycThresholdMinor` per currency, default 0 (always) |
| Before delivery only | Too late for a payment dispute | No |

Who is in scope (updated 24 Dec 2026, owner): KYC is designed for many countries from day one.
Every country has a row in the country-to-method table (section 6). A country with a row is
in scope. **Assumption:** the person's country is decided from the organization's billing
country, with the country of the ID as the final word once checked. Alternatives are the phone
country or the profile country; each fails for someone (an Indian living abroad, a foreigner in
India). Q2. A country with no row falls back to manual document plus selfie, so no client is
ever left without a way; the Owner can set a country to `not_required` in the table. The earlier
decision "India only at first" now means: India is the first country with a provider method,
and other countries start on the manual route until a better method is added.

Not gated: sign in, dashboard, store purchases, receipts, downloads of already paid items. The
old code gated only project creation by staff (L1.4); this gate lives on the server action
itself, not only in a greyed-out button.

**Suggestion S2, waiver.** The Owner (not Finance) can waive KYC for one project with a reason
code and a fresh authenticator code. It is logged in layer 1 and shown in the client's
Identity section as "waived". The old system had no way out, so staff edited data to get past
it. A recorded waiver is safer than a workaround.

**Suggestion S3, who vouched at signing.** When the project is activated, the server stores
the identity case's pid on the project. Then the dispute question "who agreed to this project"
has one answer: the project, the accepted quotation, the payment, and the case.

## 3A. One verified person, reused (owner, 24 Dec 2026)

A registered person is never asked again and again. The verification belongs to the person
(the user account), not to a project. One `verified` case is reused for every later project,
organization and re-order.

**Still valid.** A verification is valid for `kycValidityMonths`, default 60 (a long period;
Owner sets 12 to 120). Inside that period a person sees "Already verified" at the gate, the
steps are skipped, and the project links the existing case (S3). Nothing is called at the
provider, so no cost.

**Re-check only when a risk rule fires.** Each rule is a setting the Owner can turn off. When
one fires, the client is asked once, at the step where it matters, and the old case stays on
record.

| Rule | Fires when | Default |
| :--- | :--- | :--- |
| Validity ended | `kycValidityMonths` passed | on |
| Much larger project | Project value is more than `kycRecheckMultiple` times the largest value the person was verified for, or above `kycThresholdMinor` for the first time | 5 times; threshold off |
| Legal name changed | The account name no longer matches the verified name (see below) | on |
| Company project | The project is for a company and no verified person is linked as authorised for it | on |
| Provider flag | The provider later says the record is wrong or revoked | on |
| Staff request | Owner or Finance asks, with a reason code | always possible |

"Run again before project setup steps where the spec says so": the gate in section 3 re-reads
the rules at project activation and at first payment, not at quotation acceptance. A re-check
uses the cheapest method (a new provider call, not the full document route).

**Several organizations.** One person verified once serves every organization they own or
administer. Each project records which case vouched at activation (S3). A company project still
needs the person to say they are authorised for that company (section 13); the statement is
per organization, the identity is not.

**A second account by the same person.** Detected by the keyed reference (S8) or the provider's
own reference, never the full number. It goes to staff review as `duplicate_identity`. Staff
can link the accounts, or ask the person to use the first one. The client is never told whose
account it is.

**Name differs slightly from the account name.** A verified person whose legal name differs
slightly (spelling, order, initial, nickname) still counts as verified. The match is `review`
only the first time; staff accept it once and the pair (verified name, account name) is
recorded as accepted, so the person is not asked again. The panel offers S10, "use the name
on my ID". A real change of the account name to a different name fires the rule above.

**Small cases.**

| Case | Result |
| :--- | :--- |
| Phone changed | No re-check; the phone is not part of KYC |
| Email changed | No re-check; the email is re-confirmed as it is today |
| Name spelling corrected to match the verified name | Fine; no re-check |
| Validity about to end | Mail and bell 30 days before, once more at 7 days; the client can re-verify early, and a project in progress is never stopped |
| Account deleted, person returns | A new account has no link to the old case unless the evidence is still held under retention and the keyed reference matches. Then staff review once, then "Already verified" can apply. If the evidence was purged, a fresh check |

## 4. Where it sits in the navigation

No new item in the main rail on either side (**Suggestion S4**: fewer places to keep in sync;
identity is a step of a project, not a destination).

### Panel (client)

- **Project page**: when the gate applies, a top banner "Verify your identity to start this
  project" with a button that opens the guided steps. After success the same place shows
  "Identity verified" and the **Pay** button. This is the main entry.
- **Home attention strip**: new item `kyc_needed` (target: the project), and `kyc_review`
  ("we are checking, nothing for you to do") and `kyc_rejected` (action needed).
- **Pay button** on an instalment of a gated project opens the guided steps first and returns
  to payment on success (shortest path, no mail round trip).
- **Account > Identity** (new section, read only): status, when verified, which method, the
  verified name, when the clearance ends, a "Verify again" button, a way to contact support.

### Admin (staff)

- **Client page** gets an **Identity** section (name, status chip, method, provider, when,
  evidence behind a "Show" button).
- **Clients list**: an Identity column and the filter "Needs review". No separate queue item
  (**Suggestion S5**): staff already live in Clients; a filter plus the Home attention count
  answers "what is waiting for me" in one click.
- **Projects list**: an "Awaiting identity" chip so staff see why a project is not starting.
- **Home needs-attention** for staff: `kyc_review` (count), `kyc_credit_low`, `kyc_provider_down`.
- **Settings > Identity verification** (Owner): provider, countries, caps, credit alert,
  retention, consent text versions. Finance gets the credit card read only.
- **Operations**: provider health and the identity jobs, like other jobs.
- **Audit**: new layer 1 actions (section 14).

## 5. What changes from the old flow

| Old | Now | Reason |
| :--- | :--- | :--- |
| One long form with six required fields, phone, photo and ID file (L1.2) | Guided steps, one task each, saved one by one; ID by provider call, no upload in the normal case | The owner's complaint: too lengthy |
| Asked by a modal on every page from day one (L3.2) | Asked only when a project needs it, on that project | Right moment, right place |
| "Complete" = phone, gender, dob, file; two other definitions elsewhere (L2.2, L4 #11) | One server function, `clearance(organization)`, used by every screen and every gate | One truth |
| Upload equals "Verified" (L4 #7) | A status that is set only by a provider result or a staff decision | Honesty and evidence |
| Phone must be OTP verified before KYC counts (L2.5) | Dropped from the KYC gate | The Aadhaar OTP already proves a live phone, and SMS may be off (`phone_verification::available`). Phone verification stays an account feature. **Suggestion, Q9** |
| Gender, citizenship, free-text address asked from the client (L1.1) | Taken from the provider result; never typed by the client | Shorter, and a fact that cannot be mistyped |
| Profile locked wholesale after upload; only admin unlocks, by accident too (L1.2.7, L4 #10) | Only the fields the check vouched for (legal name, date of birth) are frozen; changes need a new check or staff | Keep the idea (L2.3), lose the blunt lock |
| Client cannot delete or replace a file (L1.2.8) | Client can start again while not verified; a verified case cannot be deleted by the client; staff delete with a reason | L2.4 kept |
| No reviewer, no log of who looked (L1.3, L4 #5) | Review queue, decisions and every evidence view logged | Court-ready trail |
| Public file URLs, guessable names (L4 #1, #2) | `files.rs` rules: content sniffed, random key, only through an access-checked route | Already built |
| Row ids in URLs (L4 #3) | Pids only | Root rule |
| Admin mail with full personal data to every admin (L4 #13) | Staff notice with no personal data and a pid link | L2.6 |
| OTP and phone written to logs (L4 #9) | No Aadhaar number or OTP in any log, queue payload, error report or database | Section 14 |
| No expiry, no consent, no retention (L4 #15) | Consent record, clearance expiry, a retention setting | Sections 7 and 10 |
| The 12 old KYC files and old rows | Not imported (section 11) | Owner |

Dropped: the "KYC counted twice" settings card, the browser-side face check as part of KYC
(L1.6, L4 #12), and the legacy profile completion percentage ring. Moved: gender, date of birth
and address collection from the profile form into the provider result.

## 6. Provider model

**Suggestion S6.** The platform talks to a provider interface, never to one vendor. The first
provider is an India Aadhaar OTP service. The same interface later serves other countries and
methods.

A provider entry in settings holds: `key` (a short code such as `in_aadhaar_otp_1`), `country`,
`method` (`aadhaar_otp`, later `pan`, `gst`, `digilocker`, `document`), `enabled`, `priority`
(first usable one wins), `pricePerCheckMinor` and `currency` (from the contract, **unverified**),
and the name of the secret that holds its credentials. Credentials live in environment secrets,
never in the repository and never in the database in plain text (same pattern as the SMS
settings).

What the interface must offer, in words:

| Operation | Meaning | Result the platform understands |
| :--- | :--- | :--- |
| `start(subject input)` | Ask the provider to send the OTP | a provider transaction reference, a cost flag (charged, not charged, unknown), or a coded failure |
| `confirm(transaction reference, OTP)` | Check the OTP and get the verified person | verified name, date of birth, gender, address, photo, masked last four, the signed payload, signature state, a cost flag, or a coded failure |
| `health()` | Is the provider reachable | up, degraded, down |
| `balance()` | Remaining credit, if the provider offers it | a number of checks or money, or "not supported" |

Normalised failure codes (provider words never reach the client): `provider_down`,
`provider_timeout`, `credit_exhausted`, `invalid_number`, `no_mobile_linked`, `wrong_otp`,
`otp_expired`, `otp_limit_reached`, `already_in_progress`, `rejected_by_provider`. A new
provider only maps its own errors to these.

Resolution for a given person: their country's row in the table below, then the enabled
providers in that row ordered by priority, then the manual-document method last. If the
country has no row, the `*` row applies, which is manual-document.

### Country-to-method table (settings)

One row per country (two-letter code, plus `*` as the default row): ordered list of methods,
each pointing to a provider entry, and a `required` flag. The table is data, not code; adding a
country is a settings change plus, where a new vendor is used, one new provider mapping.

| Country or region | First method | Fallback |
| :--- | :--- | :--- |
| IN | `aadhaar_otp` through a provider (first build) | `document_selfie` |
| `*` and every other country at launch | `document_selfie` (ID plus selfie, staff review) | none |

**Candidate methods per region.** Every line is an **Assumption to verify** (availability,
legality, price, whether a provider covers it, whether a private company may use it). None is
built in Phase 1.

| Region | Candidate method | To verify |
| :--- | :--- | :--- |
| India | PAN check, DigiLocker document pull, GST and company lookup | Whether the provider family offers them; DigiLocker access terms |
| EU, UK | Document plus selfie with liveness through an identity-verification vendor; national eID or bank-based ID where a vendor offers it | Vendor coverage, price, GDPR role as controller or processor |
| USA, Canada | Document plus selfie with liveness through a vendor; database check where a vendor offers it | State rules on biometric data (a selfie match may need its own consent) |
| Gulf (UAE, Saudi Arabia, Qatar and others) | National ID or residency card plus selfie; national digital ID where a vendor can reach it | Whether a vendor can use the national scheme; Arabic names and transliteration |
| Singapore, Malaysia and nearby | National digital ID or bank-linked ID where a vendor offers it, else document plus selfie | Vendor coverage |
| Brazil, Mexico and other Latin America | National tax or citizen ID lookup through a vendor, else document plus selfie | Vendor coverage, local rules |
| Africa | Document plus selfie; national ID lookup where a vendor offers it | Vendor coverage, ID quality |

**Manual-document method** (`document_selfie`, the fallback for failures and for countries with
no provider): the client uploads one government ID (front, and back where it has one) and one
selfie. The owner's direction makes the selfie required: the staff reviewer compares the face
to the ID photo by eye (no automatic face matching in Phase 1; **Assumption**, and a face match
may be biometric data needing its own consent and legal check). A liveness vendor is a later
method behind the same interface.
Files use `files.rs` with a new purpose `KycDocument`: PDF, PNG or JPEG by content, 10 MB,
random key, served only through a checked route as an attachment. **Assumption:** `files.rs`
does not itself encrypt at rest; KYC files need either bucket encryption verified by
`devops-engineer` or an application-level seal. A manual case always goes to staff review.

## 7. The client flow, step by step

Mobile first (360 px wide), one task per screen, a visible "step 2 of 4", a Back button, all
text through Paraglide in English, Hindi and Arabic (right to left works with logical
properties). Dates through `Intl`. The API sends codes; the panel turns them into text.

Entry: the project banner, the strip item, or the Pay button (section 4).

| Step | Screen | What happens |
| :--- | :--- | :--- |
| 0 | **Why and how long** | Plain words: why Arknox asks, about 2 minutes, what is needed (the mobile number linked to your Aadhaar), what Arknox keeps and what it never keeps. A method choice appears only if both are possible: "Aadhaar OTP (fastest)" or "Upload an ID (a person checks it, up to 1 business day)" |
| 1 | **Your details** | Individual or company? (pre-filled from the organization). For a company: "I am authorised to act for <company name>" checkbox; optional GST number field (stored as typed in Phase 1, looked up in Phase 2). Nothing else is asked |
| 2 | **Consent** | The consent text (versioned, shown in the client's language, English authoritative) and one checkbox. Without it, no provider call is possible. Stored per section 8 |
| 3 | **Aadhaar number** | 12 digits, numeric keypad, checked on the device and on the server by length and check digit. Never put in a URL, never remembered by the browser, shown as typed with a "hide" toggle. Button: "Send OTP" |
| 4 | **OTP** | 6 digits. "Sent to the mobile linked to your Aadhaar" (the number itself is not shown, we do not have it). Resend after a wait. Attempts left shown as a count |
| 5 | **Result** | Verified: name and date of birth shown back for the client to see. Name differs: see section 9. Needs a person: "We are checking, expect an answer within 1 business day". Failed: the cause and the next best action |
| 6 | **Done** | "Identity verified." Button: "Continue to payment" or "Back to project". A mail confirms |

**Resume later.** Every step is saved as it passes. The case keeps its step, the consent and
its status. It does not keep the Aadhaar number or an OTP, so coming back to step 3 means
typing the number again; this is deliberate. An open case that is untouched for 7 days goes
back to `not_started` (the consent stays on record). Closing the browser at the OTP step
loses nothing but the OTP; the client asks for a new one, which costs a check (section 10).
One open case at a time for each person and organization; a second tab shows the same case.

**Language.** The consent shown and its language are recorded. Switching language mid-flow is
allowed; the consent step is shown again in the new language only if the text version is not
available in it.

**Suggestion S7, fewer steps.** Steps 1 and 2 can sit on one screen for an individual with no
GST: heading, one consent checkbox, "Continue". Wireframe to show both.

### Step 5 in detail: the failure paths for the client

| Situation | The client sees (code) | Next action offered |
| :--- | :--- | :--- |
| Number has the wrong length or check digit | `invalid_number` | Retype; no provider call, no cost |
| UIDAI or the provider is down, or times out | `provider_down` | "Try again in a few minutes" and, after 2 failures, "Upload an ID instead" |
| No mobile linked to this Aadhaar | `no_mobile_linked` | Upload an ID instead (the client cannot fix this on our side; they may link a mobile at an Aadhaar centre) |
| Wrong OTP | `wrong_otp`, attempts left | Retype; after 3 wrong, a new OTP must be requested |
| OTP expired | `otp_expired` | Ask a new OTP |
| Too many OTP requests | `otp_limit_reached` | Wait, or upload an ID instead |
| Provider credit exhausted | shown to the client as `provider_down` | Upload an ID instead. The client is never told about our credit |
| Name does not match | `name_mismatch` | Section 9 |
| Same identity is verified on another account | shown as "We need to check this" (`needs_review`) | A person will contact them; the client is never told whose account |
| Under 18 on the date of birth | `rejected`, reason `under_age` | Contact support |
| Closed browser, lost connection mid-call | the case is `in_progress` on return | Resume; if a call was in flight, the case shows `provider_failed` with charge unknown (section 10) |

## 8. What is stored

The owner's rules: an Aadhaar number is never stored in full. The OTP is never stored. The
rest follows the principle: keep the least that still proves who, when and how.

### Always stored (the case)

| Item | Detail |
| :--- | :--- |
| Case pid, organization, person (user), subject kind (individual or company representative) | Public id only leaves the server |
| Country, method, provider key | From settings at the time of the check, so a later provider change does not rewrite history |
| Status, reason code, step, times in UTC | Section 13 |
| Verified legal name | As returned by the provider |
| Date of birth | Stored as a real date (the old code used text, L4 #17) |
| Gender | As returned, if the provider returns it. **Assumption:** kept only if Arknox has a use for it; the recommended minimum drops it (see below) |
| Masked identifier | Last 4 digits only, e.g. "XXXX XXXX 1234" |
| Reference | A keyed hash of the identifier for duplicate detection, see below |
| Provider transaction id | The provider's reference for this check |
| Signature state | Whether the signed payload was checked: `valid`, `invalid`, `not_checked`. **Unknown:** how the provider signs and how we would check it |
| Name match result and score band | `matched`, `review`, `mismatch`, and the staff decision with who and when |
| Consent record | Text version id, language shown, acceptance time UTC, the network part of the IP (IPv4 /24 or IPv6 /48, as in the activity log), the person's pid. Never the full IP |
| Cost | Per attempt: charged, not charged or unknown, with the amount in integer minor units and currency |

### Never stored

The full Aadhaar number by default (not in the database, not in a queue job, not in a log, not
in an error report, not in a mail; the only exception is the owner's request in section 8A,
Option B, which is OFF until a lawyer approves); the OTP; any biometric; the browser's text from the form. The number
passes through memory only, from the request to the provider call, and the route's request
body must be excluded from request logging and error reporting (old bug: the old code logged
OTPs, L4 #9). **Question for a lawyer, section 16:** whether Arknox's server may receive the
number at all, or whether the number must go from the client's browser straight to the provider
(a provider-hosted page or widget). The second design is possible with the interface but gives
the provider the first view of the result; this spec assumes the first.

### The reference (duplicate detection)

A plain hash of a 12-digit number can be reversed by trying every number, so it must not be a
plain hash. **Suggestion S8:** a keyed hash (HMAC) with a secret that lives in the secret
store, not in the database. It is used only to answer "has this identity been verified on
another account". **Legal question:** whether even a keyed hash of an Aadhaar number counts as
storing it. If the lawyer says no, the fallback is to compare masked last four, date of birth
and normalised name, which gives more false positives and sends more cases to review.

### Photo and address: the tradeoff

| Option | Keeps | For a dispute | Risk |
| :--- | :--- | :--- | :--- |
| **A. Minimum (recommended)** | Name, date of birth, masked last four, reference, transaction id, signature state, a SHA-256 of the provider's signed payload, and the address reduced to city, state and postcode (no street) | Shows a named, dated check by a named provider, and proves the payload later if the provider can re-issue it | Cannot show the photo or full address from our own records; depends on the provider's retention |
| B. Evidence maximum | Option A plus the full signed payload (with photo and full address), sealed and encrypted, Owner and Finance only | Strongest: the signed payload can be handed to a court or the provider | A photo and a full address are sensitive; a breach would be serious; the payload might contain the full number, which would make B forbidden by the owner's own rule |
| C. Nothing but a pass | Status and timestamp | Almost no proof | Defeats the purpose |

**Recommendation:** A, with the contract checked first for whether the provider keeps the
transaction and re-issues it on request, for how many years (section 15). If the provider will
not, move to B but only after (a) a sandbox response shows the payload never contains the full
number and (b) the lawyer agrees. The photo is not needed to match a person to a name; it is
only useful in court. This is the main owner choice (Q4). Gender is not needed for the dispute
and is dropped in A.

### Manual case

The uploaded documents (random keys, access-checked, section 6), the document type the client
picked, the staff decision with reason, and the same consent record. A document photo shows
more than the provider result does (full number of the ID, address). Retention for these is
shorter by default (section 10, Q13).

### Where it lives

A new table set (names are suggestions for the architect): cases, attempts (one row per
provider call, with cost and coded result), evidence (sealed fields), consents, and a
credit ledger (section 10). All have a `pid`. The verified fields and documents are encrypted
at rest with a key from the secret store, kept apart from the database backups' key.
**Assumption:** the same key-from-secrets approach as `staff_access::keys` can be reused;
the architect decides.

## 8A. Keeping the Aadhaar number: owner request

### (a) The owner's request and goal

The owner wants the full Aadhaar number kept for India. Reason, as stated: software-development
scams are common, a client who disappears without paying must face consequences, and without
the number the check is believed to be useless. The goal is dispute evidence: to identify the
person to the provider, to the police or to a court, and to claim payment. This request
overrides the earlier owner decision "an Aadhaar number is never stored in full"; it is
recorded here as an open decision (Q26), not applied silently and not built silently.

### (b) What the signed provider response already proves

**Assumption:** the response has the shape the owner described; a sandbox test must confirm
it (section 15, item 6).

| Evidence | What it shows |
| :--- | :--- |
| Verified name, date of birth, gender, address, photo, signed by the provider or UIDAI | A named person, with a face, was confirmed by UIDAI's own system at a given time |
| Masked number (last 4) | A link to one Aadhaar without exposing it; enough to tell two people apart in most cases |
| Provider transaction id and timestamp | The provider can find the check in its own records, which a court or police can request |
| The OTP step itself | The person had the Aadhaar-linked mobile at that moment (UIDAI sent the OTP to it) |
| The consent record (text version, language, time, network part of the IP, account pid) | The person agreed, from a known account |
| The keyed reference | Two accounts are the same Aadhaar, without the number |

What only the full number adds:

- Handing the number to police or a court without asking the provider first. (The provider can
  still resolve a transaction id; a police or court request can name the person by the signed
  name and date of birth.)
- Re-checking the same person later without asking for the number again.
- Matching with outside records that are keyed on the number.

The signed response is evidence of identity. The full number would be a convenience for these
three uses, at a high legal and breach cost. That is the designer's view, and the owner may
disagree; the lawyer decides what is allowed.

### (c) Legal risk of storing the number (assumption to confirm by a lawyer, not advice)

To be confirmed, in writing, by a lawyer:

1. Whether the Aadhaar Act and UIDAI rules allow a private entity to store a full Aadhaar
   number at all, and in which circumstances (the rules have restricted storage, display and
   sharing of the number; the designer cannot say what applies to Arknox).
2. Whether storage, if allowed, needs a vault with a reference token, encryption standards,
   access controls, logs, and reporting to UIDAI.
3. Whether a private entity, as opposed to a licensed one, may keep the number even with the
   client's consent, and whether the provider contract forbids it.
4. DPDP Act: consent wording that names this purpose, purpose limitation, retention limits,
   the right to erasure, breach notice duties, and fines on a breach.
5. Retention: how long, and what happens on an account deletion request.
6. Whether a keyed hash of the number (S8) counts as storing it.
7. Whether the provider contract allows Arknox to receive the number or only the provider's
   page (section 8, "Number in transit").

### (d) Two designs

**Option A: recommended default.** Keep the encrypted signed response plus the masked number
plus the provider reference. Keeping the encrypted signed response is the "evidence maximum"
choice in the section 8 photo and address table, allowed only once a sandbox test shows the
payload never holds the full number and the lawyer agrees; until then, the section 8 minimum
(fields plus a SHA-256 of the payload). Consent text says what is kept. No separate vault.

**Option B: full number in a vault.** A setting `aadhaarNumberVault.enabled`, default OFF. It
cannot be turned on until the Owner enters `lawyerApproval { name, date, referenceNote }` (the
lawyer's name and the date of the written go-ahead). With the setting off the number is never
written anywhere, and the code path does not exist for the client. If on:

- A separate vault table, apart from the cases, holding only: a vault pid, the case pid, the
  number encrypted with its own key, the key id, and the stored time. The key lives in a key
  service (cloud KMS or similar, chosen by `architect` and `devops-engineer`), never in the
  repository, never in the database, with its own rotation and its own backups.
- The consent text names the storage, the purpose and the retention, in the client's language,
  and a second checkbox ("Arknox may keep my full Aadhaar number sealed for dispute use") must
  be ticked. Without it the check still works and the number is not kept (answers: no
  silent keeping).
- Access: Owner only, with a fresh authenticator code, each time. Finance and Support never.
  The number is shown for a short time, not downloadable, with a reason code. Every view is
  a layer 2 event (`kyc_number_viewed`, new) and every unlock and purge is in layer 1
  (`kyc_number_viewed` has no name or number in the row). If the log write fails the number is
  not shown.
- Retention: `aadhaarNumberKeepYears`, unset until the lawyer sets it; no purge runs while it
  is unset, and none may be shorter than the law requires. Deletion on request where the law
  requires it, by an Owner action with a fresh code, logged. Deleting the vault row does not
  remove the case or the signed response.
- Turning the setting off later stops new storage but does not delete old rows by itself; the
  Owner chooses deletion separately.
- Not allowed even in Option B: the number in logs, queues, mails, error reports, search
  indexes, exports, backups of the main database without the key separation, or any staff
  list.

### What the owner gives the lawyer

1. This section and section 16.
2. The provider's name, contract, DPA, privacy policy, the sandbox response (with a test
   number only) and the UIDAI authorisation evidence (section 15).
3. The consent text drafts in English, Hindi and Arabic, and the list of fields kept.
4. The data map: where each field is stored, who can see it, how it is encrypted, the log of
   access, and the retention periods proposed.
5. The business case: the dispute scenarios, the amounts at risk, and what the owner wants to
   do with the number (police complaint, court, re-check).
6. The retention and deletion plan, and the account-deletion behaviour.
7. A list of the questions in section 16 for a written answer.

## 9. Name match and staff review

The verified name must be comparable to a name Arknox already holds.

- **Individual client:** the account's first and last name.
- **Company client:** the person who verified is compared with the account name of the person
  (their own account), not with the company name. The company name is not verifiable by
  Aadhaar. See section 13.

How the match works (**Assumption**: thresholds are starting points, to be tuned on real
cases):

1. Normalise both: lower case, strip accents and punctuation, drop honorifics (Mr, Smt, Dr),
   collapse spaces. Treat a lone initial as matching a full name that starts with it.
2. Compare words regardless of order (Indian and Arabic names are written in different orders).
3. Score. High score: `matched`. Middle: `review`. Low: `mismatch`.
4. A name written in Hindi or Arabic script is compared to a Latin one only if the provider
   returns both; otherwise it is `review`. Transliteration is not attempted.

Outcomes:

| Result | What happens |
| :--- | :--- |
| `matched` and no duplicate, individual, provider result signed or not checked | Case becomes `verified` at once, no staff time. **Suggestion S9** (answers U4): a clean provider pass counts as approved. Staff see it afterwards in the list |
| `review` | `needs_review`. Staff compare the two names and the date of birth |
| `mismatch` | The client is offered **S10**: "Use the name on your ID for your account", one tap with a confirmation, which changes the account name and re-runs the match. Or "These are different people: contact support". Shortest path for the common case of a nickname or an old name on the account |
| Company client | Always `needs_review` in Phase 1 (**Assumption**: nothing yet proves the person may act for the company; later lookup in Phase 2 can reduce this) |
| Duplicate reference on another account | `needs_review` with flag `duplicate_identity` |
| Manual case | Always `needs_review` |
| Date of birth shows under 18 | `rejected`, `under_age` |

Review: Owner or Finance open the case, see the account name, the name on the ID, the score
band, the date of birth, the flags, and (for a manual case) the documents. Actions: **Accept**,
**Reject** (reason code from a fixed list: `unreadable`, `name_mismatch`, `expired_document`,
`not_government_id`, `under_age`, `suspected_fraud`, `other`), **Ask for another document**
(sets `in_progress` with a reason, mails the client). Target time to answer: 1 business day
(**Assumption**, Q7); a case waiting longer shows on Home as overdue. Support cannot decide.

Frozen fields: once `verified`, the account's legal name and date of birth cannot be edited by
the client. A client who needs a change starts a new check; staff may correct with a reason
(layer 1). The photo and password stay editable.

## 10. Credit balance and cost control

Arknox buys prepaid credit from the provider and pays for each call. **Unknown, all from the
contract:** price per check, whether sending the OTP and confirming it are two charged calls
or one, whether a failed or wrong-OTP call is charged, and whether the provider shows a
balance by API.

**Ledger.** The platform keeps its own ledger so that cost is visible even when the provider
shows no balance: top-ups recorded by the Owner (amount, currency, provider, date, reference
to the provider invoice), and one debit per attempt with its cost flag. Money in integer
minor units with currency. If the provider exposes a balance, a daily job compares it with
the ledger and flags a difference. **Assumption:** credit is held in one currency (INR).

| Control | Default (Assumption) | Notes |
| :--- | :--- | :--- |
| Low-credit alert | at 50 checks left, or the Owner's money threshold | Staff mail (English), a Home item `kyc_credit_low`, and a layer 1 note once a day, the same pattern as `sms_daily_limit` |
| Credit exhausted | 0 left | Provider path hidden from clients, manual path only, Home item for Owner and Finance, alert mail |
| Daily cap | 100 provider checks a day for the platform | When reached: provider path hidden until midnight UTC, manual path open, one staff alert a day |
| OTP requests per person | 3 an hour, 5 a day | |
| OTP requests per Aadhaar reference | 3 a day, across all accounts | Stops someone using Arknox to flood a stranger's phone with UIDAI OTPs. Needs the keyed reference |
| OTP requests per network | 10 a day per IPv4 /24 or IPv6 /48 | |
| Paid calls per case | at most 6 | Then only manual remains |
| Wrong OTP | 3 tries per OTP | Same shape as the existing code check, with `code_failed_repeated` in the activity log |
| Bot check | Required before sending an OTP | Reuse `platform::verify_bot` |
| Email verified | Required | Same as the phone check today |

**Who pays on failure.** Arknox pays for failures that are the provider's or UIDAI's (down,
timeout, credit side), and the client is never billed for KYC. The cost is bounded by the
limits above, not by charging the client. Whether a client-caused failure (wrong OTP, no
mobile linked) is charged by the provider is a contract question; the ledger records what the
provider actually charged. A call that timed out after being sent has "charge unknown"; the
daily reconcile job settles it when the provider offers a balance, otherwise it stays flagged
for Finance.

Each paid call carries an idempotency key made from the case and attempt, so a retry after a
network error does not charge twice, if the provider supports one (**unknown**, section 15).

KYC costs are an Arknox cost. Whether a fee is shown on the quotation is not decided (Q15).

## 11. Existing clients and the legacy files

- The 12 files in the old `uploads/kyc_documents/` and every old KYC field are **not
  imported** and not copied (owner decision; also L4 #16, #1, #2). No migration reads them.
- The legacy "KYC done" flag proved nothing (L1), so no existing client is marked verified by
  it. Every migrated client starts `not_started`.
- **Suggestion S11:** a project that is already active at the migration cutoff (the first day
  of the month after launch, `product.md`) is not gated retroactively. The gate applies to
  every project activated or first paid after the cutoff, including new projects of old
  clients. Reason: asking a client mid-project would stall work that is already under way, and
  the old system never gave them a real check. Q11.
- Old rows that carried names, date of birth and files stay out of the new database. What
  happens to the old files and the old dump in the old repository (delete, or move to private
  storage) is the owner's decision and is not made here (L4 #16, U10). It is a security
  concern independent of this feature.

## 12. Jobs

Using the existing job queue (`jobs.md`). New kinds, names for the architect:

| Job | When | What |
| :--- | :--- | :--- |
| Mail kinds for the notices in section 13 | on event | Client mails in the account's language; staff mails English only |
| `KycStaleCases` | daily | In-progress cases untouched for 7 days go back to `not_started` |
| `KycCreditCheck` | daily and after each paid call | Compare ledger with provider balance when supported, raise the low-credit alert once a day |
| `KycProviderHealth` | every 5 minutes | Only if the provider offers a health route that costs nothing (**Assumption**); otherwise health comes from call results. A run of failures opens a circuit for 10 minutes and shows the manual method |
| `KycReviewReminder` | daily | A case waiting past the target shows on Home; a reminder goes to Owner and Finance |
| `KycClearanceExpiry` | daily | Mark expired clearances, mail 30 days before |
| `KycRetentionPurge` | daily | Remove evidence past its retention, once the owner has set it and not before; every purge is logged in layer 1 without a staff member |
| `KycChargeUnknown` | daily | List calls with an unknown charge for Finance |

The interactive calls (send OTP, confirm OTP) are not jobs: the client is waiting.

## 13. Statuses, expiry, notices and company clients

### Statuses

| Status | Meaning | Client sees | Support sees |
| :--- | :--- | :--- | :--- |
| `not_started` | No case, or a stale one was reset | "Verify your identity" | Not started |
| `in_progress` | A case is open, a step is saved | "Continue" | In progress |
| `verified` | A provider pass, or a staff acceptance, and not expired | "Verified" | Verified |
| `needs_review` | Waiting for a person | "We are checking" | Under review |
| `rejected` | Refused with a reason code | The reason (translated) and "Try again" | Rejected |
| `expired` | The clearance period ended | "Verify again" | Expired |
| `provider_failed` | The provider could not complete and the client has not yet taken the fallback | The cause and "Upload an ID" | Provider failed |

`not_required` and `waived` are derived states shown on the project, not case statuses.

Allowed moves: `not_started` to `in_progress` (consent given), `in_progress` to `verified`,
`needs_review`, `rejected` or `provider_failed`; `provider_failed` to `in_progress` (manual);
`needs_review` to `verified`, `rejected` or `in_progress` (ask for another document);
`rejected` to `in_progress` (client retries; each rejection stays as history); `verified` to
`expired`; `expired` to `in_progress`. Nothing moves back out of `verified` except to
`expired`, and a staff-set revocation (Owner, with reason, fresh code) to `rejected`.

### Expiry

**Suggestion S12 (answers U6, updated by section 3A).** The check itself is a fact about a
moment and is kept as evidence under the retention rule. The clearance that lets a person
start new projects lasts `kycValidityMonths` (default 60), and ends early only by a risk rule
in section 3A or when staff revoke it. A project already activated keeps its identity link for ever; expiry never
blocks work already under way, only the next project.

### Notices

| Notice | To | When | Content |
| :--- | :--- | :--- | :--- |
| `kyc_needed` | Client (bell, strip) | Project needs it | Project name and a button |
| Reminder mail | Client, language of the account | 24 hours and 5 days after, at most 2 | Link to the project; no personal data |
| `kyc_verified` | Client (mail, bell) | Verified | Confirmation and "Continue to payment" |
| `kyc_review_started` | Client (strip) | Needs review | "We are checking, within 1 business day" |
| `kyc_rejected` | Client (mail, bell) | Rejected | Reason code as translated text, "Try again" |
| `kyc_expiring` | Client (mail) | 30 days before | "Verify again before your next project" |
| `kyc_review` | Owner, Finance (Home, mail) | A case enters review | Count and a link by pid; **no name, no details** (L2.6) |
| `kyc_credit_low`, `kyc_provider_down` | Owner, Finance | Section 10 | Number only |

No SMS for KYC. Mail wording and translations go through Paraglide; Hindi and Arabic are
checked by a native reader before launch (`product.md`). The consent text and any legal text
are written by the owner or the lawyer, not machine-translated, and English stays
authoritative.

### Company clients

**Assumption:** the contracting party is the organization, but Aadhaar proves a person, so the
evidence is a person plus a statement. Phase 1:

1. The representative (the Owner or Admin who signs) is verified as an individual.
2. The consent text for a company adds: "I am authorised to bind this company". The statement
   and its version are stored with the case.
3. The organization's GST number, if given, is stored as typed. No lookup in Phase 1.
4. A company case always goes to staff review (section 9).
5. A company can have more than one verified representative over time; the project stores the
   one who was verified at activation (S3).

Phase 2: a GST or registration lookup through the same provider family returns the legal
name, status and registered address, compared with the organization's name. It is optional and
only reduces review, never replaces the person check. **Open:** what proof of authority the
owner accepts (a board resolution, a signed authorisation letter, only the director), Q10.

### Duplicate on another account

Same reference verified on a different account: the second case becomes `needs_review` with
`duplicate_identity`. Staff see both cases and decide. The client is never told whose account.
The same person for two organizations under one account is normal and is not a duplicate. A
director verified for two companies is allowed.

## 14. API, security and audit

All under `/api/v1`. Codes, not sentences. Only pids leave the server.

### Client

| Route | What |
| :--- | :--- |
| `GET /organizations/{pid}/identity` | `{ required, status, method, step, reason?, methods[], clearanceEndsOn?, projectGate? }`. `methods` lists what can be used now (`aadhaar_otp`, `document`), already filtered by country, credit, cap and health |
| `POST /organizations/{pid}/identity/cases` | `{ method, subjectKind, authorised?, consentVersion }` starts or returns the open case |
| `POST /identity/cases/{pid}/aadhaar/otp` | `{ aadhaarNumber }` sends the OTP. The number is in this body only; never echoed |
| `POST /identity/cases/{pid}/aadhaar/verify` | `{ otp }` confirms. Answers the new status and the verified name and date of birth for the client themselves |
| `POST /identity/cases/{pid}/documents` | multipart upload for the manual method, via `files.rs` |
| `POST /identity/cases/{pid}/submit` | sends a manual case to review |
| `POST /identity/cases/{pid}/use-id-name` | S10: update the account name from the ID, then re-run the match |

Error codes: `not_found`, `kyc_not_required`, `consent_required`, `email_not_verified`,
`invalid_number`, `provider_down`, `no_mobile_linked`, `wrong_otp`, `otp_expired`,
`otp_limit_reached`, `too_many_attempts`, `kyc_daily_limit`, `credit_exhausted` (never shown to
clients), `already_verified`, `case_closed`, `bot_check_failed`, `invalid_file`,
`activity_unavailable`.

### Staff

| Route | Permission | What |
| :--- | :--- | :--- |
| `GET /admin/identity/cases` | `view_kyc_status` | List by status, `needsReview` filter, cursor paging. Support rows carry status and next step only |
| `GET /admin/identity/cases/{pid}` | `view_kyc_status` | Status view; evidence fields are present only with `view_kyc_evidence` and only after the next route |
| `POST /admin/identity/cases/{pid}/evidence/view` | `view_kyc_evidence` | Returns the sealed fields and short-lived document links; writes the activity event before answering |
| `POST /admin/identity/cases/{pid}/decide` | `decide_kyc` | `{ decision, reason }` |
| `POST /admin/identity/cases/{pid}/documents/{pid}/link` | Owner | One-use download, fresh code |
| `POST /admin/projects/{pid}/identity/waive` | Owner | `{ reason }`, fresh code |
| `GET /admin/identity/credit` | `view_kyc_credit` | Balance, ledger, usage by day |
| `POST /admin/identity/credit/topups` | Owner | Record a top-up |
| `GET`, `PUT /admin/identity/settings` | Owner (GET also Finance for credit parts) | Section 17 |
| `DELETE /admin/identity/cases/{pid}/evidence` | Owner | `{ reason }`, fresh code |

The gate is one function `clearance(organization)` used by project activation and by the
payment routes. It answers `cleared`, `not_required`, `waived` or a pending code. A refused
action answers `409 kyc_required`.

### Activity log and audit (links `activity-log.md`)

- **Layer 2, new event `kyc_evidence_viewed`** (**Suggestion S13**): written whenever a person
  opens a case's evidence or a document. Subject: the case pid. Per the rules of that log: no
  name, no field, no file name. Merging within 10 minutes applies. It fails closed like the
  other client-data events: if the write fails the answer is `503 activity_unavailable` and
  nothing is shown. The activity log's ten events are fixed and checked in the database, so
  adding this one is a change to that spec and its tables, which the architect must carry.
  Without it, the alternative is `client_data_viewed`, which cannot tell a status look from an
  evidence look.
- **Layer 1, new actions** (never deleted, trigger-protected): `kyc_verified`, `kyc_rejected`,
  `kyc_review_decided`, `kyc_revoked`, `kyc_waived`, `kyc_evidence_deleted`,
  `kyc_retention_purged`, `kyc_settings_changed` (old and new value, never a secret),
  `kyc_provider_changed`, `kyc_credit_topped_up`, `kyc_credit_low`, `kyc_document_downloaded`.
  Work the server does by itself has no staff member in it. A clean provider pass writes
  `kyc_verified` with no staff member.
- Reading the activity log stays Owner only. Finance sees evidence but not the log of who saw
  it, so the Owner can watch the Finance users.

### Security points

- No Aadhaar number or OTP in logs, traces, error reports, queue payloads, mails or the
  database; the two routes with them are excluded from body logging. A test posts a known
  number and searches every output for it.
- Provider credentials and the reference key only in the environment, never in the repository,
  never in a response, never in a log. Rotation is documented by `devops-engineer`.
- Provider responses are untrusted input: validated by shape, size and type before use.
  Provider text is never shown to the client.
- Ownership checked on every request, not only an unguessable pid.
- The provider call has a timeout and runs outside the database transaction, so a slow
  provider does not hold a lock. `security-reviewer` must review before launch (auth, personal
  data, uploads and a new public endpoint all apply).

## 15. What the owner must verify about the provider (all unverified)

The vendor page says: UIDAI KUA licence, signed JSON, data kept in India, masked logs. None of
this is confirmed. Before signing or building the live path:

1. **Authorisation.** Is the vendor on UIDAI's published list of authorised entities, and for
   which kind of service (a KUA or a sub-KUA relationship, or a reseller of another KUA)? Ask
   for the licence number and check it with UIDAI directly, not from the vendor's page.
2. **Contract.** Parties, term, termination, service levels, uptime, support, liability, who
   is the "Aadhaar user" under the arrangement, and whether Arknox needs its own registration.
3. **Data processing agreement.** What the vendor does with the data, sub-processors, where it
   is stored, breach notice time, deletion on request, audit rights.
4. **Pricing page and invoice.** Price per call, minimum top-up, credit expiry, taxes, whether
   OTP send and OTP verify are two charges, whether failed calls, wrong OTPs and "no mobile
   linked" are charged, refund of unused credit.
5. **Retention and re-issue.** How long the vendor keeps a transaction, and whether it can
   re-issue the signed payload or a certificate for a transaction id for a court. This decides
   Option A or B in section 8.
6. **The payload.** From a sandbox test: what exactly the response contains (does it ever hold
   the full number), how it is signed, with what key and algorithm, and how Arknox would check
   the signature. The spec's "signature state" depends on this.
7. **Limits and behaviour.** Rate limits, timeouts, idempotency keys, a sandbox, a status or
   health route, a balance route, how outages are announced.
8. **Masked logs.** What "masked" means and whether a request that fails contains the number.
9. **Exit.** How Arknox moves to another provider without losing the evidence it already holds.

## 16. Questions for a lawyer or CA (not answered here)

The designer gives no legal advice. These are the questions, not answers.

1. **Aadhaar Act and UIDAI rules.** Whether and how a private company may collect an Aadhaar
   number or authenticate through a vendor, what it may store (the masked number, a keyed hash
   of the number, the name, the photo, the signed payload), what it must never store, what
   consent wording UIDAI requires, and whether a private company is permitted to use Aadhaar
   verification for this purpose at all, or must use an alternative (offline verification, a
   Virtual ID, DigiLocker).
2. **Number in transit.** Whether Arknox's server may see the number, or it must go straight
   from the browser to the provider.
3. **DPDP Act.** Notice and consent wording, purpose limitation, the consent record as
   designed here (version, language, time, network part of the IP), rights to erasure and
   correction, a grievance contact, breach reporting, and any duty linked to the provider.
4. **Retention and deletion.** How long identity evidence may or must be kept for payment
   disputes and tax, and whether it may be kept after the client deletes their account
   (`account_deletion.rs` currently removes account data); what the client must be told.
5. **Evidence in court.** Whether the stored fields plus the transaction id are enough, and
   what form a provider's signed record needs to be admissible.
6. **Company clients.** What proof of authority to hold.
7. **Other countries.** Per country, whether identity checks are required or allowed at all
   (Phase 3).
8. **The old data.** Any duty about the old KYC files and the dump in the old repository.

## 17. Settings needed

All Owner only, changes need a fresh code and are in layer 1 (secrets are never shown).

| Setting | Default (Assumption) | Notes |
| :--- | :--- | :--- |
| `kycCountryMethods` | IN: `aadhaar_otp` then `document_selfie`; `*`: `document_selfie` | Section 6 table, per country: methods in order, `required`, `not_required` flag |
| `kycValidityMonths` | 60 | 12 to 120 |
| `kycRecheckMultiple` | 5 | Section 3A, 0 turns the rule off |
| `aadhaarNumberVault.enabled` | off | Section 8A; cannot be saved on without `lawyerApproval` |
| `aadhaarNumberVault.lawyerApproval` | empty | name, date, reference note |
| `aadhaarNumberKeepYears` | unset | No purge while unset |
| `providers[]` | one India Aadhaar OTP entry, off until credentials exist | key, country, method, enabled, priority, price, currency, secret name |
| `kycThresholdMinor` by currency | 0 | 0 means always |
| `kycDailyChecks` | 100 | |
| `kycLowCreditChecks` | 50 | |
| `kycOtpPerPersonHour`, `Day` | 3, 5 | |
| `kycOtpPerReferenceDay` | 3 | |
| `kycOtpPerNetworkDay` | 10 | |
| `kycMaxPaidCallsPerCase` | 6 | |
| `kycReviewTargetHours` | 24 business hours | |
| `kycEvidenceKeepYears` (provider cases), `kycDocumentKeepYears` (manual) | unset until the lawyer answers; placeholder 7 and 3 | A purge never runs while unset |
| `kycConsentVersion` per language | owner supplies the text | |
| Secrets (environment) | provider credentials, reference key, evidence key | |

## 18. Phases

**Phase 1 (this spec):** the country-to-method table and the provider interface for every
country; an India Aadhaar OTP provider; manual document plus selfie for every other country
and for failures; reuse of one verified person (section 3A); consent;
name match; staff review and decisions; statuses; the server gate (activation and first
payment) with waiver; credit ledger, alert, caps and abuse limits; notices; staff screens;
activity events and audit actions; panel in English, Hindi and Arabic. Not asked at sign up.

**Phase 2:** PAN and GST lookup and DigiLocker as extra methods; company authority checks;
the amount threshold in use; an optional second provider; the Aadhaar number vault (Option B)
only if the owner records the lawyer's written go-ahead.

**Phase 3:** a better method per region (section 6 candidates) one country at a time, each
after a vendor check and a legal check; sanctions or business-registration checks where the
owner wants them (U12). The manual route already covers every country from Phase 1, so
Phase 3 only improves speed and strength.

## 19. Cases across the whole feature

- The client changes their account name after verification: frozen; staff-assisted change
  only, and the name match is not re-run.
- A client deletes their account: the evidence follows the retention rule and the lawyer's
  answer (Q16.4); the client is told what is kept and why before they confirm.
- A user verifies for two organizations: one case per organization, same reference, not a
  duplicate.
- A client opens two tabs: one open case, both show the same step.
- The provider answers after the client left: the result is saved on the case and shown on
  return.
- A provider returns a different name spelling or a middle name: handled by the match;
  otherwise review.
- Staff create the project for a client: the client gets the same banner; staff cannot activate
  it until clear or waived.
- Provider switched in settings: old cases keep their original provider key.
- A refund after KYC: does not change identity status.
- Clock or time zone: all times UTC; shown through `Intl` in the client's zone.
- A person is rejected and tries again: each attempt and rejection stays as history; the limit
  on paid calls counts per case, and a new case after rejection needs the owner's rate limits.

## 20. Open owner decisions (recommended default for each)

1. **Gate point.** Before activation or first payment, whichever first. Default: yes (S1).
2. **How a person's country is decided.** Default: organization billing country, then the
   country of the ID; the country-to-method table is in settings.
3. **Selfie in the manual route.** Default: required (owner's direction), compared by eye by
   staff, no automatic face match in Phase 1.
4. **Evidence kept.** Option A, B or C (section 8). Default: A, moving to B only if the
   contract and lawyer allow.
5. **Keep a keyed hash of the Aadhaar number for duplicates.** Default: yes, if the lawyer
   agrees; otherwise masked last four plus date of birth plus name.
6. **Does a clean provider pass count as approved with no staff review.** Default: yes for
   individuals (S9); company cases and duplicates always reviewed.
7. **Review time target and who decides.** Default: Owner or Finance, 1 business day.
8. **Validity of a verification.** Default: 60 months, ending early only by a risk rule
   (section 3A).
9. **Is phone OTP part of the KYC gate.** Default: no (dropped).
10. **Company proof of authority.** Default: the verified representative's statement plus staff
    review; a document is requested only on doubt.
11. **Projects already active at the cutoff.** Default: not gated retroactively; new projects
    are gated.
12. **Waiver by Owner.** Default: yes, reason code and fresh code (S2).
13. **Retention of provider evidence and of manual documents.** Default: unset until the
    lawyer answers; placeholder 7 years and 3 years; no purge while unset.
14. **Who may download a manual document.** Default: Owner only with a fresh code; Finance
    views in the browser.
15. **Does the client see a KYC fee on the quotation.** Default: no, Arknox absorbs it.
16. **Daily cap and low-credit threshold.** Default: 100 checks a day, alert at 50 left.
17. **Per-check price and top-up size.** Default: from the contract; first top-up small until
    the failed-call charging rule is known.
18. **Provider choice.** Default: not the vendor on the owner's page until section 15 is
    answered; the code is built against the interface.
19. **Use "use the name on my ID" for mismatch (S10).** Default: yes.
20. **New activity event `kyc_evidence_viewed` (S13).** Default: yes, fail closed.
21. **Consent text.** Default: the owner or lawyer provides English; Hindi and Arabic follow
    and are read by a native reader; the Aadhaar-specific wording comes from the provider and
    the lawyer.
22. **Under 18.** Default: reject, contact support.
23. **Old files and the old dump.** Default: not imported; separate decision to delete or move
    them (L4 #16).
24. **Support's view.** Default: status and next step only, never names, scores or files
    (matches the earlier decision).
25. **Countries without a provider.** Default: manual document plus selfie from day one;
    a country can be set `not_required` by the Owner.
26. **Keeping the full Aadhaar number (section 8A).** Default: Option A (signed response,
    masked number, reference). Option B stays built-in but OFF until the owner records the
    lawyer's name and date; recommended not to enable it before the lawyer answers section 16.
27. **Risk rules for a re-check.** Default: validity ended, project value 5 times the largest
    verified before, legal name changed, company without an authorised person, provider flag,
    staff request.
28. **Name pairs accepted once.** Default: staff accept a differing spelling once and it is
    remembered for that person.
29. **Return after account deletion.** Default: a new account is a new check unless the
    evidence is still held and the reference matches, then one staff review.
30. **Validity reminders.** Default: 30 days and 7 days before, client only.

## 21. Wireframes to draw (text only, for approval, in this order)

1. Client: project page banner and the Pay button when identity is due (mobile and desktop).
2. Client: step 0, why and how long, with the method choice.
3. Client: steps 1 and 2 as one screen (individual) and the company variant.
3b. Client: "Already verified" shortcut at the gate, and the re-check prompt with its reason.
4. Client: Aadhaar number, then OTP (both states with errors: wrong OTP, expired, limit).
5. Client: result screens (verified, name differs with the "use my ID name" action, under
   review, rejected, provider failed with the upload fallback).
6. Client: manual document upload, with the review wait state.
7. Client: Account > Identity, and the Home strip items.
8. Staff: Client page Identity section for Owner or Finance, and the Support view.
9. Staff: review screen (name comparison, flags, documents, Accept, Reject with reason, Ask
   for more), including the "Show evidence" confirmation.
10. Staff: Clients list Identity column and filter, Projects chip, Home items.
11. Staff: Settings > Identity verification (country-to-method table, provider, caps, credit
    card, top-up record, validity and risk rules, retention, consent versions, the Aadhaar
    number vault switch with the lawyer approval fields).
12. Mails: client reminder, verified, rejected; staff review and low-credit notices.

## 22. Decisions to record

Empty. The owner's answers to section 20 are recorded here, with the date.

## 23. Decided 2 Jan 2027 (owner)

These decisions replace the earlier drafts where they differ. Built on branch `kyc-verification`.

**Provider and India route.** APITxT (`apitxt.com`) is the provider. For India, DigiLocker
replaces the Aadhaar OTP design: one consent at DigiLocker shares Aadhaar, PAN and driving
licence together. Arknox sends no Aadhaar number, receives only the masked one
(`xxxxxxxx1234`) and keeps only that. Other checks (GST, PAN, passport, driving licence, voter
ID, CIN, PAN to GSTIN) are run by staff for a client from the admin client page; their
returned data is stored.

**Who pays.** The client is never charged. Arknox pays the provider from its prepaid credit;
on a provider failure Arknox absorbs the cost. Reference cost per check, INR before tax:
DigiLocker 5, PAN 5, GST 2, others 3. A refused call for low credit sets a staff-only alert in
Settings, Identity; it clears on the next good call.

**Caps and switches.** Owner-set in Settings, Identity: an enable switch (off until a key is
saved), a daily cap over all checks (default 50), a per-person cap of starts an hour (default
3) and how long a proof stays valid (default 60 months). A person who holds a valid proof is
shown it and no provider call is made. A session still waiting is resumed, not started again.

**Data inventory (what is stored in `kyc_verifications`).**

| Item | How |
| :--- | :--- |
| Status, kind, provider reference, times, cost in minor units and currency, error code | Plain |
| Masked identifier (`xxxxxxxx1234`; GSTIN and CIN in full, being business numbers; other numbers cut to their last four) | Plain |
| Documents shared (`AADHAAR`, `PAN`, `DRIVING_LICENSE`) | Plain |
| The provider's answer: name, date of birth, gender, address, PAN, licence data | Sealed with the staff key (XChaCha20-Poly1305), context bound to the row |
| The DigiLocker consent link (valid 20 minutes) | Sealed, removed when the session ends |
| Consent: text version `2027-01`, time in UTC, keyed hash of the IP | Plain, hash with the staff key |
| Who started it, and whether staff did | Plain |
| The provider key | Sealed, write-only, never returned, never logged |

Never stored: the full Aadhaar number (every `uid` or Aadhaar field is cut to its last four
digits before anything is saved), the OTP, any photo. **Photo: dropped.** The provider's
base64 photo is removed before sealing; it is the heaviest and most sensitive item and is not
needed to match a person to a name. Revisit with the lawyer (section 16) if a court needs it.

**Access and audit.** Permissions are reused, not added: reading the status list needs
`view_customers` (Support sees status only); opening an answer and running a check need the
billing permission (Owner and Finance); settings need `manage_settings`. Every check run,
every opening of an answer and every settings change is an audit row (`kyc_check_run`,
`kyc_evidence_viewed`, `kyc_settings_changed`).

**Jobs.** `kyc.reconcile` runs with every hourly sweep: it reads each waiting session once at
the provider and closes those that lapsed (20 minutes plus 5 of grace) or were lost before the
provider answered. The panel also settles a session each time its owner's page asks (at most
once every 3 seconds).

**Not built in this step.** The non-India manual route (document upload plus staff review),
the project gate that blocks activation or first payment until a proof exists (the panel shows
a notice on a project, the server does not yet refuse), staff Home attention items, renewal
mails 30 and 7 days before a proof lapses, and a provider balance read (the provider has no
balance call we use; low credit is learned from a refused call).
