# How UI blocks are added, rendered and checked in Arknox

For another AI (or person) who needs to do the same. Code is in `arknox-platform`.

## 1. Where blocks are used

| App | Stack | Block source |
| :--- | :--- | :--- |
| `apps/web` (public website) | Astro 7 + React 19 + Tailwind 4 | Shadcnblocks Pro (paid, lifetime, single user) |
| `apps/panel` (client panel), `apps/admin` (staff) | React + Vite + Tailwind 4 | coss ui (`cosscom/ui`, Base UI) first, then shadcn/ui |

Rules that apply to both (see the root `CLAUDE.md`):

- Icons are Hugeicons stroke-rounded only. Never Lucide, Bootstrap or Font Awesome icons. Replace them inside third-party blocks.
- No text is hard-coded: every visible string comes from Paraglide (`messages/en.json`, `hi.json`, `ar.json`; add all three languages in the same change).
- Layout must work right to left: use logical classes (`ms-`, `me-`, `ps-`, `pe-`, `start-`, `end-`, `text-start`, `rounded-ss`), never `ml-`, `pl-`, `left-`, `text-left`.
- Copy a block's text, images and sizes exactly; the owner edits the content later.
- Licence: the repository stays private and block source is never redistributed.
- No inline `<style>` or inline scripts in shipped HTML (CSP).

## 2. Adding a website block (Shadcnblocks)

1. The API key lives only in `apps/web/.env.local` (`SHADCNBLOCKS_API_KEY`, git-ignored). Registry config is in `apps/web/components.json` (`@shadcnblocks`, see `apps/web/SHADCNBLOCKS-SETUP.md`).
2. From `apps/web`: `npx shadcn@latest add @shadcnblocks/<id> --overwrite`. The file lands in `src/components/` (e.g. `hero192.tsx`).
3. Port it: `node ../../scripts/port-block.mjs <file>`. The codemod fixes the `cn` import, the container, colour tokens, logical (RTL) classes, swaps icons to Hugeicons and moves images to our CDN/assets.
4. Pass text, photos and links in as props from Paraglide. Do not leave English literals in the block.
5. Use it from an `.astro` page **without a `client:` directive**. The block is then rendered to plain HTML on the server and no React JavaScript is shipped. Add `client:*` only for a real interaction or animation, and remember the CSP forbids inline styles.
6. Check: `npm run build` in `apps/web` (runs `check-messages.mjs`, paraglide compile, `astro check`, `astro build`, `externalize-inline.mjs`, `check-redirects.mjs`).

`cn` = the class-merging helper (`clsx` + `tailwind-merge`) from `@/lib/utils`. Blocks import it; the codemod points the import at ours.

## 3. Adding a panel/admin component

Order of preference: coss ui (`npx shadcn add @coss/<name>`) -> shadcn/ui -> shadcn-compatible registries (Magic UI, Aceternity, 21st.dev) -> hand-written. Files go to `src/components/ui/`. Restyle with our tokens, swap icons to `@hugeicons/react` + `@hugeicons/core-free-icons`, check the licence first.

## 4. Running it in a browser

Website:

```
cd arknox-platform/apps/web
npm run dev          # Astro dev server
```

Panel / admin:

```
cd arknox-platform/apps/panel      # or apps/admin
npx vite --port 4410
```

The panel needs an API. For visual checks without the real Rust API, use a small mock HTTP server that answers the few `/api/v1/...` calls the page makes (auth/current, organizations, kyc, store, ...) and point Vite's proxy at it. The real API is `apps/api` (Rust/Loco) and is deployed separately.

## 5. How screenshots are taken

Playwright (Python) driving the system Chrome, headless:

```python
from playwright.sync_api import sync_playwright
with sync_playwright() as p:
    b = p.chromium.launch(executable_path=r"C:\Program Files\Google\Chrome\Application\chrome.exe", headless=True)
    page = b.new_page(viewport={"width": 1440, "height": 900})
    page.goto(url, wait_until="domcontentloaded")   # not "networkidle"
    page.wait_for_timeout(1500)
    page.screenshot(path="out.png", full_page=True)
```

- Use `domcontentloaded`: Cloudflare Turnstile keeps the network busy so `networkidle` never arrives.
- Check three things every time: desktop (1440), mobile (about 390), and Arabic (`/ar/...` on web, language switch in the panel) to prove RTL.
- Do not use a personal Chrome profile or logged-in browser for this.

## 6. Checklist before committing

- `npm run build` passes (web, panel, admin as changed); panel/admin also `npx tsc --noEmit -p .` and the lint.
- No hard-coded text: grep the new files for literal English strings.
- RTL grep: no `ml-`, `mr-`, `pl-`, `pr-`, `left-`, `right-`, `text-left`, `text-right`.
- Icons are Hugeicons only.
- en, hi and ar messages all added.
- Commit messages are plain English; no tool-attribution trailers.
