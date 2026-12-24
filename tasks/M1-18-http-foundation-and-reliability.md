# M1-18: HTTP foundation and reliability

Status: Completed. Accepted by the owner on 2026-12-24. It was approved by the owner on 2026-12-23 and implemented by Codex within this scope, as amended by decision 22. "Completion", at the end, records the outcome.

| | |
|---|---|
| Runs | After M1-02 and before M1-03. The number names the task. The order comes from "Depends on" |
| Depends on | M1-02, which is Completed and merged |
| Needed by | M1-03, which starts only when this task is completed and merged into `main` |
| Branch | `task/M1-18-http-foundation-and-reliability` |
| Owner's decisions | The parts of P-8 this task uses, the failure event (M1-01's observation O6), and the answers for each kind of failure. Decided on 2026-12-22 and 2026-12-23 and listed below |
| Checkpoint | None |
| Estimate | Founder 12 hours. Codex about 6 to 8 hours of working time, which the owner revised from 4 on 2026-12-23. Review about 1.5 hours, more for a correction round. Planning figures, not limits, which the owner accepted with the approval of 2026-12-23. Codex's and the review's time are not founder hours and are not added |

## Objective

Finish the HTTP groundwork that M1-01 left open, before the first business route exists: one table of error answers, no stray `Allow` header, a sanitized log line for every request that fails inside the backend, a request limit, and the caller's connection address. Every later route then inherits behaviour that has already been proved on a real process.

For a restaurant this is invisible. For the operator it means that a failure is always answered the same way, always leaves one safe line in the log, and never leaks what went wrong.

## References

- [interface design](../docs/api/interface-design.md): section 1, "Errors", "Fixed for the first implementation task" and "Fixed by the HTTP foundation"
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2 for the settings and the log lines; section 4 for the modules and the examples; section 9 "Test support"; section 11; section 13 for the review of 2026-12-23
- [security design](../docs/security/security-and-operations.md): section E, public ordering pages
- [M1-01](M1-01-backend-foundation.md), "Observations carried forward", and [M1-02](M1-02-restaurant-isolation.md), "Completion" and "The logging fault"
- `AGENTS.md`: "Security and tenant isolation", "Testing"

## The owner's decisions

Decided on 2026-12-22:

| # | Decision |
|---|---|
| 1 | The answers: 404 for an unknown, invalid or undecodable public code and for a restaurant that is not active; 429 with `rate_limited`; 503 with `unavailable` for confirmed temporary database unavailability; 500 with `internal` for an unexpected internal or database failure and for a panic. `/health` keeps its contract |
| 2 | One structured, sanitized failure event with the request identifier. A further kind, `status`, records the original three-digit status of an unexpected status. A panic's `detail` is `none` when no safe source location can be established |
| 3 | Never logged: a panic's message, SQL, a credential or connection string, a request body, customer information, an actual public code, an unsafe or machine-specific path |
| 4 | The limit: 120 requests in a minute for a client address by default, the connection's own address, no forwarded header, bounded memory with explicit removal. Proxy-aware addresses and a limit shared between instances are deployment considerations. No Redis and no distributed infrastructure |
| 5 | The `Allow` header is corrected, and a method a path does not take stays a 404 |
| 6 | Panic logging is verified in a built test program, as a real process |
| 7 | The kind `unavailable` is logged at `warn` |
| 8 | A panic's location is logged only as a path inside the package, and as `none` when no safe location can be established |
| 9 | Replaced by decision 10. It left a method a path does not take uncounted by the limiter in M1 |

Decided on 2026-12-23, after the independent review:

| # | Decision |
|---|---|
| 10 | **Every request to a limited path is counted, whatever its method.** Within the limit a method the path does not take is 404. Past the limit it is 429. HEAD is handled explicitly, so that the framework's own answer for HEAD never gives an unintended success, and a HEAD response has no body |
| 11 | **Every response with a 5xx status has exactly one failure event,** beside its `request` line. Where no specific cause was recorded, the event has the kind `status` and the original status as its `detail`. A cause that was recorded is never logged a second time. `/health` keeps its own logging |
| 12 | **A limited route reached without a connection address** is a fault in how the application was started or routed. It is answered 500 with `internal` and a failure event. Nothing is deliberately panicked. The limiter is not bypassed, the handler is not run, and no shared count is used in the address's place |
| 13 | **Database failures are classed by the step that failed:** obtaining a connection, or running a statement. The same PostgreSQL code, `55000`, is tested in both steps and must give the two different classes |
| 14 | The log event's fields include `time`. A failure line and its `request` line are tied by the request's identifier, and tests show it |
| 15 | Estimates: 12 founder hours, and 6 to 8 hours of Codex's working time. They stay as they are until the feasibility checks have run |
| 16 | After the second review of that day: `begin` may open its transaction with the driver's own constructor, which the driver marks as hidden, on a connection already obtained. It is used in one place in the database layer, with the reason and the upgrade risk written beside it, and it is checked again whenever the driver is upgraded. The transaction's ownership, restaurant isolation, clean-up, and the signatures of `commit` and `rollback` are preserved. No transaction handling is written by hand |
| 17 | After the third review: the demonstration that a location shared by the whole process is detected is twenty consecutive runs, each failing for that reason. A run in which a wait ran out, or anything else failed, does not count. The correct implementation passes twenty consecutive runs. `make check` runs the test once |
| 18 | A test route for a panic outside a request is added. The test confirms that the separate task really panicked, that the same process then answers `/health`, and that there is no panic message, no uncontrolled panic output and no wrong `request_failed` line. Ordinary request lines are allowed |
| 19 | No fourth full pre-implementation review, and no further full review of this specification unless a genuine architectural blocker is found. A focused consistency check of the last corrections, and then Codex's feasibility checks |
| 20 | How a test is built is Codex's decision, within the approved architecture and scope. The remaining review findings are recorded here as requirements and acceptance criteria for Codex to meet during development, not as test designs fixed in advance |
| 21 | **Approval, 2026-12-23.** The owner approved this task and accepted the corrections, with decisions 19 and 20. Codex runs all fifteen feasibility checks, and implements only after the required checks pass. Codex may use an equivalent test technique provided that every acceptance criterion stays intact, no existing protection or assertion is weakened, every stop condition is respected, the technique is described in the report, and no unauthorized dependency is introduced. For H13, the overlap of the two panics is shown by observable synchronization evidence, and timing alone is not proof. A feasibility check that reveals a genuine design conflict stops the work and is reported for review |

Decided on 2026-12-23, after runtime verification of the implementation:

| # | Decision |
|---|---|
| 22 | **The five operational events are always written,** at their approved levels, whatever `LOG_LEVEL` is: `started`, `stopped`, `request`, `request_failed` and `health_failed`. `LOG_LEVEL` governs only additional diagnostic application events. Every event keeps its fields, its confidentiality protections, the exclusion of SQL and its approved level. This settles runtime finding **RT-R2**, which the runtime verification report `M1-18-final-runtime.md` of 2026-12-23 calls R2, against its rows C07 and C16: with a refused database session both programs answered 503, and at `warn` the `request` line was missing, and at `error` the failure line was missing too. The report is kept outside the repository. The name RT-R2 keeps it apart from the static review's findings |

## Scope

**The error table.** One table in `http` gives each status the application returns its code and message. A later task adds a row with the first code it uses.

| Status | Code | Message |
|---|---|---|
| 404 | `not_found` | Not found. |
| 429 | `rate_limited` | Too many requests. |
| 500 | `internal` | Internal error. |
| 503 | `unavailable` | Service unavailable. |

