---
name: team-and-design-workflow
description: "How the user wants work done - wireframe first, ready-made components over hand-written UI, a team of role agents"
metadata:
  node_type: memory
  type: feedback
  originSessionId: ae5aafd1-2c63-502e-91f2-2f58cb2c6384
  modified: 2026-12-12T16:46:27.415Z
---

For any new screen or element, show a text wireframe in chat before building it; no HTML mockups (user, 2026-12-12: prototypes should cost as little code as possible). The look is judged on the real screen built from ready-made components. Prefer ready-made modern components (shadcn/ui and compatible registries, 21st.dev) over hand-written UI. Use role agents (build, test, review, security) that work as a team on changes; they are defined in the repo's `.claude/agents` with the flow in the root CLAUDE.md.

**Why:** the user says design is not their strength and they want speed, quality and long-lasting choices; they add the features.

**How to apply:** this is a standing request from 2026-12-12 to use those agents for this project's changes. Keep it proportionate for tiny fixes. Git root is `E:\my own project\arknox`, pushing to `main` of github.com/mdakashhossain1/arknox. See [[platform-stack]].
