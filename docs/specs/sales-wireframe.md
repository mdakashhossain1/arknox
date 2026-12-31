# Wireframes: leads, clients, quotations and company settings

Status: approved by the user on 2026-12-13, with the recommended choice for every decision
(D1 to D16). D4: 18% Indian tax stays until the CA answers. Flow: `sales-documents.md`.

Common to all screens:
- **Layout and RTL:** full width, logical properties. Emails, numbers, GSTIN and IFSC sit in `bdi dir=ltr`.
- **Popups:** `FormDialog wide`, two columns, stacked on mobile.
- **Lists:** `DataTable`, which already gives skeletons, empty, failure with Retry, paging, and cards below `lg`.
- **Money and dates:** `Intl`.
- **Missing component:** the app has no file-upload component. Use coss `Input type=file` plus a file row, with progress, and type and size errors.

## 0. Navigation [D1]
```
PLAIN                        RECOMMENDED
Home                         Home
Customers                    Clients      (Customers renamed: with and without account)
Leads          (new)         Sales        (new)  [ Leads ] [ Quotations ]
Quotations     (new)         Projects
Clients        (new)         Billing
Projects ...                 Hosting ...
Settings                     Settings     + Company tab
```
- **Why:** one person or company is one record. "Customers" next to "Clients" would be confusing. Leads and quotations are one pipeline.
- **Mobile:** existing sidebar sheet.

## 1. Sales: leads (`/sales`)
```
Sales                                                        [ Add lead ]
[ Leads ]  [ Quotations ]
[ Open 7 ] [ Won 3 ] [ Lost 2 ]            [ Source: All v ]  Search...
Lead                  Contact          Source    Status    Value      Updated
School ERP            Meher Works      Tender    Talking   2,40,000   2 d     [..]
Shop website          Asha Studio      Referral  Quoted    60,000     5 d     [..]
```
- **Does:** open enquiries. Sources are website, referral, tender, GeM, other. Status is New, Talking, Quoted, Won, Lost [D2]. Quoted and Won set themselves.
- **Moves:** row opens the lead. Menu has New quotation and Mark lost (with a reason).
- **States:** "No leads yet" with Add lead; no match with Clear filters.
- **Mobile:** card with title, contact, status badge and value. Tabs scroll.
- **Parts:** PageHeader, Tabs, FilterSelect, SearchInput, DataTable, Badge, RowMenu, Empty.

```
+-- Add lead --------------------------------------------------------------+
| Title        [______________________]  Contact name [__________________] |
| Source       [Referral            v]   Email        [__________________] |
| Tender/GeM no.[________] (those two)   Phone        [__________________] |
| Value [________] Currency [INR v]      Country      [India          v]   |
|                                                  [Cancel]  [Add lead]   |
+--------------------------------------------------------------------------+
```
- A matching email shows "Existing client: Asha Studio. Use it".
- **Parts:** FormDialog, TextField, SelectField, MoneyField, CurrencyField, Combobox (country names from `Intl.DisplayNames`), Alert.

## 2. Lead (`/sales/leads/<pid>`)
```
Sales / School ERP         [ Status: Talking v ]     [ New quotation ] [..]
+---------------- Requirements ------------------+ +-- Contact ------------+
| (Tiptap editor)                       [ Save ] | | Meher Works   [Edit]  |
+------------------------------------------------+ | name, email, phone    |
| Files                            [ Add file ]  | | Source: Tender  GEM/..|
| scope.pdf     1.2 MB   12 Dec      [down] [x]  | +-- Quotations ---------+
+------------------------------------------------+ | Q-0012 v2  Sent       |
                                                   +-----------------------+
```
- **Moves:** New quotation opens the builder with contact, currency and title filled.
- **States:** skeleton; not found; leaving with unsaved notes warns; an upload error stays on its row.
- **Mobile:** one column: contact, quotations, requirements, files.
- **Parts:** Breadcrumb, Select, Card, RichTextEditor, Input file, Progress, AlertDialog.