- Every error answer has the one shape, an empty `fields` list and the request's identifier, as now.
- **An unexpected status.** A 4xx or 5xx status with no row is answered as 500 with `internal`, and a failure event of the kind `status` records the original status. Today such a status keeps its number and is labelled `internal`.
- The request identifier is unchanged: generated for every request, returned in `X-Request-Id`, and never taken from the caller.

**Methods, `Allow` and HEAD.**

- A method a path does not take is answered 404, as now, and the response carries no `Allow` header. No response of the application carries one. This holds for every route, including ones added later, without naming each.
- **No route takes HEAD in M1.** HEAD is answered as any other method its path does not take. The framework would otherwise run a route's GET handler for HEAD and answer 200. One shared way of registering a route that takes GET also refuses HEAD, so no route arranges it separately and a later route cannot leave it out. `/health` keeps the behaviour it has, and may use the shared way.
- **A response to HEAD has no body,** whatever its status. The framework guarantees this, so the tests assert it and no demonstration under "Definition of done" is asked for it.

**A path value that cannot be decoded.** A route with a value in its path, such as a public code, answers 404 with `not_found` when the value cannot be decoded, for example `%FF`. It is not an unexpected status and writes no failure event. One shared way of reading a path value does this, so that no route handles it separately.

**Database failures, classed by the step that failed.** `db` classifies a failure, and `http` turns the class into the answer and the event. A handler returns the failure and does nothing else with it.

| Step | What happened | Class | Answer | `kind` | `detail` |
|---|---|---|---|---|---|
| **Obtaining a connection** | The wait for one ran out | Temporarily unavailable | 503 `unavailable` | `unavailable` | `pool_timeout` |
| | Opening a session failed with an input or output error | Temporarily unavailable | 503 `unavailable` | `unavailable` | `io` |
| | PostgreSQL refused the session, whatever its code | Temporarily unavailable | 503 `unavailable` | `unavailable` | The code |
| | Anything else | Unexpected | 500 `internal` | `database` | `none` |
| **A statement on an open session** | An input or output error | Temporarily unavailable | 503 `unavailable` | `unavailable` | `io` |
| | PostgreSQL answered with a code of class `08`, or `57P01`, `57P02` or `57P03` | Temporarily unavailable | 503 `unavailable` | `unavailable` | The code |
| | PostgreSQL answered with any other code | Unexpected | 500 `internal` | `database` | The code |
| | Anything else, such as a result that could not be read | Unexpected | 500 `internal` | `database` | `none` |

- **The step is known because the two are taken separately.** Today `begin`, `location_by_code` and `active_locations` obtain a connection and run a statement in one call and return one error, so a refused session cannot be told from a refused statement. Each now obtains its connection first and then runs its statements on it, and returns the classified failure. What each returns on success does not change. Nor does the restaurant's transaction, the settings it carries, or any isolation protection M1-02 built.
- **How `begin` keeps the driver's transaction** (decision 16). The driver's documented interface opens a transaction that owns its connection only from the pool, in one call. `begin` therefore obtains the connection and then opens the transaction with the driver's own constructor, the one the pool itself calls, which the driver marks as hidden. That call is in one place in `db` and nowhere else, with a comment that says why it is needed and that a driver upgrade may change it without notice. `RestaurantTx` still holds the driver's transaction, so what owns the connection, the rollback when it is dropped or its request is cancelled, and the signatures of `commit` and `rollback` do not change. No transaction statement is written by hand. **When the driver is upgraded, the permanent test of an abandoned `begin`, under "Acceptance criteria", and M1-02's five clean-up tests must pass before the upgrade is accepted.** `make check` runs them, and the comment beside the constructor names them.
- **Everything after a connection is obtained is a statement:** opening the transaction, setting the restaurant, a read in `restaurants`, a commit and a rollback. A failure there that a handler receives as the driver's own error is converted to a statement's failure by one conversion in `db`.
- **Any failure the table does not name is unexpected,** in either step: 500, `database`, `none`.
- The classified failure, that conversion, `http`'s way of turning the failure into an answer, the shared way of registering a GET route, the shared way of reading a path value, and the start-up function are public, because the test program is outside the crate and must use them, not copies of them. The pool stays private, and no caller outside `db` is given a raw connection.
- The classified failure can be shown by a test's `unwrap`, so every existing test that calls the three functions compiles and passes unchanged.
- `/health` is not changed. It keeps its own 503, its two reasons and its `health_failed` line.

**The failure event.** Every response that leaves with a 5xx status has exactly one failure line, written before its `request` line, with the same identifier. For `/health` that line is its own `health_failed`, as now. For every other request it is `request_failed`:

| Field | Content |
|---|---|
| `time` | The moment, in UTC, as on every log line |
| `level` | `warn` for the kind `unavailable`, as `health_failed` is. `error` for the others |
| `event` | `request_failed` |
| `request_id` | The request's identifier, the same as on its `request` line and in its `X-Request-Id` header |
| `kind` | `panic`, `database`, `unavailable` or `status` |
| `detail` | See below. It is always one of the listed forms and never free text. In the JSON line it is always text, also when it is a status's three digits |

The line has these six fields and no others.

| Kind | When | `detail` |
|---|---|---|
| `panic` | A handler panicked. Answered 500 | The source file and line, as `path:line`, when the location is safe. Otherwise `none` |
| `database` | An unexpected database failure. Answered 500 | PostgreSQL's five-character code, or `none` when there was no code |
| `unavailable` | The database was temporarily unavailable. Answered 503 | PostgreSQL's five-character code when it gave one. `pool_timeout` when the wait for a connection ran out. `io` for an input or output error |
| `status` | No cause was recorded for the response. Either the status has no row, and the answer is 500, or the status is a 500 or 503 that a handler or the framework returned bare, and the answer keeps it | The original three-digit status |

- **Which line is written** is decided in one place, by the request's own layer, in this order: a recorded panic; a recorded database failure; health's own failure; otherwise `status`. One response never has two failure lines.
- **A response with a 2xx or 3xx status, a 404 and a 429 has no failure line.**
- **The log level never removes an operational event** (decision 22). `started`, `stopped`, `request`, `request_failed` and `health_failed` are written at every value `LOG_LEVEL` accepts, each at its own approved level and with its own fields. Until now the level filtered every event, so at `warn` a failure line lost its `request` line, and at `error` an `unavailable` or `health_failed` line was lost as well. `LOG_LEVEL` now decides only whether other, diagnostic events of the application are written, and M1 has none yet. Events that are not the application's own, such as the database driver's, are still never written at any level, so no statement text can reach the log.
- **A safe location** is a path inside the package: relative, with no `..`. A path that is absolute, as for a dependency or the standard library, holds a machine's directory names and is logged as `none`. A panic for which no location was recorded is `none`.
- **The event is written for every panic,** by the request's own layer. The process's panic handler only records the location, for the request whose handler panicked and for no other. It is installed by the start-up function, so a real process has it. The tests' own in-process server does not install it, and there a panic's `detail` is `none`. The location is carried with the request's own task. One kept for a thread, or in a list for the whole process, is not acceptable. The pair of test routes cannot detect those two, so the review checks it by reading.
- **Standard error stays empty of a panic.** The program already replaces Rust's panic output with nothing. That is kept: no part of a panic's message reaches standard output or standard error.
- Nothing else is logged for a failure. A `request` line's `route` is the route's pattern, such as `/probe/{code}`, or `unmatched`. The value in the path is in no log line.
- **A panic outside a request** is not covered here. The handler records nothing for it and prints nothing, as now, and the process keeps serving. A test route shows it (decision 18). M1-07, which adds the first background work, owns what such a panic does and logs, and its task says so.

