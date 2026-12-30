# M1-07: Durable jobs

Status: Draft. Awaiting the owner's approval. Not authorized for implementation. The plan's section 13, "Architecture changed on 2026-12-27", records what this task's own review must take from the new development commands. Nothing in this task has changed for it. The plan's section 13, "M1-22 added on 2026-12-28", records what this task's own review must take from the replacement of the development script: by the owner's sequence this task follows M1-22, builds the scheduler's local stand-in and the generated secret in that tooling, and does not bring `dev/local.sh` back. Nothing in this task has changed for it. **On 2026-12-30 the owner kept `dev/local.sh`:** "Carried from M1-22's narrowing", at the end, replaces that sentence for this task's own review.

| | |
|---|---|
| Depends on | M1-02. By the owner's sequence of 2026-12-28 it follows M1-22 |
| Owner's decisions | P-1 approved. P-8 pending for this task. It is approved for M1-01, and on 2026-12-22 for the parts M1-18 and M1-03 use. Recorded in the plan's section 12. This task cannot be approved until P-8 is settled for the parts it uses |
| Checkpoint | None |
| Estimate | Founder 8 hours. Codex about 3 hours of working time. Review about 1 hour, more for a correction round. The founder's hours already include approving the task and reading the review. Codex's and the review's time are not founder hours and are not added |

## Objective

Give the application a way to finish work that a request started and could not complete, surviving a restart, without ever doing the same thing twice. Acceptance in M1-09 and texts in M1-14 depend on it.

## References

- [data design](../docs/database/domain-and-data-design.md): section 6, the job table, claiming, and the tests it requires
- `docs/adr/0003-background-jobs-in-postgresql-and-short-polling.md`
- [security design](../docs/security/security-and-operations.md): section I "Background jobs during a release"
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2 for the health path and the scheduled call; section 5 "Background jobs on the founder's computer"; section 9 for waits held in memory
- [interface design](../docs/api/interface-design.md): section 6, H6

## Scope

- A migration for `job`, with its policy, the resolver's read-only policy, and the lookup function find due jobs.
- Module `jobs`: a way for another module to register a kind of job with the function that runs it, when the application starts; a way to write a job inside the caller's own transaction; and the runner.
- The runner is a loop inside the application. It wakes every second and records that it woke. It runs due work only if a scheduled call reached this instance in the last five minutes. Both are settings, with the plan's defaults.
- Claiming follows the data design exactly, in three separate transactions: find candidates through the lookup function; claim one under its own restaurant by a conditional update, with an expiry; run it; mark it done only if the claim is still held.
- A job that fails has its attempts counted, becomes due again after the delay in the plan's section 2, and is marked failed at five attempts, with a short note that holds no personal detail. A claim lasts five minutes.
- A job of a kind this build does not know is left untouched.
- H6 `POST /internal/tick`: it records the call for this instance and runs one pass of due work. It accepts the secret, in the header `X-LS-Tick-Secret`, from untracked local settings, only in the `local` environment. `local` is the only environment M1 supports (M1-01), so the path cannot be reached in any other. The decision names `local` explicitly and has no fallback that accepts, so that an environment added later refuses every call until the signed-token check is built.
- `make run`, and `make dev` if it is later built (the owner deferred it on 2026-12-24), call the path as soon as the application answers, and then once a minute. This is the local stand-in for the scheduler, and the rule that work needs a recent call is not relaxed.
- The settings, with the plan's defaults: `TICK_SECRET`, `JOB_WAKE_MS`, `JOB_SCHEDULER_WINDOW_SECONDS`, `JOB_CLAIM_SECONDS`, `JOB_MAX_ATTEMPTS`, `JOB_RETRY_SECONDS` and `JOB_STALLED_SECONDS`. A health failure for a stalled loop is logged with the reason `runner_stalled`.
- The local secret is generated into the untracked settings file. It has no built-in value: with none configured, the path refuses every call. It is compared in constant time and never logged.
- `/health` also fails when the loop has not woken for five minutes. The loop wakes whether or not it holds a recent scheduled call.
- **A panic in a job.** This task owns what a panic outside a request does and logs, which M1-18 leaves to the first background work (recorded on 2026-12-23). M1-18's panic handler records a location only for a request and prints nothing, so without a rule here a job's panic would be silent. **Proposed, and to be settled when this task is prepared for approval:** a job whose function panics is a failed attempt like any other, the runner keeps running, and one log line records it under M1-18's rules for a panic, with the location only as a path inside the package and never the message.

## Out of scope

- Any real kind of job. The tests register a kind of their own.
- Checking Google's signed token. It is built with the first cloud environment.
- Recurring work such as the quiet-screen check and reconciliation (M2, M3). The list-active-locations function already exists, from M1-02.
- A second worker process, a queue service, a scheduling library.

## Database changes

`job`: restaurant, location, kind, subject (a kind and an identifier, with no foreign key), due time, status (pending, done, failed), attempts and their limit, claimant, claim expiry, a short error note.

## Interface

H6 answers 204 when it has run, and 401 for a missing or wrong secret.

## Acceptance criteria

- Two runners and one due job: the job's function runs exactly once.
- A claim that expires is found again, and exactly one runner takes it.
- A runner that finishes after its claim expired does not mark the job done.
- An attempt to claim a job under the wrong restaurant changes nothing.
- An instance with no scheduled call in the last five minutes runs nothing, and still reports healthy. After a call it runs due work again.
- With no secret configured, every call to the scheduled path is refused.
- A job that keeps failing is marked failed at its limit, and is not run again.
- A job of an unknown kind is still pending after a pass.
- A job written in a transaction that rolls back does not exist.

## Failure and concurrency scenarios

- The application stops while a job is running: after a restart and the claim's expiry, the job runs again. The job's own function is what must make that safe, and this task's tests state that as the rule later tasks rely on.
- Two instances wake in the same moment: no job runs twice.
- The scheduled path is called without the secret, and with a wrong one: both refused. Refusal in an environment other than `local` is tested when such an environment is added.

## Required tests

- Concurrency: two runners; the expired claim; the late finish. Each run repeatedly.
- Integration: the wrong restaurant; the unknown kind; the attempt limit; the rolled-back job; no recent call; the health path; the scheduled path's refusals; the catalogue test and the function's privileges.

## Verification

`make migrate && make check`. The report names each concurrency test and how many times it was run.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full.

## Carried from M1-22's narrowing, on 2026-12-30

For this task's pre-implementation review. Nothing here changes its scope or its status.

- **The script is kept.** On 2026-12-30 the owner withdrew the replacement of `dev/local.sh` with Cargo xtask. This task follows [M1-22](M1-22-development-tooling-modernization.md) and builds in the tooling as M1-22 leaves it: the `Makefile` and `dev/local.sh`. The plan's section 13, "M1-22 narrowed, reviewed and rewritten on 2026-12-30", holds the record.
- **Where the scheduler's local stand-in runs is this task's review to settle.** The owner permitted the existing development program as an option on 2026-12-29. Supervision in `make dev` handles two servers, and M1-22 does not change it: a stand-in that needs a third supervised process would reopen supervision, which needs the owner's decision.
- **The generated secret** joins the settings file as the link key does: as a new last line, with no existing line changed, and never replacing one that is present. M1-22 does not generalize that path. It leaves committed tests on it, which this task extends, and its name joins the three lists that hold the accepted names.
- **`make doctor`,** which M1-22 adds, gains a check for whatever this task makes a developer need.
- **The baseline** is what `main` holds when this task starts.
