# Blog, SEO and AI search

Status: built 25 Dec 2026 on `integration`. Scope: the blog, and the public website's
search-engine and AI-answer readiness. The design is unchanged; only what the blog needs
was added.

## 1. Audit before the work

| Capability | Before | Where |
| :--- | :--- | :--- |
| Blog list, pages, category pages, RSS | Present | `apps/web/src/pages/[...locale]/blog/*` |
| Menu shows Blog once a post exists | Present | `Header.astro` |
| Body format: headings, lists, quotes, links | Present (H2/H3, bold, italic, lists, blockquote, links only) | `apps/api/src/rich_text.rs` |
| Tables, images with alt and caption, code, callouts, video, charts | Missing | none |
| Table of contents, anchor links, reading time | Missing | none |
| Author box, Person schema, bio | Missing (author is a name only) | none |
| Published date | Present | post page |
| Updated date shown | Missing (only in schema) | none |
| Categories | Present | blog pages |
| Tags | Present as labels only; tag pages and blog search missing (legacy had both) | old URLs redirect to /blog and /search |
| Related posts | Partial (same category only) | post page |
| Breadcrumbs | Partial (no Home, no current page) | post page |
| Canonical, hreflang en/hi/ar | Present | `Base.astro` |
| Open Graph, Twitter cards | Partial (no default image, no Twitter tags) | `Base.astro` |
| JSON-LD BlogPosting, BreadcrumbList | Present, thin | post page |
| FAQPage, VideoObject, WebSite, full Organization | Missing | none |
| Sitemap with hreflang | Present; images missing | `sitemap.xml.ts` |
| Blog RSS | Present (no full text) | `rss.xml.ts` |
| JSON feed | Missing | none |
| robots.txt | Present, no AI rules | `public/robots.txt` |
| Pagination | Present | blog pages |
| Share buttons without trackers | Missing | none |
| Image sizes, lazy loading | Cover has fixed size; no inline images | post page |
| Font loading | Swap, no preload (caused layout shift) | `global.css` |
| Outbound link rel | Every link forced to `nofollow` by the API cleaner | `rich_text.rs` |
| Semantic HTML (article, header, time) | Present; no figure | post page |
| Markdown twin of a post | Missing | none |
| /llms.txt, /llms-full.txt | Missing | none |
| Inline images kept in the database | Missing: unused uploads are deleted after a day | `content/mod.rs` |

Counts: 18 rows present or partial, 11 missing.

## 2. What was built

Blog (apps/web):
- `data/postBody.ts` turns the editor's body into the page, a Markdown twin and facts for
  structured data. A line that is only a `[shortcode]` becomes a block: `[takeaways]`,
  `[note|tip|warning: text]`, `[table: caption]` plus `| a | b |` rows, `[chart: title |
  label=value, ... | unit]` (SVG plus data table), `[image: pid | alt | caption]`,
  `[youtube: id | title | transcript | upload date]` (youtube-nocookie, link fallback,
  transcript), `[code]...[/code]`, `[checklist]`, `[cta: /path | title | text | button]`,
  `[faq]...[/faq]`. Headings get ids and anchor links. Links to arknox.in become site
  links; other links are followed by default; `#sponsored` and `#nofollow` at the end of an
  address mark paid or untrusted links. Unit tests: `data/postBody.test.ts`.
- `data/postPage.ts` (once per post and language), components `Toc`, `ShareLinks` (plain
  links, no scripts), `AuthorBox`, `PostCta`; reading time, updated date, fuller
  breadcrumbs, related posts by category and shared tags.
- Endpoints: `/blog/post/<slug>.md` (and `/hi/`, `/ar/`), `/blog/feed.json`, full text in
  RSS, images in the sitemap, `/llms.txt`, `/llms-full.txt`.
- Structured data per post: BlogPosting (author Person, wordCount, timeRequired, image),
  BreadcrumbList, FAQPage when an FAQ block exists, VideoObject only when an upload date is given.
- Font preload (removed a 0.148 layout shift); `frame-src https://www.youtube-nocookie.com`
  added to the CSP; `.md` served as `text/markdown`.

API and admin:
- Pictures named in a post's text are kept and served (`content/mod.rs`, `content/public.rs`);
  no migration.
- The post editor has a "Special blocks" help panel and an image helper that uploads and
  gives the line to paste (`BlockHelp.tsx`), with messages in en, hi, ar.

Whole site:
- `data/company.ts` holds the company facts used everywhere. `Base.astro` emits one graph
  on every page: Organization and ProfessionalService (`#organization`: address, contact,
  sameAs, services, founding date), the founder Person, and WebSite with SearchAction.
- About page: company facts list, trust section (trademark, ISO 9001:2015, Udyam, GST with
  links to the certificates page). Services page: FAQ with FAQPage, Service list. Store
  products: brand and seller added. CEO page: ProfilePage.
- Markdown twins of home, about, services, contact, certificate and CEO pages in each language.
- robots.txt allows search and AI answer crawlers (GPTBot, OAI-SearchBot, ChatGPT-User,
  ClaudeBot, Claude-SearchBot, Claude-User, PerplexityBot, Perplexity-User, Google-Extended,
  Applebot-Extended). Choice: the owner wants visibility in search and AI answers.
