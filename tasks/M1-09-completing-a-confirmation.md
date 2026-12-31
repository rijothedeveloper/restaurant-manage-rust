# M1-09: Completing a confirmation: the job and the 120-second limit

Status: Draft. Awaiting the owner's approval. Not authorized for implementation. **Its scope grew on 2026-12-31,** by the owner's decision at M1-08's pre-implementation review: the first-confirmation time, the confirmed details version and the job that completes a confirmation are built here, and no longer in M1-08. "Carried from M1-08's rewrite", at the end, has what its own review must settle. The body below is corrected only where that decision contradicts it.

| | |
|---|---|
| Depends on | M1-08, for synchronous acceptance and its nine steps. M1-07, completed and merged, for the job |
| Owner's decisions | P-4 approved as modified. P-8 pending for this task. It is approved for M1-01, and on 2026-12-22 for the parts M1-18 and M1-03 use. P-10 approved. Recorded in the plan's section 12. This task cannot be approved until P-8 is settled for the parts it uses |
| Checkpoint | None |
| Estimate | Founder 10 hours. Codex about 3 hours of working time. Review about 1 hour, more for a correction round. The founder's hours already include approving the task and reading the review. Codex's and the review's time are not founder hours and are not added |

## Objective

Make sure a confirmation the customer gave always reaches one final answer, even if the request that carried it died, and that it can never be accepted late. A customer must not be left with an order that might or might not exist.

## References

- [data design](../docs/database/domain-and-data-design.md): section 5, decision D-28 and its clarifications; section 6
- [interface design](../docs/api/interface-design.md): section 2, C6 `processing` and `expired`, and the paragraph on M1's `notices`
- `docs/product/capabilities-and-requirements.md`: C1, as clarified for D-28
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2; section 9 for time in tests

## Scope

- **Confirming becomes two steps** (owner, 2026-12-31). A valid confirmation, which is one that passes steps 1 to 5 of [M1-08](M1-08-confirmation-and-acceptance.md), first records its time on the quote, once, with the details version it named and a job to complete it, in one short transaction under the session's lock and then the quote's. The request then attempts M1-08's acceptance, none of whose rules this task changes. A confirmation that is not valid records no time and writes no job, so an empty cart, a problem the customer must change, a missing detail, a stale revision and an allergy answer that is not "no" never start the 120 seconds. A retry never moves the time and never writes a second job.
- **The stored details version is compared when acceptance decides,** in the request and in the job alike. If the details changed after the confirmation was recorded, nothing is accepted, a new revision of the same cart is issued, and the outcome is `reconfirm`.
- In `ordering`: the function that the completion job runs. It acts only when no outcome has been recorded for that confirmation. The first recorded decision is final, whoever recorded it.
- The 120-second limit, inside acceptance: after the location's lock, when 120 seconds or more have passed since the first-confirmation time, the quote becomes confirmation expired and the outcome is `expired`. The limit is a setting, 120 by default.
- The outcome `processing`, with `retry_after_seconds` of 2: returned when acceptance has not reached an outcome within 3 seconds of the request arriving. Both are settings.
- After `expired`, `notices` gains the `staff_callback` entry, with the plan's wording. Nothing is created. The expiry and its time are recorded on the quote.
- The job is registered with the runner of M1-07 and is due at once.

## Out of scope

- Creating a callback request. It is M2, and in M1 it is shown and not created.
- Changing any acceptance rule of M1-08.
- Payments, and the longer limits that apply to them in M3.

## Database changes

One migration, on `quote` (owner, 2026-12-31, by the rule of 2026-12-28 that a column or value only a later task needs is left to that task): when a confirmation was first received; the details version it confirmed; the status `confirmation_expired`, with its outcome and the time it was recorded, beside the outcomes M1-08 adds; and the grants to write them. The exact columns, rules and grants are written at this task's own review. This replaces the sentence that stood here until 2026-12-31, which said that M1-08 would add the status and that this task changed nothing in the database.

## Interface

C6 gains `processing` and `expired`, as the interface design defines them.

## Acceptance criteria

- A confirmation whose first step committed and whose request then stopped is completed by the job, with the same result the request would have reached.
- The job and a repeated request race: one order.
- With the first-confirmation time moved back by 121 seconds, the outcome is `expired`, the quote is confirmation expired, and no later request or job run ever produces an order from it.
- With it moved back by 119 seconds, acceptance proceeds.
- A confirmation that waited for the location's lock until the limit had passed is judged by the time read after the lock, and is `expired`. The test holds the lock from another connection.
- A job for a quote that already has a final outcome does nothing.
- After `processing`, a repeat returns the final outcome once it exists.
- A new revision confirmed after an expiry is a new confirmation with its own time.

## Failure and concurrency scenarios

- The application restarts between the two steps: the job is found after the restart and completes the confirmation.
- Expiry and acceptance are attempted at the same instant for the same quote: exactly one final outcome is recorded, and every reader sees that one.
- The job fails once for a passing reason: it is run again by the ordinary rules, and still produces one order at most.

## Required tests

- Integration: each acceptance criterion, moving the stored time for the limit and shortening the request's allowance by its setting.
- Concurrency, each run repeatedly: the job against a request; expiry against acceptance.
- Integration: the restart, by running only the first step and then starting a fresh runner.

## Verification

`make check`. The report names the two concurrency tests and how many times each was run.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full.

## Carried from M1-07's closure, on 2026-12-31

For this task's pre-implementation review. Nothing here changes its scope or its status. [M1-07](M1-07-durable-jobs.md), "Completion", has each in full.

