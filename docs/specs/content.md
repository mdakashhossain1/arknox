# Website content

The public website's content, written in the admin: blog posts with categories, FAQ,
testimonials, portfolio items and home page banners. The static website (`apps/web`) reads
the published part from the API when it is built, and has a search over it.

Built 21 Dec 2026 without approval, owner reviews later. Every default below is a decision
the owner can change.

## Old rules (legacy)

From `docs/specs/admin-legacy.md` and the CodeIgniter code on `origin/arknox-legacy`
(`controllers/Blog.php`, `Search.php`, `Admin.php` content parts):

- Blog posts have a title, slug, excerpt, body, category, tags, draft or published status;
  the blog lists 10 per page; a post that is not published answers 404 (`Blog.php`).
- Only published posts are in the sitemap (`Admin:2842`).
- A portfolio item needs at least one image; one is primary (`Admin:1556`, `1613`).
- FAQ, video testimonials and home banners were separate admin pages (`Admin:1146-1211`).
- Search covered blog posts, store products, static pages, portfolio and FAQ (`Search.php`).
- Public addresses: `/blog`, `/blog/page/N`, `/blog/post/<slug>`, `/blog/category/<slug>`
  (and `/page/N`), `/blog/tag/<tag>`, `/search`, `/portfolio`, `/faq`, `/testimonials`.

Not carried over: raw head, footer and JSON-LD code editors (dropped by the owner on
19 Dec), the post view counter, uploads kept under the client's file name, and staff access
without a role check.

## Who

A new permission, `manage_content`, granted to the **Owner** and **Support** roles; Finance
has none. The Owner gives someone content access by giving them the Support role. Every
content route answers 404 without it.

## Data

Migration `m20261221_000201_content`. Every row has a random `pid`; no row number leaves
the server. Words are kept per language in a `texts` JSON column: English is required,
Hindi and Arabic optional and never machine-translated. A translation with nothing written
is dropped; one half written is refused.

| Table | Fields |
| :--- | :--- |
| `content_categories` | slug, name per language, position |
| `content_posts` | slug, title, excerpt, body (rich text), search title and description per language; category, tags, cover image, author name, created by, published, publish time, announced |
| `content_faq_groups` / `content_faqs` | group name; question and answer, shown, position within its group |
| `content_testimonials` | name; role and quote per language; optional photo and rating (1-5), shown, position |
| `content_portfolio` / `content_portfolio_images` | slug, client, https link, tags; title and description per language; images in order with exactly one primary; shown, position |
| `content_banners` | title, text and button text per language; optional image; a page of the site or an https link; optional start and end; shown, position |

A post is a **draft** (not published), **scheduled** (published with a future time) or
**published** (published and its time has come). The body is cleaned on save with the
existing `rich_text::clean` (only the editor's own tags; links get
`rel="noopener noreferrer nofollow"`).

Images are `files` rows of a new kind, `content`: PNG or JPEG, checked by content, at most
5 MB and 4,000 px a side, with camera, place and comment metadata stripped, as profile photos
are. An image is public only while a published item uses it. An image that is replaced or
whose item is deleted is removed when nothing else uses it; an upload never attached is
removed a day later, on the next upload.

## API

Admin, under `/api/v1/admin/content` (behind the admin proxy, `manage_content`):

| Route | What |
| :--- | :--- |
| `GET /settings` | `{ deployHook: bool }`, never the hook itself |
| `POST /images` | multipart `file` → `{ pid, contentType }`; `GET /images/{pid}` shows it |
| `GET,POST /categories`, `PUT,DELETE /categories/{pid}`, `PUT /categories/order` | categories |
| `GET,POST /posts` (`?status=&q=`), `GET,PUT,DELETE /posts/{pid}` | posts |
| `GET /faq`, `POST /faq/groups`, `PUT,DELETE /faq/groups/{pid}`, `POST /faq/items`, `PUT,DELETE /faq/items/{pid}`, `PUT /faq/order` | FAQ |
| `GET,POST /testimonials`, `PUT,DELETE /testimonials/{pid}`, `PUT /testimonials/order` | testimonials |
| `GET,POST /portfolio`, `PUT,DELETE /portfolio/{pid}`, `PUT /portfolio/order` | portfolio |
| `GET,POST /banners`, `PUT,DELETE /banners/{pid}`, `PUT /banners/order` | banners |

