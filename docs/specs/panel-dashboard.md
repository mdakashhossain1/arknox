# Panel shell and Home

Status: redesigned 2027-01-02 (approved Option 1: No-Sidebar Top Bar + "All tools" Mega-Menu + Progressive Home Dashboard + `coss ui` parity with `apps/admin`, including `toast.tsx` / `toastManager`). Supersedes the 2026-12-13 Harbor layout (warm beige stage + full dashed product map). Planned products appear inside the tabbed "Discover Arknox" spotlight and the searchable "All tools" mega-menu, marked "Soon", not clickable, no dates.

## Who and why

| Who | Job |
| :--- | :--- |
| New owner (sign up creates one organization, named after them) | Get from sign in to a working API call. |
| Owner or admin | Manage keys and the organization name; later, run products. |
| Member | See which organizations they belong to and keep their own account. They cannot manage keys or rename. |

Every concept has to show "one account, many products" and stay honest while only the API
key feature exists. None shows a chart, a count of things that do not happen yet, or sample data.

## Common to all three

- One account menu (the person's initial, top end): name, email, Account, language, theme
  (system, light, dark), sign out.
- Find (Ctrl K or Cmd K, and a visible button): places, actions, your organizations, key
  names of the current organization. It searches only what the panel has already loaded.
- The organization is in the address (`/o/<pid>/...`), so two tabs can hold two organizations.
- Visual language of auth design B: warm off-white stage, white surfaces, dark ink headings,
  orange for the main action, about 10px radius. No left sidebar in any concept.

## Concept 1: Harbor

**Signature: one map, two sizes.** Every product has one fixed place on Home, in three
groups: Communicate, Build, Run. Inside a product the same map shrinks to a strip under the
top bar, in the same order. There is one navigation to learn.

```
 (A) Arknox    Asha Studio v                 [ Find  Ctrl K ]     (AS)
 ----------------------------------------------------------------------
   Good morning, Asha
   +----------------------------------------------------------------+
   | Start here          (v) Verify email                           |
   |                     ( ) Create an API key     [ Create key ]   |
   |                     ( ) Make your first call                   |
   +----------------------------------------------------------------+

   Communicate     [ Email - planned ]  [ WhatsApp - planned ]  [ SMS OTP - planned ]

   Build           [ API keys  ->    ]  [ Automation - planned ]
                   [ No keys yet     ]  [ PDF tools - planned  ]
                                        [ Website builder - planned ]

   Run             [ Booking - planned ]  [ Projects - planned ]
```

- **Products:** open a place on the map; the strip moves you sideways; the Arknox mark returns Home.
- **Organizations:** the name beside the mark. Switching reloads the whole map for it.
- **New module:** it takes its planned place. The place gains one real line of state.
- **Phone:** the groups become one list. Inside a product the strip becomes a back link to
  Home. Bottom bar: Home, Find, Account.

## Concept 2: Strata

**Signature: you can see the level you are changing.** The header is three stacked bands:
You, Organization, Product. Each band holds its own switcher and its own settings. There is
no general Settings page.

```
 YOU           (AS) Asha Sharma                  Profile  Security  Sign out
 ORGANIZATION  Asha Studio v (Owner)             Name  Billing (planned)
 PRODUCTS      [Home]  API keys   + planned                    [ Find ]
 ----------------------------------------------------------------------
   +-- You ------------------------------------------------------+
   | Email verified                           Change password    |
   +--+-- Asha Studio -----------------------------------------+-+
      | Owner                                      Rename      |
      +--+-- API keys ---------------------------------------+-+
         | No keys yet                        [ Create key ] |
         +---------------------------------------------------+
```

- **Products:** tabs in the third band. More than fit go under "All products".
- **Organizations:** the switcher in the second band.
- **New module:** a new tab, with its settings inside it.
- **Phone:** the bands fold to one line, "Asha Studio / API keys"; tapping it opens a sheet
  with the three levels.
- **Cost:** three bands take height on every screen, and ten tabs get crowded.

## Concept 3: Compose

**Signature: say what you want to do.** The centre of Home is one bar listing actions.
Every module adds its actions to the bar; products are reached by their verbs.

```
 (A) Arknox    Asha Studio v                                      (AS)
 ----------------------------------------------------------------------

                     What do you want to do, Asha?
            +----------------------------------------------+
            | Search or choose an action...         Ctrl K |
            +----------------------------------------------+
              Create an API key
              Rename this organization
              Create an organization
              Change your password

              All products:  API keys   (10 planned)
```

- **Products:** choose an action, or open "All products".
- **Organizations:** the switcher, or type an organization's name in the bar.
- **New module:** registers actions and one entry under "All products".
- **Phone:** the bar sits at the bottom, above the keyboard; actions are a list above it.
- **Cost:** people must already know what to ask, and typed actions in Hindi and Arabic need
  their own search words.

## Recommendation: Harbor

- It is the only one where the many products are visible at a glance.
- Fixed places are learned once, work by touch and need no typing.
- It grows from one product to eleven without a redesign, and reads the same right to left.
- From the others it takes the Find bar (Compose) and the rule that a setting lives with the
  thing it changes (Strata).

Its weak point: today only one place is open, so the map depends on planned places. If the
user does not want planned products shown, Home is nearly empty and Compose is the better
choice until a second product ships.

## Harbor: steps

### Entry

1. Sign in opens Home of the organization last used on this device, else the first one.
2. Loading shows the Home outline. If loading fails: one message and Retry.
3. An organization in the address that is not yours: "Not found" with "Go to Home".
4. An ended session opens sign in, then returns to the same address.

### Home and first run

- "Start here" is read from real data: email verified, a key exists, a key has been used.
  It disappears when all three are true. Members see only the email step.
- Unverified email: "Send the email again". The result is the same neutral "sent" message;
  too many requests shows "Try again later".

### API keys (`/o/<pid>/keys`)

1. List: name, key prefix, last used ("Never" if unused). Empty: one line and Create key.
2. Create: name of 2 to 100 characters, then the full key is shown once with Copy and a
   ready test command for `/api/v1/whoami`. Closing asks "Have you copied it?".
3. After the call, "Check again" shows the last used time and completes "Start here".
4. Revoke: a dialog names the key and says apps using it will stop working.
5. Failures: invalid name stays in the form; role lost (403) reloads organizations and
   explains; an already revoked key refreshes the list; rate limit and network errors keep
   what was typed.
6. Members: the place on the map says "Owners and admins manage keys" and does not open.

### Organizations

- Switcher: each organization with your role, "Organization settings", "New organization".
- New: name, create, land on its Home. Rename: owner or admin only; others see the name
  read only.

### Account (`/account`)

- Profile: photo, name (2 to 100 characters, no `<` or `>`), email (shown, not editable) and
  phone. See "Account profile: photo and phone" below.
- Password: current and new (10 to 128). A wrong current password is shown on that field;
  too many attempts says to try later. Success signs out other devices, and says so.
- Sign out this device, or everywhere (asks first).

### Account profile: photo and phone

Approved 2026-12-21.

```
┌ Profile ─────────────────────────────────────────┐
│ ( AS )  [ Upload photo ]  [ Remove ]              │
│         PNG or JPG, up to 2 MB. Only you see it.  │
│ Name      [ Asha Sharma                 ]         │
│ Email     asha@studio.com  (cannot be changed)    │
│ Phone     [ IN +91 ▾ ][ 98765 43210     ]         │
│           Not verified. Used only to reach you.   │
│ [ Save ]                                          │
└───────────────────────────────────────────────────┘
```

Decisions:

- The photo saves as soon as a file is chosen, apart from Save. Remove shows only when there
  is a photo and takes effect at once. The account menu shows the photo in place of the
  initial.
- Only the person sees their photo; staff do not, for now. It is read through the session
  (`GET /api/v1/auth/current/avatar`) into an object URL, so it has no address of its own.
- PNG or JPEG, up to 2 MB and 1,024 pixels a side. The panel turns the photo the way the camera
  held it, scales it down and encodes it again before sending; the server still strips JPEG
  APP1 (EXIF, XMP) and other metadata segments, keeping only JFIF, an ICC profile and Adobe's
  colour flag before the first scan. It walks each scan's coded data, keeps only the tables,
  restart interval and scans between scans (no `APPn` or comment), and drops everything after
  the first end marker (MPF previews, a second image); a JPEG with no end marker is refused.
  A PNG keeps only `IHDR`, `PLTE`, `IDAT`, `IEND`, `tRNS`, `gAMA`, `cHRM`, `sRGB`, `iCCP`,
  `pHYs`, `sBIT` and `bKGD`; every other chunk and anything after `IEND` is dropped. The file
  name the person had is not sent.
- The phone belongs to the person, not the organization (`client_profiles.phone` stays the
  organization's contact). It is optional, any country, stored in E.164 with the country the
  person picked, never verified (no SMS provider, so no code) and shown as "Not verified".
  An empty number clears it.
- The country list comes from a calling-code table kept in the panel
  (`src/data/callingCodes.ts`) and the API (`src/phone.rs`); names come from
  `Intl.DisplayNames` in the panel's language. The default is the region of the browser's
  language, else none. A leading trunk 0 is dropped, except where national numbers keep it
  (Italy, San Marino, Vatican, Côte d'Ivoire, Congo, Gabon). The number field is left to right
  inside right-to-left pages.
- The server refuses a number that is not `+` and 8 to 15 digits under the country's calling
  code (`phone_invalid`) or has no known country (`phone_country`). Profile writes are rate
  limited with their own counters (`too_many_attempts`): one for `PATCH /current` and another
  for the photo's `PUT` and `DELETE`, so one never uses up the other.
- No birth date.

API: `PATCH /api/v1/auth/current {name, phone?, phone_country?}` (phone left out stays as it
is); `PUT /api/v1/auth/current/avatar` (multipart `file`), `DELETE` and `GET` on the same
path, signed-in person only, the photo sent inline with `nosniff`, `private, no-store` and a
sandbox CSP. `GET /api/v1/auth/current` gains `phone`, `phone_country` and `has_avatar`; no
row number or storage key is returned.

## Screens to build now, in order

1. Shell: top bar, account menu with language and theme, loading, error and not-found states.
2. Home: the map and "Start here".
3. API keys: list, create, shown-once key with test command, revoke.
4. Organization switcher, New organization, Organization settings (name, your role).
5. Account: profile, password, sign out.
6. Find, and the product strip (it matters once a second product exists; build the strip then).

Phone layout, dark mode, right to left and all three languages ship with each screen.

## Navigation

```
Home  /o/<pid>
  API keys               /o/<pid>/keys
  Organization settings  /o/<pid>/settings   (from the switcher)
Account  /account                            (from the account menu)
```

## Rules every page follows (23 Dec 2026)

- A notice above the page belongs to the page it was said on and goes when the person moves on.
  What a form or a button could not do is said beside that button.
- Only the code `forbidden` means the person's role changed. `organization_suspended` has its own
  text and refreshes the organization.
- Digits typed on an Arabic, Persian or Hindi keyboard are read as ASCII in phone numbers, codes,
  amounts, the birth year and transfer references. (The "pay the balance" amount takes ASCII,
  Arabic and Persian digits only.) An amount field keeps the text as typed: a comma before a
  group of digits separates thousands (1,000 or 1,00,000), any other comma is a decimal point
  (1,50), and two decimal points are not a number.
- A project of a store order is shown as "Store order {number}" in the reader's language wherever
  its name appears, from the API's `storeOrder`; a monthly bill's month comes from `billPeriod`.
- After money moves, balance, bills and projects are read again at once and once more two seconds
  later, when auto-pay has run. Closing a payment dialog while the payment is being confirmed does
  not stop the page from following it. Data already read stays on the page while it is read again,
  also after a read that failed, so an open payment dialog keeps what it says.
- A screen that fails to draw shows an error page with Reload. When a release replaced the code an
  open page asks for, the page reloads once by itself.
- An instalment with a part waiting for transfer approval offers no payment until staff decide.
- The payments CSV is offered only when the chosen filter has loaded. Receipts are fetched and
  saved as files; a refusal is said under the button.
- The cart's tax is worked out once, on the sum of the prices, and the total shown is sent with the
  order. If the price changed, nothing is ordered and the new total is shown.
- The website's Buy link uses the current organization, else the first one where the person is an
  owner or admin; without one it says so and offers to create an organization.
- The organization menu lists Projects, Services, Store, Hosting, Balance and Payments, as Find
  does. Organization settings, Billing, links to Balance and Payments.

## Dropped or moved from today's panel

| Today | Change | Reason |
| :--- | :--- | :--- |
| Key tables of every organization stacked on one page | One organization at a time | Clear which organization a key belongs to. |
| Name, email and two sign-out buttons in the header | Account menu | Account actions belong to the person. |
| Floating language menu | Account menu (stays in the sign-in footer) | One place for preferences. |
| Browser confirm box for revoke | Dialog | Translated, and explains the effect. |
| Old `.legacy` styles | Removed | Replaced by coss ui. |
| Side menu "Home, API keys, Settings" (auth spec, "Later") | Replaced by the chosen concept | The sign-in product preview shows that side menu and must be changed to match. |

## Not possible yet (no API)

Activity history, deleting an organization, changing email, a list of signed-in devices.
(Members, invitations and leaving came on 24 Dec 2026: `organization-members.md`.) No screen or placeholder is made for these.

## Suggestions to accept or refuse

1. Show planned products on the map, name only, no dates, not clickable.
2. Put Billing in Organization settings and Support under Help in the account menu, instead
   of on the map: they are not products.
3. Offer the `whoami` test command as the last first-run step.

## Image prompts (desktop Home)

Shared by the sample text in them: the person "Asha" is a mock-up name, not product data.

### Harbor

A flat, front-on screenshot of a desktop web application home screen at 1440 by 900, with no browser frame and no sidebar, on a warm off-white background (#f5f3ee), set in the Karla typeface with dark ink text (#15171c). A slim white top bar holds, from left to right, a small burnt-orange (#b84300) logo mark with the word "Arknox", an organization switcher reading "Asha Studio" with a chevron, a wide search button reading "Find" with a "Ctrl K" hint, and a round initial avatar at the far right. Below, centred in a column about 1120 wide, is a large headline "Good morning, Asha", then one wide white panel titled "Start here" with three horizontal steps, the first ticked, the second carrying a solid orange "Create key" button, the third muted. Under it are three horizontal bands labelled "Communicate", "Build" and "Run" in small ink headings at the left edge, each a row of equal square-ish tiles with 10px corners and rounded stroke line icons: Email, WhatsApp, SMS OTP; API keys, Automation, PDF tools, Website builder; Booking, Projects. Only the "API keys" tile is solid white with a soft shadow, an orange icon, an arrow and the line "No keys yet"; all other tiles are flat outlines with dashed borders, grey icons and the small word "Planned". Generous spacing, calm and architectural, like a well-drawn map; no charts, numbers, gradients or illustrations.

### Strata

A flat, front-on screenshot of a desktop web application home screen at 1440 by 900, with no browser frame and no sidebar, set in the Karla typeface with dark ink text (#15171c). The header is three full-width horizontal bands stacked like layers of paper, each slightly lighter than the one above, each with a small uppercase label at the left: "YOU" with an avatar, "Asha Sharma" and links Profile, Security, Sign out; "ORGANIZATION" with a switcher "Asha Studio", an "Owner" tag and links Name, Billing (planned); "PRODUCTS" with a selected "Home" tab, an "API keys" tab, a muted "Planned" tab and a "Find" button at the right. The body, on warm off-white (#f5f3ee), shows three large white cards nested like terraces, each indented further than the one above: "You", with "Email verified" and "Change password"; "Asha Studio", with "Rename"; and "API keys", with "No keys yet" and a solid burnt-orange (#b84300) "Create key" button. Thin borders (#dcdfe4), 10px corners, soft short shadows, rounded stroke line icons; no charts or numbers.

### Compose

A flat, front-on screenshot of a desktop web application home screen at 1440 by 900, with no browser frame and no sidebar, on a warm off-white background (#f5f3ee), set in the Karla typeface. A nearly invisible top bar holds a small burnt-orange (#b84300) logo mark with "Arknox" and an "Asha Studio" switcher at the left and a round initial avatar at the right. In the upper middle, a very large dark ink (#15171c) headline reads "What do you want to do, Asha?". Under it is one wide white input, about 720 wide and 64 tall, with an orange focus ring, a rounded search icon, the placeholder "Search or choose an action" and a "Ctrl K" hint. Below the input, a single white list with 10px corners shows four rows with rounded stroke line icons: Create an API key (highlighted with a pale orange tint), Rename this organization, Create an organization, Change your password. A small quiet line beneath reads "All products: API keys, 10 planned". Very large amounts of empty space; no cards grid, charts, numbers or illustrations.
