# Seasonal looks on the website

The top of the public home page wears a look for the season or a festival: a drawn landscape
and light motion that follows the pointer. Asked for on 24 Dec 2026; the owner saw ten samples
and approved adding the first two, winter and New Year.

## Decisions

- Own small canvas code, no library (24 Dec 2026). The site has no React, so react-snowfall
  would bring it in (72 KB); tsParticles is 50 KB; the small ones draw one effect only.
- Home page only, down to the "What we build" heading (24 Dec 2026). Superseded on 25 Dec
  2026: see "In the client panel and the staff admin" below.
- Defaults the owner can change: the dates and countries below, and no winter for the Gulf,
  the tropics and every zone that is not listed.

## Which look, and when

`src/season/looks.ts` decides in the visitor's browser from its own date and time zone. Nothing
is sent anywhere. The language is not used: an Arabic or English reader may be in India.

| Look | When | Where |
| :--- | :--- | :--- |
| New Year | 31 Dec to 2 Jan | everywhere |
| Winter | 1 Dec to 9 Feb | India |
| Winter | 1 Dec to end of Feb | Europe, the colder zones of North America, Japan, Korea, China, Nepal |
| Winter | 1 Jun to 31 Aug | southern Australia, New Zealand |

A festival comes before the season. On any other day the page is the plain one and no look is
downloaded. `/?look=winter` or `/?look=new-year` shows a look on any day, for checking it.

## Rules every look follows

- The text stays above the look, and the look takes no room: the page does not move when it
  appears. The greeting and the button sit in the space that is already there.
- It starts after the page has loaded.
- A button pauses it (WCAG 2.2.2), and the choice is kept in that browser. For people who ask
  for reduced motion it starts paused, as a still picture.
- It stops off screen and in a hidden tab, and draws less on a slow device.
- Light and dark mode, right to left, and phones are part of every look. The greeting goes
  through Paraglide in every language.
- Drawings are our own; no other company's artwork or characters.

## In the client panel and the staff admin

On 25 Dec 2026 the owner changed the 24 Dec decision: the seasonal look also shows in
`apps/panel` and `apps/admin`, not only on the home page. The website keeps its full look;
the apps get a gentle one, because they are work tools.

- Code: `looks.ts` is copied into each app's `src/season/` (apps do not import from each
  other and must be kept in step with the website's). Each app also has its own `state.ts`
  (date, `?look=`, pause choice), `stage.ts`, a plain snowfall and a soft fireworks scene,
  and a `SeasonLook` React component mounted once in each shell: the panel's signed-in shell
  and sign-in shell, the admin's shell and sign-in layout. The scenes and `stage.ts` load by
  dynamic import only when a look is active, so a plain day downloads nothing extra
  beyond a small gate.
- Gentle: a fixed full-viewport canvas behind the content (`-z-10`, `pointer-events: none`,
  `aria-hidden`), about 40% of the website's particle density, low opacity, no pointer
  reaction, no scenery, no layout shift. Cards and tables keep their own backgrounds, so
  text sits on them as usual; the look shows in the margins and between cards.
- Never shown: on the password and sign-in code screens (panel `/account`,
  `/reset-password`, `/verify-email`, `/join`; admin `/account`, `/two-factor` with its
  setup, `/invite`); while any dialog is open, which covers the payment, bank transfer and
  receipt steps, and while the Razorpay window is open; in print; and when the browser asks
  for reduced data. Sign-in and register stay dressed.
- Pause and play: a menu entry beside the theme in the account menu, and a small button
  beside the theme on the sign-in screens. It has an accessible label in en, hi and ar. The
  choice uses the website's storage key `arknox-season-motion`, so one choice follows the
  person on the same site origin. Reduced motion starts paused, as a still picture. A
  look-free day shows no control.
- `?look=winter` or `?look=new-year` forces a look for checking. It is read once at load, so
  a sign-in redirect does not drop it.
