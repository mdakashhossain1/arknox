# Panel sign in and sign up screens

Approved 2026-12-12: design "B, product preview".

## Layout

- From `lg` up: form on the start half, live product preview on the end half.
- Below `lg`: the form only.
- Screens: sign in, create account, forgot password, new password, plus their sent, error
  and loading states.
- Footer under the form: Privacy, Terms, Help (website pages) and the language menu.
- Create account and new password show a strength bar. It follows the length, but a single word
  with digits or marks around it, or a password with the person's name or address in it, stays
  at the middle and never turns green. The server decides. Create account links the Terms and
  Privacy Policy.
- No social sign-in: the API has none.

## Product preview

- A working React component, not an image.
- A pointer moves through the panel's menu and the main area changes with each feature.
- Features that are not built yet are marked "Coming soon". All data is marked "Sample"; no
  statistics or customer claims.
- It can be paused, visitors can click a feature themselves, and it stays still when the
  system asks for reduced motion.

## Verify email (23 Dec 2026)

The mailed link opens `/verify-email#<token>`; the token goes to `POST /auth/verify` in the body.

- Signed in to the same account: verified at once.
- Otherwise the server answers `sign_in_needed`: the screen asks for the account's password, with
  "Forgot password?" beside it (a reset also proves the address). A wrong password is said at the
  field and can be tried again.
- A link that is unknown, expired or of another account says it is not valid.
- Once used, the token leaves the address and the browser's history; a refresh still says the
  email is verified.

## Later

The dashboard itself follows the same menu: Home, API keys, Settings.