**The caller's address.** The server is started so that a request carries its connection's address, in the start-up function and in the tests' own server. The address is the connection's IP address without its port. No header is read.

**The request limiter.**

- **One limiter is one table of counts with its own limit and window.** The application creates one, for the public pages, from the settings below, where the router is built. A group of routes placed behind one limiter shares its counter. No route of the application is behind it until M1-03, which adds its two routes to that group inside `http`. Until then the application's own group is empty, and the application must start and serve with it empty. A later task may create another limiter with its own settings.
- **What is counted.** Every request whose path matches a route behind the limiter, whatever its method, and whether or not a value in its path can be decoded. A request to a path that matches no route is not behind any limiter.
- **Within the limit** the request goes on: a GET reaches its handler, and any other method, HEAD included, is answered 404. **Past the limit** every method is answered 429 with `rate_limited`, and the handler is not run.
- **The window.** An address's window begins at its first counted request, at time t0, and lasts the window's length W. Requests at a time from t0 up to, and not including, t0 + W are in it. The first N are served and any further one is answered 429. A request at or after t0 + W begins a new window with a count of one. A refused request does not lengthen the window and is not counted.
- **Bounded memory and removal.** At most a configured number of addresses is held. An address that returns after its window has ended has its entry renewed in place. Entries are removed only when the table is full and a request arrives from an address it does not hold: one pass then removes every entry whose window has ended. If the pass removed none, the request is answered 429, nothing is stored, and the limiter keeps the earliest moment at which a held window ends. It makes no further pass before that moment, because none could remove anything. There is no timer, no background task, and no pass while the table has room. A pass visits at most the configured number of entries.
- **No address.** A request that reaches a limited route without a connection address is answered 500 with `internal`. The handler is not run, nothing is counted, and nothing is stored under any key. No cause is recorded for it, so its failure line has the kind `status` and the detail `500`. Nothing is panicked. A caller cannot cause this: it means the server was started without connection addresses.
- **Time.** The limiter takes the time as a value, so that a test passes the moments it wants. The application passes a monotonic clock.

| Setting | Default | Allowed | Meaning |
|---|---|---|---|
| `PUBLIC_RATE_LIMIT_REQUESTS` | `120` | 1 to 100000 | N for the public pages' limiter |
| `PUBLIC_RATE_LIMIT_WINDOW_MS` | `60000` | 1 to 3600000 | W for the public pages' limiter |
| `RATE_LIMIT_MAX_ADDRESSES` | `10000` | 1 to 1000000 | Most addresses any one limiter holds |

A missing setting takes its default. A value outside its range stops the start with the setting's name and no value, as the existing settings do.

**The start-up function, and routes for tests.** `main`'s start-up moves into one library function that accepts test routes and passes them to the router. `main` calls it with none and behaves exactly as now: it reads the settings, reports a settings failure and returns the exit code.

- **The router takes test routes in two groups.** The group that exists today keeps its meaning: its routes are outside every limiter, and every existing test's call compiles and behaves as before. A second, new group is **limited**: its routes are given the application's own database handle and are placed behind the public pages' limiter, beside the routes M1-03 will add.
- **A test route uses the application's handle and limiter and nothing of its own.** It does not open a second pool and does not create a limiter.
- The limiter is created where the router is built. M1-03 therefore adds C1 and C2 to the limited group in `http` and does not change the start-up function.

**The test program.** One program in a directory of its own under `backend/examples/`, beside the seed tool. It calls the start-up function with the limited test routes below. It is built by the gate, started by tests as a real process, and is never part of the application or its image.

| Route | What it does |
|---|---|
| `GET /probe/panic` | Panics with a marker message |
| `GET /probe/panic/first` and `GET /probe/panic/second` | A pair, for one test, requested only on the real process. Each panics at its own source line. Each holds a value whose clean-up runs as its panic unwinds, after the location was recorded, and waits there until the other has panicked too, or for two seconds. The wait is made with the runtime's own call for blocking in place, so the thread's other work and its watch for network input pass to another thread, and the second request can be read. So neither request ends before both have panicked. Each clean-up records, where the test can read it, whether it returned because it saw the other's panic or because its wait ran out. How that record is kept and read is Codex's choice, for example a further test route. **The clean-up cannot panic:** it ignores every error from its wait, and it waits only on a runtime of several threads, which it asks the runtime about. On any other runtime it returns at once |
| `GET /probe/panic/background` | Requested only on the real process. Starts a separate task, which is not part of the request, that panics with the marker message. Waits for that task to end. Answers 200 with `{"panicked":true}` when it ended by panicking, and with `{"panicked":false}` otherwise |
| `GET /probe/status/418`, `/probe/status/502`, `/probe/status/500` and `/probe/status/503` | Four fixed routes. Each answers the bare status in its name, with no recorded cause |
| `GET /probe/{code}` | Finds the location with the lookup function. 404 when there is none or it is not active. Otherwise it opens the restaurant's transaction, reads the restaurant through the public functions M1-02 built, and answers 200 with `{"ok":true}` |

The routes are written once, in one file inside the test program's own directory, beside its main file. A panic raised there has a location inside the package with no `..`, which a file reached from `backend/tests/` would not have. The tests include that file from there, and give the routes to their in-process server where a test needs them. Each panic's line carries a marker comment. A test reads the routes file and finds the marker, so it knows the expected file and line without a constant that one of the two programs would leave unused. No test-only route is compiled into the application.

## Files this task may change

Nothing else that M1-01 or M1-02 created is changed.

| File | What may change |
|---|---|
| `backend/src/http.rs` | Everything under "Scope" that belongs to `http`. It may become a directory of files, as the plan's module table describes |
| `backend/src/main.rs`, `backend/src/lib.rs` | The start-up function, and `main` calling it |
| `backend/src/config.rs`, `.env.example` | The three settings |
| `backend/src/db.rs`, `backend/src/db/tests.rs` | The classification and its tests. `begin`, `location_by_code` and `active_locations` obtain their connection as a separate step and return the classified failure, with unchanged results on success. `begin` opens its transaction with the driver's constructor, in one place. `commit` and `rollback` keep their signatures. The opener, the pool's privacy and `health` keep their behaviour. A permanent test of an abandoned `begin` is added. No existing test in `db/tests.rs` is changed |
| `backend/examples/` | One new directory, the test program: its main file and the file of test routes. `seed.rs` is not changed |
| `backend/tests/support/` | In `mod.rs`: the tests' server is started with the connection's address, and can be started without it for the one test that needs that; it accepts the limited test routes. The existing response helper keeps every line it has and gains only the 429 row, so a 200 it checks is still health's body. A second helper sends a request and returns the status, the headers and the body for the test to assert, and is used for every other successful body and for HEAD. The test routes are included from the test program's directory |
| `backend/tests/foundation.rs` | New tests. The real-process tests live here, beside the helpers `binary`, `Backend` and `start_backend`, which they reuse. `start_backend` keeps its name, its arguments and its behaviour for the tests that call it today. Its body may become a call to a helper that also takes the program to start and further settings. A further setting may replace one it sets today, such as the number of worker threads. A function that finds the built test program is added. A test that needs a restaurant loads the two existing files `dev/restaurants.sql` and `dev/locations.sql` with the existing `fixture`. The seed helper in `support/seed.rs` is not included here, because its constants would be unused in this file. No existing test or assertion is changed, moved or removed |
| New files under `backend/tests/` | Further tests for this task, if Codex prefers them outside `foundation.rs` |
| `backend/.sqlx/` | Only if a checked query changes, and then only through `make prepare`. None is expected to |

