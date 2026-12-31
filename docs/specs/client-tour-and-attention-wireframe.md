# Wireframes: client first-time tour and the attention strip

Status: draft for the owner. Nothing is approved. Copy is shown as message keys; each key gets en, hi and ar in the same change.

## 0. What exists today (panel)

- Home (`pages/Home.tsx`): greeting, `StartHere` (API-key steps, suits developers), `ProductMap` tiles.
- Top bar: organization menu (Projects, Services, Store, Hosting, Balance, Payments), Find (Ctrl K), bell (`shell/Notifications.tsx`, owners and admins only).
- Account menu: Language, Theme, Help (external link), Support (disabled, Planned), Sign out.
- Empty states use `Message` (icon, title, text) with no button.
- API already has: wallet balances, `billingDay`, `forecast()` and `shortfall()` in the browser, instalments with server-decided `overdue` and `dueOn`, Service `status` and `nextBillOn`, Organization `suspended?`.
- Missing: tour progress, project delivery date, service end date, suspension date, per-user dismissals, an "extend support" link.
- Constraints: money visible only to owners and admins; only `pid` leaves the server; overdue comes from the server's billing day; API returns codes and numbers, not sentences.

## 1. Flow

### Tour
1. After sign-in Home loads, the strip settles, then the tour starts once for a person whose tour record is empty.
2. Skip or Close at any step; Back and Next. Skip counts as done.
3. Each Next saves progress on the server, per user (not per organization, not per device).
4. Account menu gets "Take the tour": replays the whole tour, never changes the "seen" record.
5. Each step has an `id` and a `since` version. The record keeps `seenVersion` and seen step ids. A later release that adds a step shows a small "New" marker and a one-step mini tour once, never the whole tour.
6. A serious modal always wins; the tour waits until the next sign-in.

### Attention strip
1. After sign-in the dashboard asks the server for the organization's attention items; the server decides items, order and dates; the panel only draws them.
2. Top 2 items plus "Show N more".
3. Only two kinds may open a modal: service about to be suspended, payment past due.
4. Dismissal is saved on the server per person and per item (rules in 2.3).

### Owner rule: free support
Free support lasts 3 months after delivery; everything else is optional. The strip shows the end date (formatted with `Intl`) and, when 30 days or fewer remain, an optional "Extend support" link. Never a demand, never red. After the end date the item disappears.

## 2. Wireframes

### 2.1 Home with the attention strip

```
 (A) Arknox   Asha Studio v         [ Find  Ctrl K ]      (bell 2)  (AS)
 ---------------------------------------------------------------------
  Good morning, Asha

  +-- Needs your attention (3) ----------------------------------------+
  | [!] Instalment overdue: Website, 30,000 due 5 Dec      [ Pay now ] |
  | [i] Balance may run short before 1 Jan (INR 1,200 left) [Add money]|
  | [i] Free support ends 14 Mar 2027       [ Extend support ]  [ x ]  |
  |                                          Show 1 more                |
  +--------------------------------------------------------------------+

  Start here ...            (existing, see D8)
  [ Balance ]  [ Projects ]  [ Services ]  [ Store ]  ...   (ProductMap)
```

- Each row: icon, one sentence from a message key, one action, optional dismiss. Actions go to the page that fixes it.
- Keyboard: Tab row by row, Enter or Space on the action, "Show more" expands in place; the strip is a landmark with a heading.
- Loading: one-line skeleton at final height (no jump); the tour waits. Nothing to show: no strip and no "all good" placeholder. Load failure: strip absent, never blocks Home (D9). Member role: no strip.
- Mobile: full width above the greeting, rows stack, action full width, dismiss 44 px, first item plus "Show N more".
- Dark mode and RTL: severity by icon and text, never colour alone; logical spacing; money and dates through `Intl`; project name isolated with `isolate()`.
- Parts: coss ui `Alert`, `Button`, `Collapsible`, `Skeleton`, Hugeicons rounded, existing `surface` card.

Better (recommended, D2): also a one-line version under the top bar on every page for overdue and suspension items (about 40 px), hidden on payment pages. Low-severity items stay on Home only.

### 2.2 Modal, serious cases only

```
+------------------------------------------------------+
| [!]  Your SEO service will be paused on 3 Jan         |
|                                                      |
|  We could not collect INR 6,000 for December.         |
|  Pay by 3 Jan to keep it running.                    |
|                                                      |
|  [ Pay INR 6,000 ]              [ Remind me tomorrow ] |
+------------------------------------------------------+
```

- Kinds: `service_suspension_soon` (within N days, D4) and `payment_past_due` (overdue past grace).
- At most once per sign-in session and once per item per calendar day; never on payment or balance pages; one modal at a time (two items combine into a list); calm tone.
- Focus goes to the primary action; Esc and the secondary button close it (returns next sign-in); focus returns to the strip row. `role="alertdialog"`.
- Pay failure shows the error inside the modal. If a bank transfer is pending approval, the modal does not open.
- Mobile: bottom sheet, primary button full width. Parts: coss ui `AlertDialog`, `Button`.