## 3. Clients (`/clients`, today's Customers) [D1]
```
Clients                                                     [ Add client ]
[ All ] [ Has account ] [ No account ]                         Search...
Client          Email              Country   Account   Projects   Owed
Asha Studio     hello@asha...      India     Yes       1          30,000

Client page:  [ Overview ] [ Quotations ] [ Projects ]
              [ Members ] [ API keys ] [ Activity ] [ Balance ]  (account only)

+-- Add / edit client -----------------------------------------------------+
| Legal name   [______________________]  Country     [India            v]  |
| Contact name [______________________]  State       [Tripura (16)     v]  |
| Email        [______________________]  GSTIN / Tax ID [_______________]  |
| Phone        [______________________]  Address     [__________________]  |
|                                                      [Cancel]  [Save]    |
+--------------------------------------------------------------------------+
```
- **Does:** country and state decide the tax on a quotation. State shows as a list for India, free text elsewhere.
- **States:** an email already used links to that client; a GSTIN format error sits on the field.
- **Mobile:** cards.
- **Parts:** DataTable, Tabs, FormDialog, Combobox, Textarea.

## 4. Quotation list (Sales > Quotations)
```
Sales                                                    [ New quotation ]
[ Leads ]  [ Quotations ]
[ Drafts 2 ] [ Sent 4 ] [ Accepted 3 ] [ Closed 5 ]            Search...
Number       Client        Title          Total       Status    Valid until
Q-0012 v2    Asha Studio   Shop website   INR 70,800  Viewed    28 Dec      [..]
Draft        Meher Works   School ERP     USD 3,200   Draft     -           [..]
```
- **Does:** Sent includes Viewed. Closed means expired or withdrawn.
- **Moves:** draft opens the builder; others open the quotation. Menu has Download, Copy link, Duplicate.
- **States:** per tab empty; "Expires in 3 days" warning badge.
- **Mobile:** card with number, client, total, status.
- **Parts:** DataTable, Tabs, Badge, RowMenu.

## 5. Builder (`/sales/quotations/new`, `.../<pid>/edit`)
Plain version: one long column with client, items, tax, schedule, terms, then Save.

Recommended [D3]:
```
Sales / New quotation                   [ Save draft ] [ Preview PDF ] [ Send ]
+------------------------------------------------------+ +-- Summary ---------+
| Client [search or add v]  Title [__________________] | | Subtotal    60,000 |
| Currency [INR v]  Valid until [28 Dec]  Language [v] | | Discount         0 |
+-- Items --------------------------------- [Add item] + | IGST 18%    10,800 |
| Item [Website design]   SAC [998314]           [..]  | | Total   INR 70,800 |
| Qty [1] Unit [fixed v] Rate [40,000]        40,000   | |                    |
| v Details (Tiptap)                                   | | Client: West Bengal|
| Item [Maintenance]                             [..]  | | so IGST            |
| Qty [4] Unit [month v] Rate [5,000]         20,000   | | Tax [Automatic v]  |
+-- Payment schedule (before tax) ------ [Add stage] --+ +--------------------+
| Advance    [30]% [18,000]  Due [On acceptance v] [x] | | Still needed:      |
| Design     [40]% [24,000]  Due [On milestone  v] [x] | | - client address   |
| Delivery   [30]% [18,000]  Due [Date v] [date]   [x] | +--------------------+
| Not scheduled: 0                                     |
+-- Scope sections --------------------- [Add section] +
| Heading [About this work]   (Tiptap)           [..]  |
+-- Terms --------------------------- [Reset default] -+
| (Tiptap)                                             |
| On the PDF: [x] company  [x] certificates  [x] bank  |
|             [x] signature                            |
+------------------------------------------------------+
```
- **Does:**
  - Tax is Automatic: CGST + SGST for a Tripura client, IGST for another Indian state, and for abroad see [D4].
  - A monthly line uses Qty as the number of months, so the total is fixed [D5].
  - The schedule is optional. Anything left shows as "Not scheduled", as in projects.
  - The number is given at first issue, not to a draft [D6].
- **Moves:** "add" in Client opens the client popup and returns here. Item menu has Move up, Move down, Duplicate, Remove. Send and Preview save first.
- **States:**
  - Skeleton on edit; a new one has one blank item.
  - Field errors inline; a schedule over the total blocks Send.
  - A failed save keeps the input; leaving unsaved warns.
  - If someone else saved meanwhile: "Changed by Riya, reload".