A helper that only one test file uses stays in that file. No lint is turned off to let a shared helper compile.

Not changed: `backend/Cargo.toml` and `Cargo.lock`, `backend/src/restaurants.rs`, `backend/tests/isolation.rs` and everything under `backend/tests/isolation/`, `backend/tests/support/copy.rs` and `seed.rs`, `db/`, `dev/`, `Makefile`. **No dependency and no crate feature is added.** `README.md` and `HANDOFF.md` are Claude Code's.

## Out of scope

- The public profile and menu, C1 and C2, and any other business route. The menu tables, any migration, any seed data. All of that is M1-03.
- Putting a route of the application behind the limiter. M1-03 does it for C1 and C2.
- Any other error code: 400, 401, 403 and 409 arrive with the tasks that first return them.
- Reading credentials, cross-site checks and body limits (M1-06).
- A panic in background work. M1-07 owns it.
- A forwarded header, the caller's address behind a load balancer, and a limit shared between instances. Decided with the first deployed environment.
- A `Retry-After` header and any cache header.
- A general framework for middleware, errors or metrics. Each item above is one small piece of `http`.

## Database changes

None.

## Interface

No new request. The error answers are those of the interface design, section 1. Each has the one shape:

```json
HTTP/1.1 503 Service Unavailable
X-Request-Id: 0195c2e4-7a10-7b2e-9a4f-2f0d6f1c8e11

{ "error": { "code": "unavailable", "message": "Service unavailable.",
             "fields": [], "request_id": "0195c2e4-7a10-7b2e-9a4f-2f0d6f1c8e11" } }
```

## Acceptance criteria

A refusal is always shown beside the same request succeeding. A successful response alone is not evidence that a log line is right: each criterion about the log is asserted on the lines themselves, by event, count, identifier and fields.

**What is fixed and what is Codex's to decide** (decision 20). Each criterion below states what must be shown. Where this task also describes how a test does it, that is the intended way and not the only one: the wait in the pair of panic routes, the marker that gives a panic's line, how `begin` is abandoned, and the shape of the test helpers. Codex may use an equivalent way, provided that every acceptance criterion stays intact, no existing protection or assertion is weakened, every stop condition is respected, the equivalent way is described in the report, and no unauthorized dependency or crate feature is introduced (decision 21). The counts of threads, requests and repetitions are minimums. Not Codex's to change: the criteria themselves, the stop rules, the fifteen feasibility checks, and the files the task may change.

**Errors, methods and path values**

- 404, 429, 500 and 503 each leave with their code and message, the one shape, and an `X-Request-Id` that is a version 7 UUID and is not the caller's.
- A wrong method on `/health` and on `/probe/{code}` is 404 with no `Allow` header. HEAD is 404 on both, with no body, and the GET handler did not run. **On the built program,** `POST /health` is 404 with no `Allow` header. A wrong method on a test route registered directly with the framework's own `get`, not the shared way, is also 404 with no `Allow` header, so the rule does not depend on how a route was registered.
- `GET /probe/%FF` is 404 with `not_found`, writes no `request_failed` line, and its `request` line has the route `/probe/{code}`. Beside it, `GET /probe/all-hours` is 200 with `{"ok":true}`, and `GET /probe/annex`, a location that is not active, and an unknown code are each 404. **On the built program,** `GET /%FF` is 404 with the route `unmatched`.
- For every request in these tests, the `request` line's `route` is a pattern or `unmatched`, and no value from a path is in any output.

**A response with no recorded cause**

| Request | Answer | `request_failed` | `request` line's status |
|---|---|---|---|
| `GET /probe/status/418` | 500 `internal` | `status`, `418`, at `error` | 500 |
| `GET /probe/status/502` | 500 `internal` | `status`, `502`, at `error` | 500 |
| `GET /probe/status/500` | 500 `internal` | `status`, `500`, at `error` | 500 |
| `GET /probe/status/503` | 503 `unavailable` | `status`, `503`, at `error` | 503 |

- Each writes exactly one `request_failed` line and then exactly one `request` line. This is shown on the tests' in-process server and **on the test program, as a real process.**
- **Never two failure lines.** A request that fails with a recorded cause, a panic or a database failure, writes one `request_failed` line of that kind and none of the kind `status`.
- **Health keeps its logging.** A failing `/health` writes one `health_failed` line and one `request` line, and no `request_failed` line, in the tests' server and on the built program.
- A 404 and a 429 write no failure line.

**The failure event, on the test program as a real process**

Each mechanism is produced separately and must give its own result. A mechanism that gives another result fails its test. Mechanisms 1 and 2 run with a short `DB_ACQUIRE_TIMEOUT_MS`, because they end only when the wait runs out. The others run with the default wait.

| # | Mechanism | Answer | `kind` | `detail` |
|---|---|---|---|---|
| 1 | The database port has nothing listening. The test holds the port with a socket that is bound and does not listen, so no other test can be given it | 503 `unavailable` | `unavailable` | `pool_timeout` |
| 2 | A listener that accepts a connection and never answers, as M1-01's test uses | 503 `unavailable` | `unavailable` | `pool_timeout` |
| 3 | After a successful probe, the test's database is made to refuse sessions and its open ones are ended, with the existing `disable` command | 503 `unavailable`, in under half the wait | `unavailable` | `55000` |
| 4 | After mechanism 3, the database is enabled again | 200, with no restart | No failure line | |
| 5 | After a successful probe on a pool of one connection, reading on `restaurant` is taken from the application's role | 500 `internal` | `database` | `42501` |
| 6 | `GET /probe/panic` | 500 `internal` | `panic` | The test program's own file and the line of the panic |
| 7 | A listener that accepts a connection and closes it at once | 503 `unavailable`, in under half the wait | `unavailable` | `io` |

- In each case standard output holds exactly one `request_failed` line and then exactly one `request` line, with the same identifier as the response's `X-Request-Id`, the stated fields and no others. Its level is asserted: `warn` for the kind `unavailable`, and `error` for any other.
- Neither standard output nor standard error holds the marker message, statement text, a table's name, an error's message, a connection string or the code from the path.
- After mechanism 6, `GET /health` in the same process is answered and logged as usual.
- **The failure line belongs to its own request.** The test program runs with at least two worker threads. Twenty requests are sent at once, ten to `/probe/panic` and ten to `/probe/status/502`. The log holds twenty `request_failed` lines and twenty `request` lines. Each identifier is on exactly one of each. Every `panic` line's identifier is on a `request` line for `/probe/panic`, and every `status` line's on one for `/probe/status/502`.
- **A panic's location belongs to its own request, shown with a forced order.** `/probe/panic/first` and `/probe/panic/second` are requested together. **The overlap is verified by recorded evidence, not by timing** (decision 21). The test reads the record the two clean-ups left, and passes only when both show that they saw the other's panic, so both locations were recorded before either was read. A run in which either wait ran out fails the test. The time each answer took is reported, and is not the proof. Each response's `request_failed` line has its own route's file and line as its `detail`. `make check` runs this test once.
- **A panic outside a request leaves the process serving.** `GET /probe/panic/background` answers 200 with `{"panicked":true}`, which confirms that the separate task panicked. Then `/health` is 200 from the same process, which has not restarted. Standard output holds the ordinary `request` lines for the two requests and no `request_failed` line. Neither stream holds the marker message, and standard error is empty.
- **Test routes use the application's own pool.** With `DB_POOL_MAX` at 1, after a successful `/health` and a successful probe, the test's database shows exactly one session of the application's role.

