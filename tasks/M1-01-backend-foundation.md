# M1-01: Backend foundation and local development

Status: Completed. Accepted by the owner on 2026-12-21. It was approved by the owner on 2026-12-21 and implemented by Codex within this scope. "Completion", at the end, records the outcome.

| | |
|---|---|
| Depends on | Nothing |
| Owner's decisions | P-1 approved. P-7 approved. P-8 approved for this task, with the owner's rule for `APP_ENV` and the health path `GET /health`. P-14 decided: no pushes, which is how it stood while this task was implemented and reviewed. The owner revised P-14 on 2026-12-21, when the task was closed. All are recorded in the plan's section 12 |
| Checkpoint | A: the owner starts the application locally and sees it report healthy |
| Estimate | Founder 8 hours, which already includes reading and approving this task and reading the review. Codex's working time, about 3 to 4 hours, and the review's elapsed time, about 1 hour, are not founder hours and are not added |

## Objective

Create the smallest backend that starts, reaches a local PostgreSQL 18 as the application's own database role, answers a health request, and can be checked with one command. Every later task builds on these conventions, so getting them right once is the value.

## References

- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): in section 2, the health path, the error codes and "Settings fixed for M1-01"; sections 3 to 6, including "How `make check` works" and "The checks workflow"; section 9 "Test support"; section 11
- [interface design](../docs/api/interface-design.md): section 1 "Errors", for the one error shape and what is fixed for this task
- [architecture](../docs/architecture/system-architecture.md): the application, logging, and SQLx's build-time checking
- [data design](../docs/database/domain-and-data-design.md): section 2 "Migrations", section 3 "Roles"
- [security design](../docs/security/security-and-operations.md): section F "Logs", section I
- `AGENTS.md`: "Database migrations", "Testing", "Git"

## Scope

**The application**

- `backend/`: one Cargo package with a library and a thin `main`. Modules `config`, `db` and `http` only.
- `config`: settings read from the environment at start, with the names and defaults of the plan's "Settings fixed for M1-01".
  - `APP_ENV` must be one of an explicit list of supported values. In M1 the list holds `local` and nothing else. A missing, empty or unknown value stops the start. No other environment is defined, named or prepared for in this task.
  - A required setting that is missing or cannot be read stops the start with a message that names the setting and never shows its value.
  - Every wait the application makes is a setting.
  - `config` reads the application's own database credential and no other.
- The application listens on the local machine's loopback address only. Listening on any other address is not built in this task.
- `db`: a pool of at most ten connections that connects as the application's role. Connections are opened when first needed, so the application starts while the database cannot be reached. The pool is private to this module.
- `http`: the one error shape of the interface design; a request identifier, a version 7 UUID that the backend generates for every response, ignoring any the caller sent; a 404 in that shape for an unknown path, or for a method a path does not take; a 500 with the code `internal` and no detail for an unexpected failure; and `GET /health`.
- Structured logs, one JSON line for each request, built from the fixed list of named fields in the plan's "Settings fixed for M1-01". No query string, body, header value or address parameter is logged. A path that matches no route is logged as `unmatched`, never as the path itself.

**The health path**

- The path is `GET /health`, in every environment. There is no `/healthz`, and no alias for it: `/healthz` is an unknown path and answers 404.
- A build knows the migrations whose files were in `db/migrations/` when it was built. The list is taken from the file names at build time, with no new dependency. The application never runs a migration. In this task the list is empty.
- `/health` answers 200 when the database can be reached and every migration the build knows is recorded as applied in dbmate's own table. Otherwise it answers 503 with the code `unavailable`. The body says nothing about which check failed. The reason is logged, as one of a fixed set of values.
- Reaching the database means taking a connection from the pool and checking that it is alive. It is not an SQL statement of the application's. A pooled connection that the server has closed must be found to be dead, and must not be reported as healthy.
- With no known migration, health depends only on reaching the database. dbmate's table is not read, because it may not exist yet.
- With a known migration, a table of dbmate's that is absent or cannot be read is a missing migration: 503, with the reason `migration_missing`.
- A migration in the database that this build does not know is ignored, because a migration goes out before the code that needs it.
- **One limit covers the whole health operation:** waiting for a connection, checking it, and reading dbmate's table. When `HEALTH_TIMEOUT_MS` has passed, the answer is 503, whatever step it had reached.
- Each check is made fresh, and leaves the application running whatever its result.
- The comparison takes the list of known migrations as a value, so that a test can pass any list.
- Reading dbmate's table is the one statement in the application that is not a checked query. The table belongs to the tool and may not exist when the code is compiled.

