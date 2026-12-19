---
name: handoff
description: Summarize the current project state for the next Claude Code or Codex session and, when asked, update HANDOFF.md.
argument-hint: "[update]"
disable-model-invocation: true
---

# Handoff

Arguments: $ARGUMENTS

`/handoff` produces a concise summary in the conversation and changes nothing. `/handoff update` also updates `HANDOFF.md`. An explicit owner request to update the handoff is equally sufficient.

## Steps

1. Read the current `HANDOFF.md`.
2. Inspect Git with read-only commands, as far as it exists:
   - No repository: say so and continue. Never initialize one.
   - Repository with no commits: report `git status` only.
   - No earlier handoff to compare against: summarize recent `git log` and `git status`.
   - Normal history: current branch, `git status`, recent `git log`, and changes since `HANDOFF.md` was last modified.

   Missing Git information is reported, not treated as a failure.
3. Check task states under `tasks/` and any open findings under `reviews/`, if those directories exist.
4. Summarize using the existing `HANDOFF.md` sections:
   - Current phase
   - Completed work
   - Confirmed decisions (approved by the owner)
   - Proposed decisions (not yet approved)
   - Outstanding questions and open review findings
   - Blockers
   - Incomplete work, with branch and commit references
   - Next authorized activity
   - References

## Rules

- Keep it short enough to read in two minutes. Link to authoritative documents instead of repeating specifications, requirements, architecture or conversations.
- Remove items that are no longer current rather than letting the file grow.
- Do not record a decision as confirmed unless the owner confirmed it.
- Do not name a next activity the owner has not authorized.
- Never include credentials, tokens, customer data or other sensitive information.
- Do not commit the change unless the owner authorizes it.
