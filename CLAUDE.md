# Arknox

Reply to the user in Hindi. Code, commits and docs are in English.

Code is in `arknox-platform` (`apps/api` Rust/Loco, `apps/panel` React, `apps/web` Astro).
The other top-level folders are local references and are never committed.

## Team

The main session leads: it gives each agent the context it needs, passes one agent's
findings to the next, and reports to the user. Agents do not talk to each other.

| Step | Agent | When |
| :--- | :--- | :--- |
| 1. Wireframe | `wireframer` | A new screen or a layout change. Wait for the user's approval before building. |
| 2. Build | `frontend-builder`, `backend-builder` | The part of the change each one owns. |
| 3. Test | `qa-tester` | Every change in behaviour or UI. |
| 4. Review | `code-reviewer` | Every change before it is committed. |
| 5. Security | `security-reviewer` | Auth, payments, personal data, uploads or a new public endpoint. |

Fix what testing and review find, then test again. A text or one-line fix needs only
steps 2 to 4 as far as they apply; do not start the whole team for it.

## Design

- Reuse before writing: shadcn/ui first, then shadcn-compatible registries
  (Magic UI, Aceternity UI, 21st.dev). Hand-write a component only when none fits.
- Check a third-party component's licence and source before adding it, and restyle it
  with our tokens.
- Heavy animation belongs on the public website, not in the panel.