- **Mobile:** one column, items as stacked cards, a sticky bottom bar with total, Preview and Send, and the summary at the end.
- **Parts:** Card, Combobox, CurrencyField, DateField, SelectField, NumberField, MoneyField, Collapsible, RichTextEditor, Checkbox, Menu, Alert.

## 6. PDF preview
```
+-- Preview: Q-0012 v2 ----------------------------------------------------+
| +----------------------------------------------------------------------+ |
| |                    browser PDF viewer (scrolls)                      | |
| +----------------------------------------------------------------------+ |
|                              [Close]  [Download]  [Send]                 |
+--------------------------------------------------------------------------+
```
- **Does:** the server compiles the real PDF. A draft is stamped DRAFT, and downloading it gives no number.
- **States:** spinner "Building PDF"; a compile failure or timeout shows Retry and a reference code, never LaTeX logs.
- **Mobile:** phones often cannot show a PDF inside a page, so show "Open PDF" and "Share" instead.
- **Parts:** Dialog (extra wide, `max-w-5xl`), Spinner, Alert, Button. This is the one tall popup.

## 7. PDF page (A4, style of the packages file: ruled grid boxes, centred page number)
```
+--------+----------------------------------+---------------------+
| [logo] | ARKNOX                           | arknox.in           |
|        | Quotation                        | support@arknox.in   |
|        |                                  | +91 87873 88949     |
+--------+----------------------------------+---------------------+
| Quotation no.  Q-0012 (v2)     | Date 13 Dec  Valid to 28 Dec  |
+--------------------------------+-------------------------------+
| From: legal name, address,     | To: Asha Studio, address,     |
| GSTIN                          | GSTIN, place of supply        |
+--------------------------------+-------------------------------+
| ABOUT THIS WORK                                                |
| scope text                                                     |
+----------------------------------------------------------------+
1. Price
+---+---------------------------+-------+------+--------+--------+
| # | Item and details          | SAC   | Qty  | Rate   | Amount |
| 1 | Website design            |998314 | 1    | 40,000 | 40,000 |
| 2 | Maintenance               |998314 | 4 mo |  5,000 | 20,000 |
+---+---------------------------+-------+------+--------+--------+
|                                    Subtotal          | 60,000  |
|                                    IGST 18%          | 10,800  |
|                                    Total (INR)       | 70,800  |
+------------------------------------------------------+---------+
                              - 1 -
--- page break ---
2. Payment schedule     | Stage | When | Amount | Tax | Total |
3. Company details      | GSTIN, Udyam, ISO 9001:2015 (number, valid to),
                          Trade Mark  (only items switched on)
4. Bank details         | holder, bank, account, IFSC or SWIFT, UPI
+----------------------------------------------------------------+
| TERMS                                                          |
+----------------------------------------------------------------+
                                        For ARKnox
                                        [signature image]
                                        Name, designation
                              - 2 -
```
- **Empty blocks:** a block with nothing in it is left out, and the numbering closes up.
- **Long tables:** they use `longtable` and repeat the header row.
- **RTL:** columns mirror. Hindi and Arabic are offered only after a sample PDF is proven (spec).

## 8. Quotation (`/sales/quotations/<pid>`)
```
Q-0012  Shop website     Asha Studio    [Viewed]
[ Preview ] [ Download ] [ Copy link ] [ Send ] [ Record acceptance ] [..]
Total INR 70,800     Valid until 28 Dec     Opened 3 times, last 14 Dec
[ Summary ]  [ Versions ]  [ Activity ]

Versions    v2  13 Dec  70,800  Current      [Preview] [Download]
            v1  10 Dec  66,000  Replaced     [Preview] [Download]

Activity    14 Dec  Opened by link
            13 Dec  Email to hello@asha...   Delivered        [Resend]
View link   ...../q#8f3k...   Expires 28 Dec        [Copy] [Revoke]
```
- **Does:** `..` has New version, Duplicate, Withdraw. New version opens the builder as v3. The client keeps seeing v2 until v3 is sent. The view link sits under Activity [D7].
- **States:** expired shows a banner with "New version"; accepted locks actions and shows "Project: Shop website"; a failed email shows the reason and Resend.
- **Mobile:** Send and Share stay visible, the rest goes into the menu. Share hands the PDF to WhatsApp through the phone's share sheet, with Download as the fallback.
- **Parts:** Tabs, Badge, Table, Menu, Alert, AlertDialog (withdraw, revoke), Toast.

