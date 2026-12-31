# Festival and seasonal greetings

Status: flow proposal, written 24 Dec 2026 from the owner's request of the same day. Nothing is
approved or built. Every item marked "Suggestion" or "Default" is the user's to accept, change
or refuse; each decision is recorded in the Decisions section once made.

Not legal advice. Every rule below about consent, unsubscribe, retention and message content
is a working assumption. A lawyer must confirm the rules for India, the EU, the UK and every
other country we send to before the first campaign goes out.

## 1. The request

Send clients greetings for festivals, Indian ones and those of other countries whose
languages the platform supports or will support. By email first, possibly by message (SMS or
WhatsApp) later. It must feel attractive and personal, never generic. Mails follow the
company's official template structure and branding, with a different logo or illustration for
each festival. Graphics will be made later with Gemini or SVG tools, so an asset kit is
planned here.

## 2. What exists today (read from the repo, 24 Dec 2026)

| Thing | State | Meaning for this feature |
| :--- | :--- | :--- |
| Mail purposes | `account`, `billing`, `hosting`, `sales`, `general`, `marketing`; each assigned to one sender, each sender to one connection (`email.md`, `m20261219_000010_email`) | `marketing` already exists and is meant for its own connection and subdomain (`news@news.arknox.in`), opted-in people only, always with an unsubscribe link. Campaigns use it and nothing else. |
| Mail templates | `src/mailers/<area>/<kind>/{en,hi,ar}/{subject,text,html}.t`, bare HTML (a few paragraphs, sign-off "The Arknox Team"), Arabic with `dir="rtl"` | There is no shared header, logo, footer or layout today. "The official template structure" is therefore the sign-off wording, the three languages and the per-language folder rule. This feature introduces the first real mail layout (section 8). See Suggestion S1. |
| Client language | `users.language` is `en`, `hi` or `ar` (default `en`); it follows the last panel language the person used | The language of every greeting. A future language is added to this list first. |
| Client country | `client_profiles.country` (ISO two letters, per organization, may be empty); `users.phone_country` (optional) | Audience by country. Empty means unknown. |
| Time zone | Only `billing_settings.time_zone` (company, default `Asia/Kolkata`). No time zone per client. | Recipient local time must be derived from country (section 9). |
| Birthday wish | `users.birthday_mail` switch, daily run, key `mail.birthday:<user pid>:<year>`, sent as `general` mail | A working precedent for one-per-year personal mail and for the daily run. It is not marketing consent. See Suggestion S2. |
| Company facts | `company_profile` (legal and trade name, address, country, website, email, phone, logo file) | Footer facts. Nothing is typed again in the campaign. |
| Jobs | Outbox `jobs`, Cloud Tasks delivery, daily run, sweep; handlers idempotent; a task carries only a job `pid`; `unique_key` repeats are refused while the row exists (done rows removed after 90 days) | Each recipient is one job. Dated keys. |
| Audit log | Append-only, every settings change asks for the 2FA code | Section 17. |
| Test send | Only to the signed-in staff member's own address, ten per staff member in ten minutes | Reused as is. |
| Staff roles | Owner, Support, Finance with a permission matrix (`staff-auth.md`, `admin.md`) | Section 14. |

What does not exist: any record of marketing consent, any suppression list, any bounce or
complaint intake (SMTP alone gives no delivery events), any festival data, any public
unsubscribe page, any per-recipient delivery record that outlives the 90-day job clean-up.

## 3. Who uses it

| Person | Job they come to do |
| :--- | :--- |
| Owner | Decide which festivals the company greets, approve each campaign, set the limits, see that nothing embarrassing or illegal went out. |
| Marketing staff (a Support member with the campaign permission, or a new role; section 14) | Prepare the festival list, write the warm message in three languages, pick the picture, preview, test, submit for approval. |
| Client (the person who receives it) | Read a short, warm, correct greeting in their language; turn it off in one click without signing in; choose which kinds of mail they want. |
| Staff on duty (Finance, Support) | Know a campaign is going out, and see it stopped when something is wrong. They do not run it. |

## 4. The festival calendar

### 4.1 Principle

No festival name, date or country is written in code. The calendar is data that an owner-level
person edits in the admin. The code knows only the shapes: a festival, a date rule, a country
and language list.

### 4.2 Records

**Festival** (one per occasion, global): a short stable key (for example `diwali`,
`eid-al-fitr`, `christmas`, `lunar-new-year`), a name per language (en, hi, ar; missing
languages fall back to English), a kind (`fixed`, `lunar`, `other`), tone notes for the writer,
an asset set (section 7), and a state (`draft`, `ready`, `retired`).