**Database roles and privileges**

- `dev/`: a Docker Compose file for PostgreSQL 18, listening on the local machine only, and a script that creates three roles with the names in the plan.
  - Migration role: signs in, and owns the databases and every object in them. It is not a superuser, cannot create a database or a role, and cannot bypass row security.
  - Application role: signs in, and owns nothing. It is not a superuser, cannot bypass row security, and cannot create a database, a role, a schema, a table or a temporary table.
  - Resolver role: cannot sign in, and holds no privilege yet.
- **Database-level privileges.** On every database the application uses, the application's role may connect, and neither it nor the public may create a temporary table or a schema. These privileges belong to a database and not to the server, so one shared set of statements applies them to the working database, to the template and to every copied test database, each time one is created.
- The script runs under the local server's administrative account, called the setup credential here. It exists only for local development and for tests. It creates the roles and the databases, and applies the database-level privileges. The application is never given it.
- The local passwords are generated on the first `make db-up` and kept in an untracked settings file. They are not committed and not printed.

**Migrations**

- dbmate is set up for `db/migrations/`, in strict mode, run as the migration role through its own connection setting, writing `db/schema.sql`.
- This task adds no migration file, and creates neither `db/migrations/` nor `db/schema.sql`. `make migrate` succeeds, changes nothing and says so while there is no migration file. dbmate itself is expected to stop with an error when it finds none, so the command must not simply pass that error on.

**Test support**

- Each integration test gets its own database, copied from a template. The template is created for the run by the setup credential, is owned by the migration role, and is migrated by dbmate once migrations exist. Each copy receives the database-level privileges above before the test uses it.
- Three credentials, each for one purpose. The setup credential copies and removes test databases. The migration role creates fixtures. The application role performs everything a test asserts about the application, exactly as the running application would.
- A test's database is removed when the test ends, and any left behind by an interrupted run is removed at the start of the next.

**Commands and checks**

- `Makefile` with `db-up`, `db-down`, `migrate`, `run` and `check`. `check` runs formatting, linting with warnings as errors, the query check and all tests, in the way the plan's "How `make check` works" describes. It uses databases it prepares itself, never the working database. When PostgreSQL is not running it stops with a message that says so.
- The query check must succeed while the code holds no checked query, which is the state this task leaves. Whether the tool prints a warning then does not matter, and no warning text is part of any criterion.
- Every command takes the server's address and its credentials from the environment.
- `rust-toolchain.toml`, `.gitignore` entries, `Cargo.lock`, and an example settings file that holds names and placeholders and no value that works anywhere. The commands for running locally are given in Codex's report, and Claude Code adds them to `README.md` during review.
- One GitHub Actions workflow file, as the plan's "The checks workflow" describes. It starts PostgreSQL through the same `make db-up` as local development, which generates disposable credentials while the workflow runs, and then runs `make check`. No credential of any kind is written in the file. **Codex writes the file and leaves it uncommitted. It is not staged, not committed with the task, not pushed and not run** (P-14). It is not part of this task's acceptance gate.

**Feasibility check**

- Before implementing, Codex may verify how the tools behave in disposable temporary projects and isolated databases outside the repository. It removes them afterwards, and says in its report what it created and that it was removed. No production data, no real credential and no paid service is used.

## Out of scope

- **Any permanent application table, and any business migration.** This task adds no migration file.
- Two things are allowed, and neither is a product table. dbmate's own metadata table, wherever dbmate or a test creates it. And fixture tables that a test creates inside its own test database, which disappear with that database.
- Any business route and any frontend file.
- A container image for the application, any deployment, any deployment configuration, any cloud credential, and any environment other than `local`.
- The job runner, the scheduled call, and the part of the health path that concerns them. That is M1-07.
- Committing, pushing or running the workflow.
- A workspace, a configuration library, an error-handling framework, or any dependency outside the plan's section 6. Of that list, only the dependencies marked for task 01.

## Database changes

None to the product's schema. The three roles are created by the development script, because roles belong to the server and not to a migration. Their names are fixed in the plan, because later migrations name them in grants.

## Interface

- `GET /health`: 200 with the body `{"status":"ok"}`, or 503 in the error shape with the code `unavailable`.
- An unknown path, or a method a path does not take: 404 in the error shape with the code `not_found`. `/healthz` is such a path.
- An unexpected failure: 500 in the error shape with the code `internal`.
- Every response carries `X-Request-Id`, and an error's body carries the same value.

