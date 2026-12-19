---
name: legacy-code-sources
description: Where the legacy code copies in the new arknox project came from; user will explain project goals step by step (Hindi)
metadata:
  node_type: memory
  type: project
  originSessionId: ae5aafd1-2c63-502e-91f2-2f58cb2c6384
  modified: 2026-12-12T14:44:17.289Z
---

Started a new project on 2026-12-12; the user writes in Hindi and said they will explain the project's fundamentals step by step. First steps done:

- `arknox-legacy-code/` (CodeIgniter main code + database) from `Desktop\arknox\public_html_seo.zip` and `u180592607_arknox.sql`, plus the gst/seo patch SQL files.
- `arknox-legacy-laravel/` (an earlier creativlab clone) was deleted at the user's request on 2026-12-12.
- Legacy CodeIgniter code was pushed to github.com/mdakashhossain1/arknox branch `arknox-legacy` (commit b12945a7); `main` was then reduced to a README (493f28df) at the user's request, so the code lives only on `arknox-legacy`. No new personal data, .env or dumps were pushed; KYC documents and a SQL dump are still tracked on `arknox-legacy` and remain in `main` history.
- 2026-12-12: the user had `arknox-2.0-laravel-backup/` deleted as useless (its uncommitted KYC work went with it) and asked for a fresh creativlab clone as `creativlab-laravel/` (main b504443, no .env) as the Laravel reference. They do not want it named arknox.

**Why:** these are reference copies of the old system.

Updated database: `arknox-legacy-code/database/arknox_database_updated.sql` = 2026-12-02 dump + gst_applicable.sql + seo_service.sql. Importing into local XAMPP needs utf8mb4_uca1400_ai_ci replaced with utf8mb4_unicode_ci.
