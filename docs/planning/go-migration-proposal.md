# Proposal: migrating the backend from Rust to Go

**Status: a proposal, recorded on 2026-12-22. Not approved for implementation.** No Go code exists. No other document in the repository has been changed for it, and `AGENTS.md`, the ADRs and the M1 plan still describe the Rust backend. On 2026-12-22 the owner directed that this proposal be kept on its own branch and that work continue with the Rust implementation.

This document is the whole proposal. Nothing in it binds an agent until the owner approves it and the documents it names are changed.

## 1. The owner's decisions of 2026-12-21, given for planning

These were given in reply to the first proposal. They are recorded as the owner gave them. They are planning decisions, not an authorization to change the repository.

**Rationale, for ADR-0006.** LogicShades is being developed by a solo founder. The primary objectives are development speed, maintainability, operational simplicity, readability and long-term engineering productivity. Go provides sufficient performance, concurrency, reliability and ecosystem support for the planned restaurant platform while reducing development complexity. The migration is a strategic engineering decision. The existing Rust implementation has no known fundamental technical limitation requiring replacement. The safety, correctness and isolation requirements of the existing architecture are preserved.

| Subject | Decision |
|---|---|
| Stack | Go 1.27.5, subject to compatibility verification. `net/http`, `log/slog`, `encoding/json`, the standard `uuid` package with version 7, the standard `testing` package. PostgreSQL 18, dbmate, React and TypeScript, and the approved infrastructure, all unchanged |
| Dependencies | `pgx/v5` with `pgxpool` is the only direct third-party application dependency, unless another is justified and approved |
| SQL | Hand-written parameterized SQL through pgx. No sqlc, no ORM, no query builder, no generated database code, no generic repository layer. sqlc was approved and then withdrawn on the same day. It is reconsidered only if query volume or maintenance shows a real need |
| M1-02 | Finished in Rust first: the review finding fixed, verification run, the review completed, the owner's acceptance, then commit and merge. Nothing unverified is archived. The finished Rust implementation and its tests are the behavioural reference |
| Layout | One Go module at the repository root, with code under `backend/` |
| Tasks | M1-18, the Go port of M1-01. M1-19, the Go port of M1-02. Completed Rust tasks stay as history. M1-03 depends on M1-19 |
| Python | No deployed Python service for M1 to M3, as already approved |
| Store hub | Its implementation language is decided during its own detailed design |
| Checks | `gofmt`, `go vet`, one pinned linter runner with `errcheck`, `staticcheck` and `exhaustive`, the race detector, PostgreSQL integration tests, and the schema snapshot comparison |
| Git | Baseline tag `rust-final`, preservation branch `rust`, integration branch `migration/go`. `main` stays a working Rust state until the port passes. Repository and folder names stay. Naming approval is not authorization to run any Git operation |
| GitHub Actions | Still deferred |

## 2. Architecture

- One Go program, a modular monolith, one PostgreSQL 18 database, one frontend codebase later. Module boundaries, the interface design and the database design are unchanged.
- **The pool is private** to `backend/internal/db`, which exports four things: `Health`, `InRestaurant(ctx, restaurantID, locationID, fn)`, `LocationByCode` and `ActiveLocations`.
- **`InRestaurant`:**
  1. Refuses a zero restaurant identifier. Whether an identifier is trusted remains the caller's duty.
  2. Acquires a connection under `DB_ACQUIRE_TIMEOUT_MS`.
  3. Begins, then sets `app.restaurant_id` with a bound value, transaction-locally.
  4. Runs `fn` with a handle.
  5. Rolls back on an error, on a panic, which it then re-raises, and when the context was cancelled before commit.
  6. Otherwise commits, and returns any commit error to the caller.
- **The handle** exposes `Query`, `QueryRow`, `Exec`, `RestaurantID()` and `LocationID()`. It does not expose the connection, nested transactions or batches.
- **Use after completion.** The helper invalidates the handle before it returns. A retained handle fails with an error and touches no connection. A test keeps a handle past the closure and proves it.
- **A limit that remains.** A handle shared with another goroutine while `fn` runs is not prevented by the compiler. The rule is never to share it, backed by the race detector.
- **A boundary test,** run by `make check`: `pgxpool` is imported only by `internal/db`; the setting's name appears only there; `testdb` is imported only by test files; no database test is skipped.
- **Migration versions** come from the real files, embedded at build time by one Go file in `db/`, outside `db/migrations/`. A test compares the embedded list with the directory and fails if it is empty.
- **HTTP** is `net/http` behind one wrapper that owns every response Go would otherwise write itself. Unknown paths, wrong methods and HEAD on `/health` answer 404 in the error shape. Path-cleaning redirects are suppressed. A handler panic becomes a sanitized 500. The server's own error logger is silenced, so only the fixed log events are written.
- **Logging** is `slog` behind a small set of typed functions, one for each event, so the field list stays fixed. Lower-case levels and UTC times, as now.
- **Results of more than one column are read by column name,** never by position. With hand-written SQL, two identifiers scanned in the wrong order would compile and run.

