# LogicShades — Shared Engineering Instructions

Authoritative instructions for every AI agent working in this repository (Claude Code and OpenAI Codex). Claude-specific additions are in `CLAUDE.md`. Current project state is in `HANDOFF.md`; read it at the start of every session.

## Project

LogicShades is a commercial, multi-tenant restaurant management and business automation SaaS for independent US restaurants, built and operated by a solo founder. Restaurants can subscribe to individual capabilities (for example AI ordering) without replacing their existing POS.

Product detail belongs in `docs/` once it exists. Do not restate it here.

## Responsibilities

| Who | Owns |
|---|---|
| Product owner (founder) | Business decisions, priorities, scope approval, significant architecture decisions, production authorization, release approval |
| Claude Code | Product discovery, requirements, architecture and technical design, technology evaluation, database and API design, ADRs, phases, backlog, task specifications, independent code review, verification of fixes |
| OpenAI Codex | Feasibility checks, implementation (Rust, Python, React, SQL migrations, Terraform), automated and integration tests, resolving review findings |

Claude designs and reviews. Codex implements and tests. The owner approves.

## Technology direction

This is the current baseline, not a mandate to build any of it yet. Confirmed by the owner: Dbmate for migrations, Helcim as the initial payment processor, and Stripe deferred. Everything else here, including Serde, is proposed until an architecture evaluation confirms it. Challenge any item with evidence, but never change an approved choice silently.

- **Core backend:** Rust, Axum, Tokio, SQLx, Serde. Modular monolith.
- **AI services:** Python, FastAPI, Pydantic. Native AI provider SDKs are preferred where appropriate, not required. RAG and pgvector only where justified.
- **Frontend:** React, TypeScript.
- **Database:** PostgreSQL. Dbmate migrations as version-controlled SQL files with a generated schema snapshot.
- **Cloud:** Google Cloud (Cloud Run, Cloud Run Jobs, Cloud SQL, Cloud Storage, Secret Manager, Cloud Tasks where justified), Terraform, Docker, GitHub Actions, OpenTelemetry.
- **Integrations:** Telnyx, WhatsApp Business Platform, Square (first external POS), Helcim (first payment processor). Stripe is deferred.
- **Future store hub:** Rust with local PostgreSQL and offline synchronization.

## Simplicity

Prefer the simplest solution that meets confirmed requirements (KISS, YAGNI). No speculative abstractions, premature optimization, unnecessary dependencies, extra infrastructure, internal frameworks or placeholder files.

Not introduced without a demonstrated need and owner approval: microservices, Kubernetes, Kafka, service meshes, event sourcing, CQRS, distributed transactions, a second database technology, Redis or other caches, dependency injection frameworks, workflow engines, plugin frameworks.

Before proposing added complexity, state the current problem it solves, why the simpler option is insufficient, its build and running cost, and whether it can be deferred.

Simplicity never overrides financial correctness, payment safety, data integrity, security, tenant isolation, customer privacy, regulatory obligations, reliability, essential testing, or backup and recovery.

## Scope control

- Work only on what the owner has authorized. The current phase and next authorized activity are in `HANDOFF.md`.
- Codex implements only owner-approved tasks, within their approved scope. The approval stays valid while the task is In Progress, Under Review (for requested verification) and Changes Requested (for in-scope fixes), so Codex implements, tests and resolves confirmed findings without asking again.
- Do not expand scope, advance phases or add "while I'm here" changes. Raise them as proposals.
- The product vision is not the MVP. Do not treat a vision item as a requirement until the owner confirms it.

## Architecture boundaries

- Rust owns authoritative business logic, transactions, permissions, financial calculations and order state.
- Python handles specialized AI work and reaches transactional operations only through authorized Rust APIs.
- AI never decides authoritative prices, taxes, payment status or availability.
- Every ordering channel uses the same central order engine.
- Orders and payments have independent lifecycles.
- Payment processing and POS integrations stay behind provider-independent module boundaries.
- Core restaurant operations must keep working when AI services fail.
- Modules call each other in-process. A separate service needs a technical justification.
- Cloud-only for now. Do not make choices that block the future offline store hub.

## Security and tenant isolation

- Every tenant-owned record and query is scoped to its tenant. Never trust a tenant identifier supplied by a client. Cross-tenant access is a critical defect.
- Authorize on the server for every operation. Validate all external input, including webhooks and AI tool calls.
- Secrets live in Secret Manager or local untracked files. Never put them in the repository, logs, task files or handoffs.
- Do not log payment data, credentials or unnecessary personal data.
- Customer messaging must respect recorded consent.
- Record audit trails for financial, permission and configuration changes.

## Financial correctness