## 9. Send by email
```
+-- Send Q-0012 -----------------------------------------------------------+
| To       [hello@asha.example     ]  Subject [Quotation Q-0012 from ...]  |
| Copy to  [_______________________]  Message (Tiptap, prefilled)          |
| From     Arknox <info@arknox.in>    |                                  | |
| [x] Attach PDF                      |                                  | |
| Link valid until [28 Dec]           The View button is added by itself   |
|                                              [Cancel]  [Send]            |
+--------------------------------------------------------------------------+
```
- **Does:** uses the shared mail layout in the recipient's language. The sender comes from Settings > Email [D8].
- **States:** bad address on the field; no working sender links to Email settings; a failed send keeps the popup and offers Download.
- **Mobile:** stacked.
- **Parts:** FormDialog, TextField, RichTextEditor, Checkbox, DateField.

## 10. Record acceptance (staff) and the project
```
+-- Record acceptance: Q-0012 v2 ------------------------------------------+
| Accepted on  [13 Dec]               Project that will be created         |
| How  [Purchase order          v]    Name [Shop website___________]       |
| PO / reference [_______________]    Client   Asha Studio                 |
| Proof file   [ Choose file ]        Amount   INR 60,000 + tax            |
| Note  [_________________________]   Advance  18,000  due 13 Dec          |
|                                     Design   24,000  no date             |
|                                     Delivery 18,000  20 Jan              |
|                                  [Cancel]  [Accept and create project]   |
+--------------------------------------------------------------------------+
```
- **Does:** this follows the New project screen's fields, filled from the quotation and before tax. Only the name can change. No payment is marked received; it is recorded later in the project. The quotation turns Accepted and the lead Won.
- **Moves:** goes to `/projects/<pid>`, which links back to the quotation.
- **States:** proof is required for staff [D9]; already accepted says so and links to the project; a failure creates neither.
- **Mobile:** stacked, summary first.
- **Parts:** FormDialog, DateField, SelectField, TextField, Input file, Textarea.

## 11. Client page (public, no account) [D10, D11]
Plain version: the embedded PDF with an Accept button under it.

Recommended: a readable summary with the PDF one tap away.
```
(logo) ARKnox                                             [ Language v ]
Quotation Q-0012 (v2)  for Asha Studio          Valid until 28 Dec
+--------------------------------------------+ +-------------------------+
| About this work (scope)                    | | Total   INR 70,800      |
| Items          Qty    Rate     Amount      | | incl. IGST 10,800       |
| Website design  1     40,000   40,000      | | [ Accept quotation ]    |
| Maintenance     4 mo   5,000   20,000      | | [ Download PDF ]        |
| Payment schedule                           | | Questions? Email us     |
| Terms                                      | +-------------------------+
+--------------------------------------------+
Company name, address, GSTIN

Accept:
+-- Accept Q-0012 v2 ------------------------------------------------------+
| Your name    [__________________]   Code sent to h***@asha.example       |
| Designation  [__________________]   [_][_][_][_][_][_]   Send again     |
| [ ] I accept this quotation and its terms                                |
|                                              [Cancel]  [Accept]          |
+--------------------------------------------------------------------------+
```
- **Does:** view, download and accept only. Accepting creates the project with no staff step (spec) and emails a confirmation to both sides. It binds the version on screen.
- **States:**
  - Loading skeleton.
  - A wrong or revoked link gives one neutral "This link is not available".
  - Expired shows "Expired on 28 Dec, ask us for a new one", with no Accept.
  - A newer version sent while the page is open shows "Updated, please review" and reloads.
  - Already accepted shows who and when.
  - Wrong code on the field; too many tries says wait.
  - Network error keeps the input.
  - Success: "Accepted. We will send the next steps."
- **Mobile:** total and Accept in a sticky bottom bar; items become cards.
- **Parts:** Card, Table, Button, Dialog, TextField, OTPField, Checkbox, Alert, Skeleton, Select. This lives outside the admin app, so the listed coss parts are needed there [D10]. Terms stay in English as the authoritative text.