- No festival greeting in the apps.

Still later: an admin switch to choose and date the looks, per app, and the other looks.

## Adding a look

1. Write `src/season/<name>.ts` with a function that returns a `Scene` (`stage.ts`).
2. Add its name and dates in `looks.ts`, with a test, and its import in `SeasonLook.astro`.
3. For a festival, add the greeting to `messages/*.json` and to the home page with
   `data-greeting="<name>"`.

Festivals that follow the moon (Eid, Diwali, Holi) need their dates entered for each year.

## Later, not built

- Dates for the looks that have none (see "Which looks exist now").
- Choosing, dating and switching off looks from the admin, as banners already work.

## Logo with accessory (replaces the hand-drawn doodle, 31 Dec 2026)

The hand-drawn SVG hats in `logoVariants.ts` are gone from `apps/web`. The logo now swaps to a
picture of the whole logo wearing its accessory, one per look: new-year (party hat), winter (santa
cap), diwali (diya), holi (colour gun), eid (crescent and lantern), summer (sunglasses and sun),
monsoon (umbrella), autumn (leaves), spring (flower crown), national-day (flag).

- Files: `src/assets/seasons/<look>-logo-<128|256>.<avif|webp>`, transparent, square, made from the
  512 px masters. Vite gives them hashed names under `/_astro/`; `logoDress.ts` loads them by
  `import.meta.glob` only when a look is active (it is a dynamic import from `logo.ts`), as a
  `<picture>` with AVIF, then WebP, `srcset` 128w/256w and a `sizes` from the box.
- No layout shift: the picture is absolutely positioned over the existing logo box
  (`[data-logo]`, 32 px header, 36 px footer). The logo fills 88.76% of the picture's width, so
  the picture is drawn 112.67% of the box, offset so the logo sits where the plain one was. The
  plain `<img>` is hidden only after the picture has loaded; if it fails the plain logo stays.
  The rule is a constructable stylesheet (CSP: no inline style).
- Accessory-only overlays (`<look>-overlay.*`) are not used: the whole-logo picture is simpler
  and already reads at 32 px. The logo has no loop of its own now; the motion is in the hero.
- `panel` and `admin` still carry the old doodle file until they get the same change.

## Which looks exist now

`looks.ts` lists ten looks. Dated (picked from the visitor's date and zone): new-year, winter and
national-day (India only, 25 and 26 January and 14 and 15 August). Not dated yet, shown only with
`?look=<name>`: diwali, holi, eid (move with the moon; dates to be entered each year), summer,
monsoon, autumn, spring. Owner to confirm countries and dates before any of them is dated.
`?look=` shows any look anywhere, for checking.

| Look | Hero motion (canvas behind the content, `src/season/<look>.ts`) |
| :--- | :--- |
| new-year | rockets and bursts, falling confetti, click bursts; the old town strip is gone |
| winter | snow that the pointer pushes, settles on buttons |
| diwali | falling gold sparks, two diyas with flicker and glow, warm corners, click sparks |
| holi | drifting powder, colour bursts now and then and on click |
| eid | twinkling stars, rocking crescent, swinging lantern |
| summer | slow sun rays from the top corner, warm specks floating up |
| monsoon | slanted rain, ripples at the edge and on click |
| autumn | leaves swaying down |
| spring | petals falling, a butterfly looping through |
| national-day | thin tricolour edge, a few soft tricolour pieces, confetti on click |

Shared code: `drift.ts` (pre-drawn sprites, one loop for falling or rising pieces), `stage.ts`
(pauses off screen and in a hidden tab, adapts to slow frames, DPR capped at 2), `motion.ts`
(pause button, saved choice, reduced motion = still picture). Pieces live in the first 900 px of
the look only, as the hero is long. Each look loads by dynamic import; the largest is about 2 KB
gzip on top of `stage` and `drift` (about 2 KB).

Later: greetings for the festivals, other languages' wording checked by a person, dates.