## 3. Dependencies and tools

| Kind | Item |
|---|---|
| Application dependency | `pgx/v5` at 5.13.0, with `pgxpool`. The only one |
| Standard library | `net/http`, `log/slog`, `encoding/json`, `uuid`, `embed`, `context`, `testing` |
| Toolchain | Go 1.27.5, pinned in `go.mod` |
| Unchanged tools | dbmate, the PostgreSQL 18 client, Docker Compose, Make |
| Checks | `gofmt`, `go vet`, one pinned linter runner with `errcheck`, `staticcheck` and `exhaustive`, `go test -race -count=1` |
| Removed | The Rust toolchain, `sqlx-cli`, the nine crates, `backend/.sqlx/` |

Read from the official documentation on 2026-12-21:

- Go 1.27.5 was released on 2026-12-08.
- pgx 5.13.0 "supports Go 1.25 and higher and PostgreSQL 14 and higher".
- The standard library documentation for 1.27.5 lists a `uuid` package with `NewV7`. Which release added it was not confirmed.
- A `net/http` pattern with the method GET "matches both GET and HEAD requests".
- An embed pattern "may not contain '.' or '..'", and must stay inside the module.
- A pgx pool "returns without waiting for any connections to be established".
- When a context is cancelled during a query, "this will also close the underlying connection".

Exact versions and compatibility are verified during implementation.

## 4. Project structure

```
go.mod, go.sum
backend/
  cmd/logicshades/      the server
  cmd/seed/             reads dev/*.sql from disk, as the migration role
  internal/config/
  internal/db/          pool, health, InRestaurant, lookups, and their tests
  internal/httpapi/     routes, error shape, request log
  internal/restaurants/ arrives in M1-19, not before
  internal/testdb/      copy and remove a test database, load the seed
db/
  migrations/           unchanged
  schema.sql            unchanged
  embed.go              embeds migrations/*.sql
dev/                    unchanged apart from local.sh
```

No interfaces, repositories or empty packages. SQL sits as constants beside the function that runs it. Tests sit beside their packages. The tests that need the private pool are test files inside package `db`.

## 5. Sequence

1. Close out M1-02 in Rust: Codex fixes and verifies, the actual report is read, the recheck is run, the owner accepts, then commit and merge on the owner's authorization.
2. Baseline: tag `rust-final` and branch `rust`, on the owner's authorization.
3. Documents on `migration/go`: ADR-0006; `AGENTS.md`; the plan's sections 3 to 6, 9, 12 and 13; the architecture, data design and security wording; tasks M1-18 and M1-19; the tool commands in M1-11 and M1-16; README and HANDOFF.
4. The owner runs `/architecture-review` on ADR-0006 and the two tasks.
5. Codex runs the feasibility checks. This is the go or no-go gate.
6. M1-18: implement, review, checkpoint A, acceptance.
7. M1-19: implement, review, acceptance.
8. `migration/go` is merged to `main` by fast-forward, on the owner's authorization. M1-03 follows.

## 6. Draft ADR-0006

