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

Confirmed by the owner on 2026-12-20, after the Phase 2A architecture evaluation, and amended by the owner on 2026-12-27 for the independently deployable frontend and backend (ADR-0006). The decisions and their reasons are in `docs/adr/`, and the architecture is in `docs/architecture/system-architecture.md`. Never change an approved choice silently: challenge it with evidence and propose a new ADR.

- **Core backend:** Rust, Axum, Tokio, SQLx, Serde. A modular monolith, deployed as one service (ADR-0001). In production it is an API application: it serves no frontend file and needs no Node.js (ADR-0006).
- **AI services:** no separately deployed Python service for M1 to M3 (see "Architecture boundaries"). Managed voice AI services reach the backend through a fixed set of ordering operations (ADR-0005). A deployed Python service, RAG or pgvector needs a new decision.
- **Frontend:** React, TypeScript, Vite. One codebase, in `frontend/`, built, tested, released and rolled back independently of the backend, in this one repository. In production Firebase Hosting serves it as static files. Locally Vite's development server serves it, and the backend can serve the built files (ADR-0001, ADR-0006). How both applications are run, hosted and released is in `docs/infrastructure/development-and-deployment.md`.
- **Database:** PostgreSQL 18, with row-level security for restaurant isolation (ADR-0002). Dbmate migrations as version-controlled SQL files with a generated schema snapshot.
- **Background work:** a job table in PostgreSQL, run inside the backend (ADR-0003).
- **Real-time updates:** a WebSocket carrying JSON is the preferred primary transport for the order screen, from its first implementation, with REST for commands, loading and recovery. Short polling, which ADR-0003 made the primary on 2026-12-20, is the fallback from 2026-12-27. PostgreSQL stays the authority: its notifications, with a periodic reconciliation, are the preferred way to reach every backend instance, subject to feasibility verification. Redis stays deferred (ADR-0006).
- **Cloud:** Google Cloud, region us-west1, with separate development and production projects (Cloud Run, Cloud SQL Enterprise edition with high availability, a global load balancer, Secret Manager, one Cloud Scheduler job), Terraform, Docker, GitHub Actions. Structured logs and built-in monitoring (ADR-0004). The API has its own host name on the global load balancer, which reaches Cloud Run through a serverless NEG. Cloud Run is never reachable directly from the internet, and Cloud Armor can be attached. Firebase Hosting's own rewrites to Cloud Run are not used (ADR-0006). Terraform is the standard for infrastructure: every resource it supports is defined in version-controlled configuration, with a separate state for each environment, reviewed plans, the owner's approval for production, and no secret value in configuration or Git. One Cloud Storage bucket holds Terraform state only (Phase 2D decision S-11). Not in use without a new decision: Cloud Tasks, Cloud Run Jobs, Cloud Storage for application data or any other purpose, OpenTelemetry tracing.
- **Payments:** Helcim, as a single purchase. Stripe is deferred.
- **Provisional, not selected:** Telnyx for telephony and texts, and the voice AI provider.
- **Sign-in for owners and administrators:** Google Identity Platform, with sessions issued and ended by LogicShades and an authenticator app as the only second factor. Approved provisionally in Phase 2D, until the sign-in checks listed in `docs/security/security-and-operations.md` have been run, including an independent test that the token shows a second factor was used. Customers have no accounts. Restaurant permissions, isolation, device credentials and authorization stay in LogicShades.
- **Later milestones:** Square as the first external POS integration, and WhatsApp Business Platform.
- **Future store hub:** Rust with local PostgreSQL and offline synchronization. Not designed.

## Simplicity

Prefer the simplest solution that meets confirmed requirements (KISS, YAGNI). No speculative abstractions, premature optimization, unnecessary dependencies, extra infrastructure, internal frameworks or placeholder files.

Not introduced without a demonstrated need and owner approval: microservices, Kubernetes, Kafka, service meshes, event sourcing, CQRS, distributed transactions, a second database technology, Redis or other caches, dependency injection frameworks, workflow engines, plugin frameworks.

Before proposing added complexity, state the current problem it solves, why the simpler option is insufficient, its build and running cost, and whether it can be deferred.

Simplicity never overrides financial correctness, payment safety, data integrity, security, tenant isolation, customer privacy, regulatory obligations, reliability, essential testing, or backup and recovery.

## Scope control

