# Panel sign in and sign up screens

Approved 2026-12-12: design "B, product preview".

## Layout

- From `lg` up: form on the start half, live product preview on the end half.
- Below `lg`: the form only.
- Screens: sign in, create account, forgot password, new password, plus their sent, error
  and loading states.
- Footer under the form: Privacy, Terms, Help (website pages) and the language menu.
- Create account and new password show a strength bar. Create account links the Terms and
  Privacy Policy.
- No social sign-in: the API has none.

## Product preview

- A working React component, not an image.
- A pointer moves through the panel's menu and the main area changes with each feature.
- Features that are not built yet are marked "Coming soon". All data is marked "Sample"; no
  statistics or customer claims.
- It can be paused, visitors can click a feature themselves, and it stays still when the
  system asks for reduced motion.

## Later

The dashboard itself follows the same menu: Home, API keys, Settings.
