# Seasonal looks on the website

The top of the public home page wears a look for the season or a festival: a drawn landscape
and light motion that follows the pointer. Asked for on 24 Dec 2026; the owner saw ten samples
and approved adding the first two, winter and New Year.

## Decisions

- Own small canvas code, no library (24 Dec 2026). The site has no React, so react-snowfall
  would bring it in (72 KB); tsParticles is 50 KB; the small ones draw one effect only.
- Home page only, down to the "What we build" heading. Contact, payment, panel and admin stay
  plain.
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

## Adding a look

1. Write `src/season/<name>.ts` with a function that returns a `Scene` (`stage.ts`).
2. Add its name and dates in `looks.ts`, with a test, and its import in `SeasonLook.astro`.
3. For a festival, add the greeting to `messages/*.json` and to the home page with
   `data-greeting="<name>"`.

Festivals that follow the moon (Eid, Diwali, Holi) need their dates entered for each year.

## Later, not built

- The other sampled looks: rain, summer, autumn, spring, Diwali, Holi, Eid, Christmas.
- Choosing, dating and switching off looks from the admin, as banners already work.