- Work only on what the owner has authorized. The current phase and next authorized activity are in `HANDOFF.md`.
- Codex implements only owner-approved tasks, within their approved scope. The approval stays valid through implementation, review, correction and verification, so Codex implements, tests and resolves confirmed findings without asking again.
- Do not expand scope, advance phases or add "while I'm here" changes. Raise them as proposals.
- The product vision is not the MVP. Do not treat a vision item as a requirement until the owner confirms it.

## Architecture boundaries

- Rust owns all authoritative business logic and transactional operations, including permissions, financial calculations and order state.
- No separately deployed Python service is planned for M1 through M3. Python may be introduced for specialized AI work or offline evaluation when a demonstrated technical need justifies it and the owner approves it. Any such component reaches transactional operations only through authorized Rust APIs.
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

Requirements, architecture and technical designs come first, and are Claude's. Each implementation task then moves through these steps.

1. Claude prepares or reviews the task.
2. The owner approves the task.
3. Codex checks feasibility and implements the task, with focused tests and one run of the local gate.
4. Codex performs a static self-review.
5. Claude performs an independent static implementation review.
6. Codex fixes confirmed required findings, if any, with focused regression tests.
7. Claude rechecks the affected changes, if needed.
8. Codex performs the one authoritative final runtime verification.
9. Claude performs the acceptance review, using that verified evidence.
10. The owner accepts, and authorizes closure and publication.
11. Claude commits the verified candidate, updates the documentation, pushes the task branch and opens a GitHub pull request.
12. The owner merges the pull request by hand in GitHub, with a merge commit.
13. Claude verifies the merge and brings local `main` up to date.

**Verification is done once, and is tied to an exact tree.**

- The full runtime verification of a task runs once, at step 8, on an exact export of the reviewed candidate: the last commit plus the reviewed implementation files, identified by its Git tree. Implementation and corrections run focused checks. Reviews are static. Acceptance validates evidence. Closure does not test again: it requires the implementation commit's tree to equal the verified candidate's tree.
- If the candidate cannot be shown to be the one that was reviewed and verified, the work stops. A passing gate never stands in for a stale review or a tree that differs. A change to a verified input needs the affected review and verification again, in full when the change is broad, security-sensitive, uncertain or to a shared input such as a migration, a lockfile, a build script or configuration.
- A demonstration that was already made, such as a deliberate fault or a browser observation, is reused only while every file, tool and method it depends on is unchanged, and every report says what was run and what was reused. When the effect of a change is uncertain, it is run again.
- An ordinary recheck needs no second reviewer. A correction that touches security, authentication, authorization, restaurant isolation, financial correctness, database safety or another sensitive boundary is inspected again independently.
- At a task that completes a plan checkpoint, Claude runs one independent gate on the verified candidate before it is committed. Not at every task.
- No agent merges a pull request, enables auto-merge or pushes to `main`. One message from the owner accepts a task and authorizes its closure: both commits, the named deferral notes, the push of the task branch and one pull request. Anything outside that scope is asked for separately.

**Task states:** a task file's status is Draft, Approved, Completed or Blocked. Only the owner moves a task to Approved, and only the owner blocks or unblocks one. The file says Approved from the owner's approval until closure sets it to Completed. Implementation, review, correction and verification are steps of an Approved task: they are told apart by the step the task has reached, and the status does not change for them. New scope, a significant design change or a material change to acceptance criteria needs owner approval.

**A task must contain** enough for Codex to work independently: scope (and what is out of scope), dependencies, acceptance criteria, important failure scenarios and testing expectations.

**Challenging a design:** Codex may challenge an approved design when it finds a concrete implementation problem. Stop the affected work, describe the problem and a proposed alternative, and wait. Do not implement a significant technical or architectural change before it has been reviewed.

## Review and remediation

- Claude reviews the actual diff and test evidence, not a summary of them.
- Findings are evidence-based and actionable, with a severity: Critical, High, Medium, Low or Advisory. Defects are kept separate from optional improvements.
- Reviews prioritize correctness, security, maintainability and requirements compliance. No cosmetic or style-preference requests, and no speculative refactoring.
- A new requirement found during review is raised as a proposed scope change, not as a defect.
- Every required finding is resolved before a task is accepted, whatever its severity. Codex fixes it or explains a disagreement with evidence, and Claude verifies each fix. An optional finding is fixed only when the owner selects it, and is otherwise deferred with the condition for returning to it.
- Every implementation review is saved to `reviews/<task-id>-review.md`. The later steps read it, and it names the files that are the task's candidate. It is a generated file and is not committed. Other routine reviews stay in the conversation, and a file is written for one only when its findings need a durable record.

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