**The operational events at every log level** (decision 22, runtime finding RT-R2)

Permanent tests, on the built program and on the test program, each as a real process, with `LOG_LEVEL` at `info`, at `warn` and at `error`:

- The program writes its `started` line, and a served request writes its `request` line.
- With the database refusing sessions, `/health` on the built program is 503 with one `health_failed` line and then one `request` line, and a probe on the test program is 503 with one `request_failed` line of the kind `unavailable` and then one `request` line. Each pair has the response's identifier.
- Every line has its approved level, `info` for `started` and `request` and `warn` for the two failure lines, and its approved fields and no others.
- At each level, neither stream holds statement text, a connection string, an error's message or a value from a path.
- With `LOG_LEVEL` at `info`, nothing about the default behaviour changes, and every earlier test passes unchanged.

**The failure event, elsewhere**

- **At the classifier, in `db`'s own tests,** each on a copied database:
  - **The same code in both steps.** A session refused with `55000` while a connection is obtained is `unavailable` with `55000`. A statement answered `55000` on an open session, `SELECT lastval()` in a session that has used no sequence, is `database` with `55000`. Both are in one test.
  - A session ended by the administrator while its statement runs is `unavailable` with `57P01`.
  - A statement refused for a missing privilege is `database` with `42501`.
  - A wait for a connection that ran out is `unavailable` with `pool_timeout`.
  - **Every row of the table, with values.** The part that turns a step and a failure into a class is tested with values, as the safe-location function is. For a statement: `08006`, `57P02` and `57P03` are `unavailable`; `42501` and `55000` are `database`; an input or output error is `unavailable` with `io`; a failure with no code is `database` with `none`. For obtaining a connection: any code, such as `28P01`, is `unavailable`; a failure that is none of the named ones is `database` with `none`.
  - **An abandoned `begin` leaves a clean connection.** A permanent test abandons `begin` after its first step, after its second, and so on until it completes. After each, the pool's one connection has no open transaction and no restaurant setting, and a following `begin` works. The session may have been replaced.
- **At the function that decides a safe location,** with paths as values: a relative path is kept; an absolute path, and one with `..`, is `none`.
- **In the tests' in-process server,** which has no panic handler: a handler that panics is answered 500 with one `request_failed` line of the kind `panic` and the detail `none`. M1-01's test that the response holds nothing of the message still passes unchanged.
- Every `detail` seen in any test is one of: `none`, `pool_timeout`, `io`, five characters of digits and capitals, three digits, or a relative `path:line` with no `..`.

**The limit**

- **At the limiter, with addresses and times as values:**
  - The Nth request is served and the next is refused.
  - A request one millisecond before t0 + W is in the old window, and one at t0 + W begins a new one.
  - A refused request neither counts nor lengthens the window.
  - Two addresses do not affect each other.
  - A table with room makes no pass. A full table refuses a new address while every entry is live, and accepts it once an entry has ended. The pass removes ended entries and leaves live ones. While the table is full of live entries, a second new address before the earliest end is refused without a second pass. The limiter's own tests can see its passes.
  - **Counted exactly under concurrency.** More than N requests for one address, made from several operating-system threads released together, at one moment, have exactly N served. At least eight threads and at least four times N requests, repeated at least a hundred times, each time with a fresh count.
  - **A pass under concurrency.** With a full table of ended entries, requests arrive from several operating-system threads released together, from new addresses and from held ones. Each is counted exactly once, and the table never holds more than its most. At least eight threads, repeated at least a hundred times.
- **In the tests' in-process server, with a low limit N:**

  | On a limited GET route | Within the limit | Past the limit |
  |---|---|---|
  | GET | 200 | 429 `rate_limited` |
  | POST | 404, no `Allow` | 429 `rate_limited` |
  | HEAD | 404, no body, the GET handler did not run | 429, no body |

  - POST and HEAD are counted: after N of either, a GET is 429.
  - Two limited routes share one counter.
  - Requests that carry different `X-Forwarded-For` and `Forwarded` values share one counter. No header changes whose count a request falls under.
  - A 429 has a `request` line with the status 429 and no `request_failed` line.
  - A request to a path that matches no route is 404 past the limit and is not counted.
  - `/health` is answered throughout.
  - A second application in the same test has its own count.
  - More than N requests at once to one limited route, with the server on a runtime of at least four worker threads and at least four times N requests sent together, repeated at least ten times, each time with a fresh count: exactly N are 200 and the rest are 429. This test asserts statuses only, because the tests' log capture belongs to one thread.
- **No connection address.** With the tests' server started without connection addresses, a GET to a limited route is 500 with `internal`. The handler did not run. The log holds one `request_failed` line with the kind `status` and the detail `500`, then one `request` line. More than N such requests are each answered 500: none is 200, which a bypass would give, and none is 429, which a shared count would give. Beside it, `/health` on the same server is 200, and the same route on a server with addresses is 200.
- **On the test program, as a real process, with the limit taken from the settings:** past the limit, GET, POST and HEAD are each 429, and the log holds a `request` line for each and no `request_failed` line.
- Each of the three settings takes its default when missing, and stops the start, naming the setting and no value, at zero and above its range.

**Everything earlier still holds**

- Every test of M1-01 and M1-02 is present and passes, with no assertion changed. The existing response helper still checks health's body on every 200 it is given. The comparison of each changed earlier file with the last commit is in the report.
- M1-02's tests that a restaurant's transaction leaves a clean connection after a commit, a rollback, a statement's error, a drop and a cancellation pass unchanged, now through the driver's constructor.
- **On the built program,** M1-02's test of one `request` line for each health request still passes, and the built program answers `/health` exactly as before, in success, failure and recovery.
- `Makefile` and `dev/local.sh` are unchanged, so `make check` still verifies and never writes.

## Failure and concurrency scenarios

- The database is unreachable while a request is being handled: 503, one line, and the next request after it returns is served without a restart.
- A statement is refused or fails: 500, one line with the code, and nothing of the statement.
- A handler panics: 500, one line, and the process keeps serving.
- Two requests fail at the same moment: each has its own failure line, with its own identifier and its own cause.
- Many requests from one address: 429 past the limit, counted exactly under concurrent requests, so that N are served and the rest refused.
- More addresses than the limiter may hold: memory does not grow, and a new address is refused until an entry ends.
- A request arrives while a pass runs: it is counted once.
- The server is started without connection addresses: every limited route answers 500, and nothing is served uncounted.

**Codex stops, reports exactly what the tool did, and proposes nothing further until Claude Code and the owner have decided, if:**

- a feasibility check below meets its stop condition; or
- a rule needs a dependency, a crate feature, or a change to a file that the table above does not list; or
- a mechanism in the table gives a result other than the one stated, and the cause is not a fault in the implementation.

## Feasibility checks

Codex verifies each by running it before implementing, in disposable programs and isolated databases outside the repository, removes what it created, and reports what it found. None has been run. **No check needs anything this task builds.** A disposable program may use this package's library as it stands today, with its router, its logger and its request layer, and add routes of its own. Where a row speaks of a log line, it is the line the existing layer writes for a disposable route, or the value the framework or the driver reports. The number in brackets is the check's number in the earlier M1-03 drafts, N for one proposed by the second review of M1-03, or R for one proposed by a review of this task. The plan's section 13 maps every earlier check to its place.

