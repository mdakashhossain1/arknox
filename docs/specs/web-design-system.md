# Website design system (apps/web)

Direction: "The Registered House", a calm, ledger-like corporate look for government and private buyers. Light mode is the review target; dark mode keeps working through the same tokens. Sources: the art-director, motion and performance position papers. Where they disagreed on something not covered by the owner's rule, the lighter option was chosen and is listed under Decisions.

## Tokens (`src/styles/global.css`)

- Paper `--page #faf8f5`, `--surface #f2efe9`, `--line #e4dfd6`, `--ink #10162a`, `--muted #4a5266`.
- Navy `--night #0f1b33`, `--night-deep #0b1426`, `--night-card #16264a`. Accent `--accent #b84300` (text and buttons on light), `--bright #ff7a3d` (on navy), `--tint #fdeee4`.
- Rule: about 70% paper, 20% navy (at most two bands per page plus the footer), 10% orange.
- Shadows: `shadow-card`, `shadow-lift`, `shadow-float` (layered, tinted, never pure black).
- Motion: `--dur-fast 150ms`, `--dur-base 300ms`, `--dur-slow 600ms`; `--ease-out`, `--ease-in-out`, `--ease-spring`. Only transform, opacity, translate, scale and background-position are animated.
- Fonts: Source Serif 4 (display, 500-700) and IBM Plex Sans (text, 400-700), both subset to Latin and the weight range in use, self-hosted from `src/assets/fonts` (19 KB and 18 KB). Hindi uses Noto Sans Devanagari (70 KB) and Arabic Noto Sans Arabic (78 KB), one family per script, loaded only when a page contains those glyphs (unicode-range). Metric-adjusted fallbacks avoid layout shift. Karla, Momo Trust Display and the old Noto packages were removed.

## Components

`SecHead` (eyebrow, serif title with word reveal, lead), `PageHeader` (paper, eyebrow, optional shaped photo), `Photo` (five crop shapes: arch, circle, leaf, squircle, pill; offset tint plate; AVIF and WebP through `astro:assets`; a class-based gradient placeholder with `data-missing-photo` until the file exists), `Marked` (`*word*` becomes `mark.hl`, optional word split), `Tabs` (sliding indicator, keyboard, RTL aware), `Marquee` (real tech stack only), `Stats` (real numbers only), `ContactBand` (the single closing call to action; the footer no longer repeats it), navy `Footer`.
Utility classes: `card`, `card-hover`, `spot`, `beam`, `icon-tile`, `band-navy`, `dots`, `paper`, `tick`, `eyebrow`, `tilt-stage/tilt-card`, `timeline-line`, `read-progress`, `reveal`, `words`, `parallax`.

## Effects (all inside `prefers-reduced-motion: no-preference`, default state is the final state)

1 word reveal (h2, scroll timeline), 2 highlight underline draw, 3 card lift with layered shadow and icon motion, 4 spotlight glow (fx), 5 border beam (one per viewport), 6 bento grids, 7 count-up on real numbers (fx), 8 timeline progress line, 9 tabs with sliding indicator (fx), 10 fixed-angle tilt on the hero ledger card, 11 shaped photo parallax and hover zoom, 12 marquee, 13 blog reading progress bar, 14 button shine, 15 cross-document 150 ms fade.
Everything is plain CSS except `src/scripts/fx.ts` (about 1 KB gzipped: spotlight, count-up, tabs). CSP: no `style` attribute and no `<style>`; the script only uses CSSOM `style.setProperty`.

## Component sources (ported to plain Astro and CSS, no React)

- Magic UI (MIT, github.com/magicuidesign/magicui, registry JSON at magicui.design/r): `bento-grid` hover pattern (content lifts, call to action slides in, overlay) became `.tile` in `ServiceTile.astro`; `shine-border` (radial gradient at 300% size, `shine` keyframes, mask-composite border) became `.shine`, used on service tiles, certificate cards, blog cards, the founder card and the About ledger; `border-beam` was already ported as `.beam`.
- shadcn/ui patterns (MIT): accordion with plus/chevron toggle and open state (`FaqItem.astro`), card, badge.
- Tailark blocks were checked: the registry now needs a paid plan, so none of its markup was copied; the bento, split, team, stats and footer layouts are our own composition.
- Aceternity and 21st.dev: nothing copied (spotlight, tilt and glare already exist as `.spot` and `.tilt-card`).
- New components: `ServiceTile`, `CertCard` (ID-card style with perforation and verify link), `FounderCard`, `FaqItem`. Restyled: process steps (connected rail with a travelling dot), Stats (icon, gradient number, grow rule), About facts ledger, contact channel cards, blog cards (padded cover, category chip, tags, reading time), footer (watermark, link underline).

## Budgets

JS: fx at most 2 KB gzipped. CSS: one shared sheet, cap raised from about 20 KB to 23 KB gzipped (now 22.1 KB) for the ported component styles listed under Component sources. Home HTML gzipped under 35 KB. One eager image per page. Photos at most 3 above 40 KB per page, AVIF and WebP with width and height.

## Decisions

