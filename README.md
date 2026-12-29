# LogicShades

A multi-tenant restaurant management and business automation platform for independent US restaurants. Restaurants can adopt individual capabilities, such as AI phone and messaging ordering, direct online ordering or a kitchen display, without replacing their existing POS.

## Status

**Phase 1 — Product Discovery and Business Requirements is complete.** Parts 1A, 1C, 1D, 1E and 1F are closed, and part 1B (customer validation) is deferred to run alongside development. **Phase 2 — Technical Architecture: part 2A (system architecture) is closed.** The owner approved its decisions on 2026-12-20, except sign-in for owners and administrators, which part 2D decided provisionally. Part 2B (domain and data design) is closed. Part 2C (interfaces and API design) is closed. Part 2D (security and operations) is closed. Part 2E (the M1 implementation plan) is final: the owner approved the plan on 2026-12-21. Phase 0 — engineering environment and project governance — is complete and accepted by the owner. **M1 implementation has started.** The first task, M1-01 (backend foundation and local development), is completed and was accepted by the owner on 2026-12-21: a Rust service in `backend/` that starts locally and reports its own health, with its local database setup in `dev/`. The second task, M1-02 (restaurant isolation), is completed and was accepted by the owner on 2026-12-22: the first four tables, with row-level security that keeps one restaurant's data out of another's, and the tests that prove it. The third, M1-18 (HTTP foundation and reliability), is completed and was accepted by the owner on 2026-12-24: one table of error answers, a log line for every failure, and a request limiter for the public pages. The fourth, M1-03 (menu, hours and the public menu), is completed and was accepted by the owner on 2026-12-24: a restaurant's menu and opening hours in six more tables, and the first two business routes, which show a restaurant's public profile and its menu. The fifth, M1-04 (frontend shell and the menu page), is completed and was accepted by the owner on 2026-12-26: the first frontend, in `frontend/`, and the page a customer sees, with the restaurant's hours and menu. The sixth, M1-19 (independent local development), is completed and was accepted by the owner on 2026-12-28: the page and the backend can be run and changed independently on a developer's computer, with the page calling the backend directly under the backend's own cross-origin allowlist. The seventh, M1-05 (pricing and tax), is completed and was accepted by the owner on 2026-12-28: one calculation, in whole cents, of what a cart costs and the tax on it, which every way of ordering will use. It was merged into `main` that day. Nothing can be ordered yet. M1-06, ordering sessions and request security, was approved by the owner on 2026-12-28. It is paused: its first check showed that Safari does not accept the session cookie over local HTTP, so the owner added M1-25, trusted local HTTPS, to run before it, and approved it on 2026-12-28. It needs a one-time setup of the developer's computer before it can be built. M1-25 is next. The other sixteen task specifications are drafts. Four tasks were added on 2026-12-28: M1-22, M1-23, M1-24 and M1-25. The owner split M1-06 into two tasks: M1-06, ordering sessions and request security, and M1-23, cart management and customer details. And the owner added M1-24, customer data retention and deletion, which must be complete before any real customer's data is processed. See [HANDOFF.md](HANDOFF.md) for the current state and the next authorized activity.

## Technology direction

One Rust (Axum, SQLx) modular monolith for all business logic, one PostgreSQL database with Dbmate migrations, and one React and TypeScript codebase, on Google Cloud (Cloud Run, Cloud SQL) managed with Terraform. The frontend and the backend are released independently: the approved target, of 2026-12-27, is Firebase Hosting for the frontend, and Cloud Run for the backend's API on a host name of its own, behind a load balancer, with infrastructure in Terraform and the order screen's live updates over a WebSocket ([ADR-0006](docs/adr/0006-independently-deployable-frontend-and-backend.md)). Nothing is deployed yet. Locally the page and the backend run either independently, for development, or as one built site, as described below, and [development-and-deployment.md](docs/infrastructure/development-and-deployment.md) says what is built, what is the target and what is still open. No separately deployed Python service is planned for the MVP milestones. The confirmed direction is in [AGENTS.md](AGENTS.md), and the decisions are in `docs/adr/`.

## Running locally

The backend runs on your own computer only. It needs these tools:

- Docker with Compose, running.
- Rust 1.100, which `rust-toolchain.toml` selects, with rustfmt and Clippy.
- dbmate 2.39 and sqlx-cli 0.9 (`cargo install sqlx-cli --version 0.9.1 --locked --no-default-features --features postgres`).
- Node 26, with npm, for the frontend.
- The PostgreSQL 18 client programs, `psql` and `pg_dump`.
- `make`.

From the repository root:

```sh
make db-up      # start PostgreSQL 18 in Docker and create the local roles and database
make migrate    # apply migrations and rewrite db/schema.sql
make prepare    # rewrite the stored query metadata in backend/.sqlx
make seed       # load the three demonstration restaurants, with their menus and hours
make check      # formatting, Clippy, the query check, every test, the schema comparison, and the frontend's checks
make run        # build the frontend, then start the backend on 127.0.0.1:8080
make dev        # for development: the page on 127.0.0.1:5173 and the backend on 127.0.0.1:8080, together
```

`make prepare` is needed only after a checked query or the schema changes, and `make seed` only once: a second run changes nothing and says so. `make check` verifies and never rewrites a file.

In a second terminal, or in a browser:

```sh
curl -i http://127.0.0.1:8080/health
```

