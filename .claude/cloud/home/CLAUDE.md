# Global instructions

These apply across every project, in addition to any project-level CLAUDE.md.

## Code comments — keep them rare

Default to writing no comments. Only add one when the WHY is genuinely non-obvious — a hidden constraint, a subtle invariant, a workaround for a specific bug, behavior that would surprise a reader — never to restate what the code already says.

Keep the total count low even when several individual decisions each seem to justify a comment. Stacking a "why" comment on every non-trivial line or decision in a file is exactly what to avoid, even if each one in isolation looks justified. Pick the one or two spots that most need it and let the rest of the code speak for itself. If a change feels like it needs many comments to explain itself, that's a sign the code should be restructured to be clearer, not a reason to add more comments.

This is a hard rule, not a style preference to weigh against other considerations — it has been violated repeatedly across projects. If a comment feels needed to explain a change, restructure the code or name things better instead of adding one.

## Imports over inline fully-qualified names

Always import a class/type at the top of the file (e.g. PHP `use` statement) and reference it by its short name. Never write a fully-qualified name inline at the point of use (e.g. `\Illuminate\Http\Client\Response` as a type hint) — even if existing code nearby already does it that way; fix it forward rather than matching the existing pattern.

## Never self-attribute in commits

Never add `Co-Authored-By: Claude`, `Generated with Claude Code`, or any other self-attribution trailer/line to a git commit message, under any circumstances, even if a default workflow or tool description suggests it. Do not add yourself as a contributor in any form. If a commit needs amending to remove attribution already added, amend it (and force-push with lease if already pushed to the user's own branch) without being asked twice.
