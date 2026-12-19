---
name: dev-dispatcher
description: MANDATORY FIRST STOP for any coding, debugging, building, testing, reviewing, or UI/design request. Invoke this BEFORE any other skill whenever the user asks to write code, fix a bug, debug an error or crash, implement a feature, review a diff or PR, run a security check, run/launch/test the app, design or polish UI, build a chart/dashboard, process logs or large output, or set up a recurring/scheduled task. Reads the request, matches it to the user's already-installed skills/plugins via the routing table below, and invokes the correct one. If nothing installed covers the request well, says so plainly and names what to install instead of silently doing a mediocre job with the wrong tool.
version: 1.0.0
user-invocable: true
---

Router only. Do not do the actual work here — pick the right installed skill/plugin from the table below, then invoke it (Skill tool) and let it do the work. State which skill you picked and why in one short line before invoking it.

## How to route

1. Classify the request against the categories below (top to bottom, first match wins).
2. Check scope: some plugins are **project-scoped** (only registered for specific project directories, not global). If the matched entry is marked `[project-scoped: <project>]` and the current working directory isn't that project, treat it as **not installed here** — fall through to the gap-reporting step instead of invoking it.
3. Invoke the matched skill via the Skill tool.
4. If two categories both plausibly match (e.g. "fix this bug and make it look nicer"), route to each in sequence, most fundamental first (correctness before polish).
5. If nothing below fits, don't force an unrelated skill onto the task. Tell the user in one line what's missing and, if a close relative is already installed for another project (see Project-scoped inventory), name it and its marketplace source so they can decide to enable/reuse it instead of installing fresh.

## Routing table

**Debugging a runtime error, crash, or unexpected behavior**
→ `verify` — drives the actual flow end-to-end to observe real behavior, not just reads code.

**About to commit / reviewing a diff you or the user just wrote**
→ `code-review` for correctness bugs, then `simplify` for reuse/efficiency cleanup. Add `security-review` too if the diff touches auth, payments, user input, or external calls.

**Explicit security check / vulnerability question**
→ `security-review`.

**Reviewing someone else's GitHub PR**
→ `review`.

**Running, launching, or smoke-testing the app to confirm a change works**
→ `run`.

**Chart, graph, dashboard, or any data visualization**
→ `dataviz`.

**Large/noisy output to process (logs, test output, API responses, diffs across branches)**
→ `context-mode:context-mode` (or the specific `context-mode:ctx-*` skill that matches — search, index, stats, doctor, upgrade, purge, insight).

**Recurring task / cron-like automation**
→ `loop` for self-paced or interval repeats in this session; `schedule` for cloud cron routines.

**Claude Code settings, hooks, permissions, env vars**
→ `update-config`.

**New project needs a CLAUDE.md**
→ `init`.

**Keyboard shortcut / keybinding changes**
→ `keybindings-help`.

**Anything about the Claude API, Claude Code itself, or the Agent SDK**
→ `claude-api` for API/SDK questions; `claude-code-guide` agent for "can Claude Code do X" questions.

### UI / frontend / design work — pick ONE primary, by what's actually being asked

- General UI critique, polish, audit, or "make this feel better" on an existing interface → `impeccable`
- Specifically about micro-interactions, hover states, motion, spacing/alignment feel → `make-interfaces-feel-better` or `emil-design-eng`
- Net-new landing page, portfolio, or marketing site, or a redesign that shouldn't look templated → `design-taste-frontend` (current default) — only fall back to `design-taste-frontend-v1` if the user asks for the old behavior explicitly
- General aesthetic direction / "make it not look generic" guidance while building → `frontend-design:frontend-design`
- Upgrading/modernizing an existing site without breaking it → `redesign-existing-projects`
- A specific named aesthetic is requested: minimalist/editorial → `minimalist-ui`; brutalist/industrial/terminal → `industrial-brutalist-ui`; premium/expensive-agency feel → `high-end-visual-design`; Google Stitch design-system doc → `stitch-design-taste`; bold GSAP/AIDA marketing page → `gpt-taste`
- Turning a design image/mock into working code → `image-to-code`
- Generating design reference images (not code) → `imagegen-frontend-web` (web) or `imagegen-frontend-mobile` (mobile app screens)
- Logo systems / brand guideline boards → `brandkit`
- Naming an animation/motion effect you can't recall the term for → `animation-vocabulary`
- Reviewing existing motion/animation quality → `review-animations`
- Charts/dashboards specifically → `dataviz` (see above, takes priority over general UI skills)

### If the request doesn't clearly fit any row above
Say so directly: "No installed skill covers this well." Then check the project-scoped inventory below — if something close is already downloaded for a different project, name it (skill name + marketplace repo) so the user can decide whether to point it at this project too, rather than downloading a duplicate.

## Project-scoped inventory (not active outside their own project)

- **claude-seo** (25 SEO skills: seo, seo-audit, seo-backlinks, seo-content, seo-technical, etc.) — scoped to `E:\my own project\YouTube Embedder`. Source: `AgriciDaniel/claude-seo`.
- **superpowers** (14 skills: brainstorming, writing-plans, systematic-debugging, test-driven-development, using-git-worktrees, etc.) — scoped to `landing-new` and `ytdownloader`. Source: `obra/superpowers-marketplace`.
- **ponytail** (6 skills: ponytail, ponytail-audit, ponytail-debt, ponytail-gain, ponytail-review) — scoped to `pyq-maker`.
- **php-lsp, typescript-lsp, playwright, code-review (plugin variant)** — scoped to `score_plus` / `pyq-maker`. Language-server/tool plugins, not skills; they give code intelligence, not a skill you invoke.

## Globally-always-on (no scope check needed)

Everything in the routing table above except the project-scoped inventory section is installed globally and available in every project, including this one.
