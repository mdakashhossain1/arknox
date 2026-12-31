# AI connection (MCP) for website content

Status: built 1 Jan 2027 on `integration`, without approval; the owner reviews later. Every
default below is a decision the owner can change.

External AI tools (Claude, Gemini, ChatGPT or any MCP client) write website content from their
own chat. The API is a remote MCP server; the admin issues the tokens. It reuses the content
rules of `docs/specs/content.md` and `docs/specs/blog-seo.md`: nothing the admin refuses is
accepted here.

## Scope of the tools

Content only: blog posts, FAQ, SEO fields, website images and the sitemap. Never money, users,
clients, orders, secrets or settings. Website content belongs to the platform, not to a client
organization, so these tables carry no organization; a token belongs to the staff member who
issued it and stops with them.

## Server

`POST /api/v1/mcp`, MCP Streamable HTTP, JSON-RPC 2.0, one JSON object per request and one JSON
answer (no stream, no batch). `GET` and `DELETE` answer 405. Protocol versions `2025-11-25`,
`2025-06-18` and `2025-03-26` are accepted; the client's is echoed back, otherwise the newest
is offered. Notifications answer 202. Methods: `initialize`, `ping`, `tools/list`, `tools/call`.

A tool failure is a result with `isError: true` and `{"error":"<code>"}`; a protocol failure is a
JSON-RPC error whose message is a code. Answers never carry a row number, only `pid`.

## Tokens

Made in the admin, **Content > AI connection**, by staff with `manage_content` (Owner,
Support), after a fresh authenticator code (staff sign-in already needs two-factor).

| Field | Rule |
| :--- | :--- |
| Format | `mcp_` plus 43 random URL-safe characters; only its SHA-256 is stored; shown once |
| Scope | `read`, `draft` (includes read) or `publish` (includes draft) |
| Expiry | 1 to 365 days, default 90 |
| Rate limit | 1 to 600 calls a minute, default 60, per token |
| IP | optional list of addresses; empty means any |
| Limits | at most 10 live tokens |
| Revoke | the issuer or an Owner; effective at once; revoked rows stay listed |

A token stops working when it expires, is revoked, its owner is disabled, or the owner's role
loses `manage_content`. Failures answer 401 `invalid_token` (one code for unknown, expired,
revoked or owner gone), 403 `ip_not_allowed`, 429 `rate_limited` with `Retry-After`.

## Tools

| Tool | Scope | What |
| :--- | :--- | :--- |
| `content_guidelines` | read | our style, SEO and format rules, limits and the shortcodes |
| `list_content` | read | posts, FAQ groups or categories; filter by status and text |
| `get_content` | read | one post, with its words in every language |
| `create_draft_post` | draft | a new post; always a draft |
| `update_draft_post` | draft | changes the given fields of a draft; a live post is refused |
| `set_seo_fields` | draft | SEO title and description of a post; of a live post needs publish |
| `list_faq` | read | groups with their questions |
| `create_faq_group`, `create_faq` | draft | a question starts hidden; showing it needs publish |
| `list_media` | read | website images |
| `upload_image` | draft | PNG or JPEG, base64, up to 5 MB, the admin's image checks |
| `get_sitemap_status` | read | the public addresses the content gives, counts, deploy hook set |
| `publish_post` | publish | needs an English SEO title and description; may schedule |
| `unpublish_post` | publish | back to draft (the rollback) |
| `refresh_sitemap` | publish | asks the website to rebuild; once per 5 minutes |

The sitemap itself is made by the website at build time from published content. "Refresh" is
therefore a rebuild request through the existing deploy hook.

## Safety

- Post bodies go through `rich_text::clean`; every word through the same `texts::clean` as the
  admin. Hindi and Arabic are optional; the guidelines tell the AI not to machine-translate.
- No tool deletes anything. A draft is never public. Edits to live content need `publish`.
- Every tools call, allowed or refused, writes an `mcp_calls` row (token, tool, outcome, target,
  address) and an audit-log row `mcp_call` with the token's owner as actor. Token creation and
  revoking write `mcp_token_created` and `mcp_token_revoked`. Publishing and unpublishing also
  write the usual `content_published` and `content_unpublished`. A call with an unknown token
  writes `mcp_denied` with the address.
- The route also has the per-key and per-address limit of the other API-key routes.
- The 1 MB JSON limit is raised to 8 MB for this route only, for images.

## Rollback

Unpublish a post (`unpublish_post`, or the admin), revoke the token (stops at once), or read the
audit log to see what each token did. Earlier text of an edited draft is not kept.

## Admin screen

Content tab **AI connection** (Hugeicons, coss components, English, Hindi and Arabic):

```
AI connection (MCP)                                       [ + New token ]
Server address  https://api.example.org/api/v1/mcp   [Copy]
Set up:  [Claude] [Gemini] [ChatGPT]   numbered steps, with the address and a token field
Tokens   Name  Scope  Expires  Last used  Limit  [Revoke]
Recent activity   When  Token  Tool  Result
```

New token dialog: name, scope, days, calls a minute, allowed addresses, code. The token is shown
once, with a copy button, in a second dialog.

## Out of scope

OAuth for MCP, resources and prompts, streaming, deleting content, FAQ editing after creation
(done in the admin).