A healthy backend answers 200 with `{"status":"ok"}`. Any other path, such as `/healthz`, answers 404. To see it report an outage, leave the backend running, run `make db-down`, and ask again: it answers 503 after two seconds. Run `make db-up` and it answers 200 again without a restart. Stop the backend with Ctrl+C.

After `make seed`, a restaurant's public profile and menu can be read with its public code. The seed's codes are `all-hours`, `night-owl` and `closed-cafe`:

```sh
curl -i http://127.0.0.1:8080/api/v1/o/all-hours
curl -i http://127.0.0.1:8080/api/v1/o/all-hours/menu
```

The first answers with the restaurant's name, its location, its weekly hours and whether it can take an order now. The second answers with the menu, by category, with every price as cents and as display text. An unknown code answers 404. Both routes share one request limit of 120 a minute for an address, and answer 429 past it.

The same restaurants have a page. With `make run` going, open one in a browser:

```
http://127.0.0.1:8080/o/all-hours
http://127.0.0.1:8080/o/night-owl
http://127.0.0.1:8080/o/closed-cafe
```

The page shows the restaurant, whether it is taking orders, today's hours with the week's hours behind "View all hours", and the menu. Nothing can be ordered from it yet. A code no restaurant has shows a not-found page. `make run` builds the page each time it starts, into `frontend/dist/`, which is not committed.

**For development, run the page and the backend independently.** `make dev` starts both, and Ctrl+C stops both. In two terminals, `make dev-frontend` and `make dev-backend` start one each. Open the page on the development server:

```
http://127.0.0.1:5173/o/all-hours
```

A change to a frontend file appears in the browser at once, with no build and no backend restart. The page calls the backend directly, at `http://127.0.0.1:8080`, and the backend lets exactly the origin `http://127.0.0.1:5173` read its answers. So use that address and not `localhost`, which the backend refuses. Here the backend is an API only: a page or a file on port 8080 answers 404. `make dev-frontend` needs only Node 26: no database, no Docker and no `.env`. These commands are verified on macOS only.

| Command | What it does |
|---|---|
| `make db-up` | Starts the local database. The first run also writes `.env` with generated local passwords |
| `make db-down` | Stops the local database and keeps its data |
| `make migrate` | Applies migrations to the local database, and regenerates the schema snapshot `db/schema.sql` |
| `make prepare` | Regenerates the query metadata in `backend/.sqlx/` from the migrated local database. It is the only command that writes it. Commit the result with the change that needed it |
| `make seed` | Loads three demonstration restaurants and their four locations, with their menus and weekly hours, as the migration role. One of the three has no hours, to show a restaurant that is closed. It can be repeated |
| `make check` | Runs every check, on a freshly migrated template database. It is the gate a task must pass. It never writes the snapshot or the metadata, and fails when either is out of date. It then installs the frontend's packages from the lock file with `npm ci`, and lints, type-checks, tests and builds the frontend. It needs Node 26, and says so when it is missing |
| `make run` | Installs the frontend's packages when they are not installed, builds the frontend, and runs the backend, which serves the page |
| `make dev` | Starts the development server for the page and the backend as an API, and supervises them: if either stops, the other is stopped and the command says which ended. It needs what both of the next two need |
| `make dev-frontend` | Installs the frontend's packages when they are missing or older than the lock file, and starts Vite's development server on `127.0.0.1:5173`. It reads no `.env` and passes no database setting on |
| `make dev-backend` | Runs the backend on `127.0.0.1:8080` as an API only, allowing the origin `http://127.0.0.1:5173`. It needs `.env` and the database, and nothing of Node |

**Run one `make` command at a time in a folder.** A build that starts while `make prepare` is rewriting the query metadata fails for lack of it. The one exception is `make check`, which may run while `make dev` is running.

**Keep `.env` with its database.** `.env` is private, is never committed, and holds the passwords of the local database that `make db-up` created. If `.env` is deleted while that database's Docker volume still exists, a new `.env` gets new passwords that the old database does not accept, and `make db-up` stops with "Role setup failed".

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
| `docs/adr/` | Architecture decision records, ADR-0001 to ADR-0006 |
| `docs/infrastructure/` | How the two applications are run, hosted and released: [development-and-deployment.md](docs/infrastructure/development-and-deployment.md) |
| `docs/database/` | Domain and logical data design: [domain-and-data-design.md](docs/database/domain-and-data-design.md) |
| `docs/api/` | Interface design: [interface-design.md](docs/api/interface-design.md) |
| `docs/security/` | Security and operations: [security-and-operations.md](docs/security/security-and-operations.md) |
| `docs/planning/` | The M1 implementation plan: [m1-implementation-plan.md](docs/planning/m1-implementation-plan.md) |
| `backend/` | The Rust backend: one package, with its tests |
| `frontend/` | The frontend: one Vite, React and TypeScript project, with its tests. Its packages and its build output are not committed |
| `db/` | The dbmate migrations, and the generated schema snapshot |
| `dev/` | Local development: the database container, the roles, the seed data and the script behind the `make` commands |
| `Makefile` | The local commands: `db-up`, `db-down`, `migrate`, `prepare`, `seed`, `run`, `check` |
| `tasks/` | Task specifications for Codex, one file each. M1-01, M1-02, M1-18, M1-03, M1-04, M1-19 and M1-05 are completed. M1-06 and M1-25 are approved. The rest are drafts awaiting approval, including M1-20 and M1-21, added on 2026-12-27, and M1-22, M1-23 and M1-24, added on 2026-12-28 |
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