## Acceptance criteria

Health, each case shown by a test:

- **A reachable database with no known migration.** From a clean checkout, `make db-up`, `make migrate` and `make run` start the application, and `GET /health` answers 200.
- **The database unavailable at start.** The application starts, answers 503, and answers 200 once the database is available, without a restart.
- **The database unavailable after start.** With the same running application: 200 while it holds an open pooled connection; then 503 after new connections to its database are prevented and its existing sessions are disconnected; then 200 again once connections are allowed. The application is not restarted at any point.
- **A known migration is missing.** 503, also when the database holds a newer migration than any the build knows.
- **Every known migration applied, with newer ones present.** 200.
- **The limit.** When the database accepts a connection and never answers, the answer is 503 within `HEALTH_TIMEOUT_MS`, measured over the whole request.
- No business migration is added to produce these cases. A test passes its own list of known migrations as a value, and writes rows to dbmate's table in its own test database as the migration role.
- `GET /healthz` answers 404.

Roles and privileges:

- A test proves the application is connected as the application's role. That role is not a superuser, cannot bypass row security, cannot create a database or a role, and owns no database, schema or table.
- As the application's role, an attempt to create a table, to create a temporary table, to create a schema and to create a database is each refused. Each test asserts that the refusal is PostgreSQL's insufficient-privilege error, code `42501`, and not any other error. A statement that fails for another reason, such as a mistake in its SQL, fails the test.
- The temporary-table refusal is shown in a copied test database, which proves the database-level privileges were applied to the copy.
- Two integration tests each have their own database. In each, the migration role creates a fixture table of the same name and gives the application's role the right to use it. Each test writes to it as the application's role at the same time, and neither sees the other's rows. Nothing remains afterwards, and no table is added to the product.

Logs and settings:

- A request's log line is valid JSON holding only the permitted fields. A request with a query string logs none of it, and a request for an unknown path logs `unmatched`.
- When the database cannot be reached, the reason is logged as a fixed value. The value of the database setting appears in no log line and no error message, shown by a test that uses a marker password.
- Starting with `APP_ENV` missing, empty, or set to a value that is not supported, each fails with a message that names the setting. Starting without any other required setting does the same.
- The application's listening address is the loopback address, shown by a test.

Commands:

- `make check` passes on the founder's computer from a clean checkout with PostgreSQL running. **This is the acceptance gate.** With PostgreSQL stopped it fails with a message that says so.
- `make migrate` succeeds with no migration file, and changes nothing.
- `Cargo.lock` is committed with the task.
- The workflow file exists in the working tree, uncommitted. It runs the same `make db-up` and `make check`, and contains no credential, no cloud sign-in and no deployment step. It is reviewed by reading it. It has not been run, and the report says so.

## Failure and concurrency scenarios

- The database is unreachable at start, or becomes unreachable later: the application stays up, reports unhealthy, and recovers by itself.
- A pooled connection was closed by the server while idle: the next health request does not report healthy from it.
- A migration the build knows has not been applied: 503. A schema newer than the build knows: healthy.
- The feasibility check finds that a tool assumption in the plan's section 5 is wrong: Codex stops and reports it before working around it.

## Required tests

- Unit: settings parsing, including `APP_ENV` missing, empty and unknown, and another required setting missing; the error shape's serialization; the comparison of known and applied migrations, with an empty list, with a known one missing beside a newer one, and with every known one applied beside newer ones.
- Integration: the health cases and the limit; the 404 shape, for a path, for a method and for `/healthz`; the 500 shape, through a failing handler that only the test adds; the role and privilege tests, with the error code asserted; the two-databases test; the log-line tests; the marker-password test; the listening address.
- **How a test makes the database unavailable.** Using the setup credential, it prevents new connections to its own test database, and disconnects the existing sessions of that database and of no other. Later it allows connections again. Before the outage it makes one successful health request, so that the application holds an open pooled connection when the outage begins. For the start-up case it prevents connections before the application starts. For the limit, it points the application at a listener of its own that accepts a connection and never answers. No automated test stops the shared server or touches another test's database. Stopping the container is the owner's manual check.

## Verification

`make db-up && make migrate && make check`, then `make run` and `curl -i http://127.0.0.1:8080/health`.

The report gives the exact commands and their real output. Any password, connection string, token or other secret in that output is replaced with `[redacted]` before it is reported.