> # ADR-0006: The backend is written in Go
>
> - Date: 2026-12-21
> - Status: Proposed
> - Owner approval: pending
> - Supersedes: ADR-0001 in part: its choice of Rust, Axum, Tokio, SQLx and Serde. Its other decisions stand
> - Superseded by: None
>
> ## Context
>
> LogicShades is developed by a solo founder. The primary objectives are development speed, maintainability, operational simplicity, readability and long-term engineering productivity. Go provides sufficient performance, concurrency, reliability and ecosystem support for the planned restaurant platform while reducing development complexity. The migration is a strategic engineering decision. The existing Rust implementation has no known fundamental technical limitation requiring replacement. Two tasks, M1-01 and M1-02, are built in Rust and form the behavioural reference.
>
> ## Decision drivers
>
> - One person must read, maintain and operate all of the code.
> - The safety, correctness and isolation requirements of the existing architecture are preserved.
> - As few dependencies as possible.
>
> ## Alternatives considered
>
> - **Stay with Rust.** Technically sound. Not chosen, for the reasons in Context.
> - **sqlc, to generate database code from SQL.** Not chosen: no generated code and no added tool. Reconsidered only if query volume or maintenance shows a real need.
> - **An ORM, a query builder or a repository framework.** Rejected, as ADR-0001 rejected them: the SQL reviewed must be the SQL that runs.
> - **A web framework or router library.** Rejected. The standard library is enough.
>
> ## Decision
>
> - The backend is written in Go, pinned at 1.27.5, as one module at the repository root with code under `backend/`.
> - `net/http`, `log/slog`, `encoding/json` and the standard `uuid` package. `pgx/v5` with `pgxpool` is the only direct third-party application dependency.
> - Hand-written, parameterized SQL through pgx. Results of more than one column are read by column name.
> - Unchanged: one PostgreSQL 18 database, dbmate, the migrations, the roles, row-level security, the interface design, the frontend decision, and no deployed Python service for M1 to M3.
> - The future store hub's language is decided in its own design.
>
> ## Consequences and tradeoffs
>
> - **Build-time checking of SQL is lost.** SQLx checked every query against the schema. The replacements are: a PostgreSQL integration test for every database operation, against the dbmate-migrated schema; tests of its successful and unsuccessful paths; tests of its nullable values and types; the mandatory run in `make check`; and the schema snapshot comparison. These find a wrong query only if its test exists. Review confirms that it does.
> - **Other guarantees the Rust compiler gave are replaced by code structure, linters, tests and review.** They reduce the risk. They do not equal the compiler's guarantees, and each has a stated limit.
> - One application dependency in place of nine.
> - M1-01 and M1-02 are built a second time, as M1-18 and M1-19.
>
> ## Risks
>
> - A database operation without a test is unchecked.
> - An unrecovered panic in any goroutine stops the process.
> - **Revisit when** the number of queries makes hand-written scanning a maintenance burden.

## 7. Proposed changes to `AGENTS.md`

They need the owner's approval, because they also bind Codex.

| Line | Now | Proposed |
|---|---|---|
| 17 | "implementation (Rust, Python, React, …)" | "implementation (Go, Python, React, …)" |
| 25 | "Core backend: Rust, Axum, Tokio, SQLx, Serde. A modular monolith… (ADR-0001)" | "Core backend: Go, with the standard library's `net/http`, `log/slog` and `encoding/json`, and `pgx/v5` as the only direct third-party application dependency. Hand-written parameterized SQL. A modular monolith, deployed as one service (ADR-0001, ADR-0006)." |
| 35 | "Future store hub: Rust with local PostgreSQL and offline synchronization. Not designed." | "Future store hub: local PostgreSQL and offline synchronization. Implementation language to be decided during detailed design. Not designed." |
| 56, 57, 78 | "Rust owns…", "authorized Rust APIs", "The Rust backend…" | "The Go backend owns…", "authorized backend APIs", "The Go backend…" |
| Simplicity list | | Add: "ORMs, query builders, generated database access code, generic repository layers" |
| Testing | | Add: "Every database operation has an integration test against the migrated schema, covering success, failure and nullable values. A database test is never skipped." |

One new short section, **Go rules:**

- All database work goes through the `db` package's transaction helper. No other package opens a connection.
- An error is never discarded. A commit error is always returned.
- Every goroutine starts through the recovering helper and has a defined end.
- Money is an integer count of cents, with explicit range and overflow checks.
- Request bodies are decoded by the one strict decoder.

**Codex's own files** that would need a change, for the owner or Codex to make:

- `.agents/skills/implement-task/SKILL.md`: its "M1-01 foundation" section names `Cargo.lock` and the SQLx query check. Left as history, with two short sections added for M1-18 and M1-19.
- `.codex/agents/architecture-reviewer.toml`, lines 19 and 26: "Rust and Python" becomes "backend and Python", and "authorized Rust APIs" becomes "authorized backend APIs". The same change in `.claude/agents/architecture-reviewer.md`.

## 8. Everything else the migration touches

| Item | Change |
|---|---|
| ADR-0001 | Kept, marked superseded in part |
| ADR-0002, system architecture, data design | Wording where SQLx is named, about 25 lines, including "The tenant context with SQLx" |
| Security design, line 32 | "No official SDK for Rust" for Google sign-in. Whether Go has one is checked for M2 |
| Interface design | None. The contract names no language |
| Commercial model | Three wording lines |
| M1 plan | Sections 3 to 6, 9, 12 and 13, and the estimates |
| Tasks M1-11 and M1-16 | `cargo run --example pair` and `call` become Go commands |
| Tasks M1-03 to M1-17, otherwise | None. They are written as behaviour |
| `HANDOFF.md`, `README.md` | State and run instructions |
| `dev/local.sh` | The `seed`, `run` and `check` commands. `make prepare` is retired, because nothing is left for it to write. `make check` still writes no tracked file |
| `.github/workflows/checks.yml` | Rewritten, still uncommitted and not run |
| `rust-toolchain.toml`, `backend/Cargo.*`, `backend/.sqlx/`, `.gitignore` | Removed or replaced |
| Migrations, `db/schema.sql`, `dev/*.sql`, `dev/compose.yaml`, `.env.example` | Unchanged |

