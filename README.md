# LogicShades

A multi-tenant restaurant management and business automation platform for independent US restaurants. Restaurants can adopt individual capabilities, such as AI phone and messaging ordering, direct online ordering or a kitchen display, without replacing their existing POS.

## Status

**Phase 1 — Product Discovery and Business Requirements is complete.** Parts 1A, 1C, 1D, 1E and 1F are closed, and part 1B (customer validation) is deferred to run alongside development. Phase 2 (technical architecture) is next and has not started. Phase 0 — engineering environment and project governance — is complete and accepted by the owner. There is no application code yet. See [HANDOFF.md](HANDOFF.md) for the current state and the next authorized activity.

## Technology direction

Rust (Axum, SQLx) modular monolith for core business logic, Python (FastAPI) for AI services, React and TypeScript for the frontend, PostgreSQL with Dbmate migrations, and Google Cloud managed with Terraform. The full baseline is in [AGENTS.md](AGENTS.md).

## Who does what

- **Founder** — business decisions, priorities, scope and release approval.
- **Claude Code** — requirements, architecture, task specifications and independent review.
- **OpenAI Codex** — implementation, testing and fixing review findings.

## Where things are

| File | Purpose |
|---|---|
| [AGENTS.md](AGENTS.md) | Shared engineering rules for Claude Code and Codex |
| [CLAUDE.md](CLAUDE.md) | Claude-specific instructions (imports AGENTS.md) |
| [HANDOFF.md](HANDOFF.md) | Current phase, decisions, open questions, next step |
| `docs/product/` | Product discovery: vision, customers, capabilities and requirements, user journeys, commercial model, MVP scope and delivery plan |
| `reviews/` | Requirements review records |
| `.claude/agents/` | Claude Code subagents |
| `.claude/skills/` | Claude Code skills |

## Claude Code skills

Type the command in a Claude Code session opened in this folder. All five run only when you invoke them.

| Command | Use it to |
|---|---|
| `/product-discovery` | Run structured product discovery with the founder |
| `/requirements-review` | Review requirements for gaps, conflicts and excess scope |
| `/architecture-review` | Challenge an architecture or technical design |
| `/create-adr` | Record a significant architectural decision |
| `/handoff` | Summarize the project state in the conversation. `/handoff update` also updates HANDOFF.md |

## Claude Code subagents

Both are read-only (Read, Grep, Glob) and are normally run by the review skills.

| Subagent | Role |
|---|---|
| `requirements-analyst` | Independent review of requirements and business workflows |
| `architecture-reviewer` | Independent challenge of technical designs |
