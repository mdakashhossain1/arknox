# Arknox

Reply to the user in Hindi. Code, commits and docs are in English.

Code is in `arknox-platform` (`apps/api` Rust/Loco, `apps/panel` React, `apps/web` Astro).
The other top-level folders are local references and are never committed.

## Product

Arknox is being built to launch as the user's own platform. Read `docs/product.md` before
planning any feature.

- Keep the business logic that works; give it a new flow, look and security. The old code's
  structure and screen layout are not to be followed.
- The navigation and end-to-end flows are our own design, never a copy of another product.
- Suggest better placement or flow in the wireframe; the user decides. Record each decision
  in the feature's spec under `docs/specs`.

## Public identifiers

A database row number (`id`) never leaves the server: not in a URL, an API response, a form
field, an email or a page, for users, admins or the public. Use the row's random `pid`
(UUID v4); every table whose rows are referred to from outside has one. An unguessable id is
not access control: check ownership on every request.

Build order: sign in, sign up and dashboard first, then legacy features one at a time. The
public website waits.

## Global from the start

Arknox is for every country, not only India.

- No user-facing text is hard-coded. Messages go through Paraglide JS in `apps/web` and
  `apps/panel`; add every supported language in the same change. The API returns error
  codes, not sentences.
- Format dates, numbers and money with `Intl`. Store times in UTC and money in integer
  minor units with its currency code.
- Layout must work right to left: use logical properties (`ms-`, `pe-`, `start`, `end`).
- Do not assume Indian phone numbers, addresses, taxes or payment gateways.
- English public URLs stay as they are; other languages live under `/<lang>/` with hreflang.
- Legal text is not machine-translated; English stays authoritative.

## Team

The main session leads: it gives each agent the context it needs, passes one agent's
findings to the next, and reports to the user. Agents do not talk to each other.

| Step | Agent | When |
| :--- | :--- | :--- |
| 1. Old rules | `legacy-analyst` | The feature exists in the legacy code or a creativlab module. |
| 2. Flow | `product-designer` | A new feature or a changed journey. |
| 3. Design | `architect` | A new module, service or integration. |
| 4. Wireframe | `wireframer` | A new screen or a layout change. Text only; wait for the user's approval before building. |
| 5. Build | `database-engineer`, `backend-builder`, `frontend-builder` | The part of the change each one owns. |
| 6. Test | `qa-tester` | Every change in behaviour or UI. |
| 7. Review | `code-reviewer` | Every change before it is committed. |
| 8. Security | `security-reviewer` | Auth, payments, personal data, uploads or a new public endpoint. |
| Public pages | `seo-specialist` | Anything that changes the public website. |
| Release | `devops-engineer` | CI, hosting, secrets, deploys. |

Fix what testing and review find, then test again. A text or one-line fix needs only
build, test and review; do not start the whole team for it.

## Design

- Icons are always rounded and friendly. Never Bootstrap Icons, Font Awesome or a
  sharp-cornered set; replace such icons in third-party components too.
- The icon set is Hugeicons stroke-rounded: `@iconify-json/hugeicons` in `apps/web`,
  `@hugeicons/react` with `@hugeicons/core-free-icons` in `apps/panel`.
- A wireframe is a text drawing, never a throwaway HTML mockup. Once it is approved, build
  the real screen with ready-made components; the user judges the look there.
- Reuse before writing: in the panel coss ui (`cosscom/ui`) first; otherwise shadcn/ui,
  then shadcn-compatible registries
  (Magic UI, Aceternity UI, 21st.dev). Hand-write a component only when none fits.
- Check a third-party component's licence and source before adding it, and restyle it
  with our tokens.
- Heavy animation belongs on the public website, not in the panel.