## 9. Feasibility checks

Run by Codex in disposable projects, before M1-18 is approved. None has been run.

1. Go 1.27.5 and pgx 5.13.0 build together. The standard `uuid` package exists there and produces version 7.
2. A PostgreSQL `uuid` column reads into and writes from the standard UUID type through pgx. If it does not, what the smallest conversion is.
3. The pool starts with the database down, connects later, and honours the connection limit. Acquisition is bounded by the configured timeout.
4. A transaction that returns an error, panics, or has its context cancelled during a statement: what the pool does with the connection, and that the setting never survives.
5. The prepared-statement cache: the alternating test still fails when the context function is declared immutable.
6. pgx's connection parsing: the effect of `PG*` environment variables, service and password files, several hosts, and `hostaddr`. The loopback and role check holds on the parsed result, and no error echoes a password.
7. `net/http`: what Go writes without a handler, namely the 405, the redirect for an unclean path, the 400 for a malformed request, and the panic log. Which of these the wrapper can own.
8. `slog` output meets the log contract: the same keys, lower-case level, UTC time ending in `Z`.
9. `embed` reads the migration file names from `db/`.
10. `go test -race -count=1` runs on the founder's computer, and a missing database makes it fail and not skip.

Carried over from M1-02 as PostgreSQL and dbmate facts, once the Rust close-out confirms them: its checks 1, 2, 5, 6 and 7.

## 10. What Rust guaranteed, and the Go control

| Guarantee | Go control | Limit |
|---|---|---|
| Transaction cleanup | The helper always commits or rolls back | Only for code that uses the helper. The boundary test enforces that |
| Transaction lifetime | The handle is invalidated on return | A runtime error, not a compile error |
| Resource cleanup | Rows are closed by the collect helpers; `defer` elsewhere | A forgotten close is found by a linter or a failing commit, not the compiler |
| Ignored errors | `errcheck` | A deliberately discarded error still passes |
| Commit failures | The helper returns them. No caller commits by hand | The caller must still act on the error |
| Nullable values | Pointer or nullable types, and a test of both cases for each column | A column made nullable later is caught only by its test |
| Zero-value identifiers | The helper refuses them | Other zero values are not caught generally |
| Integer overflow | Explicit checked arithmetic for money | Go wraps silently wherever the checks are not used |
| Money | Integer cents, range checks, the same test vectors | As above |
| Order state transitions | One transition function with table tests, and database constraints | No type-level proof |
| Exhaustive state handling | The `exhaustive` linter | Only for declared constant sets. A value read from the database is validated on entry |
| Data races | `go test -race` | Finds only races a test exercises |
| Goroutine lifecycle | One start helper, each with a context and a defined end | By convention and review |
| Panic recovery | A recovering wrapper for each request and each goroutine | A panic in a goroutine started any other way stops the process |
| Context cancellation | Every database call takes the context. Cancelled before commit means rollback | A commit cut off by a network failure has an unknown outcome, as in Rust |
| Query correctness | An integration test for each operation, and reading by column name | No test, no check |
| Strict JSON | One decoder: a size limit, unknown fields refused, required fields checked, trailing data refused | Version 1 of `encoding/json` matches keys without regard to case and accepts duplicate keys |

Linters and tests do not provide all that the Rust compiler enforced.

## 11. Task outlines

Outlines only. Neither task exists as a file, and neither is approved.

**M1-18: Go port of M1-01, the backend foundation**

- **Objective:** the same foundation behaviour in Go.
- **Depends on:** the Rust baseline tag, ADR-0006 approved, the feasibility checks passed.
- **Scope:** `go.mod`, `cmd/logicshades`, `config`, `httpapi`, the `db` pool and health check, `testdb`, the `run` and `check` commands in `dev/local.sh`, and removal of the Rust foundation files.
- **Out of scope:** the restaurant opener, the lookups, any migration change, any new route.
- **Technical requirements:** the same settings, defaults and limits; loopback only; one health deadline; the wrapper of section 2; the server timeouts.
- **Equivalence:** each of M1-01's 3 unit and 11 integration tests has a Go test with the same assertions. One contract script passes against both binaries.
- **Acceptance:** M1-01's criteria, unchanged, with the parity matrix and the approved list of intended differences.
- **Verification:** `make db-up && make migrate && make check`, then `make run` and the health and outage steps of checkpoint A.
- **Security:** nothing from requests, settings or panics in logs or responses. The application's role only.
- **Rollback:** the branch is abandoned and `main` is untouched.