- **Recovery from a real stop of the process is evaluated here** (owner, 2026-12-31). M1-07 built no real kind of job, so it showed "the application stops while a job runs" by a claim left unrecorded and an expiry moved back. This task registers the first real kind. Its review decides how a real stop is shown: the job claimed, the process ended and started again, and the confirmation then completed, or expired, with one order at most.
- **The timing this task is reconciled with.** A claim lasts 60 seconds, one run 30 seconds at most, the loop wakes every second, and an instance runs work only after a scheduled call in the last five minutes. A job whose worker stopped is taken again about a minute later, which is inside the 120 seconds but is not guaranteed: two stops in a row, or a late restart, end as `expired`, which is safe. A job that fails is due again after 30, 60, 90 and 120 seconds.
- **Deferred to this task from M1-07's review, by the owner:**
  - **O2.** Four conditions that no test would miss: the expiry condition when a failure is recorded; the condition that the claim has expired before a job is marked `abandoned`; one of the names the script clears at its start; and the scheduled path's refusal with no secret configured, exercised with one header only.
  - **O3.** A pass can be run directly only by a test inside the package. This task decides where its tests live, and opens that one function if they live outside.
  - **O4.** A pass begun by the development program's stand-in is not awaited when the program stops. Registering a kind in that program makes it reachable: a `job_failed` line could follow `stopped`.
- **What M1-07 gives this task.** A job is written with `jobs::enqueue` in the cause's transaction. A kind is registered at the start, and its function is given a handle that opens transactions for its own restaurant and location only. A function may run again, so it reads the current state first, and its failure carries a fixed code. The baseline is 218 backend and 60 frontend tests, 278 in all.

## Carried from M1-08's rewrite, on 2026-12-31

For this task's pre-implementation review. The owner's decision of that day moved the scope named in the status line, and the owner approved M1-08 that day, accepting that the points below are decided at this task's own review. Nothing else here changes this task's scope or its status.

- **What M1-08 gives this task.** Acceptance is one function that knows nothing of HTTP and needs no credential: it is given the restaurant's transaction, the session, the revision and the details version, takes the session's, the quote's and the location's locks in that order, reads the time after the last, and returns an outcome. Its nine steps are decided from values already read, so that this task can ask whether a confirmation is valid without deciding it. The first recorded outcome of a revision is final, and a repeat returns it.
- **Preserved from D-28, and built here:** the limit of 120 seconds from the first valid confirmation; the time set once, which a retry returns to and cannot restart; the check made with the time read after the locks; an order already accepted staying accepted; and a fresh confirmation of a new revision starting its own 120 seconds.
- **Where the 120-second check sits** among M1-08's nine steps is settled here. M1-08 reads the time once, after the location's lock, and this task's check uses that reading. "Changing any acceptance rule of M1-08" stays out of scope: the expiry is this task's own check, added at that reading, and the nine steps are not altered.
- **The address's limit is the HTTP caller's,** taken after acceptance reports that it recorded a final outcome. Acceptance itself applies the contact number's limit and never sees an address.
- **What a confirmation limit counts.** M1-08 counts a confirmation when its final outcome is recorded. Once a confirmation is recorded before its outcome, that record is what should be counted, so that a `processing` poll, a retry and the job's own run use no further allowance, and an expired confirmation uses one. The job has no caller's address, so this review also settles whether the address's allowance is taken when the confirmation is first recorded, by the request that carried it.
- **A confirmation refused with 429 can never become an order through a job** (owner, 2026-12-31). A limit is therefore applied before, or in the same transaction as, the record of a confirmation and its job: a confirmation that a limit refuses records no time and writes no job, and the job's own run never accepts what a limit refused. This task's tests show it.
- **Details changed after a durable confirmation need a new revision and the customer's explicit confirmation** (owner, 2026-12-31). M1-08's `reconfirm` for a request that is already stale when it arrives issues no revision, and that is unchanged: this rule is for a change made after the confirmation was recorded.
- **The limits' other rules carry over as M1-08 has them:** the contact number is counted by the number stored with the recorded outcome; an address's allowance is returned when a rollback is known and kept when a commit's result is not; a 429 and a repeat use nothing.
- **An expiry is a recorded change the order screen will show,** so it raises the location's change counter by one, in the transaction that records it, and a replay does not (owner, 2026-12-31). It takes the location's state row as M1-08's refusals do.
- **A second accepted quote for a session, and a second order for a quote,** are refused by the database from M1-08. The job and a request racing are therefore safe by the data, and this task's tests show it.
- **The estimate** predates the moved scope, and is revised at this review (M1-08's proposal Q8). The plan's totals are not changed for it until then.

## Carried from M1-08's closure, on 2026-12-31

For this task's pre-implementation review. Nothing here changes its scope or its status. [M1-08](M1-08-confirmation-and-acceptance.md), "Completion", has each in full.

- **Deferred to this task from M1-08's review, by the owner:**
  - **O1.** No committed test compares a refusal's `decided_at` with the release of the location's row. This task adds its 120-second check at that same reading of the clock, and its review decides the test: one confirmation refused in a race held on the state row, with its `decided_at` later than the clock the holder read before releasing it.
  - **O2.** `CONFIRMATION_ADDRESS_LIMIT`, `CONFIRMATION_NUMBER_LIMIT` and `CONFIRMATION_LIMIT_WINDOW_MS` have no unit test of their ranges. This task adds settings of its own, and a new test covers both sets. No inherited test is edited.
  - **O4.** C6 with no cookie, and with another location's cookie, is not asserted to answer without a `Set-Cookie` header. This task is the next to add tests of C6.
- **What M1-08 leaves.** A `locked` cart or details request records no use of the session, as M1-06's table now states. The settings a development command accepts are twenty-seven. The baseline is 247 backend and 60 frontend tests, 307 in all.