## 12. Settings > Company (`/settings/company`, Owner only)
```
Settings   [General] [Company] [Email] [Sign in] [Payments] [Tax]
+-- Legal details ------------------------------------------------- [Save] +
| Legal name [__________]   Address [______________________]              |
| Trade name [__________]   City [______]  State [Tripura v]  PIN [_____] |
| Business type [Propr. v]  Country [India v]                             |
| Website [_____________]   Email [__________]  Phone [__________]        |
| Logo [preview] [Replace]                                                |
+-- Registrations and certificates ------------------------------- [Add] -+
| Name          Number             From     Until     File   On documents |
| GST           (GSTIN, private)    Aug 24   -         view   (on)   [..]  |
| Udyam         UDYAM-TR-02-...    -        -         view   (on)   [..]  |
| ISO 9001:2015 E20240913795       Sep 24   Sep 27    view   (on)   [..]  |
| Trade mark    6590479            -        -         view   (off)  [..]  |
+-- Bank details -------------------------+-- Signature ------------------+
| Bank, account ending 4821, IFSC         | [preview]  [Upload] [Remove]  |
| [x] Show on documents                   | Name [______] Role [_______]  |
| Edit in Payments ->                     | [x] Show on documents  [Save] |
+-----------------------------------------+-------------------------------+

+-- Add certificate -------------------------------------------------------+
| Name    [______________________]   Valid from [date]  Until [date]       |
| Number  [______________________]   Next audit [date] optional            |
| File    [ Choose PDF or image ]    [x] Show on documents                 |
|                                                    [Cancel]  [Save]      |
+--------------------------------------------------------------------------+
```
- **Does:** this is the single source for document facts. Bank details are not entered twice [D12]. Files are private and are not published to the website.
- **States:** skeleton; an empty list with Add; "Expires in 60 days" or "Expired" badge (an expired one is left off new documents, with a notice); signature, bank and legal changes are audit logged [D13]; upload type and size errors.
- **Mobile:** tabs scroll, the table becomes cards, cards stack.
- **Parts:** FormCard, TextField, SelectField, Combobox, Table or DataTable, Switch, Badge, RowMenu, FormDialog, DateField, Input file, AlertDialog.

## Decisions for you
| # | Question | Recommendation | Other choice |
| :-- | :-- | :-- | :-- |
| D1 | Where clients and sales live | Rename Customers to Clients; one Sales item with Leads and Quotations | Three separate menu items |
| D2 | Lead view and statuses | Table with the five statuses | Drag board (no ready component in the app) |
| D3 | Builder layout | Full page, sticky summary, Preview on demand | Live PDF beside the form (slow, narrows the form) |
| D4 | Tax for clients outside India. **Conflict:** `projects-billing.md` says Indian tax applies in every country; you have now asked for a different rule | Default to export zero rated, with a manual override, after your CA confirms. Until then keep 18% IGST | Always Indian tax. Projects and invoices must follow the same answer |
| D5 | Monthly services | A fixed number of months in this slice | Open-ended subscription, which a project total cannot hold today |
| D6 | When the number is given | At first send, download or link, so deleted drafts leave no gap | On draft creation |
| D7 | View link | One link per quotation, always the latest sent version, copyable until revoked (the token must be stored encrypted) | A new link per version, shown once |
| D8 | Sender for quotations | New "Sales" purpose in Email settings | Use General |
| D9 | Proof when staff record acceptance | A file or a reference is required | Optional |
| D10 | Where the client page lives | Customer panel app, `/q#<token>`, never the admin app (built on 2026-12-20) | Website app |
| D11 | Proof of who accepts | Email code before accept | Link alone (anyone it is forwarded to can accept) |
| D12 | Bank details | Stay in Settings > Payments, Company only shows them. One account for now | Move them to Company, or one account per currency |
| D13 | 2FA code on Company changes | Yes for signature and legal details (bank already has it) | No code |
| D14 | Who sees Sales | Owner and Finance (the `billing` permission) | Support also sees leads, without amounts |
| D15 | Discount, not in the spec | One discount on the subtotal | None, or per line |
| D16 | Reusing content | Duplicate a quotation, one default terms text | Saved item catalogue and templates |

Left out of this slice: client decline or change requests (the spec says view and accept only), separate technical and financial tender PDFs (tender desk, step 5), and NDA or scope documents (the lead holds uploaded files).
