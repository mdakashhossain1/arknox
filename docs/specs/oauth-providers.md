# Sign in with Google, GitHub, Claude and ChatGPT (clients)

Status: built. One flow for every provider; Google's behaviour is unchanged. Staff never use
these (email, password and 2FA only). Code: `apps/api/src/oauth_sign_in.rs`,
`controllers/oauth.rs`; panel `src/auth/OAuth.tsx`, `src/account/LinkedAccounts.tsx`; admin
Settings > Sign-in methods.

## Providers

| Provider | Kind | Scope | Who the person is | Address used only when |
| :--- | :--- | :--- | :--- | :--- |
| Google | OpenID Connect, PKCE, secret in the body | `openid email profile` | `sub` | `email_verified` is true |
| GitHub | OAuth 2.0 web flow, PKCE, secret in the body | `read:user user:email` | numeric user id from `GET /user` | the `primary` and `verified` entry of `GET /user/emails` |
| Claude (beta) | OpenID Connect, PKCE; confidential (secret in the body) or public (no secret) | `openid email profile` | `sub` (unique per app) | `email_verified` is true (an absent claim counts as not verified) |
| ChatGPT | OpenID Connect, PKCE; confidential (HTTP Basic) or public (no secret) | `openid profile email` | `sub` | `email_verified` is true |

OpenID providers sign the ID token with `RS256` (Google) or `ES256` or `RS256` (Claude,
ChatGPT); the keys come from the provider's published key set and are cached. GitHub has no
ID token: the access token is used for the two account reads and then dropped. ChatGPT
sign-in is limited to selected partners (client ids start with `oaiapp_`); it stays off until
the owner has one. Defaults of all addresses are in `settings.rs` and can be overridden per
environment (`github_sign_in`, `claude_sign_in`, `chatgpt_sign_in`, `google_sign_in`), which is
how the tests use local stand-ins.

## Flow and rules (same for every provider)

1. `GET /api/v1/auth/{provider}/start?intent=sign_in|sign_up&lang=` stores state, PKCE verifier
   and nonce in the server session and redirects to the provider. Off or incomplete:
   back to the page with `<provider>_error=unavailable`.
2. `GET /api/v1/auth/{provider}/callback` uses the attempt up at once. State must match (digest
   comparison), the attempt must be at most 10 minutes old and made for this provider. Problems
   land on `/login` or `/register` with `<provider>_error=failed|cancelled|unverified_email|account_unverified|unavailable`.
3. OpenID: signature, issuer, audience (and `azp`), `exp`, `iat`, nonce are checked before any
   claim is read. GitHub: only a primary and verified address counts.
4. A known identity (provider + subject) signs in. Otherwise a verified address is needed:
   an existing account with that address is never linked on the address alone: the person goes
   to `/login/{provider}` and links with that account's password (`GET` shows the masked
   address, `POST /api/v1/auth/{provider}/link` takes `{ password }`; `invalid_current_password`,
   `too_many_attempts`, `link_unavailable`). An account whose own address is not verified is
   refused (`account_unverified`). Signing in with no account goes to
   `/register?<provider>=no_account`; signing up opens an account (random password, address
   verified, waiting client claims applied) in one transaction.
5. An identity already linked to another account, or an account that already has that
   provider, is refused at link time (`link_unavailable`). Unique keys on `(provider, subject)`
   and `(user_id, provider)` back this up.
6. Sign-in runs the same device and new-country notice as the password path. Clients have no
   2FA and no suspended state of their own (an organization is suspended, not a person), so
   there is nothing more to check than on the password path.
7. Audit log (customer actions, provider name in the entry's target, no tokens, no address):
   `oauth_signed_in` (with the usual `sign_in` entry), `oauth_linked`, `oauth_registered`,
   `oauth_unlinked`. Older `google_linked` entries still show.
8. Rate limits are the same as Google's were: the visits use the coded limiter, the password
   step the password limiter.

## Account page

`GET /api/v1/auth/identities` lists linked providers (`provider`, `linked_at`, `can_unlink`);
`DELETE /api/v1/auth/identities/{provider}` unlinks. Unlinking is refused with
`last_sign_in_method` when it is the only way left to sign in: the account was opened by a
provider, has no other linked provider and has no password reset or change on record. The
panel shows the section only while something is linked and disables the button with the reason.
Linking an extra provider happens through sign-in with the matching verified address.

## Data

- `oauth_identities`: `user_id`, `provider`, `subject`, `created_at`, `last_used_at`,
  `opened_account`. No tokens, no address, no profile. Google's old `google_identities` rows were
  moved in by the migration (`opened_account` true, so unlinking stays blocked until another way exists).
- `platform_settings`: per provider `<p>_on`, `<p>_client_id`, `<p>_client_secret` (encrypted with
  the staff keys, context `platform_settings:<p>_client_secret`) and `<p>_client_secret_updated_at`.
- `GET /api/v1/platform` answers `google`, `github`, `claude`, `chatgpt`: true only while the
  provider is on and complete (id set, and a readable secret where one is required: Google, GitHub).
- Admin: `PUT /api/v1/admin/settings/{google|github|claude|chatgpt}` (owner, fresh code),
  shown as one card per provider with the redirect URI to register.

## What the owner registers

Redirect URI is exactly `<PANEL_URL>/api/v1/auth/<provider>/callback`; the admin card shows it.

- Google: OAuth client (web application) in Google Cloud Console; authorized redirect URI as above; client id and secret.
- GitHub: OAuth app in GitHub developer settings; authorization callback URL as above; client id and a client secret.
- Claude: app for Sign in with Claude in the Claude Console (beta); redirect URI as above; client id (`clid_…`); a secret only for a confidential client.
- ChatGPT: request a client id (`oaiapp_…`) from OpenAI (selected partners); register the redirect URI as above; a secret only if OpenAI made a confidential client (`client_secret_basic`).

Decisions: one button per enabled provider in a vertical list on sign-in and sign-up; no
auto-linking by address; brand names are not translated; provider marks are the providers' own.
