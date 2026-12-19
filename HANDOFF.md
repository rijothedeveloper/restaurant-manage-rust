# Handoff

Last updated: 2026-12-18

## Current phase

Phase 0 — engineering environment and project governance — is complete and was accepted by the owner on 2026-12-18. Phase 1 — Product Discovery is the next planned phase. It has not started and requires separate owner authorization.

## Completed work

- Shared and Claude-specific instructions: `AGENTS.md`, `CLAUDE.md`.
- Project navigation: `README.md`.
- Two read-only subagents in `.claude/agents/`.
- Five skills in `.claude/skills/`.
- These 11 files form the initial local commit on `main`, authorized by the owner. There is no remote and nothing has been pushed. The primary repository is maintained locally on the founder's Mac.

## Validation status

All Phase 0 validation is complete.

- Independent Codex review of the Phase 0 files is complete, and all ten of its findings are resolved, as confirmed by the owner.
- Static configuration validation: both subagent tool configurations and all five skill metadata configurations were inspected, and `claude plugin validate .claude/skills` passed.
- Live execution in Claude Code: both read-only subagents and all five skills passed, including the `/handoff update` write path.
- The live tests used hypothetical inputs. Nothing from them is a requirement or a decision.

## Confirmed decisions

- Roles: Claude Code owns architecture, technical design and reviews. Codex owns implementation and testing. The founder approves significant decisions. See `AGENTS.md`.
- Dbmate is the database migration tool.
- Helcim is the initial payment processor.
- Stripe integration is deferred.
- Development workflow and task states as written in `AGENTS.md`.
- Orders and payments have independent lifecycles.
- Git: one branch per implementation task, related minor documentation changes may be grouped, and no commit or push without owner authorization.
- Keep the two subagents and five skills. No additional agents, skills, hooks, configuration or governance documents.

## Proposed decisions (not yet approved)

- The rest of the technology direction in `AGENTS.md`, including Serde, is a baseline for architecture evaluation, not a set of accepted decisions.
- Native AI provider SDKs are a preference where appropriate, not a requirement.

## Outstanding questions

- Whether and when a remote will be used.
- Whether to add a `.gitignore`. `.DS_Store` is untracked and was left out of the initial commit.
- MVP scope and the first commercial capability. To be settled in product discovery.
- The product vision exists only in the owner's Phase 0 brief. It should be recorded in `docs/product/` during discovery.

## Blockers

None.

## Next authorized activity

None. Phase 1 — Product Discovery is the next planned phase. Do not start it until the owner authorizes it.

## References

- `AGENTS.md` — shared engineering rules and workflow.
- `CLAUDE.md` — Claude-specific instructions.
- `README.md` — navigation, skills and subagents.
