# Handoff

Last updated: 2026-12-19

## Current phase

Phase 1 — Product Discovery and Business Requirements, authorized by the owner on 2026-12-19. Phase 0 is complete and was accepted by the owner on 2026-12-18.

Discovery runs in six parts, one at a time: 1A vision and objectives, 1B customers and problems, 1C capabilities and differentiation, 1D restaurant workflows, 1E commercial model, 1F MVP scope. Part 1A is in progress: the first questions are with the owner.

## Completed work

- Phase 0: `AGENTS.md`, `CLAUDE.md`, `README.md`, two read-only subagents and five skills. Validation is complete: independent Codex review with all ten findings resolved, static configuration validation, and live execution of both subagents and all five skills.
- Phase 1: the owner's brief and a first competitor check are recorded in `docs/product/vision-and-objectives.md`.

## Incomplete work

None. Phase 0, the `.gitignore` and the Phase 1 documents written so far are committed on `main`. There is no remote and nothing has been pushed.

## Confirmed decisions

- Roles: Claude Code owns architecture, technical design and reviews. Codex owns implementation and testing. The founder approves significant decisions. See `AGENTS.md`.
- Dbmate is the database migration tool.
- Helcim is the initial payment processor.
- Stripe integration is deferred.
- Development workflow and task states as written in `AGENTS.md`.
- Orders and payments have independent lifecycles.
- Git: one branch per implementation task, related minor documentation changes may be grouped, and no commit or push without owner authorization.
- Keep the two subagents and five skills. No additional agents, skills, hooks, configuration or governance documents.
- Phase 1 produces product documents under `docs/product/` only. No application code, schemas, API specifications, technical architecture, infrastructure, implementation tasks or backlog.
- Business context and product principles: see `docs/product/vision-and-objectives.md`.

## Proposed decisions (not yet approved)

- The rest of the technology direction in `AGENTS.md`, including Serde, is a baseline for architecture evaluation, not a set of accepted decisions.
- Native AI provider SDKs are a preference where appropriate, not a requirement.

## Outstanding questions

- Phase 1A questions for the owner: see the end of `docs/product/vision-and-objectives.md`.
- Whether and when a remote will be used.

## Blockers

None.

## Next authorized activity

Continue Phase 1 discovery with the owner, one part at a time, starting from the owner's answers to the 1A questions. Do not start Phase 2 or technical architecture without owner authorization.

## References

- `AGENTS.md` — shared engineering rules and workflow.
- `CLAUDE.md` — Claude-specific instructions.
- `README.md` — navigation, skills and subagents.
- `docs/product/vision-and-objectives.md` — business context, principles, candidate capabilities and open questions.