### 2.3 Items, order, dismiss rules

| # | Kind | Shown when | Severity | Dismiss |
| :-- | :-- | :-- | :-- | :-- |
| 1 | `service_suspension_soon` | Suspension within N days | Serious, modal | Not dismissible; "Remind me tomorrow" only closes the modal |
| 2 | `payment_past_due` | Overdue past grace | Serious, modal | Same |
| 3 | `instalment_overdue` | Server `overdue` is true | High | Not dismissible; goes when paid |
| 4 | `payment_due` | Due in 3 days or fewer | Medium | 1 day |
| 5 | `balance_low` | Balance below next bills | Medium | 3 days; returns sooner if shortfall grows |
| 6 | `service_ending` | Ending within 14 days | Low | 7 days |
| 7 | `support_ending` | Free support ends in 30 days or fewer | Info | Until the end date |

- `instalment_overdue` replaces `payment_due` for the same instalment.
- Dismissals stored on the server as `{ key, until, atSeverity }`; a dismissal ends early if severity rises. An item disappears at once when the cause is fixed. After money moves, reload the strip, and again two seconds later.

### 2.4 The tour

Five steps, all pointing at something visible on Home, so it never changes page.

```
1 of 5                                                   [ x ]
+------------------------------------------+
| (icon) Your balance                        |
| Add money here. Your bills are paid from   |
| it on their due date.                      |
|                                          |
|  [ Skip tour ]        [ Back ]  [ Next ]   |
|   o  o  o  o  o                            |
+------------------------------------------+
       ^ points at the Balance tile
```

| Step | Id | Since | Points at | Keys |
| :-- | :-- | :-- | :-- | :-- |
| 1 | `balance` | 1 | Balance tile | `tour_balance_title`, `tour_balance_body` |
| 2 | `projects` | 1 | Projects tile | `tour_projects_*` |
| 3 | `services_store` | 1 | Services and Store tiles | `tour_services_store_*` |
| 4 | `notifications` | 1 | Bell in the top bar | `tour_notifications_*` |
| 5 | `help` | 1 | Account menu button | `tour_help_*` (names Help and "Take the tour") |

Shared keys: `tour_next`, `tour_back`, `tour_skip`, `tour_done`, `tour_step_of`, `tour_replay`, `tour_new`.

- Next, Back, Skip are buttons; Esc skips; arrow keys move between steps. Replay never writes "seen".
- Target missing (member without money tiles): skip the step silently and recount. Save failure: keep going, retry on the next step. Read failure: do not start (never on a guess). Resize: recompute the highlight.
- Mobile: popover as a bottom card, target scrolled into view, buttons at least 44 px.
- Mini tour for a later feature: one step, no counter, "Not now" and "Show me", shown once; a small "New" `Badge` on the tile and menu item; at most one mini tour per sign-in.
- Dark mode and RTL: restyle with our tokens; popover side logical (start and end); step arrows mirror; Hindi and Arabic text wraps and grows, never truncates. Reduced motion: no animated movement.
- Parts: suggested Driver.js (MIT; the builder must check its licence file and source), fallback a coss ui `Popover` with a hand-made dim layer.

### 2.5 Keyboard and screen reader

- Focus moves into the popover and stays inside; on close it returns to where it was; the dimmed page is unreachable. `role="dialog"` with label from the step title; a polite live region says "Step 2 of 5".
- Strip: a `section` with a heading; each action has a full name ("Pay now, Website, 30,000"); dismiss names its item; severity is read as text.
- If Driver.js cannot manage focus, trap it or announce steps, wrap it with a custom popover or use the fallback. Do not ship a tour a keyboard user cannot finish.

### 2.6 Empty states with a button

```
        (folder icon)
   No project yet
   When we start a project for you, it appears
   here with its payments.
   [ Ask about a project ]    Browse the store
```

| Page | Title key (exists) | New button key | Goes to |
| :-- | :-- | :-- | :-- |
| Projects | `projects_none` | `projects_none_action` | Contact or quotation request (D3) |
| Services | `services_none` | `services_none_action` | Store or contact |
| Balance | `balance_empty` | `balance_empty_action` | Add money |
| Hosting | `hosting_none` | `hosting_none_action` | Contact |
| Notifications | `notifications_none` | none | Note only |

Clients cannot create projects (staff start them from a quotation), so the button asks, never says "Create project". Use the existing `Message` with an `action` slot. Members see only the sentence.

## 3. Data needed from the API

