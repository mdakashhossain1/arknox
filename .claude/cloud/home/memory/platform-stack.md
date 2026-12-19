---
name: platform-stack
description: "Stack and state of arknox-platform, the from-scratch rewrite of the legacy Arknox site"
metadata:
  node_type: memory
  type: project
  originSessionId: ae5aafd1-2c63-502e-91f2-2f58cb2c6384
  modified: 2026-12-12T16:03:59.100Z
---

`arknox-platform/` replaces the legacy CodeIgniter site. The user chose Rust + Loco (on Axum) on 2026-12-12; frontend React (panel) and Astro (public site, phase 1); target GCP Cloud Run + Cloudflare free tiers + Neon; must absorb many future IT services (email, OTP, PDF, AI, booking) without re-architecting.

**Why:** the user wants production-grade security, low cost and as much pre-built, tested library code as possible.

**How to apply:** prefer Loco's built-ins before writing code; explain choices in simple Hindi before big steps (the user stopped coding once to ask for that). Phase 0 (auth with database sessions, organizations, hashed API keys, audit log) is built and uncommitted; nothing deployed. Local Postgres is portable, in `%LOCALAPPDATA%\arknox-dev`. See [[legacy-code-sources]].
