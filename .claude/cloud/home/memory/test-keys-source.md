---
name: test-keys-source
description: Where the user said to find gateway/mail testing keys; test keys only
metadata:
  node_type: memory
  type: reference
  originSessionId: ae5aafd1-2c63-502e-91f2-2f58cb2c6384
  modified: 2026-12-13T09:47:48.913Z
---

On 2026-12-13 the user said testing keys are in the settings of the Arknox legacy database: table `settings` in `arknox-legacy-code/database/arknox_database_updated.sql`, JSON values (`razorpay_settings`, `cashfree_settings`, `smtp_settings`, `google_oauth_settings`, `turnstile_settings`). Razorpay and Turnstile have test keys; Cashfree test fields are empty.

**How to apply:** use test keys only, never the live ones, and never print or commit any of them. The SMTP entry is a real mailbox, so ask before sending with it. Read only that table, not client data. See [[legacy-code-sources]].