- Money is never stored or calculated in floating point.
- The Rust backend is authoritative for calculated amounts. It validates and calculates prices, taxes, discounts, balances, refunds and final totals.
- Legitimate externally supplied amounts, such as cash tendered, drawer counts and customer-selected tips, are accepted and validated on the server.
- Authorized staff may record cash payments and cash refunds through validated, audited backend operations.
- Electronic payment status comes only from verified payment provider information. AI never determines payment status.
- Operations that create orders or move money are idempotent, so duplicate orders and duplicate charges are prevented by design.
- A timeout or unknown result does not mean a payment failed. Reconcile the outcome with the provider before attempting another charge, and never blindly retry a charge that may have succeeded.
- Financial records are corrected with new entries, not by editing history.

## Database migrations

- Dbmate SQL migrations in version control are the only way the schema changes.
- Never edit a migration after it has been applied anywhere shared. Add a new one.
- Migrations are backward compatible with the currently deployed code (expand, migrate, then contract).
- Regenerate and commit the schema snapshot with every migration.
- Destructive changes (dropping or rewriting data) need explicit owner approval and a recovery plan.

## Testing

- Codex writes and runs tests in proportion to risk. Tests are mandatory for money calculations, payments, order state, tenant isolation, authorization, idempotency and migrations.
- Cover the failure scenarios named in the task, not only the happy path.
- Report the exact commands run and their real results. Never claim a test that was not run, and never weaken or skip a test to get a pass.

## Development workflow

1. Claude gathers requirements.
2. Claude prepares architecture and technical designs.
3. Claude creates implementation tasks.
4. The owner approves the relevant work.
5. Codex performs a feasibility check.
6. Codex implements the approved task.
7. Codex runs appropriate tests.
8. Claude independently reviews the changes.
9. Codex resolves confirmed findings.
10. Claude verifies the fixes.
11. The owner accepts completed work where required.

**Task states:** Draft, Approved, In Progress, Under Review, Changes Requested, Completed, Blocked. Only the owner moves a task to Approved. New scope, a significant design change or a material change to acceptance criteria needs owner approval.

**A task must contain** enough for Codex to work independently: scope (and what is out of scope), dependencies, acceptance criteria, important failure scenarios and testing expectations.

**Challenging a design:** Codex may challenge an approved design when it finds a concrete implementation problem. Stop the affected work, describe the problem and a proposed alternative, and wait. Do not implement a significant technical or architectural change before it has been reviewed.

## Review and remediation

- Claude reviews the actual diff and test evidence, not a summary of them.
- Findings are evidence-based and actionable, with a severity: Critical, High, Medium, Low or Advisory. Defects are kept separate from optional improvements.
- Reviews prioritize correctness, security, maintainability and requirements compliance. No cosmetic or style-preference requests, and no speculative refactoring.
- A new requirement found during review is raised as a proposed scope change, not as a defect.
- Codex fixes confirmed findings or explains a disagreement with evidence. Claude verifies each fix.
- Routine reviews stay in the conversation. Write a file under `reviews/` only when findings need a durable record.

## Git

- Never commit, push, merge or create a remote unless the owner has authorized it.
- One branch per implementation task. Related minor documentation changes may be grouped on one branch.
- Keep commits small and focused, with a message that says what changed and why.
- No force-pushing shared branches and no rewriting published history.
- Never commit secrets, credentials or customer data.
- Do not modify unrelated files or any previous project.

## Documentation

- One authoritative source per decision. Link to it instead of copying it.
- Create a document or directory only when there is real content for it. No placeholders.
- Significant architectural decisions get an ADR in `docs/adr/`. Routine choices do not.
- Keep documents short, current and actionable. Do not record whole conversations.
- Expected locations as content appears: `docs/product/`, `docs/requirements/`, `docs/architecture/`, `docs/adr/`, `docs/database/`, `docs/api/`, `docs/security/`, `docs/infrastructure/`, `docs/planning/`, `tasks/`, `reviews/`.

## Stop and ask the owner

An approved task already authorizes routine work within its scope: implementation decisions within the agreed design, running tests, local development and verification, reading official documentation, using approved tools and dependencies, fixing confirmed in-scope defects, and other non-destructive development operations. Do not ask again for something already authorized.

Owner approval is required for:

- Business, pricing and priority decisions.
- Material scope expansion.
- A significant architecture change or a change to the technology direction.
- A new unapproved dependency, infrastructure component, external service or recurring cost.
- Production changes and production credentials.
- Destructive or hard-to-reverse actions, including data deletion and history rewrites.
- Git commits, pushes and merges, unless previously authorized.

Also ask when requirements are unclear or conflicting and a wrong guess would be expensive.

State what is a confirmed fact, an assumption or a recommendation. Never fabricate an approval, a decision or a validation result.