- Default share image `public/og-default.png`; Twitter tags on every page.

Owner decisions applied: no testimonials or review data anywhere public (hidden from footer,
sitemap, search, home; code kept, `showTestimonials` in `company.ts`); no "trusted by"; no CEO
credentials; no ISO 27001, Startup India, trial or money-back claims; FAQ fallback texts
rewritten (no refunds; money paid can be reused for another project or service; no 24/7 or
live chat; no PayPal); founding date 2024-08-24 from the trademark registration, shown as
"Operating since" month and year; trademark number, class and date shown as text only. The
certificate PDF and private addresses are not published.

## 3. Checklist

| Item | Status |
| :--- | :--- |
| Unique title and description per page, canonical, hreflang with x-default | Done (post titles trimmed by writers, see section 4) |
| Sitemap including images; robots.txt with sitemap lines | Done |
| JSON-LD parses and has required fields (checked on the sample post in en, hi, ar) | Done |
| Markdown twin, llms.txt, llms-full.txt, JSON feed, RSS full text | Done |
| Core Web Vitals on the sample post (local build) | Lighthouse mobile and desktop: performance 100, accessibility 100, best practices 100, SEO 100; CLS 0 |
| Cover image alt text field | Open (cover is decorative, alt is empty) |
| Responsive image sizes and WebP for uploads | Open (uploads are served as given) |
| Search Console and Bing verification | Bing file present; Search Console needs the owner |
| Legal name, company type | Open (owner has not given them; not published) |

## 4. Writer guidelines

- Title: one clear idea, about 50 to 60 characters including the site name; put the topic first.
  Use the SEO title field when the headline is longer.
- Meta description: 120 to 160 characters, says what the reader gets, no clickbait.
- Summary line (excerpt): one or two sentences at the top that answer the question. Add a
  `[takeaways]` list of three to five points.
- One H1 (the title). H2 for sections, H3 under them; headings say what the section answers.
- Images: always write alt text describing the picture, and a caption when it adds meaning.
  Use charts and tables for numbers and always keep the data in text.
- Links: two to four internal links to services, portfolio, store or other posts; external
  links only to authoritative sources, written as normal links. Mark paid links `#sponsored`.
- E-E-A-T: name a real author, state facts you can support, link the source, never invent
  numbers, clients, reviews or credentials, update the post and the updated date when facts change.
- Translations are written by people. Legal text is never machine-translated.

## 5. Off-page plan (white hat)

Publish useful guides regularly; share them on the company's own profiles listed in
`sameAs`; ask partners and clients (with their consent) to link to relevant case pages; list the
business in genuine directories (Google Business Profile, Bing Places) with identical name,
address and phone; contribute honest answers on developer communities. No bought links, no link
exchanges, no fake reviews.

## 6. Measuring

Add the site to Google Search Console (domain property) and Bing Webmaster Tools; submit
`https://arknox.in/sitemap.xml` and `https://arknox.in/sitemap-store.xml`; watch coverage,
queries, Core Web Vitals and rich-result reports (Article, FAQ, Breadcrumb, Organization).
Check `/llms.txt` after each publish. Ask an AI assistant about Arknox once a month and note wrong answers.

## 7. Proposals, not built

1. Tag pages and blog search (tags are labels now; search page exists site-wide).
2. Author profiles in the admin (photo, role, bio, links) replacing `data/authors.ts`.
3. Cover image alt field and generated Open Graph image per post.
4. Image resizing and WebP at build time, with `srcset`.
5. Newsletter and comments (need a privacy and moderation decision).
6. A visual editor for tables and images instead of shortcodes.
7. Review collection with verified customers, then Review schema.

## 8. Sample post

`/blog/post/sample-how-to-plan-a-website-or-app-project` (en, hi, ar) exists only in the
development database. Delete it in the admin under Content, Posts, "Sample: How to plan...",
and delete the "Guides" category if unused. Its quote is from the CEO page; its video is
a public Google Search Central video, linked and embedded without a transcript or upload date.

## 9. Citations and documents

Every verifiable claim carries a numbered citation (`Cite.astro`) and the page ends with a
Sources list (`Sources.astro`) naming the redacted PDF, its number and date, and an official
verification link. The registry is `apps/web/src/data/documents.ts`: trademark 6590479,
ISO 9001:2015 E20240913795 (valid until 25 Sep 2027), Udyam UDYAM-TR-02-0007126, GST
(GSTIN, private). Used on About, the certificates page and the home trust strip; Markdown twins and
llms files use footnotes with absolute links; the Organization carries `hasCredential`.
Only the redacted copies in `public/assets/certificates` are published. The business name is
"Arknox" everywhere; the street address, postcode and personal email were removed from the
site and legal text (only Udaipur, Gomati, Tripura, India remains).
Verification links: IAF CertSearch, udyamregistration.gov.in (home page; the verify page has no
stable deep link), services.gst.gov.in search, tmrsearch.ipindia.gov.in. The GST site blocks
automated fetches, so that link was not machine-checked.
