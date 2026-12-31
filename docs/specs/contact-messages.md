# Contact messages

The website's contact form stores every message, tells the support address by mail and lists
it in the staff app. The old behaviour (only a `wa.me` link built in the browser) lost the
message whenever the visitor did not press send in WhatsApp.

## Flow

1. The visitor fills the form on `/contact` (any language). The page posts JSON to
   `POST /api/v1/public/contact` on its own origin, so the site's CSP (`default-src 'self'`) is
   unchanged. The production route `<site>/api/v1/public/contact` must reach the API edge worker
   (see Open items).
2. The API cleans and checks the fields, stores the row, then tells every notification channel.
   It answers `201 {"ok":true}`.
3. On `201` the page shows a thanks text and a "Continue on WhatsApp" link (the free
   `wa.me` click-to-chat link, optional). On any other answer, including `429`, a network
   failure or a refused field, the page says so and opens WhatsApp after three seconds, so the
   lead is never lost.
4. Staff open **Messages** in the staff app (Owner and Support; the `support_actions`
   permission), read a message, and press **Mark handled**. That writes `contact_message_handled`
   to the staff audit log with the actor, time and address, once; pressing it again changes nothing.
   Opening a message is written to the activity log as `client_data_viewed`.

## Fields

| Field | Rule |
| :--- | :--- |
| `name` | 2 to 100 characters, no `<`, `>`, control or invisible direction characters |
| `email` | valid address, at most 254 characters, lower-cased, no control characters |
| `phone` | 7 to 15 digits, at most 25 characters; digits, `+`, space, `-`, `.`, brackets |
| `service` | `App Development`, `Web Development`, `Source Code Purchase`, `Consultation` or `Other` |
| `message` | 1 to 1,000 characters, line breaks and tabs allowed, other control characters refused |
| `website` | honeypot, hidden from people; when filled the API answers `201` and stores nothing |

Errors are codes: `invalid_name`, `invalid_email`, `invalid_phone`, `invalid_service`,
`invalid_message`, `invalid_request`, `too_many_attempts` (429 with `Retry-After`),
`bot_check_failed`.

## Table `contact_messages`

`pid` (UUID v4, the only id that leaves the server), `created_at` (UTC), `name`, `email`, `phone`,
`service`, `message`, `ip`, `country` (from the trusted proxy header, may be empty), `status`
(`new` or `handled`), `handled_by` (staff `pid`), `handled_at`. Row numbers are never sent.

## Abuse protection

- Per client address: the existing coded rate limit (`auth_rate_limit`), answering `429 too_many_attempts`.
- Per email address: three messages an hour, counted in the table; the fourth gets `429` with `Retry-After`.
- Turnstile: `platform::verify_bot` runs only while the platform bot check is switched on; no new setting.
- The answer never depends on whether the email belongs to an account: no account is looked up.
- The message body is never logged and never put in a mail subject.

## Notification channels

`contact::Channel` lists the ways staff hear about a message. The stored row and the staff inbox
are always on and are not a channel. Today there is one channel:

| Channel | What it does |
| :--- | :--- |
| `Email` | queues the job `mail.contact_message`, which mails the support address (the company profile's email) from the `General` mail purpose; template `src/mailers/contact/notice` (English only, internal) |

### Later: WhatsApp API (extension point, not built)

The owner decided not to use the official WhatsApp Business API now (cost); the server calls no
WhatsApp API. If it is wanted later, add a `Channel::WhatsApp` variant to `Channel::ALL` with its
own job; the form, the table and the staff screen do not change. The free `wa.me` link on the
website stays an optional extra after the message is saved.

## Staff screen

Messages (`/messages`): tabs New, Handled and All, newest first, 20 a page; a sheet shows one message
with Reply by email and Mark handled. Routes: `GET /api/v1/admin/contact-messages`,
`GET /api/v1/admin/contact-messages/{pid}`, `POST /api/v1/admin/contact-messages/{pid}/handle`.

## Retention

No deletion job exists for this table today, so nothing deletes messages. Open item: delete
messages 12 months after `created_at` with a daily job, and record it in
`docs/legal/data-inventory.md`.

## Open items

- Retention job (above).
- Route the site's `/api/v1/public/contact` path to the API edge worker in production
  (`apps/edge`), or the form falls back to WhatsApp every time.
- With the platform bot check on, the form sends no Turnstile token yet, so the API refuses it
  and the visitor is sent to WhatsApp. Add the widget to the page before switching the check on.
- The support address is the company profile email; the mail is skipped, with a log line, while it is empty.