| # | What is verified | Why it matters | Expected | Evidence | Stop if |
|---|---|---|---|---|---|
| H1 (4) | The route the existing request layer logs for a disposable route with a path value | A public code must never reach a log | The pattern, such as `/probe/{code}` | The `request` line for a request with a marker value, and a search of all output for the marker | The marker appears, or the route is `unmatched` |
| H2 (5) | The connection's address reaches a layer of the router | The limiter counts by it | `127.0.0.1`, in a disposable server started as `main` starts the application and in one started as the tests' server is, each with connection addresses turned on | The value seen in each | It is absent in either |
| H3 (6) | Whether a client can connect from a second loopback address on macOS | It decides how two addresses are tested | Not without changing the system. Two addresses are then tested at the limiter with values | The attempt and its error, or its success | The answer cannot be established. If it succeeds, one HTTP test is added: N requests from each of the two addresses are all served, so each has its own count |
| H4 (7) | The existing logger with a query on every request, in a real process, at `info` and at `debug` | M1-02 found lines dropped only on the built program | Exactly one `request` line for each request, and no statement text | Standard output of twenty requests at each level to a disposable route that runs a query | A line is missing or repeated, or statement text appears |
| H5 (10) | A panic's location and the request's identifier together, with no message | The event must be useful and safe | Both are available to the request's layer after the handler's task has ended. Standard error empty | The two values and both output streams of a disposable process | The location cannot be had together with the identifier. The fallback, `none` for every panic, is the owner's decision |
| H6 (N) | A test starts an example that the same `cargo test` built | Cargo sets no path variable for an example | The path is found beside the built program's own, under `examples/`. A routes file shared by the example and a test file compiles under the lint gate with no lint turned off | The test's command and the process it started, and the lint's output, in a disposable package with one example | The path cannot be found reliably on a clean checkout; or the shared file cannot compile clean in both |
| H7 (N) | The location reported for a panic raised inside a dependency or the standard library | Such a path names a machine's directories | An absolute path, which the rule turns into `none` | The reported path for each | The path is relative and cannot be told from the package's own |
| H8 (11, N, R) | One router that removes `Allow`, logs the route's pattern, sees the connection's address, and has one layer on a group of routes that sees every method | The pieces interact. The header is added outside the application's layer. The framework runs a GET handler for HEAD. A layer on a group must see a wrong method to count it | All hold together, on `/health` and on a grouped GET route with a path value. On that route POST and HEAD pass through the group's layer and are then 404 with no `Allow`. HEAD does not run the GET handler when the route is registered the shared way, and its response has no body. A path that matches no route does not pass through the group's layer when the router sets its own fallback, as it does today. A group with no route, which the application has until M1-03, starts and serves | The response's status, headers and body for GET, POST and HEAD; how many times the group's layer ran, for a matched and an unmatched path; whether the GET handler ran; the `request` line; the start with an empty group | Any one is lost when the others are in place; or a wrong method does not pass through one layer on the group; or HEAD cannot be refused by one shared way of registering a route; or a path that matches no route is counted; or a group with no route stops the start |
| H9 (N, R) | What the driver returns for each of mechanisms 1, 2, 3, 5 and 7, and for a session ended by the administrator while its statement runs | Each must give its stated class. PostgreSQL's code for the last is known, and how the driver surfaces it is not. Nor is it known that a closed connection surfaces as an input or output error at once | 1 and 2: the pool's own timeout. 3: a database error with `55000`, from obtaining a connection. 5: a database error with `42501`, from the statement. 7: an input or output error, from obtaining a connection. The last: a database error with `57P01` | The driver's error variant and code for each, and the step it came from | Any differs. The cause is reported with PostgreSQL's and the driver's exact answer |
| H10 (N) | A privilege taken away is seen by a pooled connection that already succeeded | A refusal must not depend on a fresh session | The next statement on that connection is refused with `42501` | The two results on one pooled connection | The statement still succeeds |
| H11 (N) | An undecodable path value through the real router | The framework's own answer is 400, which the table would turn into 500 | The framework's 400 is confirmed, and one shared way of reading a path value gives 404 in its place | The response with the framework's own reading, and with a shared one | 404 cannot be had without each route handling it separately |
| H12 (R) | `SELECT lastval()` on an open session that has used no sequence | The same code must be producible on a statement, to test both steps with `55000` | A database error with `55000`, from the statement | The driver's error variant and code | Another code, or no database error. Another statement that gives `55000` on an open session is then proposed |
| H13 (R) | The process's panic handler reaches the right request when the handler runs in a spawned task, as the existing layer runs it | The location must be recorded for the request that panicked and for no other | Two requests panic at different source lines, and neither ends until both have panicked, as the pair of test routes arranges. Each has its own line with its own identifier. Blocking in place inside a clean-up, while a panic unwinds, works on the runtime of several threads, also with one worker thread, and causes no second panic. The record the clean-ups leave shows, in each run, that both saw the other's panic. Timing alone is not taken as proof of the overlap. With the right design, twenty consecutive runs pass. With the location deliberately kept in one place for the whole process, twenty consecutive runs each have at least one wrong location, with the overlap confirmed in each. A panic raised in a file beside a program's main file, in a directory under `examples/`, is reported with a relative path and no `..`. A panic on a thread with no request records nothing and prints nothing | The two pairs of identifier and location, with the right design and with the deliberately wrong one, for each of the twenty runs, with the clean-ups' record of the overlap and the time each answer took; the path reported for the included file; both output streams | A location reaches another request; or the order cannot be forced without a dependency; or the overlap cannot be shown by recorded evidence; or either request takes one second or more; or the clean-up causes a second panic or stops the process; or any of the twenty runs with the wrong design passes; or the included file's path is not a safe one; or it needs a dependency, a crate feature, or something each handler must do |
| H14 (R) | How long obtaining a connection takes when PostgreSQL refuses the session, and when a port is held and not listened on | Mechanism 3 is stated as `55000` and mechanism 1 as `pool_timeout`. A refusal that waited the whole time would be reported as a timeout | With the default wait, a refused session is returned at once, in well under half the wait, with `55000`. A held port ends at the wait, with the pool's timeout, whether the system refuses the connection or ignores it | The time taken and the driver's error for each | A refused session takes the whole wait or returns the pool's timeout. If a held port behaves differently on the founder's computer, it is reported, and mechanism 1 uses the port of a listener just closed |
| H15 (R) | A transaction that owns its connection, opened with the driver's hidden constructor on a connection already obtained from a pool of one. The check calls that constructor itself, not the pool's own call | `begin` must take its two steps separately and still return the driver's transaction. Decision 16 allows this path and no other | The transaction reads and commits as the pool's own does. Dropped without a commit, it is rolled back, and the next user of the pool's one connection finds no open transaction and no restaurant setting. The same holds when the call is cancelled while the transaction is being opened, and when it is cancelled while a statement runs in it | For each of the three cases, what the next user of that one connection sees: no open transaction and an empty restaurant setting. The session may have been replaced, as M1-02's tests allow. Cancelling while the transaction is being opened is done by abandoning the call after its first step, after its second, and so on | Any case leaves an open transaction or a setting behind; or the constructor cannot be called from the package with its dependencies and features as they are; or the result can only be had with transaction statements written by hand. Codex stops and reports |

