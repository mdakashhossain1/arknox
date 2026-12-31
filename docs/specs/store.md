# Store (digital products)

Status: built 21 Dec 2026 without approval; the owner reviews later. Every default below is
a decision the owner can change.

Legacy rules: `admin-legacy.md` (Store rows; "Admin downloads need a completed, unexpired
order and are logged"; "Only ... active products are in the sitemap"), `controllers/Store.php`,
`controllers/StorePayment.php`, `Admin:3127-3868`.

## Rules kept from the old system

- Only active products are shown, sold and listed in the sitemap.
- A client cannot buy a product they already own.
- Files are downloaded only for a completed (paid) order, and only for a limited time
  (the old store gave one year). Every download is logged.
- Staff can download a file of a paid, unexpired order, logged.

## What is new

- No parallel money system: an order owns one billing project ("Store order SO-00001") with
  one instalment due the day it is placed. It is paid like any bill: from the balance (at
  checkout or later), online through the existing Razorpay gateway order of that project
  (test mode only), by a reported bank transfer, or by a payment staff record. Receipts
  (`RCT-` numbers per company) are the usual payment receipts. An order is paid when its
  instalment is covered; nothing else marks it paid.
- Several products per order (the old store took one), all in one currency.
- Product files are private (`files` kind `product_file`); nothing serves them but a download
  link. Pictures (`product_image`) are public only while the product is on sale.
- A download link works once, for 5 minutes, for the person who asked for it, signed in, while
  they still manage the organization. Using it is what counts. For another person it is `not_found`
  and stays unused; without a session it is 401.
- Refunded is a status only: no money moves (return money through billing: a payment
  reversal or a balance refund). It stops downloads. Cancelled is for an unpaid order: its
  instalment is removed, its project completed, and the client's panel leaves that project
  out (a project total cannot drop to zero). Cancelled is final; refunded can be reopened
  while its bill is still paid.
- Money returned by a payment reversal, before or after the order is marked refunded, leaves
  nothing owed on a refunded order: its bill is taken off and its project completed as on
  cancelling (a bill still partly paid is cut to what is paid), so auto-pay, reminders and the
  panel leave it alone. A cancelled or refunded order counts as nothing pending wherever staff
  see what a client owes (the client list, the project lists and the project page, `pending`).
  The panel shows the project of a refunded order only while it is still paid in full, and a
  bank transfer reported for a closed order is refused (`project_closed`). Closing a bill never
  runs auto-pay. Such an order cannot be reopened (`order_closed`); the client orders
  again. An order that was paid and whose payment was reversed can be marked refunded or
  cancelled; one that was never paid only cancelled.
- The bill of an order is changed only through the order: changing the amount or adding,
  editing, splitting or removing an instalment on its project is refused (`store_order_bill`),
  and so is reopening the completed project of a cancelled or refunded order.
  The order counts as paid once its project received what the order costs.
- External file links (old Google Drive / Dropbox redirects) are not carried over.
- The order confirmation mail goes to the organization's owners and admins with a checked
  address, in their language, with a link to the order in the panel (public ids only). It is
  not sent for an order cancelled or refunded in the meantime. The
  billing "payment received" mail follows when it is paid.
- When staff cancel an order, the same people get a plain mail (`mail.store_order_cancelled`, en,
  hi, ar): the order was cancelled, and any amount already paid stays in the balance for another
  project or service. It never promises a refund (policy: no refunds). One job per order and person.

## Flow

Staff (Billing permission), Store in the admin app:
- Products: New product (English title, slug, price, currency) starts off sale. The product
  page edits details per language (English required; Hindi and Arabic optional, falling back
  to English), category, price before tax, downloads per file, days to download, pictures
  (up to 8) and files (up to 10), and puts it on or off sale (on sale needs a file).
  Since 23 Dec 2026 the product page and the category dialog use the content editors' language
  tabs (each language in its own name, a dot on a written translation, the same "not machine
  translated" hint), with one field per language, not separate Hindi and Arabic fields.
  When the product page is read again, fields nobody touched there take the server's values
  (per language) and typed ones stay.
- Orders: list; an order shows client, totals, items with files and download counts,
  receipts' bill, the download log; actions: Open bill (its project), Cancel (unpaid),
  Mark refunded (paid), Reopen (refunded), each with a note.
- Categories: add, edit, delete (products stay, without a category).

Client (Owner/Admin), Store in the panel:
- Browse products on sale, add to cart (kept in the browser per organization), choose "Pay
  from balance" (only when the balance covers it) or "Pay online or by bank transfer", place
  the order. The order page shows state, totals, downloads (with how many are left), Pay from
  balance / Pay online or by transfer (the order's project page) and receipts.
- Website: `/store` and `/store/<slug>` (en, hi, ar) built from the public API; Buy links to
  the panel at `/store/add/<slug>`, which adds the product to the current organization's cart
  (after sign-in if needed).

## Text wireframes

Admin, Store:

```
Store                                      [ Products ] [ Orders ] [ Categories ]
                                                                   [ New product ]
Product            Price        Files  Orders  Status
SEO starter kit    ₹1,000.00    2      14      On sale
```

Admin, order:

```
Orders / SO-00012   Paid             [Open bill] [Mark refunded]
Meher Works · placed by Meher on 20 Dec 2026
Before tax ₹1,000 | Tax (sample) ₹180 | Total ₹1,180 | Paid ₹1,180
Items        SEO starter kit  ₹1,000
             kit.zip  2 MB · 2 of 5 downloads used        [Download]
Download log kit.zip  client: Meher · 21 Dec 2026 10:00
```

Panel, Store:

```
Store                                                         [ My orders ]
+------------------+ +------------------+    Cart
| picture          | | picture          |    SEO starter kit   ₹1,180  [x]
| SEO starter kit  | | Ads kit          |    Total with tax    ₹1,180
| ₹1,180   [Owned] | | ₹590 [Add to cart]|   ( ) Pay from balance (available ₹2,000)
+------------------+ +------------------+    (o) Pay online or by bank transfer
                                              [ Place order ]
```

## Decisions (defaults the owner can change)

1. Download limits: 5 downloads per file, within 30 days of payment; set per product
   (1-100 downloads, 1-3650 days) and copied into the order when it is placed. Each item has
   its own last day (`downloadsUntil` on the item; the order's own is the first of them).
2. A download link lasts 5 minutes and works once. It is used, and the download counted, only
   when the file could be read; it is read before anything is locked, then the link is checked
   again and counted. No more unused links work at a time than downloads are left for the file:
   a new link always works, and ends the oldest ones above that number. The daily clean-up
   deletes links that ended over a day ago.
3. File types: PDF, PNG, JPEG, DOCX, XLSX and ZIP (not an Office macro file), up to 25 MB;
   pictures PNG or JPEG up to 10 MB and 4000 px. The upload body limit for product files is
   25 MB plus form overhead; the hosting front must allow it.
4. One order, one currency. At most 20 products per order.
5. A product in an unpaid order cannot be ordered again (`order_open`); the client pays that
   order or staff cancel it. A suspended organization cannot place orders.
6. Tax: the billing settings' tax rate (a sample until the CA decides), added at checkout;
   prices are stored before tax. The website shows prices with that sample tax. An order's tax
   is worked out on the sum of its prices, rounded half up once.
7. Store screens are under the Billing permission (Owner and Finance).
8. Order numbers `SO-00001` from a sequence (separate from receipt numbers).
9. Staff downloads are logged (download log and audit `store_file_downloaded`) but not counted.
10. The website reads `ARKNOX_API_URL` and `ARKNOX_PANEL_URL` at build time. Without the API,
    the store page says products are coming; without the panel address, Buy is replaced by
    "Buying opens soon". Setting these in the build is a hosting step (hosting work is paused).
11. The store's sitemap is `sitemap-store.xml`, apart from `sitemap.xml`; the main sitemap or
    `robots.txt` should name it. A "Store" link belongs in the website's main navigation and
    footer (owned by the content work).

## API

Public: `GET /api/v1/store/products?lang=en|hi|ar`, `GET /api/v1/store/products/{slug}`,
`GET /api/v1/store/images/{pid}`.
Each product carries `taxRateBp`, so a cart can show the total the server will charge. A picture
is answered only while its product is on sale, and may then be cached for a year like the
website's other pictures (its bytes never change under its address).

Client (Owner/Admin): `GET /api/v1/organizations/{pid}/store/orders`, `GET .../orders/{order}`,
`POST .../orders` (Idempotency-Key; `{products, pay: balance|later, expectedTotal?, currency?}`),
`POST .../orders/{order}/pay`,
`POST .../orders/{order}/items/{item}/files/{file}/link` (the last three rate limited).
`GET /api/v1/store/downloads/{token}` uses a link, with the session of the person who asked for it
(rate limited). The two order `GET`s take `?lang=en|hi|ar` (23 Dec 2026): an order line keeps its
product's title in every language it had when the order was placed (`store_order_items.title_hi`,
`title_ar`; lines placed before got the product's translations of that day) and shows it in that
language, else in English. The order mail uses the client's mail language the same way; staff
screens show the English title as recorded.

`expectedTotal` (with tax, in minor units) and `currency` are what the client was shown; when sent
and different from what would be charged, nothing is placed (`price_changed`). A repeated
Idempotency-Key answers the order it placed; with other products or another `pay` it is
`idempotency_mismatch`. The note of a status change is for staff: only their answers carry it.

Who placed an order or downloaded a file is kept as the account's public id. Staff see the name
the account has now, and none once the account is deleted (`account-extras.md`).

The order's project is named in English in the database. Every answer that names a project
(projects, payments, notices, balance entries, transfers, the payment report) also gives
`storeOrder` (`SO-00001`) for such a project, and the apps, the mail and the receipt PDF write
"Store order SO-00001" in the reader's language.

Staff, `/api/v1/admin/store` (Billing): categories (`GET`, `POST`, `PUT/DELETE /{pid}`),
products (`GET`, `POST`, `GET/PUT /{pid}`, `POST /{pid}/status`, `POST /{pid}/images`,
`DELETE /{pid}/images/{image}`, `POST /{pid}/files`, `DELETE /{pid}/files/{file}`), orders
(`GET`, `GET /{pid}`, `POST /{pid}/status`, `GET /{pid}/items/{item}/files/{file}/download`).

Error codes: `invalid_slug`, `slug_taken`, `invalid_name`, `invalid_summary`,
`invalid_description`, `invalid_amount`, `invalid_currency`, `no_files`, `file_limit`,
`file_type`, `file_too_large`, `mixed_currency`, `already_owned`, `order_open`,
`insufficient_balance`, `transfer_pending`, `already_paid`, `order_closed`, `not_paid`,
`download_expired`, `download_limit`, `organization_suspended`, `idempotency_mismatch`,
`price_changed`, `store_order_bill`, `project_closed`, `not_found`.

Mail about an order, its payments and their reversals links to the order's page in the panel,
not to its project, which the panel leaves out once the order is closed.

Audit: `store_order_placed` (client; the order number, with its total in the amount and
currency columns), `store_catalog_changed`, `store_product_created`,
`store_product_updated`, `store_product_status_changed`, `store_order_status_changed`,
`store_file_downloaded`.