Tour progress (per person):
```
GET /api/v1/auth/current/tour -> { seenVersion, steps: [...], dismissedAt? }
PUT /api/v1/auth/current/tour <- { stepId } | { skip: true } | { markAllSeen: true }
```
The panel holds the step registry; the server stores only what the person has seen and refuses unknown step ids.

Attention (per organization, owners and admins only):
```
GET  /api/v1/organizations/{org}/attention -> Item[]  (sorted, dismissed removed)
POST /api/v1/organizations/{org}/attention/{key}/dismiss { until? }
```

| Kind | Fields |
| :-- | :-- |
| `service_suspension_soon` | `servicePid`, `name`, `suspendsOn`, `owed`, `currency`, `instalmentPid?` |
| `payment_past_due` | `projectPid`, `instalmentPid`, `projectName`, `amount`, `currency`, `dueOn`, `daysLate` |
| `instalment_overdue` | `projectPid`, `instalmentPid`, `amount`, `currency`, `dueOn` |
| `payment_due` | `projectPid`, `instalmentPid`, `amount`, `currency`, `dueOn` |
| `balance_low` | `currency`, `available`, `needed`, `nextBillOn` |
| `service_ending` | `servicePid`, `name`, `endsOn` |
| `support_ending` | `projectPid`, `projectName`, `supportEndsOn`, `extendUrl?` |

Amounts are integer minor units with a currency code; dates are UTC; responses are `private, no-store`; errors are codes only.

New on the server: `deliveredAt` on a project (set by staff; support end is computed from it), service `endsOn` and `suspendsOn`, a per-person dismissal table, a per-person tour record. The server decides items so the strip, emails and staff screens share one rule; compute `balance_low` on the server (D6).

## 4. States

| State | Tour | Strip | Modal |
| :-- | :-- | :-- | :-- |
| Loading | Waits | One-line skeleton | Waits |
| Empty | Starts if new | Absent | None |
| Error loading | Does not start | Absent, quiet retry if repeated | None |
| Error saving | Continues, retries | Error beside the dismiss button | Error inside |
| Member | Shorter (no money steps) | None | None |
| Organization suspended | Not started | One item with the existing suspended text | Not used |
| Offline | Not started | Last read stays | None |

## 5. Message keys (en, hi, ar together)

`tour_*` (plus `tour_replay`, `tour_new`, `tour_mini_title`, `tour_mini_show`, `tour_mini_later`); `attention_title`, `attention_more`, `attention_dismiss`, one sentence key `attention_<kind>` and one action key `attention_<kind>_action` per kind; `attention_support_ending`, `attention_support_extend`; `modal_suspension_*`, `modal_past_due_*`, `modal_later`; `*_none_action`; screen-reader-only keys for severity and the step counter. Hindi and Arabic copy goes to a native reader before launch.

## 6. Decisions for the owner

- D1. Tour library: Driver.js if the licence, focus and RTL check passes, else a coss ui `Popover`. (Recommended: Driver.js first.)
- D2. Strip placement: Home only, or also a one-line version on every page for overdue and suspension. (Recommended: both.)
- D3. Where "Ask about a project" goes: contact link, quotation request form, or wait for Support.
- D4. Suspension rules: how many days before suspension a modal appears, the grace period after due, staff override. The hosting spec still lists this as open.
- D5. Free support: "near" = 30 days or fewer; where "Extend support" goes and its price; who sets the delivery date and whether it can change; per project or per organization.
- D6. Low balance computed on the server (recommended) or the browser forecast.
- D7. Does a skip count as done forever (proposed)? Resume after leaving mid-way, or only from Help?
- D8. `StartHere` (API keys): keep for developers and hide for non-technical clients, or replace by the tour?
- D9. Strip load failure: silent (proposed) or a visible retry line.
- D10. Dismiss durations (1, 3, 7 days, until the end date for support) are proposals.
- D11. Members get no strip and a shorter tour (proposed). Should they see anything about their organization's suspension?
- D12. Existing users at launch: everyone gets the full tour once (proposed), or only new sign-ups.

Not verified: Driver.js licence and keyboard, screen-reader and RTL behaviour; that `ProductMap` has a tile for every tour step. The builder must check both.

## Owner decisions (24 Dec 2026): recommended defaults accepted

D1 Driver.js first (fall back to Popover if the licence, focus or RTL check fails); D2 strip on Home plus a one-line version on every page for serious items; D3 "Ask about a project" opens the website contact page until Support exists; D4 NOT decided: build without the suspension and past-due modals until the hosting rules are set; D5 "near" is 30 days, "Extend support" opens the contact page; D6 low balance computed on the server; D7 skip counts as done, resume only from Help; D8 keep StartHere below the tour for developers; D9 silent on load failure; D10 dismiss durations as proposed; D11 members get no strip and a shorter tour; D12 everyone gets the full tour once. The `support_ending` item waits for `deliveredAt` from project delivery phase 1.