**Verified by reading, and to be confirmed by these checks.** On 2026-12-22: the framework answers an undecodable path value with 400; PostgreSQL refuses a session to a database that does not allow connections with `55000`; Cargo builds examples during `cargo test` and sets a path variable only for the package's binary; a session ended by the administrator is told `57P01`, `admin_shutdown`, from PostgreSQL 18's source and its table of codes. On 2026-12-23, in the downloaded source of the framework and the driver and in PostgreSQL 18's source:

- The pool keeps trying, until its wait runs out, after a refused connection and after the codes `53300` and `57P03`. It returns any other failure to connect at once. An idle connection that fails its check is discarded and a new one is opened in the same call.
- The pool's own way of opening a transaction is obtaining a connection and then calling the driver's transaction constructor on it. That constructor is public and marked as hidden, and the documented interface offers no other way to open a transaction that owns a connection already obtained. H15 tests it.
- A layer placed on a group's routes also wraps each route's answer for a method it does not take, so one layer sees every method. Placed on the routes only, it leaves the fallback alone, and the framework panics if the group has no route. Placed on the whole group, it also wraps the group's fallback, and a path that matches no route would pass through it unless the router sets its own fallback, as it does today.
- The framework empties the body of a response to HEAD.
- In the runtime, giving a thread its next task wakes no other thread when that thread had none waiting, and only one thread watches for network input. A thread blocked in a clean-up can therefore leave a second request unread. The runtime's call for blocking in place hands the thread's work and that watch to another thread, and it refuses to run on a runtime of one thread.
- The framework runs a route's GET handler for HEAD unless the route names HEAD.
- `lastval()` with no earlier `nextval()` in the session raises `55000`. The schema has no sequence, so no session of the application has used one.

**Not known until run:** whether the driver passes `57P01` on or reports a lost connection first; whether a connection closed by the other end surfaces as an input or output error at once; whether a port that is bound and not listened on refuses connections on the founder's computer. Nor is it known that blocking in place works inside a clean-up while a panic unwinds, what path the compiler reports for a panic in a file inside an example's directory, or that a transaction opened with the hidden constructor cleans up as the pool's own does. H9, H13, H14, H15 and the classifier's tests settle them.

## Required tests

- Unit, with no database: the limiter, with its concurrency cases on several threads; the safe-location function; the error table; the settings.
- In `db`'s own tests, against a copied database: the classifier's cases, with `55000` in both steps; the table's rows with values; the abandoned `begin`.
- Integration, in each test's own copied database, on the tests' in-process server: the in-process criteria above, with the method table, the server without addresses and the responses with no recorded cause.
- **On the test program, as a real process,** read from standard output and standard error: mechanisms 1 to 7; the four status routes; `GET /probe/%FF`; the twenty requests at once; the pair of panics with a forced order; the panic outside a request; the one session; the limit from the settings for GET, POST and HEAD; and the route's pattern. A logger installed for one test thread does not prove what a real process logs, which M1-02 found.
- **On the built program:** the health regression, a failing health request's lines, `POST /health` and `GET /%FF`.
- **On the built program and on the test program,** at `info`, `warn` and `error`: the operational events of decision 22.
- Through `make check`: formatting, Clippy with warnings as errors on every target, the query metadata check and every test.

## Verification

`make db-up && make migrate && make check`. Then `make run`, and by hand: `curl -i localhost:<port>/health`, `curl -i -X POST localhost:<port>/health`, `curl -I localhost:<port>/health`, `curl -i localhost:<port>/missing`, with the program's own log lines for those requests.

**The report must hold all of this. A missing item means the verification is incomplete, not that it passed.**

- The exact commands and their real output, with every secret replaced by `[redacted]`.
- Every test by name with its result, and the totals.
- What each of the fifteen feasibility checks found, with its evidence.
- For each of mechanisms 1 to 7 and each of the four status routes: the response, and the two log lines.
- The demonstrations of "Definition of done".
- The twenty consecutive runs of the pair test as built, and the twenty with the deliberately wrong design, each with the clean-ups' record of the overlap, the time both answers took and the locations logged.
- The comparison of every changed earlier file with the last commit.
- What was left behind: no test database, no running program, and `git status` after `make check` showing that it wrote nothing.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition, each of these is shown once, described in the report, and not committed:

- **The panic test fails** when the event is not written, and when the marker message is made to appear on either stream.
- **The test of the pair of panics** passes twenty consecutive runs as built, and fails twenty consecutive runs when the location is kept in one place for the whole process. A failing run counts only when the clean-ups' record shows that both saw the other's panic and the failure is a wrong location. A run in which a wait ran out, or anything else failed, does not count, and the demonstration is then incomplete.
- **The test of a panic outside a request fails** when the panic handler is made to need a request.
- **The outage tests fail** when a refused session is classed as unexpected, and when a missing privilege is classed as unavailable.
- **The test of `55000` in both steps fails** when the code is given one class whatever the step.
- **The `Allow` test fails** when the header's removal is taken out.
- **The HEAD test fails** when a GET route is registered without the shared way.
- **The path test fails** when a route reads its path value without the shared way.
- **The status tests fail** when an unexpected status is let through with its own number, when a bare 500 writes no failure line, and when a response with a recorded cause also writes a `status` line.
- **The limit's tests fail** when the window is never renewed, when two limited routes are given separate counters, when a method the path does not take is not counted, and when the address is taken from a forwarded header.
- **The test without connection addresses fails** when the limiter lets the request through.
- **The log-level tests fail** with the operational events filtered by `LOG_LEVEL`, as they were before decision 22, and pass with the correction. Both runs are in the report.

## How this task moves

As the plan's section 11 sets out, and with the owner's existing review, verification and closing procedures. The owner approved this task by itself on 2026-12-23. Codex runs the fifteen feasibility checks, implements on the branch above only after the required checks pass, and reports. Claude Code reviews the changes and the evidence. The owner accepts. With the owner's authorization the branch is pushed, a pull request is opened and merged into `main`, and the task is closed. M1-03 does not start before that merge.

## Completion

**Completed, and accepted by the owner, on 2026-12-24.** This section records the outcome. When the task was closed, nothing above it was changed except the status line.