**Manual, by the owner:** checkpoint A. Start it, open the health address in a browser, stop the database, see it report unhealthy, start the database, see it recover.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition:

- The commands in the report let someone who has not seen the task start the application.
- The report states, for each tool assumption in the plan's section 5, what Codex found when it ran the tool, and that any temporary project or database used to find out has been removed.
- The report gives the exact version of every dependency added, and says that they build and test together.
- The report says that the workflow file was written, is uncommitted and was not run.

## Completion

**Completed, and accepted by the owner, on 2026-12-21.** This section records the outcome. When the task was closed, nothing above it was changed except the status line and the note on P-14 in the table.

- **Implementation commit:** `4f115c3daf3e0cb1ab88b00d83c7aa136b1c1769`, "feat(backend): establish Rust backend foundation and health checks (M1-01)", on the branch `task/M1-01-backend-foundation`.
- **Independent review:** Claude Code's static review and a focused recheck, both made on the working files before they were committed, found no required finding. Findings O4 and O5 were corrected by Codex and verified. The review report is not kept in the repository. The committed implementation files are byte for byte the ones that were reviewed. `README.md` was added to the commit afterwards and was not part of that review.
- **Runtime verification, 2026-12-21:** `make db-up`, `make migrate` and `make check` passed in the working tree, with 3 unit tests and 11 integration tests and none failed or ignored. With PostgreSQL stopped, `make check` failed with its message, and it passed again once PostgreSQL was restored.
- **Clean checkout, 2026-12-21:** the same commands, and `make run` with `GET /health` answering 200, passed in a fresh clone of the commit, with its own database, volume and ports and a build from nothing.
- **Checkpoint A, by the owner:** done on 2026-12-21. The application started locally. `GET /health` answered 200 with PostgreSQL running, 503 with it stopped, and 200 again after it was restarted, without the application being restarted.
- **The checks workflow** was written and is uncommitted. It has not been run.
- **Published** on GitHub, on the task branch, under the owner's authorization of 2026-12-21.

### Observations carried forward

None of these changes this task's scope or its acceptance. They are recorded here so that they are not lost. The identifiers are those of the review.

| Item | Observation | What happens with it |
|---|---|---|
| O1 | If `.env` is deleted while the local database's Docker volume still exists, `make db-up` generates new passwords that the existing database does not accept, and stops with "Role setup failed" | A warning was added to `README.md`. No code change is planned |
| O2 | The health deadline tests accept an elapsed time of the limit plus at most one fifth, which is 250 to 300 ms | The assertions are kept as they are unless real instability is seen |
| O3 | The check that `DATABASE_URL` names the application's role on a loopback address is tested: `config::tests::settings` covers a wrong user, a remote host and a socket. An earlier review statement that it was untested was wrong. What remains is that the check does not look at a `hostaddr` given in the URL or in `PGHOSTADDR`, which the database library uses in preference to the host | For future evaluation. The first deployed environment must change this check in any case |
| O4, O5 | The outage test's session query, and the one test request that did not bypass proxy settings | Resolved before the commit |
| O6 | A panic produces a clean 500 and leaves no diagnostic, because the plan's log fields have no event for a failure | The owner decides before M1-03 |
| O7 | The checks workflow downloads dbmate without a checksum, pins one exact package revision of the PostgreSQL client, and compiles `sqlx-cli` on every run | Reviewed before GitHub Actions is enabled |
| `Allow` header | A method that `/health` does not take is answered with the approved 404, and the response also carries `allow: GET,HEAD`, which the web framework adds. It is incorrect on a 404 and it names HEAD, which is also answered 404 | To be addressed before M1-03 |
| Error shaping | The error shape is produced for the three statuses this task can return, 404, 500 and 503. Any other 4xx or 5xx would be labelled `internal` | The first task that returns another error code restructures it |

**The health limit, as observed.** The health operation runs under one configured limit, `HEALTH_TIMEOUT_MS`, 2,000 ms by default, which covers waiting for a connection, checking it and reading dbmate's table. With PostgreSQL stopped, the running application answered 503 in 2,002 ms by its own log on 2026-12-21, and 2,001 ms in Codex's earlier run: the limit, and then the time to write the answer. The owner accepted this observation for M1-01 on 2026-12-21. A strict end-to-end ceiling of 2,000 ms was not proven and is not claimed. The acceptance criterion above and the tests are unchanged.
