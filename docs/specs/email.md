# Email: several senders, one place to manage them

Status: approved by the user on 2026-12-13. Build order: the admin screen on sample data, then
the API once the billing tables are in.

Requested by the user on 2026-12-13: separate addresses (no-reply, info, support and so on),
different things sent from different addresses, and room for later automations (automatic
replies, finding jobs, clients and projects, newsletters) without reworking the section.

## Model

| Thing | What it is |
| :--- | :--- |
| Connection | A mail server login: host, port, encryption, username, password. |
| Sender | An address people see: from name, from address, reply-to, and the connection it uses. |
| Purpose | A kind of mail, fixed in code. Each purpose is assigned to one sender. |

A purpose with no sender uses the default sender. A future feature adds its own purpose and
appears in the list by itself; the admin only picks a sender for it.

| Purpose | Mail in it | Suggested address |
| :--- | :--- | :--- |
| Account and security | email check, password reset, staff invite, 2FA lock | `no-reply@arknox.in` |
| Billing | receipts, instalment reminders, balance, auto-pay | `billing@arknox.in` |
| Hosting alerts | site stopping, payment overdue | `alerts@arknox.in` |
| General | contact-form answers, notes to a client | `info@arknox.in` |
| Marketing | newsletter, offers | `news@news.arknox.in` |

- Marketing uses its own connection and subdomain, so that spam complaints about a newsletter
  do not stop password resets from arriving. It goes only to people who opted in and always
  carries an unsubscribe link.
- There is no support desk (dropped earlier). A `support@` address can still be added as a
  sender or reply-to that lands in a normal mailbox.

## Screen: admin > Settings > Email

```
Email
[ Senders ]  [ Connections ]  [ What is sent from where ]

Senders                                                      [ + Add sender ]
+---------------------------------------------------------------------------+
| Arknox            no-reply@arknox.in   Main server   Default   [Test] [..] |
| Arknox Billing    billing@arknox.in    Main server             [Test] [..] |
| Arknox News       news@news.arknox.in  Bulk server   Off       [Test] [..] |
+---------------------------------------------------------------------------+

Add sender (popup, two columns)
  From name      [..............]   Reply-to     [..............] optional
  From address   [..............]   Connection   [ Main server  v]
                                             [ Cancel ]  [ Save, asks 2FA code ]

Connections                                              [ + Add connection ]
| Main server   smtp.hostinger.com:465   TLS   no-reply@...   Last sent OK    |

What is sent from where
| Account and security    emails about sign-in and passwords   [ no-reply@ v ] |
| Billing                 receipts and reminders               [ billing@  v ] |
| Hosting alerts          site and payment warnings            [ default   v ] |
| General                 replies and notes                    [ info@     v ] |
| Marketing               newsletter, opted-in people only     [ news@     v ] |
```

## Rules

- Passwords are write-only and stored encrypted, like the other admin secrets.
- Every change asks for the 2FA code and is written to the audit log.
- A sender or connection that is in use cannot be deleted, only replaced first.
- Account and security mail cannot be switched off.
- A test send goes only to the signed-in staff member's own address.

## Settled while building the screen

- A sender can be switched off; mail assigned to it is not sent, and its row says so. The
  default sender and the account and security sender cannot be switched off.
- Marketing uses a sender, connection and domain that no other mail uses.
- A test can be sent from a switched-off sender.
- The first sender added is the default.

For the API: changing a connection's host, port or username asks for its password again, so a
stored password is never sent to a new host. The test recipient comes from the session.

## Settled while building the API (2026-12-19)

- A sales purpose sits beside the others (quotations and replies to enquiries), as on the
  screen.
- Encryption choices are TLS / SSL (port 465), STARTTLS (587) and None. None is only for a
  local test server such as Mailpit, in development and tests; a password is never sent over
  it. Outside development and tests a host must resolve to public addresses only. The
  mailer looks the name up again when it connects, so a name that changes its answer in
  between is not stopped; only an Owner with a fresh code can store a host.
- Changing the encryption also asks for the password again, as host, port and username do.
- With no sender set up yet, the server's own mailer settings still send account mail.
- A test send is limited to ten per staff member in ten minutes, on top of the per-client
  limit. Failed sends are shown as the connection's last send and are not audited.
- A sender or connection removed by someone else answers `already_removed`, so the admin
  app does not read it as an ended session.

## Later, not in this work

Receiving mail (automatic replies, reading job or project enquiries) and finding clients are
separate modules. The connection list leaves room for incoming-mail settings. Unrequested
mail to people who did not opt in is restricted by law in many countries, so outreach needs
its own rules before it is built.

## Language of client account mail (decided 20 Dec 2026)

The owner decided that client account mail (the welcome mail with the email check link, and the
password reset mail) is written in the client's language.

- `users.language` holds `en`, `hi` or `ar` (default `en`, which older accounts get).
- Sign up sends the panel's language; any other value, or none, is stored as English.
- `PUT /api/v1/auth/language {language}` (signed in) sets it; `invalid_language` for any other
  value. The panel sends it whenever the language it is used in differs from the stored one, so
  the mail follows the last language the person used.
- `GET /api/v1/auth/current` returns `language`.
- Templates are in `src/mailers/auth/{welcome,forgot}/{en,hi,ar}`; the Arabic ones are right to
  left. Staff mail (invite link, 2FA lock) stays English.

## Project mail (built 21 Dec 2026)

Client project mail (new project, amount change, payment received, payment reversed) goes
from the Billing purpose, in the recipient's language, with templates in
`src/mailers/billing/<kind>/{en,hi,ar}`. Rules and recipients are in `projects-billing.md`.

Amounts in project mail come from `money::shown`, per the project's currency: its own
minor digits, Indian digit groups only for INR (thousands for every other currency), and
its common sign only where one is unambiguous (`₹`, `$` for USD, `€`, `£`, `¥`); every
other currency, other dollars included, is written with its code (`AED 1,250.00`,
`CAD 120,000.00`). A minus comes before the sign. Digits stay Latin in every language,
as on invoices and quotations.