- **Decision 22 commit:** `40e2488f23b0c46d6c7966c08990e27497821e2f`, "docs: record decision 22 on operational log events (M1-18)", on the branch `task/M1-18-http-foundation-and-reliability`. Two files.
- **Implementation commit:** `1e803dc0c97c6682937b3f0d67e0b63ee3e2f5ed`, "feat(backend): add HTTP foundation, failure events and request limiter (M1-18)". Twelve files, three of them new: the limiter and the two files of the test program. This is the commit that was verified.
- **Closure commit and merge,** recorded on 2026-12-24 after the merge: `3cb429b9d00aa1aa2c88c0afb569618d94c71262`, "docs: close M1-18, record owner acceptance and verification". With the owner's authorization the branch was pushed and pull request 1 was opened into `main`. The owner merged it on 2026-12-24 as merge commit `f861b5c2eb18259dd7219c2cebef03be60044550`, which keeps the four commits. The merge commit's content is identical to the closure commit's. No workflow ran and no tag was added.
- **Independent review:** Claude Code's static reviews with the `architecture-reviewer`, on 2026-12-23. The first found one required finding, R1: the permanent test of an abandoned `begin` asserted "no open transaction" only on the driver's own counter. Codex added an assertion on the server's state, and a recheck closed it. A full review after the logging correction found no required finding. The committed files are byte for byte the ones reviewed. The review report is not kept in the repository.
- **Runtime verification by Codex, 2026-12-23:** `make db-up`, `make migrate` and `make check` passed, the gate twice, each time with 63 tests and none failed, ignored or filtered: 21 in the library, 29 in the foundation tests and 13 in the isolation tests. All 34 tests inherited from M1-01 and M1-02 passed, and the comparison with the last commit showed no earlier assertion changed. All 54 rows of the acceptance matrix passed. The report is kept outside the repository.
- **Clean checkout by Claude Code, 2026-12-24:** in a fresh clone of the implementation commit, with its own database, volume and port and a build from nothing, `make db-up`, `make migrate` and `make check` passed with the same 63 tests, and wrote nothing. Through `make run`, `GET /health` answered 200, and `POST /health`, `HEAD /health` and `GET /missing` answered 404 with no `Allow` header and, for HEAD, no body. Each response carried its own version 7 identifier, and each had exactly one `request` line with that identifier, between `started` and `stopped`. With `LOG_LEVEL` at `error` and the database refusing sessions, the built program wrote `health_failed` at `warn` and then `request`, and the test program wrote `request_failed` of the kind `unavailable` with `55000` and then `request`, each pair with the response's identifier, and both wrote `started` and `stopped`. Standard error was empty, and no connection text or statement text appeared. The temporary database and clone were removed.
- **No checkpoint** is assigned to this task.

### The runtime finding RT-R2

The first runtime verification failed on one point. With `LOG_LEVEL` at `warn` the `request` line was missing, and at `error` the failure line was missing as well. The plan had given `LOG_LEVEL` no meaning, M1-01 had been accepted with the level filtering every event, and decisions 7 and 11 could not both hold at `error`. The owner settled it with decision 22. The five operational events now go to a target of their own that the filter passes at every level. The two real-process tests at `info`, `warn` and `error` failed with the old filter, by timing out while waiting for `started`, and pass as built.

### What the fifteen feasibility checks found

As Codex reported them. They were run before implementation, in disposable programs and databases that were then removed.

| # | Found |
|---|---|
| H1 | The route logged for a path value was the pattern, `/probe/{code}`. The marker value appeared in no output |
| H2 | The connection's address, `127.0.0.1`, was seen in both ways of serving |
| H3 | A client could not connect from a second loopback address on macOS without changing the system. Two addresses are tested at the limiter with values, and no HTTP test of two addresses was added |
| H4 | With a query on every request, at `info` and at `debug`, every request had its one line and no statement text appeared |
| H5 | A panic's location and the request's identifier were both available, with nothing on standard error |
| H6 | A test started the example that the same `cargo test` had built, and a routes file shared with a test file compiled under the lint gate |
| H7 | A panic inside a dependency or the standard library reported an absolute path, which the rule turns into `none` |
| H8 | One router removed `Allow`, logged the pattern, saw the address and counted GET, POST and HEAD through one layer. HEAD did not run the GET handler. Unmatched paths were not counted, and an empty group started |
| H9 | Mechanisms 1 and 2 gave the pool's timeout, 3 a database error `55000`, 5 a database error `42501`, and 7 an input or output error. A session ended by the administrator gave a database error `57P01` |
| H10 | A privilege taken away was refused with `42501` on the pooled connection that had just succeeded |
| H11 | The framework's own path reading gave 400 for undecodable bytes, and the shared reader gave 404 |
| H12 | `SELECT lastval()` gave a database error `55000` on an open session |
| H13 | With the location carried by the request's task, twenty pairs of overlapping panics each had their own location. With one shared location, twenty pairs each had a wrong one. Blocking in place inside the clean-up worked with one worker thread. A panic with no request wrote nothing |
| H14 | A refused session returned in about 17 milliseconds. A held port ended at the three-second wait |
| H15 | The driver's hidden constructor on a pool of one left no open transaction and no restaurant setting after a commit, a drop, a cancellation during a statement and an abandoned opening. The session was replaced once |

### The definition-of-done demonstrations

Each was shown in a disposable copy with one change, and was not committed. Codex's report holds the forty failing runs.

- **The log-level tests failed** with the operational events filtered by `LOG_LEVEL`, and passed as built.
- **The test of the pair of panics** passed twenty consecutive runs as built. With one location shared by the whole process it failed twenty consecutive runs, each on a wrong location, with both clean-ups recording that they overlapped.
- **The panic tests failed** when the event was not written, when the marker message reached either stream, and when the panic handler was made to need a request.
- **The outage tests failed** when a refused session was classed as unexpected, when a missing privilege was classed as unavailable, and when `55000` was given one class whatever the step.
- **The method and path tests failed** when the `Allow` header was kept, when a GET route was registered without the shared way, and when a path value was read without the shared way.
- **The status tests failed** when an unexpected status kept its number, when a bare 500 wrote no failure line, and when a recorded cause also wrote a `status` line.
- **The limit's tests failed** when the window was never renewed, when two limited routes had separate counters, when a method the path does not take was not counted, when a forwarded header was trusted, and when a request with no connection address was let through.
- **The test of an abandoned `begin` failed** when a transaction was left open on the server: it reported `idle in transaction`.

### Equivalent techniques, under decision 21

Codex described each in its report. The limiter reads a clock under its lock, so that time advances in the order admissions are counted. The clean-ups' record of the overlap is two JSON lines on the test program's standard output. The statement half of the `55000` test runs `lastval()` through the pool and converts the error. `begin` is abandoned by a count of polls, and a second session reads the server's state. Successive fresh servers show that each application has its own count. The log-level tests stop the program with an interrupt signal sent by the system's `kill` command.

### What this task fixes for later tasks

- A route that takes GET is registered with `http::get`, which also refuses HEAD. A value in a path is read with `http::PathValue`.
- A handler returns the classified database failure and does nothing else with it. A driver's error from a statement converts with `?`.
- A status the application returns needs a row in the error table. Without one it is answered 500 and logged with the kind `status`.
- A public route joins the limited group where the router is built.
- An operational event is written to the operational target, so that it appears at every `LOG_LEVEL`. A diagnostic event must name the application's diagnostic target exactly, or it is never written.
- When SQLx is upgraded, `abandoned_begin` and M1-02's five clean-up tests must pass before the upgrade is accepted.

### Observations carried forward

None of these changes this task's scope or its acceptance. The identifiers are those of the last review. The owner deferred all four on 2026-12-24.

| Item | Observation | What happens with it |
|---|---|---|
| O1 | A path value of `%00` decodes, reaches the lookup, and would be answered 500 where 404 is meant. No route of the application is affected yet | M1-03, which already requires a public code's form to be checked before the lookup |
| O2 | A test run that selects targets does not rebuild the test program, so it can exercise an old build. `make check` is not affected | Any filtered run in a verification report builds the example first, as Codex's did |
| O3 | A limiter table that is full of live addresses refuses every new address until an entry ends, which is the approved rule for M1 | Before the first deployed environment. The security design now lists it as a third deployment consideration |
| O4 | A diagnostic event written without the application's exact target would never appear. M1 has no diagnostic event | When the first diagnostic event is added |
| A panic after the caller has gone | By reading, and not tested: if a caller disconnects before its handler panics, no line is written for that panic | Nothing planned |
| A panic in background work | Not covered here. M1-07 owns it, and its task carries a proposal | M1-07 |
| Verified locally only | Everything here ran on the founder's computer | When a cloud environment exists |
