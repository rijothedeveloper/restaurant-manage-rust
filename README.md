# LogicShades

A multi-tenant restaurant management and business automation platform for independent US restaurants. Restaurants can adopt individual capabilities, such as AI phone and messaging ordering, direct online ordering or a kitchen display, without replacing their existing POS.

## Status

**Phase 1 — Product Discovery and Business Requirements is complete.** Parts 1A, 1C, 1D, 1E and 1F are closed, and part 1B (customer validation) is deferred to run alongside development. **Phase 2 — Technical Architecture: part 2A (system architecture) is closed.** The owner approved its decisions on 2026-12-20, except sign-in for owners and administrators, which part 2D decided provisionally. Part 2B (domain and data design) is closed. Part 2C (interfaces and API design) is closed. Part 2D (security and operations) is closed. Part 2E (the M1 implementation plan) is final: the owner approved the plan and the first task, M1-01, on 2026-12-21, and the other sixteen task specifications are drafts. Phase 0 — engineering environment and project governance — is complete and accepted by the owner. There is no application code yet. See [HANDOFF.md](HANDOFF.md) for the current state and the next authorized activity.

## Technology direction

One Rust (Axum, SQLx) modular monolith for all business logic, one PostgreSQL database with Dbmate migrations, and one React and TypeScript codebase served by the backend, on Google Cloud (Cloud Run, Cloud SQL) managed with Terraform. No separately deployed Python service is planned for the MVP milestones. The confirmed direction is in [AGENTS.md](AGENTS.md), and the decisions are in `docs/adr/`.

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
| `docs/architecture/` | Technical architecture: [system-architecture.md](docs/architecture/system-architecture.md) |
| `docs/adr/` | Architecture decision records, ADR-0001 to ADR-0005 |
| `docs/database/` | Domain and logical data design: [domain-and-data-design.md](docs/database/domain-and-data-design.md) |
| `docs/api/` | Interface design: [interface-design.md](docs/api/interface-design.md) |
| `docs/security/` | Security and operations: [security-and-operations.md](docs/security/security-and-operations.md) |
| `docs/planning/` | The M1 implementation plan: [m1-implementation-plan.md](docs/planning/m1-implementation-plan.md) |
| `tasks/` | Task specifications for Codex, one file each. M1-01 is approved. The rest are drafts awaiting approval |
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