Error codes: `invalid_request`, `invalid_slug`, `slug_taken`, `image_required`,
`group_not_empty`, `file_type`, `file_too_large`, `not_found`. An order names every row
exactly once. Every change answers `site`: `unchanged`, `started`, `failed` or `next_build`.

Public, under `/api/v1/content` (no sign-in, `Cache-Control: public, max-age=60`, published
only, `?lang=en|hi|ar` with English where a translation is missing; each item says the
language its words are in, `lang`, and posts and portfolio items list every language they
are written in, `languages`):

`GET /posts?lang=&page=&perPage=&category=&full=`, `GET /posts/{slug}`, `GET /categories`,
`GET /faq`, `GET /testimonials`, `GET /portfolio`, `GET /banners`, and `GET /images/{pid}`
(the bytes, cached for a year, only while a published item uses the image).

Audit log: `content_published`, `content_unpublished` (a post published or taken back, or an
item switched on or off the website) and `content_deleted`, each with what it was, such as
`post: hello-world`.

## AI tools

Outside AI tools write and publish content through an MCP connection with staff-issued tokens:
`docs/specs/mcp-content.md`.

## Publishing

`settings.content_deploy_hook` (`CONTENT_DEPLOY_HOOK`) is the website's deploy hook, a
secret: never returned or logged; https only (a local stand-in in tests). After a change to
what the website shows, the API sends it an empty `POST` (10 s limit) and answers `started`
or `failed`. Without it nothing is called and the admin says the website shows the change on
its next build. Saving a draft, or a post scheduled for later, changes nothing on the website.

A scheduled post needs a rebuild when its time comes: the task `content_due` asks for one
rebuild for all posts that became due and marks them announced; a failed hook is tried again
on the next run. It must run every few minutes on the server (with the jobs, once hosting is
set up; hosting is paused).

## Website

Read when the site is built (`src/data/api.ts`): `ARKNOX_API_URL`, 25 s per request, three
tries. When the address is set and the API still does not answer, or answers with an error,
**the build fails** with a message that names the request, so the deployment before it stays
online. This was changed in the final review (23 Dec 2026): a build used to finish without the
content, and a slow API during one build would have published a site with no blog, portfolio
and store. A 404 for a single post, product or image still means it is gone. The footer's
social links keep the ones in `site.ts` when they cannot be read.

With no API address every list is empty and the pages show the text kept in the repository: the FAQ keeps its built-in questions, testimonials and portfolio their
"being prepared" text (testimonials stays `noindex`), and the blog says it has no posts yet
(`noindex`, and not in the menu or sitemap). Everything read is checked again on the website
(expected fields, safe links, editor markup only); images are copied into the build under
`/media/<pid>.png|jpg`, so pages never load them from the API.

- **Blog**: `/blog` and `/blog/page/N` (10 a page), `/blog/category/<slug>` (and `/page/N`),
  `/blog/post/<slug>`: the old site's addresses, so their ranking carries over;
  `/blog/tag/*`, `/blog/search*` and `/search/page/*` redirect (301). A post page has
  `BlogPosting` and `BreadcrumbList` JSON-LD, the cover as the link preview image, and
  `hreflang` only for the languages it is written in; in a language it is not written in,
  it shows the English text marked `lang="en"`, says so, and its canonical is the English
  page. RSS per language at `/blog/rss.xml`, `/hi/blog/rss.xml`, `/ar/blog/rss.xml`.
- **FAQ**: groups with headings (when more than one), `FAQPage` JSON-LD.
- **Testimonials**: a page and the first three on the home page. No review or rating
  structured data: Google does not show reviews a business publishes about itself.
- **Portfolio**: cards on `/portfolio` and a page per item at `/portfolio/<slug>`.
- **Banners**: up to three at the top of the home page. A banner that has not started is in
  the page but hidden; a small script shows it from its start and hides it after its end.
- **Menu**: Blog appears in the header and footer once a post is published; a search link
  is in the header.
- **Sitemap**: only published posts, categories with posts, and shown portfolio items, each
  in the languages it is written in; `/blog` and `/testimonials` once they have content.
