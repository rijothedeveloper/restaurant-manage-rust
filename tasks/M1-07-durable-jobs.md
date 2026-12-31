# M1-07: Durable jobs

Status: Completed. The owner accepted it on 2026-12-31, and "Completion", at the end, holds the record. It was approved by the owner on 2026-12-30, as rewritten and independently rechecked that day, and authorized for implementation by Codex within this scope. It was Draft until then. **Rewritten on 2026-12-30,** after the pre-implementation review of that day and the owner's decisions on it, which are recorded below. "History", at the end, says what the earlier text was.

| | |
|---|---|
| Depends on | M1-02 (isolation, the resolver's functions), M1-18 (the error table, the request layer, the panic rule), M1-26 and M1-06 (the settings file read as data, a generated key), and M1-22 (the tooling as it is, `make doctor`, the tooling tests). All are completed and merged |
| Followed by | M1-08, which writes the first real job, and M1-09, which runs it. M1-14 uses it for texts |
| Owner's decisions | Decided on 2026-12-30 and recorded below. None is open |
| Checkpoint | None |
| Branch | `task/M1-07-durable-jobs` |
| Estimate | Accepted by the owner on 2026-12-30, as planning figures: founder 8 hours. Codex 10 to 14 hours of working time, which includes its feasibility checks and the final verification. Review about 4 hours. Codex's and the review's time are not founder hours and are not added |

## Objective

Give the application a way to finish work that a request started and could not complete. The work survives a restart, is taken by one worker at a time, is retried a bounded number of times, and never blocks the rest for long. Completing a confirmed order (M1-09) and sending a text (M1-14) are built on it.

A restaurant sees nothing new from this task: it builds the mechanism and no real kind of job.

**The rule every later task relies on:** a job may run again after an interruption. This task guarantees that one claim is held by one worker, and that a stale worker records nothing. It does not, and cannot, guarantee that a job's function runs once. The function reads the current state first, and the guarantee against a second order, a second message or a second financial operation is on those records themselves ([data design](../docs/database/domain-and-data-design.md), section 6). **Running a job again must never produce a second business effect.**

## References

- [data design](../docs/database/domain-and-data-design.md): section 2 (identifiers, time, naming, migrations), section 3 (the resolver's functions, the required isolation tests) and section 6 (the job table, claiming)
- [ADR-0003](../docs/adr/0003-background-jobs-in-postgresql-and-short-polling.md), which stands unchanged
- [security design](../docs/security/security-and-operations.md): section I, "Background jobs during a release"
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2 (the health path, the scheduled call, the log lines, the runner's values), section 5 ("Background jobs on the founder's computer"), section 9, section 11, and section 13, "M1-07 reviewed and rewritten on 2026-12-30"
- [interface design](../docs/api/interface-design.md): section 6, H6, and the error table
- [M1-18](M1-18-http-foundation-and-reliability.md): the rules for a panic, the failure line and what is never logged
- [M1-22](M1-22-development-tooling-modernization.md): "Completion", "What later tasks rely on"
- [M1-09](M1-09-completing-a-confirmation.md), for the 120-second limit this task's timing is reconciled with

## The owner's decisions

Decided on 2026-12-30: 1 to 12 on the pre-implementation review of that day, and 13 to 18 at the final approval, after the independent recheck.

| # | Decision |
|---|---|
| 1 | **The scheduled path's contract** is accepted in principle: the header, the answers 204, 401 and 503, a challenge of its own on the 401, and the health reason `runner_stalled`. Its exact text is under "Exact values", and decision 13 approves it |
| 2 | **The scheduler's local stand-in runs inside the existing development-only program,** and goes through the real router and the real check of the secret, under `make run`, `make dev-backend` and `make dev`. M1-22's process supervision is preserved. `tower` is approved as a development-only direct dependency if check F5 shows it is needed, at the version already locked and with the fewest features |
| 3 | **A panic in a job is a failed attempt.** The runner keeps running. One new operational log event, `job_failed`, records a failed run with approved, safe values only |
| 4 | **Claiming and retries.** Each claim has an identifier of its own, and the attempt is counted in the statement that takes the claim. Every success and failure checks the claim's identifier and that it has not expired. A reported failure releases the claim and schedules the next attempt. The delays are 30, 60, 90 and 120 seconds. An expired fifth claim ends as failed with no sixth run. A stale worker cannot overwrite a newer one's result. Jobs of an unknown kind cannot starve the others |
| 5 | **Bounded execution and one job at a time,** for M1. The loop and the scheduled call never run two passes at once on an instance. A stuck job cannot block the others without limit, a run that timed out cannot continue unnoticed, and the health path keeps its meaning. No approved timing value is changed without the owner, who then changed one: the claim, in decision 14 |
| 6 | **`TICK_SECRET` is the only new environment name.** The other values are typed configuration fields with the plan's defaults, which a test sets directly |
| 7 | **A missing secret:** the application starts, and every scheduled call is refused. `make doctor` warns and points to `make db-up`. A secret that is present and malformed stops the start |
| 8 | **The estimate:** 10 to 14 Codex hours and about 4 of review. The founder's 8 hours stand |
| 9 | **By hand, on the final candidate:** the three serving commands, and a few rows of supervision. No observation of a Terminal window by the owner, unless the implementation changes supervision or gives a reason |
| 10 | **A job's function reaches the database only through its own restaurant.** It is given no unrestricted database access. This is a required isolation guarantee |
| 11 | **Out of this task:** completing an order, sending a text, any payment operation, any external scheduler, and deployment. No Redis, no message broker, no separate worker, no scheduling framework |
| 12 | The baseline is 188 backend and 60 frontend tests, 248 in all, kept by name. The workflow is the one of `AGENTS.md`: one final runtime verification, tied to a tree |
| 13 | **The exact contract is approved,** as "Exact values" has it: the scheduled path and its answers, which are P-8's values for this task; the `job_failed` operational event; the form of `TICK_SECRET`; and the table, its function and their privileges |
| 14 | **A claim lasts 60 seconds,** in place of five minutes. Only the claim changes: the scheduler window and the stalled time stay at five minutes, and M1-09's 120-second limit on a confirmation is preserved. A 60-second claim improves the chance of recovery. It does not guarantee recovery before a confirmation expires |
| 15 | **One run may last 30 seconds, and a pass starts no new job after 30 seconds.** Both are provisional. The pass limit is separate from the run limit |
| 16 | **The find is limited to the registered kinds before it takes at most 100 jobs** |
| 17 | **Every job belongs to a restaurant and a location** |
| 18 | **Approved on 2026-12-30,** with its 46 acceptance criteria, 12 failure scenarios, 9 feasibility checks and 18 deliberate faults, and the estimate: founder 8 hours, Codex 10 to 14, review about 4. ADR-0003, the earlier decision records and the baseline of 248 tests are preserved. No dependency changes but the one decision 2 allows |

## Scope

### The job table

One migration adds `job`, with its policies, its privileges, one index and the function that finds due jobs. "Exact values" gives each.

- A job holds references only: its restaurant and location, its kind, its subject as a kind and an identifier, when it is due, its status, its attempts and their limit, the claim, and a short note. It never holds personal data.
- **The subject is not a foreign key,** as the data design has it. It is written by backend code in the cause's own transaction and is read only under the job's restaurant. A job whose subject is gone does nothing.
- **Nothing deletes a job.** The application's role has no permission to. Removal of finished jobs belongs to M1-24.

### Writing a job

- A module writes a job **inside its own open transaction** for a restaurant, so that the job and its cause are saved together or not at all.
- The restaurant and the location are taken from that transaction, never from an argument. A transaction opened with no location cannot write a job: the write is refused and nothing is written.
- The writer gives the kind, the subject and when it is due: at once, or after a stated time, by the database's clock.
- The limit on attempts is the configuration value, filled in when the job is written. A caller never passes a number of its own.
- A job may be written for a kind that no running build knows yet. It waits.

### Kinds and their functions

- A module registers a kind, with the function that runs it, when the application starts. The registry is a plain map built at the start and not changed afterwards. Registering one kind twice stops the start.
- A kind's name is lower-case letters, digits and underscores, begins with a letter, and is at most 40 characters.
- **What a function receives:** the job's identifier, its restaurant, its location and its subject, and a handle that opens a transaction **for that job's restaurant and location, and for nothing else.** The connection pool, and any way to open a transaction for a restaurant the caller names, are not reachable from a function.
- **The handle opens one transaction after another.** A function holds none open while it calls anything outside the database, as the data design requires of an outside effect.
- **A function may carry values of its own,** such as settings or a sender, given when it is registered. It never carries the database or its pool. The types constrain what a function is given, and the review of each task that registers a kind confirms what it carries.
- **What a function returns:** success, or a failure that carries a fixed code. The code is a constant in the code, in the form of a kind's name. A database failure is carried as the existing classification, which holds PostgreSQL's code and no text. Nothing a function returns can hold a sender's or a customer's text.
- This task registers no real kind. The shipped program's registry is empty. The tests and the probe program register kinds of their own.

### Claiming, running and recording

Three separate short transactions, each under the job's own restaurant, as the data design has it. Every stored time is the database's clock.

1. **Find.** The function returns up to 100 due jobs of the kinds this build knows, oldest due first: pending, due, and either unclaimed or with an expired claim. It changes nothing. With no kind registered, a pass asks the database nothing.
2. **Claim.** One update, which succeeds only if the job is still pending, due, unclaimed or with an expired claim, and below its limit. It writes a **new identifier for this claim,** the claim's expiry, and **raises the attempts by one.** If it changes nothing, another worker has the job, or the job is at its limit: see the next step.
3. **At the limit.** A job that is pending, at its limit, and unclaimed or with an expired claim is marked failed, with the note `abandoned`, in the same transaction, and is not run. So an expired fifth claim ends as failed and a sixth run never happens.
4. **Run.** The function runs in a task of its own, with the location slot M1-18's panic rule uses, for at most the run limit.
5. **Record success.** The job is marked done, the claim cleared and the note cleared, **only where this claim's identifier is still on the row and the claim has not expired.**
6. **Record failure,** for a returned failure, a panic or a timeout, under the same condition. The claim is cleared and the note written. Below the limit the job stays pending and is due again after the retry time multiplied by the attempts made: 30, 60, 90 and 120 seconds. At the limit it is marked failed.
7. **A record that changes nothing is dropped.** The worker's claim was lost or had expired. It writes nothing more for that job. **A worker whose claim has expired cannot record an outcome against a newer claim,** whether a success or a failure.

- **A run that passes the run limit is cancelled, and is never left detached.** The runner then waits for that run's task to end before it does anything else, and records the failure `timeout`. A run that cannot be cancelled therefore stops the pass, and the health path reports it: it cannot continue unnoticed. A run cannot be cancelled only when its function never yields, which is a defect in that function. **No job then runs on that instance until the process is restarted.** Other instances are unaffected, and the job is taken again when its claim expires, and ends as failed at its limit. This is a documented limitation of this task, which the owner accepted with it.
- **A panic** in a function is contained in that run's task. The runner goes on to the next job.
- **A job of a kind this build does not know** is never returned by the find, so it is never claimed, counted or failed, and takes no place in a pass.

### Passes, the loop and the scheduled call

- **A pass** is one find, then the jobs it returned, one at a time, in order. It starts no further job once it has lasted the pass limit. What is left is found by the next pass. **The pass limit only stops further jobs from starting. It is separate from the run limit,** which bounds each run, so a pass can end up to one run limit after its own limit.
- **One pass at a time on an instance.** The instance has one pass lock. The loop and the scheduled call each try to take it and never wait for it. Whoever finds it held runs nothing. So one job runs at a time on an instance, and two instances are kept apart by the claim.
- **The loop** wakes every wake interval. If the pass lock is free it records that it woke. If a scheduled call was accepted within the scheduler window, it runs a pass, and records again before each job. With no recent call it touches no database and writes no log line.
- **The scheduled call,** once its secret is accepted, records the call and runs a pass, unless one is already running. It answers when that pass has ended. This is ADR-0003's recovery: work resumes on a call even if the loop has stopped.
- **A database failure in the runner's own statements,** the find, a claim or a record, ends that pass. Nothing more is recorded for the job, and a claim already taken expires by the ordinary rule. In a scheduled call it is that request's failure, answered 503 or 500 with the existing failure line. In the loop it writes no line, and the next wake tries again: the once-a-minute call is what reports it.
- **The scheduler window and the stalled time use the process's own steady clock,** not the wall clock.
- **The loop is started by the start-up function.** It ends with the process. A job that was running then is taken again when its claim expires.

### Health

- `/health` also fails, with the reason `runner_stalled`, when the loop has recorded no wake for the stalled time. The loop records a wake only when the pass lock is free or during its own pass, so a pass that is stuck, whoever runs it, also stops the record.
- The order of reasons is the database, then the migrations, then the runner. The runner's check reads memory, and is outside the health deadline.
- The record begins when the runner is built. A runner whose loop was never started is therefore healthy until the stalled time has passed.
- The loop wakes whether or not it holds a recent call, so an instance with no call stays healthy.

### The scheduled path, H6

`POST /internal/tick`, with the header `X-LS-Tick-Secret`. "Exact values" has every answer.

- It accepts the secret only in the `local` environment, which is the only one M1 supports. The decision names `local` explicitly and has no fallback that accepts, so that an environment added later refuses every call until the check of Google's signed token is built.
- **The call is recorded only after the secret is accepted.** A refused call opens no window and runs nothing.
- The secret is compared in constant time, by a means the approved crates already give (check F4). It is never logged: not the configured value and not a presented one, right or wrong.
- The path is outside the request limiter and the cross-origin routes. It reads no body.

### The secret and the settings file

- `TICK_SECRET` is 64 lower-case hexadecimal characters. **Absent:** the application starts and the path refuses every call. **Present and anything else,** an empty value included: the start stops, naming the setting and not its value.
- `make db-up` writes one into a new settings file, after the link key, and adds one line to an existing file that has none, **as a new last line, with no existing byte changed.** It never replaces one that is present. When both the link key and the secret are missing, the link key's line comes first.
- The same protections as the link key: the file must be readable by its owner alone before a line is added, with the refusal naming `TICK_SECRET` only when the link key is present and the secret alone is being added, and `PRIVATE_LINK_KEY`, as today, when both are missing; the guard against another checkout runs before the line is written; a present value that is not 64 lower-case hexadecimal characters is refused as `Invalid TICK_SECRET` before Docker is called; a second run changes nothing.
- The name joins the accepted names in the script, in the tooling test's list, in `.env.example` and, at closure, in the README. The accepted names become twenty-four.
- **Only the backend that a serving command starts receives it.** Every other action removes it once the settings are read: `db-up`, `db-down`, `migrate`, `prepare`, `seed`, `check`, the doctor, and the four actions on a test database. Within `run` and `dev` it is also removed wherever the link key is removed, before npm and Vite. The tooling tests' stand-ins assert that.

### The local stand-in for the scheduler

- It is in `backend/examples/development.rs`, which `make run`, `make dev-backend` and `make dev` already start. `dev/local.sh` starts no further process, and no line of its supervision changes.
- When the program's environment holds `TICK_SECRET`, it sends `POST /internal/tick` with the header **through the application's own router,** in the process: once when it starts serving, and then every 60 seconds. The call passes the same request layer and the same check as a call from outside, and is logged as a request.
- With no `TICK_SECRET` it sends nothing, and the program's output is what it is today.
- The shipped program has no stand-in. With no caller its loop wakes, runs nothing and stays healthy, as a version deployed without traffic would.

### `make doctor`

The Settings row gains one case: a settings file that is accepted and holds no `TICK_SECRET` is a warning, "no TICK_SECRET", with the next step `make db-up`. No row is added, no value is printed, and the doctor still changes nothing.

### The claim and the 120-second limit

This is the reconciliation the owner asked for, and the reason for decision 14: a claim lasts 60 seconds. **It improves the chance of recovery, and does not guarantee recovery before a confirmation expires.** The 120-second limit is M1-09's and is unchanged.

- A confirmation writes its job (M1-08), due at once (M1-09), and the request then attempts acceptance itself. The runner finds that job within about a second and takes a claim on it.
- If the instance stops at that moment, the claim is still on the row. The restarted instance cannot take the job until the claim expires.
- **With the five-minute claim of the first plan** that is after the 120-second limit, so the confirmation ends as `expired`. That is safe: no order is made, and none is made twice. But the recovery M1-09 is written for then works only when the job had not yet been claimed.
- **With the 60-second claim** the job is taken again about a minute after the stop, inside the limit, once the new instance holds a scheduled call.
- **What makes the shorter claim safe:** a live worker never holds a job longer than the run limit, 30 seconds, because the runner cancels it. The claim has only to outlast one run, with room for the record. A provider call, in M2, gets a time limit below the run limit.
- **The cost of the shorter claim:** a job runs again sooner after a stop, which the function must already tolerate, and an outage of the database of about a minute uses up an attempt.
- **It does not always recover inside the limit.** Two stops in a row, or a restart or a first scheduled call that comes later than about a minute after the claim, still end as `expired`. That is safe: expiry is judged inside acceptance, by the database's clock, so the result is `expired` and never a late or a second order.

## Exact values

### The scheduled path

| | |
|---|---|
| Request | `POST /internal/tick`. Header `X-LS-Tick-Secret`, whose value is the secret's 64 characters. No body is read |
| 204, no body | The secret was accepted. The call is recorded. A pass ran to its end, or one was already running. A job that failed, panicked or timed out does not change this answer |
| 401, `unauthorized`, with `WWW-Authenticate: LS-Tick realm="internal"` | No secret is configured; or the header is missing, empty, sent more than once, of another length, or wrong. One answer for all. Nothing is recorded and nothing runs |
| 503, `unavailable` | The database was temporarily unavailable during the pass's own statements: the find, a claim or a record. The existing failure line is written. The call stays recorded |
| 500, `internal` | Another unexpected failure of that request, with its existing failure line |
| Any other method | 404, as for every path |
| Headers | `X-Request-Id`, as on every response. No cross-origin header. A preliminary request is answered 404 |
| The request's log line | `route` is `/internal/tick`. No header's value is in any line |

### The `job_failed` event

The sixth operational event, written at every `LOG_LEVEL`, once for every run that ended in a failure, a panic or a timeout, and once when a job is marked failed at its limit without a run.

| Field | Value |
|---|---|
| `time`, `level`, `event` | As every line. `event` is `job_failed`. `level` is `warn` for the kind `unavailable`, and `error` for every other |
| `job_id` | The job's identifier |
| `job_kind` | The job's kind |
| `attempt` | The attempts on the row after this claim. For `abandoned`, the attempts on the row |
| `kind` | `error`, `database`, `unavailable`, `panic`, `timeout` or `abandoned` |
| `detail` | For `error`, the function's fixed code. For `database` and `unavailable`, what the request's failure line already gives: PostgreSQL's code, `pool_timeout`, `io` or `none`. For `panic`, the source file and line when the path is inside the package, otherwise `none`. For `timeout` and `abandoned`, `none` |
| `final` | `true` when the job is now failed, otherwise `false` |

**Never in this line, or in the job's note:** a panic's message, an error's message, statement text, the subject, a restaurant's or a customer's data, the secret, or an absolute path. M1-18's list applies in full. Standard error stays empty of a panic.

### The note on a job

`error`, `database` or `unavailable`, followed by a colon and the detail; or `panic`, `timeout` or `abandoned` alone. A code that is not in a kind's form is written as `none`. The table refuses any other text.

### Configuration

`TICK_SECRET` is the one environment name. The rest are fields of the configuration, with these defaults, not read from the environment.

| Field | Default | Meaning |
|---|---|---|
| The wake interval | 1 second | How often the loop wakes |
| The scheduler window | 5 minutes | How recent an accepted scheduled call must be for the loop to run work |
| The claim | 60 seconds. Approved on 2026-12-30, in place of five minutes | How long a claim lasts |
| The most attempts | 5 | Filled into each job when it is written |
| The retry time | 30 seconds | Multiplied by the attempts made |
| The stalled time | 5 minutes | How long without a recorded wake before `/health` fails |
| The run limit | 30 seconds. Provisional, approved on 2026-12-30 | The longest one run may last |
| The pass limit | 30 seconds. Provisional, approved on 2026-12-30 | After it, a pass starts no further job. It does not shorten a run |

- Each is a duration or a count, and a test sets it directly, in milliseconds where it needs to.
- **The run limit must be shorter than the claim.** A runner is not built otherwise, and the start stops.

### The database

One migration file, `job`, with a down section. It only adds.

**The table `job`.**

| Column | Type and rule |
|---|---|
| `id` | `uuid`, the primary key, default `uuidv7()` |
| `restaurant_id`, `location_id` | `uuid`, not null, with the composite reference to `location` that `ordering_session` has |
| `kind` | `text`, not null, in a kind's form. No list of kinds: a newer build's kind must be storable |
| `subject_kind` | `text`, not null, in a kind's form |
| `subject_id` | `uuid`, not null. No foreign key |
| `due_at` | `timestamptz`, not null |
| `status` | `text`, not null, default `pending`, one of `pending`, `done`, `failed` |
| `attempts` | `integer`, not null, default 0, from 0 to `max_attempts` |
| `max_attempts` | `integer`, not null, from 1 to 100 |
| `claim_id` | `uuid`, null when unclaimed |
| `claim_expires_at` | `timestamptz`, null exactly when `claim_id` is null |
| `error_note` | `text`, null or in the note's form above |
| `created_at`, `updated_at` | `timestamptz`, not null, default `statement_timestamp()`. Every update sets `updated_at` |

- A job that is done or failed holds no claim.
- **One index,** on `(due_at, id)` where the status is `pending`.
- **Row-level security** is enabled, with the standard restaurant policy for the application's role, and a second policy `lookup`, for reading only, for the resolver's role.
- **The application's role:** `SELECT`, `INSERT`, and `UPDATE` of `due_at`, `status`, `attempts`, `claim_id`, `claim_expires_at`, `error_note` and `updated_at`. No `DELETE`, and nothing else.
- **The resolver's role:** `SELECT` of `id`, `restaurant_id`, `kind`, `due_at`, `status` and `claim_expires_at`, and nothing else.

**The function `public.due_jobs(kinds text[])`.**

- It returns a table of `job_id uuid`, `restaurant_id uuid` and `kind text`: the jobs whose status is `pending`, whose `due_at` is not after `now()`, whose `claim_expires_at` is null or not after `now()`, and whose kind is one of `kinds`. Ordered by `due_at`, then `id`. At most 100.
- `LANGUAGE sql`, `STABLE`, `SECURITY DEFINER`, with `search_path` set to `pg_catalog, public`, owned by the resolver's role, executable by the application's role alone: created, granted and handed over exactly as the two functions of `202612210002_location_lookups.sql` are.
- It writes nothing, and returns no subject.

**With the migration:** `db/schema.sql` is regenerated by `make migrate`, and the query metadata by `make prepare`, and both are committed with it.

## Files this task may change

| File | For |
|---|---|
| One new file in `db/migrations/`, and `db/schema.sql` | The table and the function |
| `backend/.sqlx/` | The regenerated query metadata |
| `backend/src/jobs.rs`, and files under `backend/src/jobs/` if wanted, both new | The module |
| `backend/src/lib.rs`, `backend/src/config.rs`, `backend/src/http.rs`, `backend/src/db.rs` | The start, the secret and the fields, the route and the health reason, the find |
| `backend/src/main.rs` | The start-up function takes the caller's kinds, so the shipped program, the development program and the probe each pass theirs. The first two pass none |
| `backend/examples/development.rs` | The stand-in |
| `backend/examples/probe/` | Kinds for the tests of a real process |
| `backend/Cargo.toml`, `backend/Cargo.lock` | Only for `tower` as a development dependency, if F5 shows the need. No locked version changes |
| `backend/tests/`: new test files; `support/`; `isolation/catalogue.rs`; `development.rs`; `foundation.rs`, for its helper that starts a real process and for no assertion; `tooling.rs` and `tooling/` | The new tests, and the named changes below |
| `dev/local.sh`, `.env.example` | The secret, and the doctor's one case |

Nothing else. In particular: no file under `frontend/`, `backend/src/ordering*`, `backend/src/pricing.rs` or `backend/src/menu/`, no other migration, the `Makefile`, `dev/compose.yaml`, and no workflow. `README.md` and the documents under `docs/` are Claude Code's, at closure.

## Inherited tests

All 248 are kept by name. No assertion changes but these, each of which only admits what this task adds.

| Where | What changes |
|---|---|
| `backend/tests/isolation/catalogue.rs` | `job` joins the tables that must exist and the tables the application may read and insert into, with its seven updatable columns. The resolver's policy is expected on `job` as well, with its six columns. The functions become five, with `due_jobs(text[])` and its result |
| `backend/tests/tooling.rs` | `TICK_SECRET` joins the list of accepted names |
| `backend/tests/tooling/` | An assertion on the settings file's exact content after `make db-up` admits the secret's line after the link key's. The doctor tests' settings file gains a `TICK_SECRET` line. A stand-in that asserts the link key's absence asserts the secret's as well, and the settings files of those tests gain a `TICK_SECRET` line, so that the assertion means something |
| `backend/tests/support/` | The function that builds the application for a test gives it a runner and its kinds |
| `backend/examples/probe/` | It registers the test kinds. Its existing routes are unchanged |

`backend/tests/development.rs` keeps its assertion that the development program's output is exactly its requests and `stopped`: it starts the program with no secret.

## Out of scope

- Any real kind of job. Completing a confirmation is M1-09, and texts are M1-14.
- Checking Google's signed token, and refusal in an environment other than `local`. Both are built with the first deployed environment (M1-21).
- Recurring work, such as the quiet-screen check and reconciliation (M2, M3).
- Removing finished jobs (M1-24). A stop of the shipped program on a termination signal (M1-21).
- A second worker process, a queue service, a scheduling library, Redis, a message broker.
- Running several jobs at once on an instance, and a job that belongs to no location.

## Acceptance criteria

**Kept**

1. Every existing command and request does what it does today. The 248 inherited tests are present by name and pass, with only the changes "Inherited tests" names.
2. The migration applies to an empty database after the earlier ones, its down section removes what it added, and `make check` finds the schema snapshot and the query metadata current.
3. No dependency is added, but for `tower` as a development dependency when F5 shows the need, with no locked version changed.

**Writing and finding**

4. A job written in a transaction that commits exists, pending, with no attempt, with the transaction's restaurant and location and the configured limit. One written in a transaction that rolls back does not exist.
5. A write in a transaction that has no location is refused, and nothing is written.
6. The find returns a due job of a registered kind, and not: a job due later, a done or failed job, a job under an unexpired claim, or a job of a kind that is not registered.
7. With 101 due jobs of a registered kind, one pass handles 100, oldest due first, and the next pass the last.

**Claiming**

8. Two runners have each found one due job before either claims it. Both then claim: exactly one succeeds, the function runs exactly once, and the job is done with one attempt.
9. A claim that has expired is found again by two runners before either claims it. Exactly one takes it, and the attempts are then two.
10. A runner whose function finishes after its claim was taken by another does not mark the job done: the row keeps the later claim, and the later runner's result is what is recorded.
11. The same for a failure: a failure reported after the claim was lost writes nothing.
12. A claim attempted under another restaurant changes nothing, and the same statement under the job's own restaurant takes the claim.

**Retries and the limit**

13. A job whose function always fails runs exactly five times. After each of the first four, it is pending, unclaimed, with the note, and due 30, 60, 90 and 120 seconds after that failure by the database's clock. After the fifth it is failed and is never found again.
14. A job at four attempts whose fifth claim expires with no result is marked failed with the note `abandoned` by a later pass, and its function does not run a sixth time.
15. A job that succeeds after a failure is done, with its note cleared.

**Kinds**

16. With 100 due jobs of an unknown kind, all due before it, a job of a known kind is run by the first pass, and the 100 are unchanged.
17. Registering one kind twice stops the start.

**A function's reach**

18. A function reads, through the handle it is given, rows of its own restaurant, and none of another restaurant's that exist in the same tables.
19. Nothing a function is given can open a transaction for another restaurant. This is shown by the types, and the review confirms it by reading.

**Limits**

20. A function that waits for ever is cancelled at the run limit. The job is recorded as a failed attempt with the note `timeout`, and the next due job runs in the same pass or the next.
21. A pass that has lasted the pass limit starts no further job, and a later pass runs what was left.
22. While one pass runs, a scheduled call answers 204 and starts no second pass: no second job runs at the same time on that instance.
23. A runner whose run limit is not shorter than its claim is not built.

**The loop and the scheduled call**

24. With a recent scheduled call, a job that becomes due afterwards is run by the loop, with no further call.
25. With no scheduled call in the scheduler window, the loop runs nothing, asks the database nothing and writes no line, and `/health` answers 200. After a call, due work runs again.
26. A scheduled call with the right secret answers 204 and runs due work, also when the loop was never started.

**The scheduled path's refusals**

27. With no secret configured, a call with any header is answered 401.
28. With a secret configured, a call with no header, an empty one, two headers, a value of another length, a prefix of the right value, and a wrong value of the right length is each answered 401, with the challenge, and the error table's body.
29. After any refused call, due work still does not run on an instance with no accepted call.
30. `GET`, `PUT` and `OPTIONS` on the path are answered 404.
31. A present `TICK_SECRET` that is empty, too short, upper-case or not hexadecimal stops the start, and the message names the setting and holds no part of the value.

**Failures and the log**

32. A function that panics is one failed attempt, with the note `panic`. On a real process: standard output holds exactly one `job_failed` line for it, with the location inside the package; neither stream holds the panic's message; standard error is empty; and a second job is run by the same process afterwards.
33. A function that returns a code in a kind's form has that code in its line and in the job's note. One that returns a code that is not in a kind's form, and holds a marker, leaves the marker in no log line and not in the row: the note is `error:none` and the detail is `none`.
34. On a real process, after accepted and refused scheduled calls, neither stream holds the configured secret or a presented value.
35. `/health` answers 503 when no wake was recorded for the stalled time. With a runner whose loop was never started, there is one `health_failed` line whose reason is `runner_stalled`. With a function that never yields, the status alone is asserted, and the test releases the function at its end. With the database unreachable as well, the reason is the database's.

**The settings file and the commands**

36. `make db-up` on a new file writes the link key and then the secret, each 64 lower-case hexadecimal characters, in a file of mode 600. On a file with the link key and no secret it adds the secret as a new last line and changes no earlier byte, with and without a final line break. A second run changes nothing.
37. A present secret that is not valid, and a file that others can read and that needs the secret, are each refused before Docker is called, with the messages above, and nothing is written.
38. The query tool, the seed, dbmate, `psql`, Docker and npm never receive `TICK_SECRET`. The backend that `run`, `dev` and `dev-backend` start does.
39. `make doctor` warns "no TICK_SECRET" with `Next: make db-up` for an accepted file without one, passes the row with one, prints no value, and still changes nothing.

**The stand-in**

40. The development program started with a secret logs a request to `/internal/tick` answered 204 when it starts serving. Started with none it logs no such request.
41. Shown once by hand: under `make run`, `make dev-backend` and `make dev`, the call is made at the start and again a minute later.

**Supervision**

42. `make dev` still stops both servers, as M1-22 measured: shown once by hand on the final candidate, for an interrupt through a pseudo-terminal, a termination signal to `make` alone, the backend ended and the frontend ended.

**The contract's other rows**

43. With the database unreachable and a kind registered, an accepted scheduled call answers 503 with one `request_failed` line, and the loop writes no line. When the database is reachable again, the loop runs due work with no further call.
44. A function that returns a database failure is one failed attempt, whose note and line carry `database` or `unavailable` with the classification's detail, at `error` and at `warn`.
45. `final` is true only on the line that leaves the job failed, and `attempt` is the row's count. A job abandoned at its limit writes one `abandoned` line, and a later pass writes none.
46. The table refuses: a note outside the note's form; a kind or a subject kind outside a kind's form; a claim identifier with no expiry, and the reverse; a done or failed job that holds a claim; attempts above the limit; and another restaurant's location.

## Failure and concurrency scenarios

1. **The application stops while a job runs.** After a restart and the claim's expiry the job runs again, and its attempts show both. The job's own function makes the second run harmless.
2. **Two instances wake together.** No job is held by two claims.
3. **A worker outlives its claim.** It records nothing, for a success or for a failure.
4. **A job that can never succeed.** It ends as failed after five runs and takes no further part.
5. **A job that never returns.** It is cancelled, and the others run. If it cannot be cancelled, `/health` fails.
6. **A panic in a function.** One failed attempt, one line, the runner goes on.
7. **A build that does not know a kind.** That job waits, untouched, and delays nothing.
8. **A refused scheduled call.** No window opens, nothing runs, no secret is logged.
9. **A function that tries to reach another restaurant.** It has no means to.
10. **A settings file that others can read, or an invalid secret.** Refused before anything is changed.
11. **The secret reaching a program that has no use for it.** It does not.
12. **The development program's stand-in changes how it stops.** It does not: the inherited tests of its stop pass, and the by-hand rows show it.

## Feasibility checks

Codex runs these first, outside the repository or in disposable test databases, and reports each. A result under "Stops the work" stops the affected work, and Codex reports it and waits.

| # | Experiment | Expected | Stops the work |
|---|---|---|---|
| F1 | Two connections as the application's role, the same restaurant set. One runs the claim update and holds its transaction. The other runs the same update. The first commits | The second waits, then changes no row | It changes a row, or fails |
| F2 | As the application's role, with restaurant A set and with none: call `due_jobs`, then read `job` directly | The function returns both restaurants' due jobs. The direct read shows A's rows, or none | The function sees only the caller's, or the direct read sees another restaurant's |
| F3 | In the probe program, a function that panics with a marker, run in a task that carries the location slot. Read both streams of the real process | One line with the location inside the package. No marker. Standard error empty. The next job runs | The location cannot be carried without a store for the thread or the process, which M1-18 forbids |
| F4 | Compare two 32-byte values in constant time with what the approved crates give, with `Cargo.toml` unchanged | It compiles, and the crate documents the comparison as constant-time | It needs a new direct crate |
| F5 | The development program sends a request through its own router, in the process | It works with the present dependencies, or with `tower` at the locked version as a development dependency | It needs anything else |
| F6 | Interrupt the real development program while a function is waiting | It stops within the bound the inherited tests already hold, and `stopped` is its last line | It does not |
| F7 | Set the scheduler window, the stalled time and the run limit to tens of milliseconds | The tests of each pass without a paused clock | They need a Tokio feature that is not enabled |
| F8 | `make db-up` in the tooling tests' sandbox, on a new file, a file with the link key only, and a file with neither | One secret line each time, every earlier byte kept, and a second run changes nothing | An earlier byte changes |
| F9 | Cancel a run at the run limit while it holds an open transaction through its handle | The transaction is rolled back, and the runner's wait for the run ends | The wait does not end for a function that awaits |

## Required tests

- **Concurrency,** on a runtime with several worker threads and real connections: criteria 8, 9 and 10. **Each is repeated 25 times inside the test, in the gate,** and the report says so. The overlap is forced, not hoped for. For criteria 8 and 9 both runners have found the job before either claims it. For criteria 10 and 11 the test kind's function waits on a signal from the test. An expired claim is made by moving the stored time.
- **A runner is a value.** A test builds one, or two, on its own test database, and runs one pass directly, or its find and its claim as separate steps. Nothing in the runner is a process-wide static.
- **Isolation:** criteria 12, 18 and the catalogue's changes, as the application's real role, with two restaurants.
- **Integration:** the rest of criteria 4 to 31, 33, 35 and 43 to 46, in the test's own process. A test that waits for a function that never yields bounds its own wait.
- **On a real process,** through the probe program and the development program: criteria 32, 34 and 40.
- **The tooling:** criteria 36 to 39, in the tooling tests' sandbox, with its stand-ins.
- No test waits a minute. The stand-in's interval is shown by hand.

## Verification

- **The gate:** `make db-up`, `make migrate`, `make prepare`, `make check`, once, by Codex's `verify-task`, on an exact export of the reviewed candidate, with the temporary folder at the macOS default.
- **By hand, recorded, once, in that verification:** criteria 41 and 42; `make doctor` before and after `make db-up` on a settings file with no secret; and each deliberate fault below.
- **What each depends on,** for the rule on reuse in `AGENTS.md`: the three serving commands and the supervision rows depend on `dev/local.sh`, the `Makefile`, `backend/examples/development.rs`, `backend/src/` and `frontend/vite.config.js`. The doctor and the settings-file demonstrations depend on `dev/local.sh` and the `Makefile`. Each fault depends on the file it changes and on the test it names.
- The review and the acceptance review run nothing. Closure runs no gate: this task completes no plan checkpoint.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition, each fault below is shown once, in a disposable copy with that one change, to fail a named test, beside a passing control. None is committed. Fault 18 is the one exception: it is shown by reading, because the types and not a test are what refuse it.

| # | Fault | Must fail |
|---|---|---|
| 1 | The claim no longer requires the job to be unclaimed or expired | Criterion 8 |
| 2 | The attempt is counted when a failure is recorded, not at the claim | Criterion 14 |
| 3 | Success is recorded without checking the claim's identifier | Criterion 10 |
| 4 | Failure is recorded without checking the claim's identifier | Criterion 11 |
| 5 | A failure leaves the claim in place | Criterion 13 |
| 6 | The retry time is not multiplied by the attempts | Criterion 13 |
| 7 | The find ignores the registered kinds | Criterion 16 |
| 8 | The scheduled call is recorded before the secret is checked | Criterion 29 |
| 9 | An empty configured secret is accepted, with an empty header | Criterion 28 or 31 |
| 10 | The loop runs a pass without a recent call | Criterion 25 |
| 11 | The run limit is removed | Criterion 20, whose test bounds its own wait, so that it fails and does not hang |
| 12 | The scheduled call runs a pass without taking the pass lock | Criterion 22 |
| 13 | The task that contains a function's panic is removed | Criterion 32 |
| 14 | The code is written without the check of its form | Criterion 33 |
| 15 | The health path ignores the runner | Criterion 35 |
| 16 | The secret is left in place for npm | Criterion 38 |
| 17 | The secret replaces a line that is present | Criterion 36 |
| 18 | The function's handle is opened with a restaurant from the caller | By reading, against criterion 19 |

## What later tasks rely on

- **A function may run again.** It reads the current state first and does nothing if the work is done. The guarantee against a second effect is on the record of that effect.
- **A function's failure carries a fixed code,** and never text that came from a request, a customer or a provider.
- **A function reaches its own restaurant only,** through the handle it is given.
- **A job is written in its cause's transaction,** with the location that transaction was opened for.
- **A job written before its kind exists waits.** That is M1-08's state until M1-09.
- **A run lasts at most the run limit,** so a provider call inside one gets a shorter limit.
- **A test builds a fresh runner and runs one pass.** M1-09 and M1-14 are written against that.
- **A task that adds a setting** adds its name in the script, the tooling test, `.env.example` and the README, in the same change.

## How this task moves

It is Approved. It follows the thirteen steps of `AGENTS.md`, "Development workflow": Codex runs the feasibility checks and implements on the branch above; Claude Code reviews statically with its independent reviewer; Codex runs the one final runtime verification; and Claude Code's acceptance review validates the evidence. One message from the owner accepts the task and authorizes its closure, and the owner merges the pull request by hand.

## History

The earlier text of this file is in Git, at `6a7f37fa602f6b86f8f00c3f4c5a181ad95aae9d` and before. The plan's section 13 holds the decisions as they were made.

- **2026-12-21 and 22.** The task was written with the plan: the table, the runner, the scheduled path with a local secret, and seven settings. P-8 was pending for it.
- **2026-12-23.** It gained the ownership of a panic outside a request, as a proposal.
- **2026-12-27 to 30.** Notes were added for the new development commands, for the replacement of the development script, and then for the owner's decision to keep the script.
- **2026-12-30.** The pre-implementation review, with the `architecture-reviewer`, returned "changes required before approval": where the stand-in runs, P-8 and the panic rule were open, the claiming rules had gaps, and the table had no exact values. The owner decided its nine points, and this text replaced the earlier one.
- **2026-12-30, later.** An independent recheck found the rewritten text ready with minor clarifications, which were applied. The owner then approved it, with decisions 13 to 18: among them a claim of 60 seconds in place of five minutes.
- **Changed from the earlier text:** one environment name where there were seven; the stand-in in the development program, where the text named `make run` and a deferred `make dev`; a claim with an identifier of its own and the attempt counted at the claim; a run limit, a pass limit and one pass at a time; the find limited to known kinds; a function's handle for its own restaurant; and the `job_failed` event.

## Completion

**Completed, and accepted by the owner, on 2026-12-31,** on the acceptance review's verdict, "ready with minor issues". This section records the outcome. When the task was closed, the text above this section was changed in two places only: the status line and the branch's row.

- **Specification commit:** `d17cb879ce411313734feaa299af274e1a585f2e`, "docs: approve M1-07 durable jobs". It was local on `main` and is published with this task's branch.
- **Implementation commit:** `285df1d9494e1dac4ec1f7e0c3bbcb868a2ab8da`, "feat(jobs): add durable jobs with claims, retries and a scheduled tick (M1-07)", on the branch above. Thirty-one paths: nineteen changed and twelve new. Its tree is `c527e2450390a262dbefe8bdeaddc7e80781e979`, which is the tree that was reviewed, verified and accepted, and its parent is the specification commit.
- **What was built.**
  - **The table and the find.** Migration `202612300002_job.sql` adds `job`, with its checks, one index, its two policies and its privileges, and the function `public.due_jobs(text[])`, owned by the resolver's role. The application's role cannot delete a job.
  - **The module `jobs`.** `backend/src/jobs.rs` holds the registry of kinds, the runner, its loop and a pass. `backend/src/jobs/store.rs` holds the write of a job and the statements that claim and record.
  - **Claiming.** The claiming statement writes a new identifier, the expiry and the raised attempts together. Success and failure lock the row and then require that identifier and an unexpired claim, by the database's actual clock. A job at its limit with an expired claim is marked failed with `abandoned` in the claim's own transaction.
  - **Bounds.** One pass lock for an instance, tried and never waited for. A run in a task of its own, cancelled and awaited at the run limit. No further job after the pass limit, checked before a claim commits: a claim that has committed is always run.
  - **A function's reach.** A function is given a handle with private fields and one method that opens a transaction for its own restaurant and location.
  - **The scheduled path,** `POST /internal/tick`, and the health reason `runner_stalled`, in `backend/src/http.rs`. The secret is compared in constant time through a type of the approved `hmac` and `sha2` crates.
  - **The `job_failed` event,** the sixth operational event. A database failure's detail is now limited, where it is made, to PostgreSQL's code, `pool_timeout`, `io` or `none`.
  - **`TICK_SECRET`,** in the configuration, the example settings, the script and the tooling tests. The script refuses an invalid value for every action, which is stricter than this task asked, and exports the secret only for the backend a serving command starts.
  - **The stand-in,** in `backend/examples/development.rs`, through the application's own router. `tower` 0.5.3 is a development-only dependency, with one feature, because check F5 showed the call needs it. No locked version changed.
  - **The start-up function takes the caller's kinds.** The shipped program and the development program pass none, and the probe passes two for its tests.
  - No real kind of job, nothing under `frontend/`, `backend/src/ordering*` or `backend/src/pricing.rs`, no other migration, no change to the `Makefile` or the Compose file, and no workflow.
- **The nine feasibility checks** passed, as the final verification ran them again.
- **Independent review, by Claude Code with the `architecture-reviewer`.**
  - **The full review failed,** on three Low findings and nothing higher: a claim whose commit crossed the pass limit was left unrun, using an attempt with no record; a new tooling test wrote a file outside its sandbox and could lose a race; and the four actions on a test database were not exercised with a secret present. Codex corrected all three, each with a regression test.
  - **The recheck passed with minor issues,** with independent reinspection, because the first correction changed the path from a claim to a run. No required finding, and four optional ones, O1 to O4, below.
  - Codex's gate while implementing predated four of the tests and the corrections. The final verification ran on the reviewed tree and supersedes it.
- **Runtime verification by Codex, once,** on 2026-12-31 from 08:08 to 08:16 UTC, on an exact export of the candidate tree, with an empty home folder, a build from nothing, offline, and a database project of its own.
  - **All 46 acceptance criteria, the 12 failure scenarios, the 9 feasibility checks and the 18 deliberate faults were supported. Every one was run, and none was reused.**
  - **The gate,** `make db-up`, `make migrate`, `make prepare` and `make check`, passed once, with 218 backend tests (72 in the library, 11 development, 72 foundation, 13 isolation, 16 menu and 34 tooling) and 60 frontend tests, none failed, ignored, skipped or filtered.
  - **All 248 inherited tests are present by name.** Thirty are new: twenty-three in the library, three development and four tooling.
  - **The migration** was applied, reversed and applied again on a copy, and all 214 exported files were byte for byte the same after each generator, the schema snapshot and the query metadata among them.
  - **By hand,** in pseudo-terminals: under `make run`, `make dev-backend` and `make dev` the scheduled call was answered 204 at the start and again about 60 seconds later; and `make dev` stopped both servers within two seconds for an interrupt, a termination signal to `make` alone, the backend ended and the frontend ended.
  - **`make doctor`** warned "no TICK_SECRET" with `Next: make db-up`, and passed the row after `make db-up` had appended the secret, with every earlier byte kept and no value printed.
  - **Each fault** failed its named test in a fresh copy, and the restored file passed. Fault 18 was shown by reading, as this task has it.
- **No observation by the owner was required,** by decision 9: supervision was not changed.
- **Acceptance review by Claude Code, on 2026-12-31.** It validated the evidence and ran nothing. The identity script built the same candidate tree from the checkout as the runtime report records, and the report's review digest was the digest of the review on disk.
- **No gate at closure.** The staged index and then the implementation commit were each required to have the candidate tree, and did. This task completes no plan checkpoint.
- **Failures and retries.**
  - No failure of the gate.
  - **Fault 13's first attempt gave no evidence:** its test passed against a probe program built before the fault was made. Codex found the cause, built the probe explicitly, and the fault then failed as intended beside its restored control.
- **The owner's decisions at acceptance, on 2026-12-31.**
  - **The candidate tree is accepted,** and one message authorized the closure: both commits, the note in M1-09, the push of the task branch and one pull request.
  - **The five recorded limits are accepted.** They are under "Limitations" below.
  - **O1 is deferred here, and O2, O3 and O4 to M1-09,** as the table below has them.
  - **M1-09's pre-implementation review evaluates recovery from a real stop of the process,** with the first real kind of job.
  - **The regression baseline for later tasks** is 218 backend and 60 frontend tests, 278 in all. Criterion 1 above names the 248 that this task inherited.
- **Limitations.**
  - "The application stops while a job runs" was shown by a claim left unrecorded and an expiry moved back, and not by stopping a real process. No real kind of job exists yet.
  - The by-hand runs of the serving commands used self-signed certificates that nothing trusts, and no browser, on one Apple Silicon Mac.
  - The doctor's first runs in the verification returned a failure only because the disposable home folder had no authority. They were repeated with a disposable authority, and the Settings row was right each time.
  - The report's run window is about eight minutes. Its transcripts agree with one another, and the timing was not checked independently.
  - A function that never yields stops job work on its instance until the process is restarted, as "Claiming, running and recording" has it.
- **Publication.** On 2026-12-31 the owner authorized pushing this branch, with the specification commit beneath it, and opening one pull request into `main`. The task is published on its branch by that pull request, and the owner merges it in GitHub.

### Deferred, and when each returns

By the owner's decision of 2026-12-31. None blocks this task. Each is an optional finding of the last review.

| Item | What it is | Returns |
|---|---|---|
| O1 | One health test gives `/health` 90 milliseconds to answer across the pool's first database connection. On a loaded gate it could fail with no defect behind it. Nothing shows it failing | If the gate ever fails there |
| O2 | Four conditions that are right as written and that no test would miss: the expiry condition when a failure is recorded; the condition that the claim has expired before a job is marked `abandoned`, without which a second instance could fail a job whose fifth attempt is still running; one of the four names the script clears at its start; and the refusal with no secret configured, exercised with one header only | [M1-09](M1-09-completing-a-confirmation.md), or sooner if `backend/src/jobs/store.rs` is changed |
| O3 | A pass can be run directly only by a test inside the package | M1-09, which decides where its tests live |
| O4 | A pass begun by the development program's stand-in is not awaited when the program stops. It cannot matter while no kind is registered | M1-09, which registers the first real kind |

### What later tasks rely on, as built

"What later tasks rely on", above, stands. These are the names it was built with.

- **Writing a job:** `jobs::enqueue`, given the open transaction, the kind, the subject's kind and identifier, and a delay. Zero is at once. It refuses a transaction with no location.
- **Registering a kind:** `jobs::Registry::register`, with a function from a `jobs::Job` to a result. The start-up function takes the registry.
- **Inside a function:** `job.handle.begin()` opens a transaction for the job's own restaurant and location. A failure is `jobs::Failure::Code` with a constant, or a database failure passed on as it is.
- **In a test inside the package:** a runner is built from a database, the settings and a registry, and `tick` runs one pass. The settings are fields, set directly.
- **The settings a development command accepts are twenty-four,** with `TICK_SECRET`, and the operational log events are six, with `job_failed`.
- **The baseline is 218 backend and 60 frontend tests, 278 in all,** inherited by name.