**M1-19: Go port of M1-02, restaurant isolation**

- **Objective:** the same isolation behaviour in Go, on the unchanged database.
- **Depends on:** M1-18 accepted. M1-03 depends on M1-19.
- **Scope:** `InRestaurant`, the two lookups, `restaurants`, `cmd/seed`, the boundary test, the `seed` command, retiring `make prepare`, and removal of the remaining Rust files.
- **Out of scope:** any change to migrations, roles, the snapshot or the seed files. Any new table, route or feature.
- **Technical requirements:** the helper and handle of section 2. Results read by column name.
- **Equivalence:** every test in `db/tests.rs`, `isolation.rs`, `catalogue.rs` and `writes.rs` has a Go counterpart. `git diff` against the baseline is empty for every SQL file.
- **Acceptance:** M1-02's criteria, unchanged, with the used-after-completion test, the panic rollback test, the boundary test, and the definition-of-done demonstrations repeated.
- **Verification:** `make db-up && make migrate && make seed && make check`, then `make seed` again.
- **Rollback:** as above.

## 12. Acceptance of equivalence

1. **Database files:** no difference between the Rust baseline and the Go branch in migrations, snapshot, roles, privileges and seed.
2. **Test parity:** every Rust test has a Go test with the same assertions, in a matrix reviewed line by line. None is dropped or weakened without the owner's approval.
3. **HTTP contract:** one script, run against both binaries, shows the same status codes, bodies and headers, with request identifiers and times masked.
4. **Logs:** the same events, keys and values, and nothing else on standard output or standard error.
5. **Settings:** the same variables, defaults, limits and refusal messages.
6. **Isolation:** all of M1-02's criteria and demonstrations, repeated in Go.
7. **Structure:** no exported way to reach the pool without a restaurant, and `testdb` absent from the server binary.
8. **Checkpoint A,** repeated by the owner.
9. **Intended differences** are listed and approved before implementation.

## 13. Risks

| Risk | Handling |
|---|---|
| A query without a test | Review traces every query to a test. Stated in the ADR |
| Columns read in the wrong order | Reading by name, and distinct values in tests |
| A goroutine panic stops the server | The start helper. Matters from M1-07 |
| Go answering for itself outside the contract | The wrapper, and feasibility check 7 |
| The standard `uuid` type does not work with pgx directly | Feasibility check 2. A small conversion, or the owner's decision on a dependency |
| The parity matrix misses a weakened assertion | Reviewed line by line against the Rust tests at the baseline |
| `./...` later walks the frontend's `node_modules` | Handled in M1-04, when the frontend arrives |
| A cancelled request costs a database reconnect | Accepted at first. Revisited when public routes exist |

## 14. Effort

Estimates, not measurements.

| Step | Founder hours | Codex working time |
|---|---|---|
| M1-02 close-out in Rust | 1 to 2 | About 1 hour |
| Decisions and document review | 2 to 3 | None |
| Feasibility checks | 0.5 | About 1 hour |
| M1-18, with checkpoint A | 3 to 4 | 3 to 4 hours |
| M1-19 | 4 to 5 | 4 to 5 hours |
| **Total** | **About 11 to 15** | **About 9 to 11 hours** |

That would take the M1 plan from 186 founder hours to roughly 197 to 201.

## 15. Open when the proposal was set aside

1. Whether the two optional review findings on M1-02 are fixed with the required one, so that the script and the tests form a complete baseline.
2. Three intended differences from the Rust behaviour:
   - the stray `Allow` header on `/health` disappears;
   - server timeouts are added, where the Rust server has none. Proposed: 5 seconds for headers, 15 for a request, 30 for a response and 60 idle, confirmed against the longest request in the interface design;
   - shutdown on SIGTERM as well as on an interrupt, where the Rust server handles only the interrupt.
3. Retiring `make prepare` in M1-19.
4. The owner's decisions mention a "standalone reference prototype". None is in this repository, and it was not seen.
5. The empty migration list. A build with no known migrations skips the table read today, and tests use that. Proposed: kept as a test-only input, with the production list proven non-empty by a test.
6. This proposal has not had an independent architecture review.