- **Search** (`/search`, `noindex`): a build-time index per language
  (`/search-index.json`, `/hi/search-index.json`, ...) of pages, services, blog posts,
  portfolio and FAQ, searched in the browser (every word must match; title first). No
  package added (Pagefind was considered; the index is small and this needs no new tool).
  Results are drawn with `textContent`, never as HTML.

## Admin screens

Sidebar **Content** (was "planned") with tabs Blog posts · Categories · FAQ · Testimonials ·
Portfolio · Banners. Each tab says when the website has no deploy hook.

```
Content                                           (What the public website shows…)
[Blog posts] Categories  FAQ  Testimonials  Portfolio  Banners
ⓘ The website is not rebuilt automatically yet. Changes appear after its next build.
(All | Draft | Scheduled | Published)        [Search posts   ] [+ New post]
┌ Title                         Status        Languages        Updated     ⋯ ┐
│ Shipping a Rust API          (Scheduled)   English हिन्दी     20 Dec 2026  ⋯ │
│ /blog/post/shipping-a-rust-api  5 Jan 2027, 10:00                          │
└───────────────────────────────────────────────────────────────────────────┘
```

Post editor (`/content/posts/new`, `/content/posts/<pid>`):

```
← Blog posts
New post                                   [Status badge] [Publish / Save draft / Schedule]
┌───────────────────────────────────────┐  ┌ Publishing ─────────────────┐
│ English | हिन्दी • | العربية            │  │ Status [Draft ▾]            │
│ (Optional. Left empty, the website…)  │  │ Publish on [datetime]       │
│ Title   [                         ]   │  │ Web address [            ]  │
│ Summary [                         ]   │  └─────────────────────────────┘
│ Article [ rich text editor        ]   │  ┌ Details ────────────────────┐
│ ▸ Search engines                      │  │ Category [No category ▾]    │
│   Search title / Search description   │  │ Tags [Rust, Web        ]    │
└───────────────────────────────────────┘  │ Author [Asha Rao       ]    │
                                           │ Cover image [img][Upload]   │
                                           └─────────────────────────────┘
```

FAQ: a card per group (↑↓ to order, **Add question**, ⋯ rename or delete), questions listed
with ↑↓, a Shown or Hidden badge and ⋯ edit or delete. Testimonials, Portfolio and Banners:
one list with ↑↓, a thumbnail, a status badge and ⋯ edit or delete; each opens a dialog with
the language tabs, its fields, an image upload and **Show on the website**. A portfolio
dialog lists its pictures with ↑↓, **Make main** and remove.

## Decisions (defaults the owner can change)

1. Content access: a new `manage_content` permission for Owner and Support (no new role; the
   roles are Owner, Support and Finance as decided on 19 Dec).
2. Old blog addresses kept as they were (`/blog/post/<slug>`); tag pages are not rebuilt and
   redirect to `/blog`. Tags still show on each post and count in search.
3. A translation is optional; the website falls back to English and marks it, with the
   English page as canonical.
4. Posts are scheduled with a time in the staff member's own time zone, stored in UTC.
5. The deploy hook is a server setting, not an admin setting, so it can never be read back.
   Every change to visible content calls it; the hosting's own build queue absorbs bursts.
6. Website images: PNG or JPEG, 5 MB, 4,000 px, metadata stripped; copied into the static
   build. No alt text field: images are decorative next to their title; portfolio pictures
   are described as "<title>, picture N".
7. Up to three banners at once on the home page; banners show and hide by their own times
   in the visitor's browser.
8. Testimonials and portfolio items start hidden; FAQ questions start shown.
9. Search is built into the site (no new package); results open the page, or the question
   on the FAQ page.
10. The home page shows the first three testimonials and the newest three posts when there
    are any.
11. No review or rating markup for testimonials (self-serving reviews are not shown by
    Google, and nothing is invented).

## Open

- Run `content_due` every few minutes once hosting is set up.
- Set `CONTENT_DEPLOY_HOOK` and `ARKNOX_API_URL` for the website build when hosting resumes.
- Old blog posts are not imported; the migration cutoff (19 Dec) decides whether they are.
- Hindi and Arabic interface text needs the native reader check before launch.