**Occurrence** (one per festival per year per country group): the actual date, or a date and
the day before, with a source line ("Government of India holiday list", "Moonsighting
committee announcement") and who confirmed it and when.

**Country rule** (one per festival per country): whether the festival is greeted in that
country at all, the offset in days from the date (`0` same day, `-1` the evening before), the
local hour (default 10:00), and the languages it is written in for that country.

Why separate occurrence from festival: fixed festivals (Christmas 25 Dec, New Year) can
repeat from a rule; lunar and lunisolar festivals (Diwali, Holi, Eid al-Fitr, Eid al-Adha,
Lunar New Year, Navratri days) move every year and differ by country and by sighting of the
moon. For these there is no rule the code can trust. A person enters the date for the year,
and the system refuses to schedule a lunar festival with no confirmed occurrence for that year.

### 4.3 Who maintains it

- The Owner owns the list and decides which festivals are on.
- A staff member with the campaign permission proposes occurrences. A second person (the
  Owner) confirms them. Each occurrence needs a source note; this is the proof if a date turns
  out wrong.
- A yearly reminder, a daily-run check, 60 days before the year end: "Occurrences for next
  year are missing for N festivals" appears in the admin Home needs-attention list for the
  Owner. Same warning 14 days before any festival that has no confirmed date.
- Where a date depends on a moon sighting (Eid), the occurrence can be entered as "expected"
  and later "confirmed". A campaign sends only on a confirmed date. Suggestion: the Owner may
  choose to confirm the day before the festival.
- Seed data: a first list is prepared by a person from the sources they trust, entered through
  the same screen, not shipped inside code. Dates for 2027 mentioned in this document
  (Diwali around 29 Oct, Holi around 22 Mar, Eid al-Fitr around 9 to 10 Mar, Eid al-Adha around
  16 to 17 May, Lunar New Year 6 Feb) are working examples from memory for planning only and
  must be checked against an official calendar before they are entered.

### 4.4 Who is greeted for what

A festival is greeted for a recipient when: the festival is on, a confirmed occurrence exists
for the recipient's country, the country rule is on, and a text exists in the recipient's
language. A recipient with no known country gets only festivals marked "global" (for example
New Year), never a regional one. We do not guess religion from a name, a country or a
language: a person in India is not assumed to celebrate Diwali. Suggestion S3: let the client
choose, on the preferences page, which festival groups they want ("Festivals I celebrate"),
and send a greeting only for the groups they ticked, with a first-time choice that is a tick
list, empty by default. This is the most respectful and the most personal option, and it is
also the safest on the "do not assume" side. Phase 1 default: send the festival to everyone
with marketing consent in the festival's countries, since few clients exist, and show the
choice on the preferences page from the start so nobody is greeted twice for something they
unticked.

## 5. Audience rules

An address receives a campaign only when all of these hold at the moment of sending (checked
again inside the job, not only when the campaign was approved):

1. The user is active, not deleted, and the address is verified.
2. The user has given marketing consent that is recorded (section 5.1) and has not withdrawn
   it.
3. The address is not on the suppression list (hard bounce, complaint, manual).
4. The recipient's country is in the campaign's country list, and their language has a text.
5. The festival group is not unticked by the person (if S3 is accepted).
6. The campaign is still approved and not paused or cancelled.
7. The same person has not already had a marketing mail today, and not more than the weekly
   cap (Default: one marketing mail per person per 3 days; two festivals close together do not
   both go, the higher-priority one wins).

Organization with many users: consent belongs to the person, not the organization. Each user
decides. A campaign never goes to a team address typed in a company profile that is not a
user.

### 5.1 Consent record (new)

A consent record is a row per person and channel: status (`granted`, `withdrawn`), when (UTC),
how it was given (`signup_checkbox`, `panel_preferences`, `email_link`, `staff_entered_with_proof`),
the wording version shown at that time, and the country at that time. No IP address is stored
unless the lawyer says it is needed as proof. History is kept, not overwritten.

- Sign up gets an unticked checkbox: "Send me greetings, news and offers by email."
  Nothing is pre-ticked. It is separate from accepting terms.
- Existing clients have no marketing consent today. They are not mailed. The old birthday
  switch is not marketing consent. Suggestion: show them one calm, dismissible card in the panel
  ("Would you like festival greetings and news?") that records a choice either way.
- No staff member can mark someone as consenting without a proof note (for example "signed
  form, 12 Jan"), and that action is audited.
- Buying a service does not create marketing consent. Some countries allow mailing existing
  customers about similar products without consent (soft opt-in); we do not rely on this in
  Phase 1. The lawyer may allow it later.

### 5.2 Never mix with transactional mail

- Marketing mail is sent only from the `marketing` purpose, sender and connection, on the
  marketing subdomain. No other purpose can send a campaign template, and a campaign cannot use
  another purpose's sender.
- A campaign never carries money facts: no balance, no overdue amount, no invoice, no payment
  link, no password or security text. The template engine for campaigns exposes only a short
  list of fields (section 8.3); amounts and billing data are not available to it.
- Transactional mail never gets festival content, banners or offers.
- Suppression for marketing does not block transactional mail. A complaint on a greeting does
  not stop a password reset from arriving.
- An operational notice that is a real service notice (for example "support hours over the
  holidays") is allowed inside a greeting as a short line, but a payment reminder is not. That
  line is reviewed by the lawyer once as a rule.

### 5.3 Unsubscribe and preferences

- Every campaign mail has, in the footer, a visible "Unsubscribe" link and a "Mail
  preferences" link, and in the headers `List-Unsubscribe` and
  `List-Unsubscribe-Post: List-Unsubscribe=One-Click` (RFC 8058), so mail apps show their own
  button.
- One click, no sign-in, no reason asked: the link carries a long random token made for that
  recipient and campaign (never a row number, never the user's `pid`; only a hash of the token
  is stored). Opening the link in a browser shows a calm page "You will no longer get
  festival greetings and news from Arknox", with "Undo" and "Choose what I get". A mail
  scanner opening a link must not unsubscribe by accident: the link opens the page, the page's
  button or the one-click POST does the change.
- The withdrawal is effective at once for all future sends, including jobs already queued
  (each job re-checks). Within the cap of the strictest law we know of, nothing is sent after
  the click.
- Preference page (public by token, and the same inside the panel at Account > Mail
  preferences): topics `Festival greetings`, `News and offers`, `Birthday wish` (the existing
  switch moves here), and, if S3 is accepted, the festival groups. A master "Nothing at all
  except account and billing mail" button. All texts through Paraglide, the page in the
  person's language, right to left for Arabic.
- Token pages are rate-limited and say the same thing for a wrong or expired token ("This link
  is not valid. You can change your choices from your account.") so they reveal nothing.
- Replying "STOP" to a greeting is not parsed in Phase 1; the reply-to goes to a normal
  mailbox that staff read, and staff can withdraw consent by hand (audited). Suggestion.

### 5.4 Legal rules (working assumptions; a lawyer must confirm all of this)

| Area | What we assume and design for |
| :--- | :--- |
| India | The Digital Personal Data Protection Act 2023 and its rules: consent for a stated purpose, easy withdrawal, notice in clear words, withdrawal as easy as giving. The IT Act applies to content. For SMS, TRAI rules (sender ID and templates registered on a DLT platform, consent and do-not-disturb preferences). Confirm the rule texts and dates that are in force. |
| EU and EEA | GDPR plus the ePrivacy rules on electronic marketing: prior opt-in consent, with a narrow existing-customer exception; right to withdraw; right to erasure and access. Needs a stated lawful basis, a privacy notice, and a record of consent. |
| United Kingdom | UK GDPR and PECR, similar to the EU with its own soft opt-in. |
| United States | CAN-SPAM (opt-out model: truthful sender and subject, physical postal address in the mail, working unsubscribe honoured within 10 business days); state privacy laws; the TCPA for texts (written consent). |
| Canada | CASL (express or implied consent, identification, unsubscribe within 10 business days). |
| Gulf and others | Local rules differ and may restrict marketing messages; check per country before the first send there. |

Design choice that covers all of them at once: opt-in only, consent recorded with wording
version, physical address and company name in every footer, honest sender and subject, one
click unsubscribe honoured at once, a suppression list that is never erased. A country can be
switched off for campaigns with one setting if the lawyer says no (section 15).

Data kept and for how long (to confirm with the lawyer): consent history, suppression entries
and withdrawals kept as long as the relationship plus the period the lawyer names; delivery
records 13 months; job rows follow the 90-day clean-up. When a client deletes their account,
the address is moved into a hashed suppression entry if they had withdrawn consent (so a
re-import cannot mail them), and everything else about their campaigns is removed with the
account.

## 6. The flow, end to end

### 6.1 Staff: from idea to sent

1. Owner or a staff member opens **Campaigns** in the admin rail. The calendar tab shows the
   next 90 days: each festival, its date per country group, and its state (`needs text`,
   `needs picture`, `needs date`, `ready`, `scheduled`, `sent`).
2. Choose a festival occurrence to create a **campaign**: a campaign is one festival, one year,
   many countries, three or more languages. Status `draft`. The campaign copies the festival's
   default texts and picture; staff edit.
3. Fill the **message** for each language: subject line, one short warm paragraph, an optional
   block (section 8.2). Each text field has a limit (subject 60 characters, message 400
   characters) so the greeting stays short.
4. Pick the **picture set** (default from the festival) and see the preview.
5. Pick the **audience**: countries (defaults from the country rules), languages, and
   see a live count of how many would get it today, with the count of those excluded and why
   (no consent, suppressed, no text in their language, no country). Counts only; names are not
   listed on this screen. (A named list needs a separate permission, section 14.)
6. **Preview** in English, Hindi and Arabic, light and dark, desktop and phone width, with the
   images off (fallback view). Fields with a missing translation are flagged and the campaign
   cannot be submitted until each selected language has text.
7. **Test send**: to the signed-in staff member's own address only; a language and a sample
   name are chosen; the subject starts "[TEST]". Ten per staff member in ten minutes. A test
   does not count against caps and is not a campaign delivery. At least one test per
   language since the last edit is required before submitting (Default).
8. **Submit for approval.** Status `waiting_approval`. The text and picture are locked; a
   change returns it to `draft` and removes the approval.
9. **Approval** by the Owner (section 14; a different person from the author when there is
   more than one Owner or approver). The approver sees the same preview, the audience counts, the
   send plan (local hour per country group, first and last send time in UTC, how many per hour),
   the estimated cost and the daily cap check. The approver can approve, reject with a reason,
   or approve with "ask me again 1 hour before". Approving asks the 2FA code. Status `approved`.
10. **Scheduled.** The system plans one delivery per recipient with its UTC send time
    (section 9) and hands the near ones to the job queue. The campaign page shows a progress bar
    by country group.
11. **Sending.** Each job re-checks the recipient and the campaign (section 5), builds the mail
    in the recipient's language with their name, sends from the marketing sender, writes the
    delivery result.
12. **Done.** The campaign shows sent, delivered, bounced, complained, unsubscribed, clicks
    (aggregate, no named list by default). The campaign ends `sent` when the last delivery is
    resolved or the festival's end time passes.
13. **Stop button** at any time (Owner and the author): `paused` stops every unsent job at the
    next check; `cancelled` is final. Sent mail cannot be recalled.

### 6.2 Client: the greeting

1. A mail arrives from the marketing sender, named like "Arknox" with a clear from address on
   the marketing subdomain, at the person's morning, in their language.
2. Subject line carries the festival wish and the first name where it fits ("Happy Diwali,
   Asha"). If the name is missing, the subject is the plain wish; never "Dear customer".
3. They see the festival picture, a short greeting by name, one warm sentence, optionally one
   of an offer or a holiday note, and the footer with company facts and the unsubscribe and
   preferences links.
4. One tap on Unsubscribe in the mail app, or the footer link, removes them. A tap on the
   button opens the panel only if they want it.

### 6.3 Failure paths

| What goes wrong | What happens |
| :--- | :--- |
| Festival has no confirmed date for the year | Cannot be scheduled; admin Home warns the Owner; the campaign page says "Date missing". |
| Date changes after approval (moon sighting) | The campaign returns to `approved, date changed`, nothing sends until the Owner confirms the new date. Unsent deliveries are re-planned. |
| Missing text in a language | Recipients in that language are excluded and counted as "no text"; the Owner is told on approval. They are not sent English instead (Default), because a wrong-language greeting reads as generic. Option: send English to them. |
| Approval comes late (local hour already past) | The system sends to groups still ahead of their local hour that day; others are skipped, never sent late at night or the next day (Default: nothing after 21:00 local, nothing after the festival day ends). The approver is shown the number skipped before approving. |
| Recipient withdrew after approval | The job re-checks and sends nothing; delivery marked `skipped_consent`. |
| Address bounced hard | Added to the suppression list at once; future campaigns skip it. |
| Mail rejected temporarily (soft bounce, full mailbox) | Cloud Tasks retries with backoff for up to the cut-off time of that recipient's local day; then `expired`. A greeting is not sent a day late. |
| Marketing connection down or the credentials rejected | Jobs retry; the campaign shows "Sending paused: server error"; after the cut-off remaining deliveries expire; the Owner sees a failed-jobs card in Operations. |
| Bounce or complaint rate over the limit | Automatic pause (section 12); Owner notified on Home and by account mail; review needed to resume. |
| Daily cap reached | Remaining deliveries move to the next allowed hours of the same festival window, or expire if the window ends. The approval screen warns beforehand. |
| Duplicate run of the planner or a job | Unique key per campaign and recipient; a repeat sends nothing. |
| Image fails to load for the client | Alt text and background colour carry the greeting (section 7.4). |
| Staff submits Arabic text with unmatched Latin text | Preview shows the line; the template wraps names and Latin words in `bdi`, so order stays right. |
| Staff tries to send a test to another address | Refused; test goes only to the signed-in staff member's own address. |
| Approver is also the author | Allowed only when there is a single approver and the setting "allow self approval" is on; the audit entry says so. |
| Campaign edited while approved | Edit unlocks to `draft`, approval is removed. |
| Account deleted mid-campaign | The job finds no user and sends nothing. |
| Unsubscribe link token expired or forged | Neutral page, no change, no information. |

## 7. Asset kit (graphics made later)

### 7.1 Principles

- Art has no words in it. All text (greeting, festival name) is live HTML text, so one image
  works for English, Hindi and Arabic, and a screen reader and a blocked-image client still get
  the message.
- Art is direction-neutral: nothing that reads as a left to right sequence, no arrows, no
  text, no flags that imply a language. A mirrored version is not required.
- Mail clients do not reliably show SVG (Gmail and Outlook do not). The master art is kept
  as SVG (or the Gemini source), but what the mail loads is a PNG or JPEG export.
- Religious and cultural images are reviewed before use by a person from that community, the
  same way Hindi and Arabic text gets a native check (product decision 19 Dec 2026). No image
  of a deity or sacred text is used; patterns, lamps, lanterns, crescents, flowers, colours.
  The Owner decides.
- All graphics must be ones we may use: made with a tool whose terms allow commercial use, or
  drawn by us; the source and the licence note are kept with the asset record.

### 7.2 Files per festival

Folder: one per festival key; file names are lowercase and carry the pixel size, a version
number and the mode. Public, immutable, cached for a year; a changed picture gets a new
version number, never an overwrite, so an old mail never changes after it is sent.

| File | Size (px) | Shown at | Use | Format and weight |
| :--- | :--- | :--- | :--- | :--- |
| `<festival>/header-light-v1.png` | 1200 x 360 | 600 x 180 | Top band behind the greeting, for light mail clients | PNG-8 or JPEG, under 90 KB |
| `<festival>/header-dark-v1.png` | 1200 x 360 | 600 x 180 | Same band for dark mode | PNG-8 or JPEG, under 90 KB |
| `<festival>/hero-light-v1.png` | 1200 x 600 | 600 x 300 | Optional large picture under the greeting | JPEG under 120 KB |
| `<festival>/hero-dark-v1.png` | 1200 x 600 | 600 x 300 | Dark twin | JPEG under 120 KB |
| `<festival>/mark-v1.png` | 240 x 240 | 120 x 120 | Small festival emblem next to the company logo | PNG-24 with transparency, under 20 KB |
| `<festival>/preview-v1.jpg` | 1200 x 630 | n/a | Used on the admin calendar and the web preview; also used on the website decoration (section 18) | JPEG under 100 KB |
| `<festival>/source-v1.svg` or `.png` | any | n/a | Master, kept in the asset record, never loaded by a mail | |

Shared (not per festival): `brand/logo-light-v1.png` and `brand/logo-dark-v1.png`, 480 x 120
shown at 240 x 60 (the logo can come from the company profile logo file; two exports with
transparent background, so the dark variant is white or light). Total weight of images in one
mail: under 300 KB. The mail's body width is 600 px; images are exported at 2x for sharp
phone screens.

### 7.3 Light and dark mail clients

- Layout colours come from named tokens in the mail layout: light and dark text, background and
  card colours. The dark set is declared with `prefers-color-scheme` and the
  `color-scheme` and `supported-color-schemes` meta tags, for clients that honour them (Apple
  Mail, recent Outlook builds, Gmail partly).
- Two images per slot (light and dark) are swapped by media query where supported. Gmail and
  some Outlook builds ignore this, and partly invert colours on their own. Because of that,
  every header and hero is designed to look correct on both: opaque background baked into the
  image (no transparent area that turns black or white), a safe margin, and the mark and logo
  exported with a thin light outline so they stay visible on a forced dark background.
- Phase 1 acceptance: each festival's set is previewed in an inbox preview for Gmail (web and
  app), Apple Mail, Outlook (desktop and web) in light and dark. The Owner signs off on the set
  before the festival is marked `ready`.

### 7.4 Fallback when images are blocked

- Every `img` has a real `alt` that says something ("Diwali lamps"); decorative marks have
  empty alt.
- The band behind the header has a background colour in the festival's colour, so the greeting
  text sits on a coloured band even with no picture. Text colour is chosen for contrast on
  that colour (at least 4.5:1).
- The greeting, the name, the message and the links are always live text. No call to action is
  an image.
- The plain text part (`text.t`) carries the whole greeting and both links, as every mail
  already has.
- The preview screen has an "Images off" toggle so staff see this view before approving.

### 7.5 Where the asset lives in the product

Each festival has an asset set record with: the files above (stored with the existing `files`
mechanism or the public CDN folder), alt text per language, brand colour pair (band and text),
who made it and with what tool, licence note, the reviewer's name and date, and a state
(`draft`, `approved`). An asset set that is not `approved` cannot be attached to an approved
campaign. Mail clients fetch the images from the CDN of our own domain, with no per-recipient
parameter and no open-tracking pixel (section 12.4).

## 8. Template structure

### 8.1 One shared layout (new)

Suggestion S1: build one reusable layout for brand mail, with named slots, and use it for
campaigns first. Existing transactional templates stay as they are until the Owner decides to
move them; this avoids touching account and billing mail in this work. The layout is table based
for mail clients, 600 px wide, with inline styles produced from the layout tokens (not
hand-written per festival), and one version per language direction (left to right, right to
left).

```
+--------------------------------------------------+
| [ company logo ]            [ festival mark ]     |  Header row
+--------------------------------------------------+
|                                                  |
|           festival header band (picture)         |  Header band
|                                                  |
+--------------------------------------------------+
|  Happy Diwali, Asha                              |  Greeting (live text, name)
|                                                  |
|  One short warm paragraph, 2 to 4 sentences.     |  Message
|                                                  |
|  +--------------------------------------------+  |
|  | Optional block: offer, or holiday note     |  |  Optional block
|  | [ Button: text link ]                      |  |
|  +--------------------------------------------+  |
|                                                  |
|  With warm wishes,                               |  Sign-off
|  The Arknox Team  (name of the sender person    |
|  optional, setting)                              |
+--------------------------------------------------+
|  Arknox <legal name>, <address>, <country>       |  Footer: company facts
|  <website>  <email>  <phone>                     |  from company_profile
|  You are getting this because you chose to hear  |  Why you got it
|  from us.  Unsubscribe  |  Mail preferences      |  Unsubscribe
+--------------------------------------------------+
```

### 8.2 Content blocks and limits

| Block | Rule |
| :--- | :--- |
| Subject | Max 60 characters per language; can contain the first name and a festival emoji only if the Owner allows emoji (Default: off). No "Re:", no "Free", no fake urgency. |
| Preheader | 90 characters; written, not left to default. |
| Greeting | "<Wish>, <first name>" through a language rule: Hindi "नमस्ते {name}", Arabic "{name} العزيز" style set by the translator; first name only, taken from the profile name; missing name leaves a plain greeting without the comma. |
| Message | 2 to 4 sentences, no more than 400 characters, written by a person per language, not machine translated (the legal rule on translation applies to legal text; for greetings, the product rule is a native reader). |
| Optional block | One of: offer (text, link, validity end date and, if any, the terms link), service note (holiday support hours), or nothing. Never both an offer and a note. Payment or balance reminders are not allowed here. |
| Sign-off | The team; with the setting "sign with a person's name", the owner's or account manager's name from a settings field. |
| Footer | Legal or trade name, postal address, country, website, email and phone, all from `company_profile`; a line saying why the person receives it; the unsubscribe and preferences links. A campaign cannot be approved while the company address is empty (a legal must for several countries). |

### 8.3 What is "personal" without being creepy

Allowed fields: first name, language, country-specific festival, "client since <year>" (as one
optional warm line, for example "Thank you for 3 years with us"), and the name of a live
service or project in one short phrase when the staff turn it on ("We hope the new website of
<project name> brings you a good season"). This last one is on a switch, off by default, since
a project name in a marketing mail needs the person to be happy that it is used; the privacy
notice says so. Not allowed: amounts, invoice data, balances, payment status, support
history, anything about a user's behaviour, tracking of what they clicked before.

Why this is better than a generic mass greeting: it is in their language, at their morning, for
a festival their country marks, with their name and a line that is true about them. If none of
those facts exist for a person, the mail falls back to the shorter plain form, never to a
filler like "Dear valued customer".

### 8.4 Right to left, Hindi and Arabic

- The layout flips by `dir="rtl"` and logical alignment (start and end, not left and right);
  the Arabic template folder follows the existing rule (`dir="rtl"`, `lang="ar"`).
- Fonts: system fonts only in mail. For Hindi a stack with Devanagari-capable fonts (for
  example Nirmala UI, Noto Sans Devanagari, system sans); for Arabic Segoe UI, Tahoma, Noto
  Naskh Arabic. A web font is not loaded in mail.
- Latin text inside Arabic (names, a product name, numbers, dates) is wrapped with `bdi` or
  with an explicit direction mark so order does not break. Digits follow the existing rule
  (Latin digits in documents and mail), unless the Owner chooses Arabic-Indic digits for
  Arabic mail; Decision D8.
- Dates in the mail use `Intl` in the recipient's language and time zone ("Offer ends 20
  November"), never typed per language. Money in an offer uses the existing `money::shown`
  rules.
- Line lengths and font size: Hindi and Arabic render larger; body is 16 px, line height 1.6,
  headings 22 to 26 px; test with long names.
- Preview shows each language with a long and a short name and one name in another script.
- A native reader checks the Hindi and Arabic text of each festival before the festival is
  `ready`, as already decided for all Hindi and Arabic text.

## 9. Scheduling and time zone

- Each delivery has a UTC send time computed from: the festival date for the recipient's
  country, the country rule's offset, the local hour (Default 10:00) and the time zone of the
  recipient.
- Recipient time zone: no zone is stored per client. Derive it from the client's country
  through an owner-editable country to time zone table (one zone per country; for countries
  with several zones, the zone of the capital or the most populated, set in the table).
  Suggestion: later, let a person choose their time zone in profile; then use it. Recipients
  with no country get the company's zone (`billing_settings.time_zone`) and only global
  festivals.
- Local-hour rule: send within a window of 09:00 to 12:00 local, spread by cap, never before
  08:00 and never after 21:00 local. A campaign scheduled with too little time sends what it can
  inside the windows and skips the rest, as the failure table says.
- Festival day is the local date in the recipient's zone. A Christmas mail for a recipient in
  Sydney is not sent by the clock of Kolkata.
- Deliveries are dated rows with a UTC time; the daily run hands over those due in the next
  24 hours to the queue, with Cloud Tasks scheduled delivery, so no new frequent scheduler is
  needed (the existing design keeps few schedules). The sweep rescues any that were missed.
  This needs jobs to accept "run not before" (Architect: confirm that the outbox can carry it).
- Job keys: `campaign.send:<campaign pid>:<user pid>` are unique because a campaign is one
  per festival per year; the key is unique for that campaign for ever. Delivery rows (kept
  13 months, not 90 days) are the source of truth for reports.
- Note for today: this document is dated 24 Dec 2026, so the Christmas and 2026 year-end
  greetings are too close to build for. The earliest real festival for a first campaign is a
  2027 one; the build is planned to be tested on New Year 2028 or a nearer festival the Owner
  picks (section 20).

## 10. Preview, test and approval

- Preview: three languages, light and dark, desktop and phone, images on and off, with a
  chosen sample name. Shows the subject, preheader, the plain text version, and the footer
  with actual company facts.
- Spam check before submit: warnings (not blockers) for ALL CAPS subject, too many exclamation
  marks, missing preheader, an image-only layout, a broken link, a link domain that is not on
  our allow list, a missing alt text.
- Link rule: links only to our own domains (and to a named allow list the Owner edits).
  Every link is a plain https link; no link shorteners. Click counting is aggregate only
  (section 12.4).
- Test send: only to the signed-in staff member's own address (existing rule); an email "From"
  shows the marketing sender; test mail carries a visible "TEST" band; unsubscribe links in a
  test do nothing but show the page text.
- Approval step is mandatory in every phase. The approval is bound to a content hash; any
  change invalidates it. Approval asks the 2FA code and is written to the audit log with the
  hash.

## 11. Sender reputation and the sending domain

- Marketing sends from its own subdomain and its own connection (already the rule in
  `email.md`). Recommended: a separate sending domain or at least subdomain per stream, for
  example `news.arknox.in`, never the domain used for password resets, with its own SPF,
  DKIM (2048 bit) and DMARC (start `p=none` with reports, then `quarantine`). Suggestion: also a
  separate IP only if the volume justifies it; at our size, a shared pool of a good provider
  is better than a cold dedicated IP.
- New domain and IP warm up: first campaigns go to the most engaged and the smallest groups,
  rising by the ramp in section 12.
- Large mailbox providers require, for bulk senders, authentication, a low complaint rate
  (keep well under 0.1% and never reach 0.3%) and one-click unsubscribe. Confirm the current
  rules of each provider at build time, as they change.
- A plain from name and address that recipients recognise, a monitored reply-to, a postal
  address and the same sender every time.
- Monitoring: the provider's reputation dashboards and Google Postmaster Tools for the
  marketing domain, checked by the Owner or the staff member monthly (a reminder card).
- Blocklist checks are manual in Phase 1.

### 11.1 What the choice of SMTP provider changes (still undecided)

| Question | Why it matters here |
| :--- | :--- |
| Delivery events (bounce, complaint, delivered) by webhook or API | With plain SMTP only, we see nothing after the handover: no hard bounces, no complaints. Section 12 cannot work without them. A provider with webhooks (or a bounce mailbox we can read) is required for Phase 1. |
| Complaint feedback loops with the mailbox providers | Needed for complaint rate; a good provider forwards them. |
| Suppression handled by the provider | Helpful as a second safety net; but ours stays the main list, since consent and suppression must survive a change of provider. |
| API or SMTP | Per-message data (headers like `List-Unsubscribe`, tags, our delivery `pid` for matching events) is easier by API; SMTP can carry headers too. The current mailer is SMTP; the campaign sender may need an API path. Architect decides. |
| Separate streams or sub-accounts | Isolates reputation of marketing from account mail. |
| Price and free tier | Marketing volume pricing per thousand mails, monthly minimums, overage; free tiers are small. Cost control (section 12.3) depends on this. |
| Rate limits and throttling control | Per-second and per-hour caps; we need our own throttle either way. |
| Data location and privacy terms | EU recipients; a data processing agreement is needed. |
| Dedicated IP availability and warm-up help | Only if volume grows. |
| Link and open tracking switches | We need to be able to switch them off by stream. |
| Authentication per domain | Several sending domains and DKIM keys for the streams. |
| Whether it allows our content | Some providers ban purchased lists or require proof of opt-in; ours is opt-in. |
| Lock-in | Keep our consent and suppression lists in our own database, so changing provider changes only the connection. |
| Reliability and support | Email fails on festival mornings; one incident can ruin the day. |

Current connection records hold only host, port, encryption, username and password, with
"last send ok". Webhook intake means a new, signed public endpoint (section 12.2) and a new
security review. If the provider is chosen late, Phase 1 cannot go to real clients; it can
only run in test.

## 12. Caps, cost control and safety

### 12.1 Sending caps (settings, Owner only)

| Setting | Default (to confirm) |
| :--- | :--- |
| Campaign sending on or off (master switch) | Off until the Owner turns it on |
| Daily marketing limit (all campaigns) | 500 a day, in Phase 1 |
| Hourly limit | 150 an hour |
| Per receiving domain limit | 20 an hour for any single domain such as one big mailbox provider, rising by the ramp |
| Maximum recipients in one campaign | 2,000 in Phase 1 |
| Ramp-up | First campaign to the smallest slice, then doubling if bounce and complaint stay low |
| Per person frequency | One marketing mail per 3 days; no more than 4 in 30 days |
| Monthly budget cap | Owner enters an amount and currency; sends stop at the cap |

The queue used for campaign jobs is a separate queue with its own dispatch rate, so campaigns
can never starve account mail, and a throttle in the queue enforces the hourly limit. The
daily limit counts rows, not clock.

### 12.2 Bounces and complaints

- Hard bounce (mailbox does not exist, domain does not exist): address suppressed for marketing
  at once, and flagged on the user's profile for staff ("address bounced"), so someone can ask
  the client for a correct one; transactional mail still tries.
- Soft bounce (full mailbox, temporary refusal): retried until the recipient's cut-off; three
  soft bounces in 30 days suppress marketing until the person confirms the address.
- Complaint (marked as spam): marketing suppressed at once and permanently (until the person
  re-opts in themselves); no message tells them they were suppressed. The Owner sees a count,
  not who, unless the user's profile is opened.
- Unsubscribe: handled as consent withdrawal; reason not asked.
- Events arrive as a signed provider webhook to a new public endpoint (signature checked,
  timestamp window, unknown events answered with 404 or ignored, replays harmless). The event
  names the delivery by our random delivery `pid`, never by a row number. Events update the
  delivery row and the suppression list inside the same transaction.
- Auto-stop: pause the campaign and the master switch for the stream if, over the last 200
  sends or the last 24 hours (whichever has more data), hard bounces exceed 2%, complaints
  exceed 0.1%, or the connection rejects more than 20% of attempts. A pause needs the Owner
  to look and press Resume, with a note. Numbers to confirm with the provider's own rules.

### 12.3 Cost control

- The approval screen shows the audience size, the estimated cost (audience times the
  provider's per-mail price, set in settings) and the month's spend so far.
- Each campaign has a cost line recorded when done. A monthly total is shown on the
  Campaigns page.
- Nothing sends over the monthly cap; the Owner can raise it with the 2FA code.
- Costs for SMS and WhatsApp (section 16) are counted per message in the same tables, in the
  currency the provider charges; money in minor units with its code, as elsewhere.

### 12.4 Tracking

- Default: no open tracking (no pixel), because it is unreliable (mailbox providers fetch
  images in advance) and a privacy concern in several countries.
- Click counts: the links go straight to the target; counts come only from the destination's
  own analytics tags or from an aggregate redirect with no per-person log. Default: aggregate
  only, no named click list. The lawyer confirms.
- Reports show: planned, sent, delivered, bounced, complained, unsubscribed, expired,
  skipped (and why). No per-person engagement score in Phase 1.

## 13. Navigation

Our own placement; suggestions are marked.

- **Admin rail**: a new item **Campaigns** (Hugeicons stroke-rounded, for example a megaphone
  or gift icon from the free set), shown to people with the campaign permission. Inside: tabs
  `Calendar`, `Campaigns`, `Festivals`, `Assets`, `Audience and consent` (counts and the
  suppression list), `Settings` (link to the settings page). Mobile: the rail opens a menu
  as for the other items.
- **Admin Settings > Email**: unchanged screens; the Marketing purpose row gets a short line
  "Used for campaigns" and a warning if no marketing sender is on. Campaign limits live in a
  new card in Campaigns > Settings, not in Email, because they are about content and cost, not
  the server. The connection stays in Email. (Suggestion S4: an alternative is one place only,
  Settings > Email > Marketing; I recommend Campaigns > Settings for limits and Email for the
  server.)
- **Admin Home needs-attention list**: dates missing, campaign waiting approval (Owner),
  campaign auto-paused, marketing connection failing.
- **Client panel**: Account > Mail preferences (new small page; birthday switch moves here from
  Profile, and Profile keeps a link). A one-time calm card on the dashboard for clients who have
  made no marketing choice. Nothing else is added to the panel.
- **Public pages (token, no sign-in)**: unsubscribe confirmation and preferences, under a
  path that contains no ids, in the person's language with right to left for Arabic. English
  public URLs stay as they are; other languages under `/<lang>/` as the project rule says.
- **Operations** screen: marketing sends show as a separate kind with failed counts.

## 14. Roles and permissions

Existing staff roles are Owner, Support and Finance with a matrix. Proposed new permissions
(names are placeholders for the Architect):

| Permission | Owner | Support | Finance | Notes |
| :--- | :--- | :--- | :--- | :--- |
| View campaigns and calendar | yes | yes | yes | counts and reports, no names |
| Edit festivals, texts, assets, drafts (`campaigns_write`) | yes | optional (Default: yes for the designated person) | no | |
| Approve and schedule (`campaigns_approve`) | yes | no | no | needs 2FA code; author is not the approver unless self approval is on |
| Pause or cancel | yes | yes (stop only) | yes (stop only) | anyone on duty can stop a bad send; only the Owner resumes |
| See named recipient lists and suppression entries (`campaigns_audience`) | yes | no | no | personal data; each view audited |
| Change limits, switches, provider settings, country rules | yes | no | no | 2FA code |
| Enter consent with proof, or remove a suppression | yes | no | no | needs reason and proof; complaint suppressions cannot be removed by staff, only by the person re-opting in |
| Confirm festival dates | yes | optional (second person) | no | |

Suggestion S5: a fourth staff role "Marketing" with write only, no approval, rather than
overloading Support; the Owner decides. With one Owner and a small team, "author and approver
must differ" is likely impossible; the self approval setting then shows a stricter second
confirmation ("I have read the Arabic and Hindi text") with an audit entry.

Client-side: a client can see and change only their own preferences; checks ownership on each
request; no id appears in a URL.

## 15. Settings (summary)

| Setting | Who | Default |
| :--- | :--- | :--- |
| Campaigns master switch | Owner | Off |
| Countries allowed for campaigns | Owner | India only, until the lawyer confirms others |
| Country rule table (festival, offset, hour, languages) | Owner | By festival |
| Country to time zone table | Owner | Filled with one zone per country |
| Daily, hourly, per-domain limits; monthly budget; frequency per person | Owner | Section 12.1 |
| Auto-stop thresholds | Owner | Section 12.2 |
| Allow emoji in subjects | Owner | Off |
| Sign with a person's name; the name and role | Owner | Team name only |
| Allow self approval | Owner | On while there is only one Owner, with the extra confirmation |
| Link allow list | Owner | Our own domains |
| Provider cost per mail (and per SMS and WhatsApp later) | Owner | Entered when the provider is chosen |
| Require test per language before submit | Owner | On |
| Website decoration (section 18) | Owner | Off |

## 16. Messages: SMS and WhatsApp (later phase, not Phase 1)

- Official routes only: for WhatsApp the official WhatsApp Business Platform (through Meta
  or an approved partner); for SMS a licensed provider. No unofficial WhatsApp tools, no
  personal numbers, no scraped contact lists.
- Consent: a separate recorded opt-in per channel and per purpose, in the language, with a
  clear wording ("Receive festival greetings on WhatsApp"), not bundled with email. Withdrawal
  by replying STOP, by a link, and in the preference page. The existing phone number on a
  profile (with its country) is for account use; it is not consent for marketing.
- WhatsApp: a marketing message outside a 24-hour customer-initiated window must be a
  pre-approved template, with a category (marketing, utility, authentication). Templates need
  review by Meta and one per language; the festival text lives in the template, and variables
  carry only the name. Quality rating and opt-out signals affect the sending limits; a poor
  rating throttles or blocks the number.
- SMS: in India registration of sender ID and templates on a DLT platform and honouring
  do-not-disturb preferences are mandatory; other countries have their own sender-ID and
  consent regimes; some do not allow marketing SMS at night or at all. Per-country rules table.
- Cost: both are paid per message, price depends on country and category and is changed by
  the provider; the price list is entered in settings, and the approval screen shows the
  estimate. A WhatsApp marketing message is far more costly than an email; keep it to a
  few festivals and an opted-in list, with a hard monthly budget.
- Same flow: campaign, per channel text, approval, schedule at local hour, caps and cost,
  bounce (delivery failure and blocked numbers) handling, audit. Channel is a field on the
  campaign delivery, so email Phase 1 is built without painting ourselves into a corner.
- Each channel text is short (SMS around 160 characters in GSM, much less in Hindi or Arabic
  because those are encoded as Unicode: about 70 characters per segment; a long message costs
  more segments), so the preview shows the segment count and cost.
- A separate approval for the template with the lawyer's check.

## 17. Audit log

Written, with the actor, time, campaign or festival `pid` and a short fixed code (no recipient
addresses, no message text; hash of content instead):

- Festival created, edited, switched on or off, retired.
- Occurrence added, date changed, confirmed (with source note).
- Country rule and country to time zone table changed.
- Asset set created, approved, replaced.
- Campaign created, edited, test sent (who, to whom is the staff member themselves, language),
  submitted, approved (with content hash), rejected (with reason), scheduled, started,
  paused (by whom or by the system with the rule that fired), resumed (with note), cancelled,
  finished (counts).
- Settings changed (limits, thresholds, switches), each with the old and new value.
- Named recipient list viewed or exported; suppression entry viewed.
- Consent entered by staff with proof; suppression removed by staff, with reason.
- Auto-stop fired, with the numbers that caused it.
- Provider webhook secret changed.
- Client consent and withdrawal are written to the consent history (not to the staff audit log),
  and visible to the client.

## 18. Website decoration (separate small switch)

The idea: festive effects on the public site (a light lamp border, snow, lanterns, a banner
strip) during a festival.

- It is a separate switch, off by default, in Campaigns > Settings. It is independent of
  email: the site can be decorated with no email and email can go with no decoration.
- It reads the same festival calendar: when a festival's occurrence is within the "show from"
  and "show until" days set for the country, and a decoration asset exists, the site shows it.
  No date is written in the site code; the site reads a small public read-only answer
  ("current decoration: festival key, asset URLs, until") from the API, cached.
- It never blocks reading: no autoplay sound, respects the visitor's reduced-motion setting,
  low weight (the `preview` and a small CSS or SVG overlay), hidden on slow connections, and
  not on checkout or login pages.
- Country: use the visitor's chosen language or country when known; no personal data is used.
  Otherwise show only global festivals.
- Heavy animation belongs on the public website, not the panel (project design rule), so the
  panel is never decorated except perhaps a single small festival mark in the empty states
  (Suggestion S6, off by default).
- Public website work waits behind the build order (sign in, sign up, dashboard first; the
  public site last) and needs the SEO specialist's review; Phase 1 has no website decoration.

## 19. Jobs

| Job | Trigger | What it does |
| :--- | :--- | :--- |
| `campaigns.calendar_check` | Daily run | Warns about festivals with no confirmed date in the next 60 days; makes Home items |
| `campaigns.plan` | At approval and again by the daily run | Builds delivery rows (one per recipient, UTC send time), skipping the ineligible; counts for the report |
| `campaigns.release` | Daily run | Hands deliveries due in the next 24 hours to the campaign queue with their "not before" time |
| `mail.campaign_send` | Cloud Tasks (scheduled) | Names one delivery by `pid`; re-checks everything in section 5; builds the language version; sends via the marketing sender; records the result. Carries no personal data |
| `campaigns.guard` | After each batch of events and in the sweep | Computes bounce and complaint rates and pauses when over |
| `campaigns.events` | Provider webhook | Writes delivery events, suppression, and consent changes |
| `campaigns.close` | Daily run | Marks finished campaigns; expires deliveries past their cut-off |
| `campaigns.cleanup` | Daily run | Deletes delivery rows older than their retention; never deletes suppression or consent |

Keys are dated or carry the campaign pid. Handlers are idempotent. Failure codes are fixed
(`consent_missing`, `suppressed`, `no_text`, `campaign_paused`, `window_closed`,
`mail_send_failed`, `cap_reached`) and shown translated in Operations; message text and
addresses never go into `last_error`.

## 20. Phased plan

| Phase | Scope | Not included |
| :--- | :--- | :--- |
| 0. Before building | Owner decisions D1 to D12; lawyer's review of consent text, footer, unsubscribe and the country list; SMTP or API provider chosen with webhooks; marketing subdomain with SPF, DKIM, DMARC; staff roles | |
| 1. Email, 5 festivals, manual approval | Festival and occurrence records, country rules; calendar screen; campaign draft, preview (en, hi, ar), test send, approval with 2FA, scheduling at local hour, caps and auto-stop, consent record and sign-up checkbox, mail preferences page, one-click unsubscribe, suppression list and bounce and complaint intake, audit; five festivals (Default list: New Year, Christmas, Diwali, Eid al-Fitr, Holi, chosen because the first three languages and a mixed client base are served; Owner may swap) | SMS and WhatsApp, offers, personal project line, website decoration, per-person festival choice (only the topic switch), more languages, named click reports |
| 2. Better personal, more festivals | Festival group choice per person (S3), optional offer and holiday note blocks, "client since" line, more festivals and countries after lawyer confirms, time zone choice in profile, A/B subject lines only on opted-in sample, brand layout offered to transactional mail (S1) | |
| 3. Messages | WhatsApp templates and SMS per country, channel consent, per-message cost, same approval and caps | |
| 4. Website decoration | The decoration switch following the calendar | |

Order of work inside Phase 1: lawyer and provider choice and the asset kit run in parallel
with design; then database (festival, occurrence, country rule, consent, suppression,
campaign, delivery, asset set), then backend, then wireframes approved, then screens.

First realistic live date: not 2026. A first test campaign can run on staff addresses
within a week of the build; the first real send should be a small, nearby festival for a
small slice (for example 50 consented clients) to warm up the sending domain.

## 21. Wireframes needed (text, shown to the user one by one for approval)

1. Campaigns > Calendar (90-day view with states and missing dates).
2. Festivals list and festival editor (names per language, date rule, country rules, asset set).
3. Occurrence editor (date, source, expected or confirmed).
4. Campaign editor (language tabs, message limits, optional block, audience with counts and
   exclusion reasons).
5. Preview and test send (three languages, light and dark, images off, plain text).
6. Approval screen (summary, send plan, cost, cap check, approve, reject, 2FA).
7. Campaign progress and report (counts by country, stop and resume, events, auto-stop notice).
8. Campaigns > Settings (limits, thresholds, switches, time zone table, link allow list).
9. Audience and consent (counts, suppression list with permission, consent by proof dialog).
10. Asset set editor (upload, alt text per language, colours, licence and reviewer, state).
11. Client panel: Account > Mail preferences, and the dashboard consent card.
12. Public unsubscribe and preference pages (token) in LTR and RTL.
13. Sign up: the marketing checkbox row (small change to the existing screen).
14. The mail layout itself (text drawing in section 8.1, plus an Arabic mirror) for approval, as
    it becomes the official brand mail structure.
15. Phase 3 only: message templates preview (WhatsApp and SMS). Phase 4 only: decoration card.

## 22. Suggestions (accept or refuse)

| # | Suggestion | Why |
| :--- | :--- | :--- |
| S1 | Build a shared branded mail layout now and use it for campaigns; move transactional mail onto it later, if the Owner likes it | The present mails are plain text-like HTML; a branded base is needed anyway and gives one structure |
| S2 | Move the birthday switch into the new Mail preferences page and treat the birthday wish under the same consent rules (lawyer to say whether it needs marketing consent) | One place for all choices; the birthday wish is now sent as general mail with no consent record |
| S3 | Let each client pick the festival groups they celebrate; greet only those | The most personal, never presumes belief, fewer complaints |
| S4 | Limits and content in Campaigns > Settings; server in Settings > Email | Keeps cost and content next to the campaign |
| S5 | A "Marketing" staff role that writes but cannot approve | Least privilege |
| S6 | Skip decorating the panel; only the public site can get decoration, later | Panel stays calm and fast |
| S7 | Shorter path: a "Repeat last year" button on the calendar copies last year's campaign (texts, picture, rules) to this year's occurrence, so the yearly work is checking, not writing | Cuts effort each year |
| S8 | Ask for marketing consent inside the sign-up and also on first panel visit once, so the list grows lawfully from day one | Today no client has consented |

## 23. Open decisions for the owner

| # | Decision | Recommended default |
| :--- | :--- | :--- |
| D1 | Is a lawyer engaged to confirm consent, footer, unsubscribe and countries before Phase 1 goes live? | Yes; no real send until confirmed |
| D2 | Which countries get campaigns in Phase 1? | India only; add others after the lawyer confirms |
| D3 | Which five festivals in Phase 1? | New Year, Christmas, Diwali, Eid al-Fitr, Holi (change if the client base differs); the owner or staff confirm that the languages and the clients' countries justify each |
| D4 | SMTP provider, with webhooks for bounces and complaints | A transactional and marketing provider with webhooks and separate streams; decide before Phase 1; with plain SMTP only, no live campaign |
| D5 | Marketing sending domain | `news.arknox.in` (already planned), with its own SPF, DKIM, DMARC |
| D6 | Existing clients without consent: ask by card, or never mail them | Ask once by the dashboard card and mail only those who agree |
| D7 | Greeting for everyone in the country, or only the festival groups they tick | Phase 1 country-wide for consented people; Phase 2 their choice (S3) |
| D8 | Digits in Arabic mail: Latin or Arabic-Indic | Latin, as in documents today |
| D9 | Offer or reminder in the greeting | None in Phase 1; one optional offer or holiday note in Phase 2; never payment reminders |
| D10 | Who approves | The Owner, with a different author where possible; self approval allowed with a second confirmation while a single Owner exists |
| D11 | Limits | 500 a day, 150 an hour, 20 an hour per receiving domain, one mail per person per 3 days; monthly budget set by the Owner |
| D12 | Auto-stop thresholds | Hard bounce 2%, complaint 0.1%, rejects 20% |
| D13 | Missing language | Skip the person; do not send English instead |
| D14 | Emoji in subject | Off |
| D15 | Open and click tracking | No open tracking; aggregate clicks only |
| D16 | Personal line "client since" and a project name in the message | "Client since" in Phase 2; project name stays off |
| D17 | Who makes and reviews the pictures and the Hindi and Arabic text; budget for community review of religious and cultural images | Owner names a reviewer per festival; no deity or sacred text images |
| D18 | Phase 3 channels: WhatsApp first or SMS first | WhatsApp for clients who already use it with us, SMS only where legally simple, after email works |
| D19 | Website decoration | Phase 4, off by default, separate switch |
| D20 | Retention periods for consent and delivery records | Consent and suppression: as long as the relationship plus the lawyer's period; delivery: 13 months |

## 24. Decisions

None recorded yet. Add each answer here with its date when the user decides.