- The home H1 only slides up (transform), it never starts at opacity 0, so the text stays in the first paint and the LCP is not delayed.
- No pointer-tracked tilt or parallax; the tilt is a fixed angle that flattens on hover.
- One font family per script for Hindi and Arabic instead of a serif plus a sans, to stay under 110 KB per locale.
- Photos are AI generated. They are illustrative and are never presented as real people: there is no quote. The founder portrait is the owner's real photo, used with his explicit approval on the Leadership page only (owner direction, 1 Jan 2027: no founder details on home or About) and in the Person JSON-LD of that page (`founder-portrait` 3:4 and `founder-square`, AVIF and WebP at 480 and 583 px, all under 12 KB). The signature image is not used on the site.
- Founder facts (name, Founder and Proprietor, education, M.Tech topic, story) come from the owner's ARKnox Company Profile PDF. His home address, personal phone, personal email and GST number are not published. The role is shown as Founder and Project Lead. Marketing pages do not say "proprietorship"; the legal pages stay accurate.
- Privacy: no street address anywhere on the site except inside the legal text. The footer, contact page, About facts, JSON-LD (country only), llms.txt and the Markdown pages no longer print the town or district; the home description, home lead and the services FAQ answer say "India". The legal pages (privacy, terms) still contain the old address text; they need the lawyer's wording and were not changed.
- The About page keeps the mission, vision and journey texts, the five values and the dated registrations. The sustainability, expertise, why-us and teamwork essays were cut as generic filler (their message keys remain).
- Portfolio shows the six services as a card grid while there are no real projects, instead of an empty page.
- Hidden pages (`cloud-solution`, `website-builder`) keep their noindex flags and were not restyled.

## Photos expected in `src/assets/photos`

hero-team (4:5), service-mobile, service-web, service-cloud, service-desktop (4:3 or 4:5), process-meeting (3:2), about-panorama (21:9), support-desk (3:5 and 4:3). Names are matched by file name without extension.

## Positioning, Leadership and Government (1 Jan 2027)

- Audiences: startups and SMEs, enterprises, government and public sector, international clients (`WhoWeServe`, data in `audiences` in `src/data/site.ts`). Only capabilities from the Company Profile and the specs are claimed. No turnover, client counts, logos, awards or testimonials.
- Navigation: Solutions (services mega menu), Who we serve, Resources, Company, Contact (`NavMenu`). Leadership is not in the header; it is linked from the footer Company column and a small card on About. The footer is a mega footer: Solutions, Who we serve, Resources, Company, then Contact and Policies.
- `/leadership`: portrait, name, Founder and Project Lead, education from the profile, next to the four certificate cards with Verify links. The Person node and `founder` on Organization are only emitted there (`founder` prop on `Base`). `/ceo` redirects to it.
- `/enterprise-and-government` (sections `#enterprise`, `#international`): procurement facts with verify links (no GST number), how an engagement runs (profile section 8), security practices (mandatory staff 2FA, audit log, daily backups, Mumbai hosting, HTTPS, from `deploy-state.md` and `admin.md`), international notes, tender call to action.
- `/capability-statement`: printable A4 page ("Print or save as PDF" button). Owner data lives in `src/data/capability.ts`: `gstin`, `gemSellerId`, `supportResponse`, `pastPerformance`. Empty values print no row; the page is `noindex` and out of the sitemap until `capabilityReady` is true.
- Contact: topic "Tender / RFQ" (`/contact?topic=tender` preselects it). The API accepts a fixed list of services, so the form sends `Other` with the message prefixed `[Tender / RFQ]`; add the value to `SERVICES` in `apps/api/src/contact.rs` to send it as a topic.
- Open facts to confirm: GST invoicing wording (tax rules wait for the CA), "hosted in Mumbai" (matches `deploy-state.md`), support response times (none published).

## Benchmarks

Looked at on 1 Jan 2027, one line per decision.

- Who we serve as four audience cards, size-based rather than industry-based (we have no industry case studies): Zoho splits by company size (small business, mid-market, enterprise); Infosys public sector pages.
- A dedicated government page with registrations and a contact route instead of price lists: AWS "how to buy" and Public Sector Contract Center; Infosys public sector overview.
- Trust strip and verifiable certifications with a link to each issuer: Cloudflare Trust Hub and compliance resources.
- Capability statement as a plain printable document, with GeM seller profile fields (MSME verification, registration certificates, financial and technical details) as the checklist of what buyers ask for: gem.gov.in vendor validation policy and seller guide. GeM publishes no capability statement template.
- Leadership on one page, away from the main navigation, beside company proof: Infosys, TCS and Cloudflare keep leadership under a Company group.
- Mega footer with Solutions, Who we serve, Resources, Company and policies: AWS, Zoho and Infosys footers.

## Shadcnblocks Pro blocks

Licence: Shadcnblocks Pro lifetime, single user. The repository must stay private and the block source must not be redistributed. The API key lives only in `apps/web/.env.local` (git-ignored).

Add a block with `npx shadcn@latest add @shadcnblocks/<id> --overwrite`, then run `node ../../scripts/port-block.mjs <file>` from `apps/web`. The codemod fixes the cn import, container, colour tokens, logical classes, Hugeicons and CDN images. Text, photos and links are passed in as props from Paraglide. Blocks render without a client directive, so no React JS ships.

| Block ID | Used for |
| :--- | :--- |
| footer19 | Site footer |
| hero192 | Home hero and the compact page header |
| trust-strip3 | Registration strip on home |
| feature203 | Who we serve, scope of work |
| services12 | Services on home |
| process1 | How we work |
| feature276 | Reasons, how it works, empty states |
| stats5 | Facts on home |
| compliance5 | Registrations and documents |
| cta10 | Contact and government bands |
| blog14 | Blog, portfolio and store lists |
| faq7 | FAQ sections (native details) |
| timeline10 | About timeline (static rewrite) |
| about1 | About intro (rewritten in block style) |

Hand-written in block style because no block fits: `service-detail`, `team-profile`. The header keeps its own menu; navbar3 needs Radix and inline styles, which the CSP forbids.
