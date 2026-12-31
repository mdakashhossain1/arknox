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

## Budgets

JS: fx at most 2 KB gzipped. CSS: one shared sheet, at most about 20 KB gzipped (now 20.2 KB). Home HTML gzipped under 35 KB. One eager image per page. Photos at most 3 above 40 KB per page, AVIF and WebP with width and height.

## Decisions

- The home H1 only slides up (transform), it never starts at opacity 0, so the text stays in the first paint and the LCP is not delayed.
- No pointer-tracked tilt or parallax; the tilt is a fixed angle that flattens on hover.
- One font family per script for Hindi and Arabic instead of a serif plus a sans, to stay under 110 KB per locale.
- Photos are AI generated. They are illustrative and are never presented as real people: there is no founder portrait (an initial avatar is used until the owner supplies a real photo) and no quote.
- Privacy: no street address anywhere on the site except inside the legal text. The footer, contact page, About facts, JSON-LD (country only), llms.txt and the Markdown pages no longer print the town or district; the home description, home lead and the services FAQ answer say "India". The legal pages (privacy, terms) still contain the old address text; they need the lawyer's wording and were not changed.
- The About page keeps the mission, vision and journey texts, the five values and the dated registrations. The sustainability, expertise, why-us and teamwork essays were cut as generic filler (their message keys remain).
- Portfolio shows the six services as a card grid while there are no real projects, instead of an empty page.
- Hidden pages (`cloud-solution`, `website-builder`) keep their noindex flags and were not restyled.

## Photos expected in `src/assets/photos`

hero-team (4:5), service-mobile, service-web, service-cloud, service-desktop (4:3 or 4:5), process-meeting (3:2), about-panorama (21:9), support-desk (3:5 and 4:3). Names are matched by file name without extension.
