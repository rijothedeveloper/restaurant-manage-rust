# M1-09: Completing a confirmation: the record, the job and the 120-second limit

Status: Completed, accepted by the owner on 2027-01-01. "Completion" holds the record. The owner approved the specification on 2026-12-31, on the condition that a focused independent recheck left no mandatory finding, which was met that day. It was Draft until then. Rewritten in full on 2026-12-31, after its pre-implementation review returned "changes required before approval" and the owner decided its points that day. The decisions, the conditions and the approval are under "The owner's decisions" and are applied throughout. **Amended by the owner on 2026-12-31,** after feasibility check V1 met its stop condition: a protected transaction needs a connection on which no transaction limit is already in force, and the `statement_timeout` fallback is withdrawn. The amendment is T1 to T8, and the task stayed Approved.

| | |
|---|---|
| Depends on | M1-08, completed and merged, for acceptance, its nine steps, its limits and the ordering-state row. M1-07, completed and merged, for the job table, the runner and the scheduled call |
| Followed by | M1-10, whose page confirms an order and handles `processing` and `expired` |
| Owner's decisions | Decided on 2026-12-31, and recorded below. P-4 and P-10 as the plan's section 12 has them. P-8 is approved for the values this task uses, which are under "Exact values". Amended on 2026-12-31 by T1 to T8 |
| Checkpoint | None of the plan's |
| Branch | `task/M1-09-completing-a-confirmation` |
| Estimate | Set by the owner on 2026-12-31, as estimates and not as limits: founder 16 to 20 hours. Codex 18 to 26 hours of working time, which covers its feasibility checks, the implementation with focused checks, its static self-review and the one final runtime verification. Review 5 to 6 hours, with an independent recheck of every correction |

## Objective

Make sure a confirmation a customer gave always reaches one final answer, even if the request that carried it died, and that it can never become an order late.

For a customer, pressing "confirm" is never left hanging: the answer is an order, a clear refusal, or "no order was placed, please review it again", and after two minutes it is never an order. For a restaurant, an order never appears from a confirmation that is older than two minutes, and a confirmation that could not be completed is shown as one staff would follow up, exactly once.

M1-08 decides a confirmation in one request. This task makes that decision durable.

## References

- [data design](../docs/database/domain-and-data-design.md): section 5, "Customer confirmation", "The life of an unpaid confirmation" (D-28) and "Failure scenarios"; section 3, "Justified exemptions"; section 6
- [interface design](../docs/api/interface-design.md): section 2, C6 with `processing` and `expired`, "Stale, repeated and out-of-order requests", and the paragraph on M1's `notices`
- [security design](../docs/security/security-and-operations.md): section E
- `docs/product/capabilities-and-requirements.md`: C1, as clarified for D-28
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2; section 9 for time in tests; section 13, "M1-09 reviewed and rewritten on 2026-12-31"
- [M1-08](M1-08-confirmation-and-acceptance.md): all of it. This task changes some of its rules, and names each under "M1-08's rules, as amended here"
- [M1-07](M1-07-durable-jobs.md): "Claiming, running and recording", "What later tasks rely on" and "Completion"
- The merged code: `backend/src/ordering/acceptance.rs`, `backend/src/http/sessions.rs`, `backend/src/http/limit.rs`, `backend/src/http.rs`, `backend/src/jobs.rs`, `backend/src/jobs/store.rs`, `backend/src/lib.rs`, `backend/src/db.rs`, `backend/src/config.rs`

## The owner's decisions

Decided on 2026-12-31, on the pre-implementation review and in the instruction to rewrite.

| # | Decision |
|---|---|
| R1 | **Both confirmation limits are applied before the durable confirmation and its job are committed,** under the session's, the quote's and the location's locks. A new confirmation refused with 429 never creates a job or an order |
| R2 | **Each durable confirmation is counted once,** even if it later expires, needs reconfirmation or is superseded. A repeat, a `processing` poll and the job's own run use nothing. A repeat that a limit refuses never revokes a confirmation already recorded |
| R3 | **The normalized contact number is recorded with the confirmation.** Its retention is M1-24's |
| R4 | **The window is anchored** on the first-confirmation time for a recorded confirmation, and on the decision time for a final outcome that was never recorded |
| R5 | **M1-08's rules that this task changes, and the inherited assertions that change, are named.** `rollback_restores_everything` keeps its guarantee that a failed order leaves no order, and a separate test covers a rollback of the first transaction. The fixture of `simultaneous_limits_and_sliding_window` is updated for the new counting time, with its assertion unchanged |
| R6 | **The order of the checks** is "The decision, in order". An accepted order and a recorded final outcome keep their precedence. Expiry is at exactly 120 seconds or later, by the database's clock read after the location's lock, and comes before a details change on a confirmation that is still pending. A genuine details change after a durable confirmation needs a new revision and the customer's explicit confirmation. A mismatched retry never replaces the confirmed details version. No old job accepts a newer revision |
| R7 | **`processing`.** The response budget is three seconds from the request's arrival, and it includes the wait for a connection and every wait for a lock. `processing` is answered only when the durable record is confirmed and the decision is still pending. If the durable record cannot be established, the answer is a retryable technical failure. Acceptance or a definitive refusal is never reported when a transaction's result is unknown. No acceptance attempt is left running after the request gives up. The job stays responsible for completion. The 120 seconds and the two-second retry interval are kept |
| R8 | **The completion job is registered through the shared start-up,** so every program behaves the same. **A confirmation is never left undecided for ever** after its job has used its attempts: once the database and the runner recover, an expired confirmation is made final even if the customer never returns. The five-attempt limit stays. The mechanism is S1 |
| R9 | **The carried findings are resolved here:** M1-07's O2, O3 and O4, and M1-08's O1, O2 and O4 |
| R10 | **A real stop of the process is shown,** with the process ended and started again and the claim's expiry moved back by a fixture, in place of a 60-second wait |
| R11 | **Configuration.** The 120 seconds and the two-second retry interval are configuration fields. The response budget is an environment setting. Accepted provisionally |
| R12 | The baseline is 247 backend and 60 frontend tests, 307 in all, and every one is kept by name |
| R13 | No Redis, Kafka, RabbitMQ or other new infrastructure, and no unnecessary abstraction |

**Proposed in the rewrite, and approved by the owner on 2026-12-31,** with the conditions K1 to K7 below.

| # | Approved | Why, and the alternative |
|---|---|---|
| S1 | **The recovery mechanism of R8 is an expiry sweep on the scheduled call.** After its pass over the jobs, each scheduled call finds up to 100 confirmations that are recorded, undecided and at least 120 seconds old, across restaurants, and for each one runs the same decision, told to do nothing but expire, in a transaction of its own restaurant and location. "The expiry sweep" has the rules | It depends on no job's attempts, so it still works after a job has failed for good or was abandoned, and it reads the truth from the data, as ADR-0003 asks of every safety rule. It can never accept: its decision stops after the expiry check, so that this does not rest on the clock. **Its cost:** one read-only database function that sees quotes across restaurants, with a policy and column grants for the resolver's role on five columns that hold no customer data, and three named changes to the catalogue test. **Its limit:** a confirmation at a location whose ordering-state row is missing stays undecided, and loudly so, until that row is put right by hand. **Rejected:** a loop over the active locations, which needs no new function but never reaches a location that stopped being active, and costs a transaction for each location on every call; a second job written with the confirmation and due at 120 seconds, which has five attempts of its own and can be exhausted the same way; putting a failed job back to pending, which undoes the five-attempt limit; and working `expired` out when C7 is read, which records nothing, raises no counter and leaves the order screen unaware |
| S2 | **The database ends an attempt at the deadline, and the application never abandons one.** Each transaction of a confirmation request is given what remains of the budget as a limit that PostgreSQL enforces itself. The intended setting is `transaction_timeout`, set for the one transaction. A job's transaction is given the whole of M1-07's run limit in the same way, so that the runner's own timer ends the run first and the database ends what the run left waiting. A sweep's is given what remains of the sweep's own limit | A future that is dropped while its statement waits for a lock leaves the statement waiting in the database, with the session's row still locked, until the holder lets go. A limit the database enforces ends the whole transaction, lock waits included. PostgreSQL 18's documentation has the setting and says that it terminates the session. Check V1 showed that an ordinary role may set it for one transaction, and that the database enforces it only when no limit was already in force as the transaction began. T1 to T8 therefore require that, and withdraw the fallback this row first named. **Its cost:** a session the database ends this way is one FATAL line in the database's log and one reconnection |
| S3 | **A technical failure of the second transaction is answered as the failure it is,** and `processing` is answered only for the deadline | The record, the job and the allowance stay either way. A 503 or a 500 is neither an acceptance nor a refusal, and it keeps a persistent fault visible in the log where `processing` would hide it |
| S4 | **When the details moved after the record, the new revision is a copy of the stored one,** and `changed` holds `details` alone | It cannot fail, and it is "a new revision of the same cart", as the interface design says. The next confirmation prices it again at step 7, as every confirmation does |
| S5 | **A confirmation recorded at a location that then stops being active** is `expired` once its time has passed, by the job or the sweep. Expiry is decided before the check that the location is active | "No order was placed" is true and safe to record for a closed location, and without it such a confirmation would never be made final |
| S6 | **The estimate.** The owner set the independent reviewer's figures in its place, as K5 has them | The task touches `ordering`, `http`, `db`, `jobs`, the start-up, the configuration and the tooling, with three tests of a real process and six carried findings |

**The owner's conditions, of 2026-12-31,** given with a conditional approval of S1 to S6 and of the exact values. Each is a requirement, and the text below applies it.

| # | Condition |
|---|---|
| K1 | **The sweep** keeps: at most 100 confirmations a call; the five attempts of a job; recovery that does not depend on a job; one transaction for each confirmation, for its own restaurant; a decision that can only expire; and exactly one expiry, one rise of the change counter and one `staff_callback` notice. A confirmation that fails every time, a missing ordering-state row included, never keeps the others from expiring. Calls, runs and requests at once stay safe. The sweep has a time limit of its own. Ordinary job activity never keeps it from running. A failure is seen, without a customer's data. The lookup gives the least it can. The recovery latency is written down, and the 120 seconds at which a confirmation can no longer be accepted are told apart from the moment its expiry is recorded. No other scheduler, queue or recovery framework |
| K2 | **Timeouts.** `transaction_timeout` is preferred, subject to check V1 and its ten points. One deadline for the request, with the wait for a connection, the waits for locks, both transactions and the commit inside what remains, and never a fresh budget for a transaction. A deadline in the application beside the database's. The clock of the expiry is the actual present time, read after the location's lock. The fallback and the stop conditions stay. T1 to T8 later revised the check, which now has seven points, and withdrew the fallback |
| K3 | **Failures and retries.** Five states are told apart: a failure known to be before the record; an unknown result of the record's commit; a record with the decision pending; an unknown result of the attempt's commit; and a known final outcome. A 500 or a 503 is never proof that no confirmation or order exists. A retry and a reconciliation use the identity a confirmation already has. M1-10 keeps these meanings. No retry, reconnection or repeat makes a second order |
| K4 | **S4 and S5.** The confirmation of the new revision uses the current details and does not loop. A recorded confirmation at a location that stops being active expires. The order of the checks and the precedence of a recorded outcome stay |
| K5 | **The estimate** is the independent reviewer's: founder 16 to 20 hours, Codex 18 to 26, review 5 to 6. Estimates, not limits |
| K6 | **The values:** 120 seconds, 2 seconds, a budget of 3000 milliseconds between 100 and 60000, 100 confirmations a sweep, five attempts, and the failure codes and answers as written |
| K7 | **Check V1 is Codex's first step,** before anything is built on it |

**The owner's approval, of 2026-12-31.** The condition was a focused independent recheck with no mandatory finding left and no new product or architectural decision needed. The recheck found one, of low severity: two deliberate faults could not fail the criteria they named. It was corrected, and a narrow independent verification of the corrections found none left.

| # | Approved |
|---|---|
| P1 | The task as rewritten and corrected: R1 to R13, S1 to S5, and the conditions K1 to K7 |
| P2 | The exact values of P-8 for this task, the database values, the `sweep_failed` event and the four configuration fields |
| P3 | The expiry sweep on the scheduled call, with the lookup `overdue_confirmations` and the least privileges it needs for the resolver's role |
| P4 | `transaction_timeout` as the preferred limit in the database, subject to check V1, with the fallback and the stop conditions. T7 later withdrew the fallback |
| P5 | The five states of an answer of C6, and the rule that a 500 or a 503 is never proof that nothing exists |
| P6 | The contact number recorded with a confirmation, subject to M1-24's requirements for keeping and removing it |
| P7 | The estimate of K5, as an estimate and not a limit |
| P8 | **Codex's first step is check V1.** Nothing is built on the limit before its result is known |
| P9 | The baseline: 247 backend and 60 frontend tests, 307 in all |

**The owner's amendment, of 2026-12-31, after check V1.** Codex ran V1 first, as K7 requires, stopped, and changed nothing. Its record is `~/Documents/LogicShades-Verification/M1-09-implementation.md`, on PostgreSQL 18.7 and SQLx 0.9.1.

- **With no limit in force as the transaction began,** the limit set for the one transaction ended it at that limit: for a wait on a held row, a slow statement, an idle transaction and a commit slowed by a deferred trigger. The code was `25P04`, nothing written was kept, the locks were released, the connection was replaced and the pool returned to its size. A limit of zero is no limit. The driver tells `25P04` from a lost connection's `57P01`. A job's run past its limit was still recorded as `timeout`.
- **With a positive limit already in force,** from the database's default or from the role's default in that database, the transaction was ended at that limit and not at the one asked for, whether the one asked for was shorter or longer, while the setting read back as the one asked for. PostgreSQL arms the timer once, as the transaction begins.
- **`statement_timeout`, set again before each statement,** bounded the statements and could not bound an idle transaction.

The owner chose to require a zero limit at the start. These are requirements, and the text below applies them.

| # | Requirement |
|---|---|
| T1 | The limit in force must be zero before a protected transaction is given its own |
| T2 | The check is made on the physical connection that the transaction uses, every time, a connection taken again from the pool included |
| T3 | A connection that fails the check is refused before any protected work and before anything is written |
| T4 | A positive limit is never reset, in the transaction or anywhere else. No setting of the server, the database or the role is changed to make the check pass |
| T5 | The limit for the transaction is set once, to what remains of the original deadline |
| T6 | Unchanged: the application's own deadline and its 250 milliseconds, the rule that a cut connection is never used again, the transaction's isolation and the restaurant's, and the rule for a commit whose result is not known |
| T7 | `statement_timeout` alone is not an equivalent. The fallback is withdrawn |
| T8 | Every guarantee of a confirmation stays: the three-second budget, the 120 seconds, the sweep, the limits and the protections against a second order |

**Latitude.** The contracts, the order of the decision, the limits, the security rules, the acceptance criteria, the feasibility checks and the stop conditions are fixed. Rust names, the shape of the types, the organisation of modules and tests, and equivalent techniques are Codex's to choose, and each equivalent technique is reported. One boundary on that latitude: the inherited unit tests in `backend/src/ordering/acceptance.rs` build a `Quote` field by field and call `initial` with five arguments, and they compile and pass unedited, so what this task adds is carried beside those shapes and not inside them.

## Scope

### What changes for a confirmation

M1-08 decides a confirmation in one transaction. From this task a **valid** confirmation, which is one that passes M1-08's steps 1 to 5, takes two:

1. **The record.** One short transaction writes, on the quote, when the confirmation was first received, the details version it confirmed and the contact number, and writes a job to complete it. The limits are applied here.
2. **The attempt.** A second transaction decides the confirmation: an order, a final refusal, `reconfirm` or `expired`.

If the request stops after the record, the job makes the attempt. If the job cannot, and the time passes, the sweep records the expiry.

A confirmation that is not valid is unchanged from M1-08: one transaction, and nothing recorded for a recovery window. That covers an existing order, a recorded outcome, a stale revision or details version, a missing prerequisite, and an allergy answer of yes or uncertain.

### The decision, in order

Decision R6. One function in `ordering` decides, for the request, the job and the sweep alike. **The first line that applies gives the answer.**

**In the first transaction,** under the session's lock and then the latest quote's:

| | When | Answer |
|---|---|---|
| D1 | The session has an accepted order | `accepted`, with that order. M1-08's step 1 |
| D2 | The revision named has a recorded final outcome: `needs_staff`, `not_accepted` or `expired` | That outcome, as recorded. M1-08's step 2, with `expired` added |
| D3 | The session has no quote, or the revision named is not the latest | M1-08's step 3, unchanged: `incomplete` with `cart`, or `reconfirm` with `revision`, and with `details` too when the details version named is not the current one |
| D4 | The latest revision holds a recorded confirmation and no outcome | **A repeat.** Nothing is recorded and no limit is applied. The details version the request names is not read. Go to the attempt |
| D5 | The details version named is not the current one, or a prerequisite is missing | M1-08's steps 3 and 4, unchanged: `reconfirm` with `details` and no new revision, or `incomplete` |
| D6 | The allergy answer is `yes` or `uncertain` | M1-08's step 5, unchanged and in this one transaction: the location's lock, the clock, the active check, the limits, the final `needs_staff`, the change counter |
| D7 | Otherwise the confirmation is valid | The record, below. Then the attempt |

**In the attempt,** A1 is decided under the session's lock and the latest quote's, before the location's lock is taken, as M1-08's steps 1 to 4 are, so that a run with nothing to do never needs the state row. A2 to A5 are decided under the location's state row as well, with the clock read after that last lock:

| | When | Answer |
|---|---|---|
| A1 | The session has an accepted order; or this quote has an outcome; or it is no longer the session's latest revision; or it holds no recorded confirmation | For a request: the answer of D1 to D3. For the job and the sweep: nothing is done |
| A2 | The clock's reading minus the first-confirmation time is 120 seconds or more | `expired`. Final |
| A3 | The location or its restaurant is not active | For a request: 404, as M1-08 has it. For the job: a failed run, to be tried again. Nothing is recorded |
| A4 | The session's details version is not the one that was confirmed | `reconfirm`, with `changed` holding `details`. A new revision, a copy of this one, becomes the current one, and this one becomes superseded |
| A5 | M1-08's steps 5 to 9 | As M1-08 has them: a final refusal, `reconfirm` from step 7, or `accepted`. No limit is applied |

- **`expired` is final and is written once.** The quote takes the status `confirmation_expired`, the outcome `expired`, no reason, the clock's reading as its time and the confirmed contact number. The location's change counter rises by one. Nothing can accept it afterwards. The customer reviews the order again, which is a new revision with its own confirmation and its own 120 seconds.
- **Exactly 120 seconds is expired.** The comparison is "the reading minus the first-confirmation time is not less than the limit", on the database's clock, read after the location's lock. The reading is the actual present time, `clock_timestamp()`, and never the time the transaction or the statement began. A request that waited for a lock is judged by when it is finally decided.
- **What "never after the limit" means.** An order's `accepted_at` is that reading, so no order has an `accepted_at` 120 seconds or more after its confirmation was first received. Its commit follows by the time the writing takes, which the database's limit on the transaction bounds: what is left of the budget for a request, and the run limit for the job.
- **Expiry before a details change** (R6). A pending confirmation whose time has passed is `expired`, whatever happened to the details since.
- **A details change after the record** (A4) is the only case in which this task issues a revision. The confirmed version is never overwritten: a retry that names another version reaches D4, where the version it names is not read.
- **No old job accepts a newer revision.** A job, and a sweep, act on one quote by its identifier, and A1 stops them when it is no longer the latest.
- **An order already accepted stays accepted.** D1 comes first, at any time, as D-28 requires.
- **Everything else is M1-08's.** Pricing, the allergy rules, the hours, the limit on a large order, the order number, the copy of the lines and the amounts, isolation, and the rules of the data that forbid a second order.

### The record

The first transaction of a valid confirmation, after D7, in this order:

1. The location's state row is created on genuine first use and locked, as M1-08 has it. "History" now also means a quote that holds a recorded confirmation.
2. The clock is read. The location and its restaurant must be active, or the answer is 404.
3. **The contact number's limit** (R1). The count is that of "The limits" below. At the limit the answer is 429, and nothing is recorded.
4. The quote is given the clock's reading as `first_confirmed_at`, the session's details version as `confirmed_details_version` and the session's normalized number as `confirmed_contact_number`.
5. The job is written with `jobs::enqueue`: kind `complete_confirmation`, subject kind `quote`, the quote's identifier, due at once.
6. **The address's limit.** The caller takes the address's allowance, while the transaction is open. With none left the transaction rolls back and the answer is 429.
7. Commit.

- **The time is set once.** Steps 4 and 5 happen only when the quote holds no recorded confirmation. A repeat reaches D4 and writes nothing, so a retry never moves the time and never writes a second job.
- **A refusal here records nothing.** After a 404, a 429 or a failure, the quote, the session's last use, the job table and the counters are what they were.
- **The record fixes what was confirmed.** The details version and the number stored are the session's at that moment, which D5 has just shown to be the ones the request named.

### The limits

Decisions R1 to R4. M1-08's "The confirmation limits" stands, with these changes.

**What uses an allowance.** One allowance is used by each durable confirmation, when it is recorded, and by each final outcome that was never recorded, which in M1 is an allergy answer of yes or uncertain. Nothing else uses one: not a repeat, a `processing` poll, the job's run, the sweep, `incomplete`, or a `reconfirm` for a request that was stale when it arrived.

| | The contact number | The address |
|---|---|---|
| Counts | Quotes at this location, counted under the location's lock: those whose confirmation was recorded with this number later than the reading minus the window, and those with a final outcome, no recorded confirmation and this number as the number recorded on the outcome, decided later than the reading minus the window | As M1-08 has it, taken by the HTTP caller before the commit of the transaction that records the confirmation or the unrecorded outcome |
| Anchor (R4) | `first_confirmed_at` for a recorded confirmation. `decided_at` for an unrecorded final outcome | The address's own window |

- **Counted once, whatever follows** (R2). A recorded confirmation stays counted when it is accepted, refused, expired, sent back by step 7 or A4, or superseded by a cart change. Its own outcome is not counted again.
- **A known rollback of the first transaction returns the address's allowance,** and an unknown result of its commit keeps it, by M1-08's rule and its codes. A deadline that falls on that commit is an unknown result, whatever code comes with it.
- **A failure of the second transaction keeps everything:** the recorded confirmation, the job and the allowance. The job, or a repeat, completes it.
- **A repeat that the general limit on session requests refuses** is answered 429 before anything is read. The recorded confirmation and its job are untouched, and the job completes it.
- **The general limit stays, untouched,** as M1-08 has it.
- The number recorded is personal data, never returned and never logged. [M1-24](M1-24-customer-data-retention-and-deletion.md) decides how long it is kept.

### The response budget, and `processing`

Decision R7, with S2, S3 and the conditions K2 and K3.

- **One deadline.** It is the request's arrival plus the budget, which is 3000 milliseconds by default. Arrival is when the backend has the request's headers.
- **Every wait is inside it.** Each wait for a database connection is cut at what remains, the one that finds the location included. Each of the request's transactions is given what remains as a limit the database enforces, so that a wait for a lock, a slow statement and an idle transaction all end at the deadline, and they end in the database (S2). Less than one millisecond is no time: no transaction is begun with it, because a limit of zero would mean no limit. What runs outside a transaction, which is the reading of the body and the statement that finds the location, is bounded by the handler's own timer.
- **No limit may already be in force** (T1 to T5). A protected transaction is any that is given the database's limit: both transactions of a confirmation request, a job's run and each confirmation of a sweep. As the first thing it does, before the restaurant is set and before any other statement, it reads the `transaction_timeout` in force on its own connection.
  - **Zero:** it sets the limit for that transaction, once, to what remains of its deadline, and goes on. For a job's run that is the whole of the run limit, as S2 has it. The limit is never set a second time in one transaction, because the database would not arm it again.
  - **Anything else:** the connection is incompatible. The transaction is rolled back with nothing done, the connection is closed and never used again, and the work fails as "Exact values" has it. The positive value is left as it is.
  - **Every time.** The check is made in each protected transaction, on the connection that transaction holds, and never once for a connection or for the pool.
  - A transaction that is not protected is not checked, and is as it was.
- **Nothing is left running.** When the deadline passes, the transaction in flight has been ended by the database, or no transaction is open, or a commit is in flight, which the database alone completes or undoes. The handler never answers while a statement of its own is still waiting for a lock, unless the database has not reported within the grace below, and the connection is then closed.
- **A deadline that falls on a commit is an unknown result,** whatever the database reports for it. The handler stops waiting at the deadline and gives that connection up. For the record's commit the answer is the 503 below, with the address's allowance kept. For the attempt's commit it is `processing`. Check V1 records what the database's limit does to a slow commit, and this rule does not depend on it.
- **Before the record is durable,** a deadline is a technical failure: 503 `unavailable`, in the one error shape, with the one failure line a bare 503 has, whose kind is `status` and whose detail is `503`. It is retryable. That is also the answer when the deadline falls on the record's commit, and any other unknown result of that commit is answered as the failure it is. The address's allowance is then kept, by M1-08's rule. The failure line is the same whichever wait the deadline cut. At the defaults the pool's own wait is also three seconds, so either may end a wait for a connection first, and both answer 503 `unavailable`.
- **After the record is durable,** which means its commit succeeded in this request or D4 found it, a deadline is `processing`, with `retry_after_seconds` of 2. The request does not begin an attempt when no time remains: it answers `processing` at once.
- **`processing` is answered for the deadline only.** Any other failure of the attempt is answered as that failure, 500 or 503 with its failure line, and an unknown result of its commit before the deadline, such as a lost connection, is such a failure (S3). Neither `accepted` nor a refusal is ever answered unless its commit succeeded.
- **For an outcome that is never recorded,** D1 to D6, a deadline is the 503 above. There is no record to justify `processing`.
- **A repeat** of the same request reaches D4 and attempts again inside its own budget. It answers the outcome once one is recorded, by D1 or D2, and `processing` until then.
- **Two protections, one deadline** (K2). The database's limit ends the transaction in the database. The handler's own timer, set to the same deadline, ends the handler's wait. The handler waits for the database's report no longer than 250 milliseconds past the deadline, a configuration field, and then answers by the same rules and closes that connection.
- **A connection whose transaction was cut is never used again,** and nor is one found incompatible. The pool replaces it. No limit set for one transaction, and no restaurant's context, is ever seen by the next user of a connection.
- **The job, the sweep and the scheduled call have no response budget.** The job has M1-07's run limit, and the sweep its own limit.

**What each answer of C6 means** (K3).

| State | Answer | What is true |
|---|---|---|
| A failure known to be before the record | 404, 429, or 500 or 503 with its failure line | Nothing was recorded. The address's allowance is returned, by M1-08's rule |
| The result of the first transaction's commit is not known: the record's, or that of an outcome that is never recorded | 503 `unavailable` at the deadline, or the failure as it is | The confirmation, or the outcome, may be recorded, and for a confirmation its job with it. The allowance is kept |
| Recorded, and the decision pending | `processing`; or the failure as it is when the attempt failed for a known reason; or 404 when the location is no longer active; or 429 when the general limit refuses the repeat | The confirmation is durable. The request, a repeat, the job or the sweep decides it |
| The result of the attempt's commit is not known | `processing` at the deadline, or the failure as it is | The confirmation is durable. It may be decided |
| A known final outcome | `accepted`, `needs_staff`, `not_accepted` or `expired` | Recorded, and the same on every repeat |

- **A 500 or a 503 never says that no confirmation or order exists.** The first two rows cannot be told apart by the status, so a caller treats every 500 and 503 on C6 as "not known" and asks again.
- **The identity of a confirmation is the one it has:** the session, by its credential, and the revision named. A retry is the same request, sent again. A reconciliation is that request, or C7. No other key is added, and none is needed: D1 and D2 answer a decided confirmation, D4 finds a pending one, and the database allows one order for a quote and one accepted quote for a session.

### The completion job

Decision R8.

- **Written** in the record, as above.
- **Registered in the shared start-up,** `start_with`, after the configuration is read, beside whatever kinds the caller passes. The shipped program, the development program and the probe all run it. A caller that passes a kind of the same name stops the start.
- **What a run does.** It opens a transaction through the handle it is given, which is for the job's own restaurant and location, and makes the attempt for the quote that is its subject.

  | The attempt gives | The run |
  |---|---|
  | A1, nothing to do: the subject is gone, superseded, decided, or its session has an order | Succeeds |
  | `expired`, a final refusal, `accepted`, or `reconfirm` with its new revision | Commits, and succeeds |
  | A3, the location is not active | Fails with the code `location_inactive`. Nothing is recorded |
  | The state row is missing, or the cart cannot be priced | Fails with the code `cannot_decide`. Nothing is recorded |
  | A database failure, an unknown commit included | Fails as a database failure |

- **A failed run is tried again by M1-07's rules:** after 30, 60, 90 and 120 seconds, five attempts in all, and no sixth. The limit is not changed.
- **Whatever the job does, it is safe to do twice.** The attempt reads the current state first, and the database allows one order for a quote and one accepted quote for a session.
- **A run's transaction has the database's limit too** (S2), which is M1-07's run limit, and the check of T1 before it. On an incompatible connection the run fails as a database failure that means "unavailable", with nothing recorded, and is tried again by M1-07's rules. A run that is cut does not go on waiting in the database, with the session's row locked, past that limit.
- **A job that has used its attempts, or was abandoned, decides nothing more.** The sweep then makes the confirmation final when its time has passed.

### The expiry sweep

Decision S1, with the owner's conditions K1.

- **When.** In the scheduled call, `POST /internal/tick`, after that call's pass over the jobs, and only on a runner whose registry holds `complete_confirmation`. A runner without that kind sweeps nothing and asks the database nothing, as M1-07 has it for a pass. Not in the runner's own loop.
- **Job activity never keeps it from running.** A pass is bounded by M1-07's pass limit and run limit, and a call that finds another pass running returns from it at once. The sweep follows in either case, outside the pass's lock, and whatever the pass did, unless the pass failed because the database was unavailable. Two calls at once are safe by the quote's lock.
- **What it finds.** One database function, `public.overdue_confirmations`, returns at most 100 quotes, in the order of their identifiers and after the identifier it is given, that hold a recorded confirmation, have the status `current` and so no outcome, and whose first-confirmation time is at least the limit before the present. It returns the quote's, the restaurant's and the location's identifiers and nothing else. It is read-only, belongs to the resolver's role and runs with that role's rights, as `due_jobs` does.
- **What it does.** For each, one transaction for that restaurant and location, and the attempt, told to stop after A2. It records `expired`, or does nothing: at A1 when the quote is decided or superseded, and after A2 when its own reading of the clock is below the limit.
- **It can never accept.** Its attempt stops after A2, whatever the function found and whatever the clock says.
- **Exactly once.** The quote's lock and "an outcome is written only while the status is `current`" give one expiry, one rise of the change counter, and one `staff_callback` notice, which C7 works out from that one outcome.
- **It takes turns, so nothing holds the rest up for good.** The program keeps, in memory, the identifier of the last quote whose attempt a sweep finished, or that failed for a reason of its own, and the next sweep asks for the quotes after it. An attempt that an unavailable database or an incompatible connection ended does not move the mark, so the next sweep begins with that quote, as criterion 63 requires. This sentence was aligned at closure, on 2027-01-01, with the correction of the review's finding R1. When the function returns fewer than 100 and the sweep has attempted them all, the round is over and the next sweep starts from the beginning. A confirmation that fails every time is therefore tried once a round, and every other one is reached, however many fail. The mark is lost when the program restarts, which only begins a round again.
- **Its time limit.** A sweep begins no further confirmation once 30 seconds have passed since it began, a configuration field, and each confirmation's transaction is given what remains as the database's limit (S2). Less than one millisecond is no time, and no transaction is begun with it. A confirmation whose transaction is cut by the limit is a failed quote, with its line. It costs that one call, and the next call goes on after it.
- **An incompatible connection ends the sweep at once,** as an unavailable database does, and the call is answered 503. Nothing is expired on it.
- **A failure of one quote.** The quote is left for a later round, and the sweep goes on to the next. One `sweep_failed` line is written for it, as "Exact values" has it. After a sweep in which any quote failed, the call is answered 500, with the one failure line a failed request has. The expiries that call recorded stay. Only a failure that means the database is unavailable ends the sweep at once, and the call is then answered as a failed pass is today. A find that fails is answered as a failed pass is. When the pass itself failed, its failure is the call's answer, whatever the sweep then did.
- **What it needs to run** is what a job needs: a scheduled call. With none, nothing is swept, and a customer's own repeat still decides.
- **A state row that is missing where history exists** stops that one quote in every round, as it stops acceptance, until the row is put right by hand. It is seen in every round, by its line and the call's answer. The recovery runbook that M1-08 made a requirement before the first production deployment covers it.

### When an expiry is recorded

Condition K1. Two moments are different, and the data keeps them apart.

- **At 120 seconds a confirmation can no longer be accepted.** Nothing is written at that moment. From it, whoever decides the confirmation next can only record `expired`.
- **The expiry is recorded when someone decides it:** the customer's repeat, at once; the job's next run; or the sweep. `decided_at` is that moment, and is never worked out as the first-confirmation time plus 120 seconds. Until then C7 shows no outcome, and the order screen shows nothing.
- **The latency is the time between the two.** The scheduled call comes once a minute (ADR-0003).

| Situation | The expiry is recorded |
|---|---|
| The customer asks again | In that request |
| The job is still being tried | At its first run after the 120 seconds. Its runs follow a failure by 30, 60, 90 and 120 seconds, so at about three minutes after the confirmation, or at the next scheduled call if that is sooner |
| The job has failed for good or was abandoned, and fewer than 100 are overdue | By the next scheduled call: within about a minute of the 120 seconds, and the length of that call's pass, which M1-07 bounds |
| A backlog of more than 100 after an outage | 100 a call: a thousand take about ten minutes |
| Some fail every time | Each of them is tried once a round. The others are reached in the same number of calls, and one more for each call a waiting confirmation used up |
| A hundred or more fail every time, and the program restarts between every two calls | The mark is lost each time, so those after the first hundred are not reached until a program stays up for two calls. Each call is answered 500, and a customer's repeat still decides |
| No scheduled call arrives, the database is down, or its transaction limit is wrongly set | Not until they return. Nothing is accepted meanwhile, and a customer's repeat still decides once the database answers and the setting is right |

### C4, C5 and C7

- **C7 stays read-only.** It works nothing out from the clock. `last_outcome` gains `expired`. `notices` gains `staff_callback`, present exactly while the latest revision's recorded outcome is `expired`. A confirmation that is recorded and not yet decided shows `last_outcome` `null`.
- **C4 is unchanged.** While a confirmation is pending, the same cart is a repeat, and another cart built on the latest revision is a new revision. The pending confirmation then stays on the superseded quote, with its time, its job and its allowance, and nothing acts on it again. After an expiry, the same cart built on the expired revision is a new revision: the customer's deliberate review.
- **C5 is unchanged.** The details are not locked while a confirmation is pending, so a late allergy answer is always recorded, and A4 then sends the confirmation back.

### Stopping a program

M1-07's finding O4. A pass that the development program's stand-in began is not awaited when the program stops. With a real kind registered, a `job_failed` line could follow `stopped`.

- **When a program stops, a pass in flight is ended first.** The runner is told when the signal arrives, and not when the server has finished its requests, because a scheduled call in flight is itself a request. No job starts after the stop begins. The run in flight is cancelled and awaited. Nothing is recorded for it and no `job_failed` line is written for it. A stop ends a sweep in the same way: no further confirmation begins, the one in flight is cancelled, and no line is written for it. Only then is `stopped` written.
- **The stop keeps its bound:** five seconds under `make dev`, as M1-19 and M1-22 have it. It never waits for a run limit.
- **A job cut this way** keeps its claim until the claim expires, and is then taken again. Its attempt is counted, as M1-07 has it.
- This applies to every program, through the shared start-up.

### For the tasks that follow

- **The record, the attempt and the budget are one function in `ordering`,** which knows nothing of HTTP. The caller supplies the deadline and takes the address's allowance. M1-16's `confirm_order` calls the same function, and its `still_placing_order` is this `processing`.
- **M1-11's poll** reads an expired confirmation as a quote with the status `confirmation_expired` and its `decided_at`.

## M1-08's rules, as amended here

Decision R5. Each is a rule of [M1-08](M1-08-confirmation-and-acceptance.md), a completed task, that this task changes. Every other rule of M1-08 stands.

| M1-08's rule | From this task |
|---|---|
| "One transaction": the credential, the use of the session and the decision are one transaction, and a 500 records nothing at all | A valid confirmation takes two. A failure of the second leaves the recorded confirmation, the job, the allowance and the session's use of the first. A failure of the first still records nothing |
| Step 2 returns a recorded `needs_staff` or `not_accepted` | Also a recorded `expired` |
| One allowance is used when a final outcome is recorded (Q1) | When a confirmation is recorded, or when a final outcome that was never recorded is. A recorded confirmation's outcome is not counted again |
| The number's count reads recorded outcomes by `decided_contact_number` and `decided_at` | Recorded confirmations by `confirmed_contact_number` and `first_confirmed_at`, and unrecorded outcomes as before |
| The location and its restaurant are checked active immediately after the location's lock, before step 5 | In an attempt, expiry is decided first |
| `changed` holds `details` only from step 3, and no revision is issued for it (Q4) | Also from A4, with a new revision. Step 3, for a request that is stale when it arrives, is unchanged |
| The state row is created when the location has no quote with an outcome | And none with a recorded confirmation |
| C6 has five outcomes, `last_outcome` three, and `notices` two kinds | C6 has seven, `last_outcome` four, and `notices` three |
| `decided_contact_number` is the session's number when the outcome is recorded | For a recorded confirmation it is the confirmed number |
| The address's allowance is returned after a failed commit unless the failure is a lost connection or carries no code | And kept when the deadline fell on the commit, whatever code comes with it |
| One reading of the clock serves the hours, the pickup time, the limit's window and what is stored (F4) | A recorded confirmation has two. The record's reading is its first-confirmation time and the limit's window. The attempt's reading is the expiry, the hours, the pickup time and what is stored |
| A session's latest revision is `current`, `accepted` or `not_accepted` | Or `confirmation_expired` |
| A recorded final outcome raises the change counter by one: `accepted`, `needs_staff` and `not_accepted` (F5) | And `expired` |

**One rule of M1-18 is amended too** (T3). Its failure lines give, for the kinds `database` and `unavailable`, PostgreSQL's code, `pool_timeout`, `io` or `none`. From this task they may also give `timeout_setting`, for the kind `unavailable`. M1-07's `job_failed` line and this task's `sweep_failed` line take the same value. A job's note does not: the job table allows a note only PostgreSQL's code, `pool_timeout`, `io` or `none` after the kind, so the note is `unavailable:none`. That is a named exception, for this one detail, to M1-07's form of a note, which is the kind, a colon and the detail, and the table's rule requires it. The table's rule is not changed, and no inherited assertion changes.

## Exact values

These are P-8's values for this task, approved by the owner on 2026-12-31 (K6). Money, text, identifiers and instants follow the rules C1, C2, C4 and C6 already use.

**Setting.** A missing one takes its default, and a value outside its range stops the start.

| Setting | Default | Range | Meaning |
|---|---|---|---|
| `CONFIRMATION_RESPONSE_BUDGET_MS` | `3000` | 100 to 60000 | The response budget of a confirmation request, from its arrival |

The names a development command accepts become twenty-eight. It is added in `dev/local.sh`, in `NAMES` in `backend/tests/tooling.rs`, in `.env.example` and, at closure, in the README.

**Configuration fields, not environment names** (R11).

| Field | Value |
|---|---|
| The confirmation's limit | 120 seconds |
| `retry_after_seconds` | 2 |
| The sweep's time limit | 30 seconds |
| How long the handler waits for the database's report past the deadline | 250 milliseconds |

The most confirmations one sweep takes, 100, is fixed in the lookup function. A job's five attempts are M1-07's.

**C6, the two new answers,** each with status 200. M1-08's five are unchanged, field for field.

| Outcome | Body |
|---|---|
| `processing` | `outcome`; `retry_after_seconds`, the whole number 2 |
| `expired` | `outcome` |

**C6, the new failure.** 503 `unavailable`, in the one error shape, when the deadline passes before the record is durable. It carries `Cache-Control: no-store` and the cross-origin headers, like every answer of the group.

**C3 and C7.**

| Field | Value |
|---|---|
| `last_outcome.outcome` | Also `expired`, with `reason` `null` and `order` `null` |
| `notices` | Also `{ "kind": "staff_callback", "text": … }`, with the plan's wording: "Simulated: staff would be asked to call the customer. Nothing was created." In this order when more than one could be present: `call_restaurant`, `staff_callback`, `allergy_alert` |

**The job.**

| | Value |
|---|---|
| Kind | `complete_confirmation` |
| Subject kind, and subject | `quote`, and the quote's identifier |
| Delay | None |
| Failure codes | `location_inactive`, `cannot_decide` |

**The `sweep_failed` event.** The seventh operational event, written at every `LOG_LEVEL`, once for each confirmation whose transaction failed in a sweep.

| Field | Value |
|---|---|
| `time`, `level`, `event` | As every line. `event` is `sweep_failed`. `level` is `warn` for the kind `unavailable`, and `error` for every other |
| `quote_id` | The quote's identifier |
| `kind` | `error`, `database` or `unavailable` |
| `detail` | For `error`, the fixed code `cannot_decide`. For `database` and `unavailable`, what a request's failure line gives |

Never in this line: a name, a number, an allergy answer, a cart, an amount, an error's message or statement text. M1-18's list applies in full.

**An incompatible connection** (T3). A protected transaction that finds a `transaction_timeout` other than zero in force.

| Where | What is answered or recorded |
|---|---|
| C6, in either of its transactions | 503 `unavailable`, in the one error shape, with `Cache-Control: no-store`. One failure line, of the kind `unavailable` and the detail `timeout_setting`. In the first transaction nothing is recorded and no allowance is used. In the attempt the recorded confirmation, its job and its allowance stay |
| A job's run | A failed run, as a database failure. One `job_failed` line, of the kind `unavailable` and the detail `timeout_setting`. The job's note is `unavailable:none`, because the job table's rule for a note has no place for the new word, and that rule and the statement that records a run are unchanged. The attempt is counted, as M1-07 has it, and the pass does not fail for it |
| A sweep | One `sweep_failed` line for the quote it had begun, of the kind `unavailable` and the detail `timeout_setting`. The sweep ends. The call is answered 503, with its one failure line, of the same kind and detail |
| The connection | The transaction is rolled back, and the connection is closed and replaced by the pool. No setting is changed |

**On a connection opened while the setting is wrong, nothing protected is done:** no order is accepted and no expiry is recorded, a confirmation that reaches a transaction there is answered 503, and work that is not protected goes on. A default changed under a running program does not reach the connections already open: they still read zero and go on, correctly, with their limit enforced. Refusals that come and go therefore mean that a default was changed while the program ran. **Once it is put right,** a connection opened while it was wrong is still incompatible: each is closed by the first protected transaction that meets it, so up to the pool's size in further refusals follow, or none after the program is started again. Recorded confirmations are then decided as after any outage: by a repeat, by a job that still has attempts, or by the sweep.

The message is the fixed word `timeout_setting` and nothing else: no value of the setting, no statement text and no name of a role or a database. The body of the 503 is the one every `unavailable` has.

**Database values.**

| Where | Values |
|---|---|
| `quote.status` | Also `confirmation_expired` |
| `quote.outcome` | Also `expired` |
| `quote.outcome_reason` | Null for `expired` |

### Worked examples

Each is on a session at `all-hours` that is otherwise complete, with cart B as revision 1 and details version 1: one Chana Masala, subtotal 999, tax 94, total 1093.

| Case | Result |
|---|---|
| C6, revision 1, details 1 | `accepted`, order `001`. The quote holds a first-confirmation time, the details version 1, the number, and one job, which the next scheduled call marks done |
| The same C6 again | `accepted`, the same order. One job, one allowance |
| The record is made and the attempt is held past the budget | `processing`, with `retry_after_seconds` 2. The quote holds its record and no outcome |
| The same C6 after the hold is released | `accepted`, order `001` |
| No further request, and a scheduled call | The job makes the order, `001`, and is done |
| The record is made, the stored time moved back by 121 seconds, then C6 | `expired`. The quote is `confirmation_expired`. The change counter is one higher. C7 shows `last_outcome` `expired` and the notice `staff_callback` |
| The same, then C6 again, a scheduled call, and C6 a third time | `expired` each time. One outcome, one rise of the counter |
| The same, then C4 with cart B built on revision 1, and C6 for revision 2 | A new revision, and `accepted`, order `001`, with a first-confirmation time of its own |
| The record is made, the stored time moved back by 100 seconds, then C6 | `accepted` |
| The record is made, then C5 changes the name, then C6 naming revision 1 and details 1 | `reconfirm`, changed `details`, with revision 2, a copy of revision 1. Revision 1 is superseded and still holds details version 1. On another session, the same with C6 naming details 2 gives the same answer |
| The same C6 again, naming revision 1 | `reconfirm` by D3, with revision 2 and with `revision` in `changed`. No third revision |
| The record is made, the stored time moved back by 121 seconds, then C5 changes the name, then C6 | `expired` |
| The record is made, the job's row set to failed with five attempts, the stored time moved back by 121 seconds, and two scheduled calls with no request | After the first call the quote is `confirmation_expired` and the counter is one higher. The second changes nothing |
| An allergy answer of `yes`, then C6 | `needs_staff`, `allergy`, as M1-08. No first-confirmation time and no job |

### Time in tests

As M1-08: no request, setting or caller supplies the time. The exact boundary is a pure function of two instants and the limit, unit-tested just below, exactly at and just above 120 seconds. A request is tested by moving the stored first-confirmation time back by a fixture, by 121 seconds for an expiry and by 100 for an acceptance, so that no test depends on a second passing or not passing.

## Database changes

One migration, with the schema snapshot and the query metadata regenerated and committed. It widens two rules and adds three optional columns, so the program M1-08 leaves keeps working while it is applied. Check V4.

**`quote`, changed**

| Column | Type | Rule |
|---|---|---|
| `first_confirmed_at` | `timestamptz` | Null, or when a valid confirmation was first recorded |
| `confirmed_details_version` | `integer` | Null, or the details version that confirmation confirmed. Not below 0 |
| `confirmed_contact_number` | `text` | Null, or the session's normalized number at that moment, in the session's form |
| `status` | `text` | The rule now also allows `confirmation_expired` |
| `outcome` | `text` | The rule now also allows `expired` |

- The three new columns are all null or all set, whatever the status.
- A `confirmation_expired` quote has the outcome `expired`, no reason, a decision time, a decided number and a first-confirmation time. No other status has the outcome `expired`.
- M1-08's rules for the other statuses are unchanged. An `accepted` or `not_accepted` quote may hold a recorded confirmation or none.
- An index on the location, `confirmed_contact_number` and `first_confirmed_at`, over the rows that hold a recorded confirmation, for the count.
- An index on the identifier, over the rows that hold a recorded confirmation and the status `current`, for the sweep. M1-08's rule already gives a `current` quote no outcome.

**The function `public.overdue_confirmations(older_than interval, after uuid)`.** It returns a table of `quote_id`, `restaurant_id` and `location_id`: at most 100 rows, in the order of the quote's identifier, for quotes that hold a recorded confirmation and the status `current`, whose `first_confirmed_at` is not later than the present minus `older_than`, and whose identifier is greater than `after` when one is given. It is stable, runs with its owner's rights, has the fixed search path of `due_jobs`, belongs to the resolver's role, and may be executed by the application's role alone. It returns no time, no status and nothing of a customer's.

**What the roles may do.**

| Role | Table | Granted |
|---|---|---|
| The application's | `quote` | Beside M1-08's: update on `first_confirmed_at`, `confirmed_details_version` and `confirmed_contact_number` |
| The resolver's | `quote` | Select on `id`, `restaurant_id`, `location_id`, `status` and `first_confirmed_at`, and a policy for reading, as `job` has. Nothing else, and no column that holds a customer's data |

No delete anywhere. The data design's list of justified exemptions gains this function, as a sixth.

**Inherited assertions that change.** Five, and no other.

1. `backend/tests/isolation/catalogue.rs`: the exact assertion of what the application's role may update on `quote` gains the three columns.
2. `backend/tests/isolation/catalogue.rs`: `quote` joins the tables that have a policy for the resolver's role, and the exact list of what that role may read gains the five columns of `quote`.
3. `backend/tests/isolation/catalogue.rs`: the exact list of functions gains `overdue_confirmations`, with its two arguments as the catalogue prints them, and with what the test already requires of a lookup function.
4. `backend/tests/tooling.rs`: `NAMES` gains the one setting. No assertion in that file changes.
5. `backend/tests/foundation/carts/safety.rs`, `rollback_restores_everything`. After the 500 it asserts today that every row is what it was. For its kinds "statement" and "commit", where the failure is in the writing of the order, that one assertion becomes five: no order, no order line, no order event and no state counter moved; the quote's lines and its stored amounts are what they were; the quote has no outcome and is still `current`; the quote holds its recorded confirmation and one job is pending; and the session's use of the first transaction is recorded. Everything else in the test stays: the 500, its one failure line, the order `001` after the rule is removed, the second session refused at a limit of one, and the control.

**Two changes to a test's setup, which are not assertions.**

- `backend/tests/foundation/carts/races.rs`, `simultaneous_limits_and_sliding_window`: the fixture that moves one quote's `decided_at` back by eleven minutes also moves its `first_confirmed_at` back by the same, because the count now reads that time. The assertion after it, that the next confirmation is accepted, is unchanged.
- `backend/tests/foundation/carts.rs`, `setup`: the program is started with the response budget raised, so that no inherited test of a held lock depends on finishing inside three seconds.

Nothing else inherited changes. In particular M1-07's tests of the scheduled call, the runner and the job table keep their assertions: their runners do not hold the kind, so they sweep nothing, and `outage_reports_once_then_loop_recovers` still sees a runner with no kind ask the database nothing. `recorded_number_and_location_scope` moves `decided_at` back on an accepted quote that now holds a first-confirmation time, and no rule of the data forbids that. Check V4 shows it before anything is built.

**Transactions and locks.** The order of locks is unchanged: the session, then the quote, then the location's state. The job's own row is locked only by the runner, in transactions of its own.

| Who | Transactions |
|---|---|
| C6, a valid confirmation | The record: session, quote, state; D1 to D7; the limits; the write; the address's allowance; commit. Then the attempt: session, quote, state; A1 to A5; write; commit |
| C6, a repeat | The first transaction ends at D4 and commits the session's use. Then the attempt |
| C6, anything else | One transaction, as M1-08 |
| The job, and the sweep | The attempt alone, in a transaction for the quote's own restaurant and location |

## Files this task may change

| File | Change |
|---|---|
| One new file in `db/migrations/`, `db/schema.sql`, `backend/.sqlx/` | The columns, the widened rules, the indexes, the function, the grants, the snapshot and the metadata |
| `backend/src/ordering.rs` and the files under `backend/src/ordering/`, with new files beside them | The record, the attempt, the expiry, the job's function and the sweep |
| `backend/src/http/sessions.rs`, `backend/src/http/limit.rs`, and new files beside them | The two transactions, the budget, the two answers, C7's additions |
| `backend/src/http.rs` | The scheduled call's sweep. Nothing else |
| `backend/src/db.rs`, `backend/src/db/tests.rs` | The find of overdue confirmations, what a deadline on a connection and on a transaction needs, and their tests |
| `backend/src/jobs.rs`, `backend/src/jobs/store.rs`, `backend/src/jobs/tests.rs` and the files under `backend/src/jobs/tests/` | Ending a pass at a stop, the note for the one new detail, telling the scheduled call whether a kind is registered, the database's limit on a run's transaction, and the tests of M1-07's O2. No change to claiming, recording, the attempts or the limits |
| `backend/src/lib.rs` | Registering the kind, and the order of a stop |
| `backend/src/config.rs` | The one setting and the four fields, with their tests |
| `backend/examples/development.rs` | Only what the stop needs |
| New test files under `backend/tests/`, and unit tests in the files above | This task's tests |
| `backend/tests/isolation/catalogue.rs`, `backend/tests/tooling.rs`, `backend/tests/foundation/carts/safety.rs` | The five named changes |
| `backend/tests/foundation/carts/races.rs`, `backend/tests/foundation/carts.rs` | The two named changes of setup |
| `backend/tests/tooling/` | A test for the script's cleared names, by M1-07's O2 |
| `backend/tests/support/`, and the existing test roots | Additions only, and a line that declares a new test module |
| `dev/local.sh`, `.env.example` | The one name and its placeholder. Nothing else |

Nothing else. In particular: no change to `backend/src/pricing.rs` or `backend/src/menu/`, no new crate or crate feature, no seed change, nothing under `frontend/`, and no workflow. `README.md` and the design documents are updated by Claude Code at closure, from Codex's report.

## Out of scope

- Creating a callback request. It is M2: in M1 the staff callback is shown and nothing is created.
- A "failed order acceptance" text. Texts are simulated in M1-14.
- The page. It first confirms, and handles `processing` and `expired`, in M1-10.
- The order screen's poll and its notices (M1-11).
- The telephone's confirmation (M1-16), and the telephone grace of D-14.
- Payments, and the longer limits that apply to them in M3.
- Any change to M1-08's pricing, allergy, hours or large-order rules, to the order number, or to the job runner's claiming, attempts and limits.
- The recovery runbook for a missing ordering-state row. It stays required before the first production deployment.
- A check of the setting when a program starts. The check is made in each protected transaction (T2). A refusal to start would be earlier, and is not part of this task.

## Acceptance criteria

**The record**

1. A valid confirmation gives the first row of "Worked examples": the order, and on the quote a first-confirmation time, the confirmed details version, the confirmed number and one `complete_confirmation` job for that quote. The first-confirmation time is not after the order's `accepted_at`.
2. The time is set once. The same request again, twenty at once among them, leaves one first-confirmation time, byte for byte, and one job.
3. Nothing that is not valid records a time or a job: an existing order, a recorded outcome, a stale revision, a stale details version, each missing prerequisite, and an allergy answer of `yes` and of `uncertain`. Each answers as M1-08 has it.
4. A refusal in the first transaction records nothing: a 404 for a location made inactive while the request waits, a 429 from each limit, and a failed commit each leave the quote, the job table, the session's last use and the counters as they were.

**The attempt, the job and the sweep**

5. **The request stopped after the record.** With the record made and no further request, a scheduled call's job completes the confirmation with the result the request would have reached, for each of: an order; a final refusal by the hours and by a staff item; `reconfirm` after a price change, with its new revision; and `expired`. The job is `done` after one attempt.
6. **A job with nothing to do** succeeds and changes no row but its own: for a quote already accepted, already refused, already expired, superseded, and one whose session has an order on a later revision.
7. **No old job accepts a newer revision.** With the record made on revision 1, a cart change making revision 2, and a scheduled call: no order, revision 2 is untouched, and the job is `done`.
8. **A failed run is tried again and still gives one order.** With a rule added to the test's own database that refuses the first event once, the first run fails as a database failure, the job is pending with one attempt, and after its due time is moved back a second run makes the order.
9. **A location that is not active.** The job's run fails with `location_inactive` and records nothing. With the stored time then moved back by 121 seconds, the next run records `expired`.
10. **Exhausted attempts.** With the job's row failed after five attempts and the stored time moved back by 121 seconds, a scheduled call's sweep records `expired` with no request from the customer. A second call changes nothing.
11. **An abandoned claim.** With the job claimed at its fifth attempt and that claim expired, a scheduled call marks the job `abandoned`, as M1-07 has it, and its sweep records `expired` once the time has passed.
12. **The sweep never accepts.** With a job failed for good and the stored time moved back by 100 seconds, a scheduled call leaves the quote undecided. Moved back by 121, the next call records `expired`. No order exists at any point.
13. **The sweep is bounded and goes on.** With 101 overdue confirmations whose jobs have failed for good, one call expires 100 and the next the last. With one of them at a location whose state row is missing, the others are expired after two calls, that one stays, the call that met it is answered 500 with one failure line, and one `sweep_failed` line holds its identifier, the kind `error` and the detail `cannot_decide`.
14. **The function finds only what is overdue and pending,** across restaurants, and returns three identifiers and no other column. Given an identifier, it returns only the quotes after it. A confirmation that is decided, superseded, not recorded or younger than the limit is not returned. The application's role, under its policy, still reads no other restaurant's quote.

**Expiry**

15. Every expiry row of "Worked examples" holds. `expired` is recorded with the status, the outcome, no reason, the clock's reading and the confirmed number.
16. **The boundary.** The pure function answers "not expired" one microsecond below 120 seconds, and "expired" exactly at and one microsecond above.
17. **Judged after the lock.** With the record made, the stored time moved back by 119 seconds and the location's state row held until the request is seen waiting and two seconds have passed on the database's clock, the answer after release is `expired`. The test waits on the database's clock, not on a fixed delay.
18. **Final.** After an expiry, no request, job or sweep makes an order from that revision, and each C6 for it answers `expired` with the same `decided_at`.
19. **A new confirmation after an expiry** has a time of its own and can be accepted.
20. **Expiry before a details change,** and **a details change before the hours:** the two rows of "Worked examples", and with the record made, the details changed and the hours removed, the answer is `reconfirm` with `details`.

**A details change after the record**

21. The two details rows of "Worked examples" hold. The new revision's lines and amounts equal the old one's, value for value. The old revision is superseded and keeps its confirmed details version, its time and its number.
22. **A mismatched retry never replaces the confirmed version.** With the record made for details version 1, C6 naming versions 0, 2 and 2147483647, with the details unchanged, each gives the decision and leaves `confirmed_details_version` at 1.
23. **No loop** (K4). Confirming the new revision with the current details version records a fresh confirmation, with its own time, its own allowance and that details version, and is accepted in that one request, with no further `reconfirm`. The order holds the changed name.

**The budget and `processing`**

24. **`processing`.** With the budget at 500 milliseconds and the writing of the order held by a lock, C6 answers `processing` with `retry_after_seconds` 2, inside the budget plus a stated margin. The record is durable, and no order exists.
25. **Nothing is left running.** After that answer, and with the lock still held, the database shows no session of the application waiting on, or holding, a lock of this task's tables.
26. **After `processing`,** with the lock released, the same request answers `accepted`. With no further request, the lock released and a scheduled call, the job makes the order.
27. **Several waits inside one budget.** With the session's row held for 300 milliseconds and then the writing of the order held, at a budget of 500, the answer still comes inside the budget plus the margin.
28. **Before the record, a deadline is a failure.** With the session's row held past the budget, a new confirmation answers 503 `unavailable`, with one failure line of the kind `status`. Nothing is recorded, and no allowance is used: with the address's limit at 1, the same confirmation is afterwards recorded.
29. **Unrecorded outcomes never answer `processing`.** An allergy answer of `yes` held past the budget answers 503.
30. **The wait for a connection is inside the budget.** With every connection of the pool held, C6 answers 503 inside the budget plus the margin, and not after the pool's own wait.
31. **A failure of the attempt is answered as the failure.** With the rule that refuses the first event, and separately with a deferred rule that makes the attempt's commit fail, C6 answers 500 with one failure line, and the recorded confirmation, the job and the allowance stay.

**The limits**

32. **Counted at the record, once.** With the number's limit at its default, five recorded confirmations with one number are each counted whether they end accepted, expired, sent back by a price change, sent back by a details change or superseded by a cart change, and a sixth is 429 with no job written.
33. **A 429 never becomes an order.** After that 429, with the window then moved past and a scheduled call, no order exists and the quote holds no recorded confirmation.
34. **A repeat, a poll and the job use nothing.** With the address's limit at 1: a confirmation is recorded and answers `processing` twenty times; the job completes it; and a second session is refused at the limit, so one allowance was used.
35. **A refused repeat revokes nothing.** With the record made and the general limit on session requests then reached, the repeat is 429, the record and the job are what they were, and a scheduled call makes the order.
36. **A known rollback of the first transaction returns the address's allowance.** With the address's limit at 1 and a rule that makes the first transaction's commit fail, C6 answers 500 and records nothing. With the rule removed, the same confirmation is recorded and accepted. A control without the rule shows a second session refused.
37. **An unrecorded outcome is still counted,** as M1-08's tests have it, and requests at once still cannot exceed what is left: M1-08's `only_new_final_outcomes_count`, `recorded_number_and_location_scope` and `simultaneous_limits_and_sliding_window` pass, the last with its fixture moving both times.

**C7 and the cart**

38. C7 is read-only: after any C7, every row but the session's last use is what it was, with a pending confirmation, an overdue one and an expired one. An overdue, undecided confirmation shows `last_outcome` `null`.
39. C7 gives `last_outcome` and `notices` exactly as "Exact values" has them after an expiry, and no `staff_callback` once a new revision exists.
40. After an expiry, the same cart built on an older revision is `stale` and writes nothing, and built on the expired revision it is a new revision.

**Stopping, and a real stop**

41. **A real stop while the request is in flight.** With the built program, the record made and the attempt held by a lock, the process is killed. After the lock is released and the orphaned session has gone, no order exists. A new process on the same database, and a scheduled call, make the order, `001`, once.
42. **A real stop while the job runs.** With the job claimed and its run held by a lock, the process is killed. After release there is no order and the job is pending with one attempt and a live claim. With the claim's expiry moved back by a fixture, a new process and a scheduled call take the job again, as its second attempt, and make one order. With the stored time moved back by 121 seconds instead, the result is `expired` and no order.
43. **`stopped` is last.** With the development program, a job's run held by a lock and an interrupt: the program ends inside five seconds, `stopped` is its last operational line, and no `job_failed` line is written for the run that was cut. The same with a sweep's transaction held in place of a run: the program ends inside five seconds, `stopped` is last, and no `sweep_failed` line is written.

**The carried findings**

44. **M1-07's O2, four cases.** A failure recorded against a claim that has expired changes nothing. A second runner that found a job before its fifth attempt began does not mark it `abandoned` while that attempt's claim is live. Each of the four names the script clears at its start is shown cleared. With no secret configured, the scheduled path refuses a call with the header present, absent and sent twice.
45. **M1-07's O3.** This task's tests of a pass live under `backend/tests/` and drive it through `POST /internal/tick`. Nothing in `jobs` is made public for them.
46. **M1-08's O1.** In a race held on the location's state row, a confirmation refused for an allergy answer of `yes` has a `decided_at` later than the clock the holder read before releasing the row.
47. **M1-08's O2.** A new unit test refuses, by name, a value of 0 and a value above the range for each of `CONFIRMATION_ADDRESS_LIMIT`, `CONFIRMATION_NUMBER_LIMIT`, `CONFIRMATION_LIMIT_WINDOW_MS` and `CONFIRMATION_RESPONSE_BUDGET_MS`. No inherited test is edited for it.
48. **M1-08's O4.** C6 with no cookie, and with another location's cookie, answers 401 with no `Set-Cookie` header.

**The database, isolation and the log**

49. The grants are exactly the table's. The database itself refuses: a first-confirmation time with no confirmed details version or no number; an `expired` outcome on a status other than `confirmation_expired`; and a `confirmation_expired` quote with a reason, or with no first-confirmation time.
50. The migration applied to a database that holds M1-08's quotes and orders changes none of them, and M1-08's program still answers C4, C5, C6 and C7 against it.
51. A job and a sweep act only inside their own restaurant and location: with pending confirmations at two restaurants, each is decided in a transaction of its own restaurant, and neither reads the other's rows.
52. With a confirmation recorded, completed by the job, expired by the sweep, failed in a sweep and answered `processing`, the captured log holds no name, no number, no allergy answer and no body. A failed run's `job_failed` line holds only M1-07's fields.
53. Every answer of C6, the two new ones and the 503 included, carries `Cache-Control: no-store`, and from the allowed origin the two cross-origin headers.

**Earlier work**

54. Every one of the 247 backend and 60 frontend tests that pass on `main`, 307 in all, is present by name and passes, with no assertion changed but the five named and no setup changed but the two named.
55. `backend/src/pricing.rs`, `backend/src/menu/` and the seed files are unchanged. In `backend/src/jobs/store.rs` the statements that claim and record are unchanged.
56. The report states, for each bullet of D-28 in the data design's "The life of an unpaid confirmation", whether M1 now implements it, and where.

**A request, the job and the sweep at once**

57. With a recorded confirmation that is overdue, its job due and the session's row held, a C6 and a scheduled call are both seen waiting and are then released: one `expired`, one rise of the change counter, no order, and the C6 answers `expired`. The same with a confirmation that is not overdue: one order, `001`, the job `done` after one attempt, and the C6 answers `accepted`. With an overdue confirmation whose job has failed for good, two scheduled calls at once give one `expired` and one rise of the counter.

**The owner's conditions**

58. **Nothing holds the rest up for good** (K1). With 101 overdue confirmations at a location whose state row is missing, and one more, made later, at another location: the second scheduled call expires that one. Each call that met a failing confirmation is answered 500. The third call tries the failing ones again, and none of them is ever expired or accepted.
59. **The sweep's time limit.** In a test inside the package, with the limit shortened and the session's row of the first overdue confirmation held: the call answers inside the limit and a stated margin; that confirmation is not expired, and no session of the application is left waiting on it in the database; and the next call, with the row still held, expires the confirmations after it. And with the first confirmation's row held for half the limit and then released, and the second's held throughout, the call still answers inside the limit and the margin, the first is expired and the second is not: the second's transaction was given what remained, and not the whole limit. The margin is shorter than that half. A call in which a confirmation's transaction was cut is answered 500, and one `sweep_failed` line holds that quote's identifier.
60. **Job activity never keeps the sweep from running.** With a pass in flight, held by a job that waits, a scheduled call does not wait for that pass, and its sweep expires an overdue confirmation whose job has failed for good.
61. **Connections.** After a transaction the database ended at the deadline, and after one that committed, the pool returns to its size, and the next transaction on each of its connections shows a `transaction_timeout` of zero and no restaurant set. The session whose transaction was cut is not among the pool's connections.
62. **A deadline that falls on a commit** (K3). With the address's limit at 2 and a deferred trigger, in the test's own database, that makes the record's commit slower than the budget: C6 answers 503, and the address's allowance is not returned. The trigger is then removed, and the test reads whether the record exists. It shows the allowance kept by the branch it is in: where the record exists, one more session is accepted and the next is refused; where it does not, the session after this one's repeat is refused. If it does, the same request answers `accepted` with one job and one order. If it does not, the same request records it and answers `accepted`, with one job and one order. The same for the attempt's commit: C6 answers `processing`, and with the trigger removed the same request then answers `accepted` with the one order. At no point are there two orders or two jobs.

**The owner's amendment**

63. **A limit already in force is refused** (T1, T3, T4). With a positive `transaction_timeout` set for the application's role in the test's own database before the program's connections are opened, in one run shorter than the response budget and in another longer:
    - **A new confirmation** answers 503 `unavailable` with one failure line of the kind `unavailable` and the detail `timeout_setting`. The quote, the job table, the session's last use and the counters are what they were. No allowance was used: with the address's limit at 1, the setting removed and new connections, the same confirmation is accepted.
    - **A confirmation recorded beforehand,** with its stored time moved back by 121 seconds: a repeat answers the same 503, and the record, its job and its allowance stay. A scheduled call's job fails with one `job_failed` line of that kind and detail, one attempt and the note `unavailable:none`, and the pass itself does not fail. That call's sweep expires nothing, writes one `sweep_failed` line of that kind and detail, and the call is answered 503. With the setting removed and new connections, the next scheduled call records `expired`, once.
    - **Nothing is reset.** Afterwards the role's setting reads as the test left it. C7, which is not protected, answers throughout.
    - Every connection is incompatible in this test, so each refusal comes in a request's first transaction. A refusal in the attempt, after a first transaction on a good connection, is the same code, and is answered by the rule criterion 31 shows.
64. **Every use is checked** (T2). In a test inside the package, on a pool of one connection: a protected transaction that commits, and one that rolls back, are each followed by a protected transaction on the same connection that is permitted. The test then sets a positive `transaction_timeout` on that session. The next protected transaction is refused by the call that opens it, so that its caller runs no statement. Nothing is written, and its connection is closed: the one after it runs on a new session and is permitted. Nothing of the refused one is seen by the next user.

## Failure scenarios

1. **The request dies after the customer confirmed.** The job completes it. Criteria 5 and 41.
2. **The application stops while the job runs.** The job is taken again, and there is one order or an expiry. Criterion 42.
3. **The backend is down for ten minutes after a confirmation.** Expired, and no order. Criteria 10 and 15.
4. **An order is made from a confirmation older than 120 seconds,** by a request, a job, a sweep, or a request that waited for a lock. Criteria 12, 17 and 18.
5. **A confirmation is never made final** because its job failed for good or was abandoned and the customer never came back. Criteria 10, 11 and 13.
6. **Two orders, or two expiries,** from a request, a job and a sweep racing. Criteria 2, 5, 10, 18 and 57.
7. **A confirmation refused with 429 becomes an order later.** Criterion 33.
8. **A customer is refused, or a confirmation is lost, because a repeat was limited.** Criteria 34 and 35.
9. **A retry replaces the details the customer confirmed,** or an old job accepts a newer cart. Criteria 7 and 22.
10. **A customer is told the order was placed, or refused, when the backend does not know.** Criteria 28, 29 and 31.
11. **A request gives up and its work goes on in the database,** holding the session's lock. Criteria 25 and 27.
12. **An allergy answer given after the confirmation is lost.** The details are never locked while a confirmation is pending, and the confirmation is sent back. Criterion 21.
13. **One restaurant's sweep or job touches another's.** Criteria 14 and 51.
14. **The staff callback notice appears twice, or never.** Criteria 10, 15 and 39.
15. **A `job_failed` line follows `stopped`,** or a stop waits for a run. Criterion 43.
16. **A customer's number or name reaches a log.** Criterion 52.
17. **Confirmations that can never be decided keep every later one from expiring,** or one that waits uses up every sweep. Criteria 58 and 59.
18. **A busy job table keeps expired confirmations from being made final.** Criterion 60.
19. **A 500 or a 503 is taken to mean that no order was placed,** when the commit's result was not known. Criterion 62, and M1-10's page.
20. **A limit set for one transaction, or one restaurant's context, reaches the next user of a connection,** or the pool runs short after sessions were ended. Criterion 61.
21. **The database, the role or a session carries a transaction limit of its own,** so that the deadline is not enforced, or a transaction is ended early, while the setting reads as the one asked for. Criteria 63 and 64.

## Feasibility checks

Codex runs these before implementing, in disposable copies with their own database, and removes them afterwards. Each can be run on `main` as it is, with a disposable prototype where the table says so. A check that meets its stop condition stops the work and is reported.

| # | Check | Expected | Stop if |
|---|---|---|---|
| V1 | **Codex's first step, run again as revised** (K7, and T1 to T8). As the role the application really runs as, with a disposable prototype of the check and the setting, inside a transaction opened as the application opens one. (1) **Zero at the start permits the work:** the transaction is ended at the limit asked for, for a wait on a held row, a slow statement, an idle transaction and a commit slowed by a deferred trigger. (2) **The ending is observed, and not read:** a second session finds the row free at the limit, whatever the setting reads back. (3) **A positive limit at the start is found and refused,** when it comes from the database's default, from the role's default in that database, and from a setting made on the session, each with a value shorter and one longer than the limit asked for: before the restaurant is set and before any other statement, with nothing written, and with the value left as it was, which for the two defaults is read from a new session. (4) **A connection used again is checked again:** on a pool of one, a protected transaction that committed and one that rolled back each leave the connection reading zero at its next check, and a connection given a positive value on its session between two uses is refused at the second. (5) **The pool and isolation:** after a transaction that was cut and after a refusal, the connection is replaced, the pool returns to its size, the next user sees no limit and no restaurant, and another restaurant's rows stay unseen. (6) **A known rollback and an unknown commit:** a statement's error keeps the connection and nothing written; for the slow commit, whether it committed is recorded. (7) **The job:** a run under M1-07's run limit is still one failed attempt, and the kind of its line is recorded. Whatever of the first run's measurements is used again is named, with the files it depended on | Each of (1) to (7) as stated. The driver's error for a transaction the database ended can be told from a lost connection | A connection that reads zero at the start is not ended at the limit asked for, in any of the four cases; or a positive limit in force is not found, on a first use or a later one; or a refusal leaves anything written, a restaurant set, or the value changed; or the pool does not recover; or a refused connection cannot be closed and is handed out again; or the handler cannot tell a transaction the database ended from a connection lost before it, by the error or by its own deadline. There is no fallback: the owner then decides |
| V2 | The wait for a connection cut at a deadline shorter than the pool's own wait, with every connection held | The wait ends at the deadline, and the pool hands out connections normally afterwards | The pool is left short of a connection, or the wait cannot be cut |
| V3 | With a disposable job kind whose run waits on a held row: start the built program, make a scheduled call, kill the process, release the row, move the claim's expiry back, start a new process and make a scheduled call | The orphaned session writes nothing and goes away. The job is taken again as its second attempt. No fixed delay is needed | The orphaned session commits anything, or holds its lock past a deadline, or the harness cannot start a second process on the same database |
| V4 | A prototype of the migration, the two transactions and the sweep, run against the 307 inherited tests | Only the five named assertions and the two named setups differ. M1-07's tests of the scheduled call pass with the sweep after the pass, `outage_reports_once_then_loop_recovers` among them | Any other inherited assertion fails |
| V5 | A prototype of `overdue_confirmations`, with its second argument, its policy and its grants: called as the application's role with quotes at two restaurants, and the catalogue test's three expectations | It returns identifiers of both restaurants and no other column. The application's role still reads only its own restaurant's quotes directly | It needs a wider grant than the five columns, or to return more than the three identifiers, or the application's role gains a read it did not have |
| V6 | Twenty C6 at once on one quote, with the pool at 10 and two transactions each, with the budget raised and at its default | Raised: twenty answers of `accepted` and no 503. At the default: record how many answer `processing`, and that each later answers `accepted` | Any 500, or a 503 with the budget raised |
| V7 | The development program with a disposable job kind whose run waits on a held row, and an interrupt | The program ends inside five seconds, `stopped` is last, and no `job_failed` follows | The stop needs the run limit, or cannot end the run |
| V8 | A deferred rule in a disposable database that makes the commit of the first transaction fail after the job row was written | The driver reports a database error with PostgreSQL's code, the job row is gone, and the allowance is returned by M1-08's rule | The job row survives a failed commit |

## Required tests

- **Integration, with the database and the built program:** every worked example, the criteria of the record, the attempt, the job and the sweep, the limits, the database's rules and the log. A pass is driven through `POST /internal/tick` with a `TICK_SECRET` of the test's own.
- **Unit:** that `timeout_setting` is the one new detail a failure may give; the boundary of the limit; the decision's order, with a case for each line of D1 to D7 and A1 to A5 and for each pair that could both apply; the setting's range and the four of criterion 47; the cases of criterion 44 that belong inside `jobs`.
- **Concurrency:** criteria 2, 17, 24 to 30, 46, 57 and 59 to 62, by holding a row or a table until the request is seen waiting, with a deadline and never a fixed delay.
- **A real process:** criteria 41, 42 and 43.
- **Inherited tests** keep their names and their assertions, but for the five named changes.

**Limits and the budget in tests.**

- M1-08's "Limits in tests" stands.
- A test that is not about the budget starts the program with the budget raised, as `setup` now does.
- A test about the budget sets it, states its margin, and is never satisfied by a fixed delay.
- A test that needs a job to run makes the scheduled call itself. After one accepted call the runner's own loop also runs for five minutes, so a test that needs the job not to run starts a program with no `TICK_SECRET`.

## Verification

The steps are those of `AGENTS.md`, "Development workflow".

- **While implementing,** Codex runs the feasibility checks, focused tests as it builds, and `make check` once before it hands off. It does not run the final verification.
- **The final verification, once,** by `$verify-task M1-09`, after Claude Code's static review has passed: on an exact export of the reviewed candidate, in a cleared environment with a disposable database, `make db-up`, `make migrate`, `make prepare` and `make check`. Then, by hand with `curl` over the local HTTPS and the development program: a confirmation answered `accepted` at the default budget, and its job marked done by the stand-in's call; a confirmation whose stored time is moved back, expired by the next call with no request; and C7 showing the notice. Its report gives the candidate's tree, the commands and their real output, the table of cases with each expected and actual value, the result of each feasibility check, each equivalent technique, the count of tests by program against the 247 and 60 inherited, and for every row whether it was run or reused.
- **Four kinds of evidence, kept apart in every report:** the inherited tests; the tests this task adds; the feasibility checks; and the deliberate faults.
- **The gate is not run again** by the review, by the acceptance review or by the closure. The closure requires the implementation commit's tree to equal the verified tree. This task completes no plan checkpoint, so no independent gate is owed.
- **After a correction,** Codex runs focused regression tests and the checks the correction affects, Claude Code rechecks, with independent reinspection because every part of this task is a sensitive boundary, and the final verification is run on the corrected candidate.
- **Evidence is used again only while what it depends on is unchanged,** by the rule in `AGENTS.md`. "Definition of done" names what each demonstration depends on.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition:

- **Criterion 56's table** is in the report.
- **Each fault below is shown once,** in a disposable copy with that one change, to fail a named test, beside a passing control. None is committed. Each is owed by the final verification. Codex may show one earlier, while it implements, and then records it in its implementation record with the SHA-256 of every file it depends on.

| # | Fault | Where the change is made | Caught by criterion |
|---|---|---|---|
| 1 | The first-confirmation time written again by a repeat | `ordering` | 2 |
| 2 | A second job written by a repeat | `ordering` | 2 |
| 3 | A time or a job recorded for a confirmation that is not valid: for an allergy answer of yes, and for a stale details version | `ordering` | 3 |
| 4 | The record and the job written in different transactions, so that one can exist without the other | `ordering` and the handler | 4 and 36 |
| 5 | The job's kind not registered in the shared start-up | `backend/src/lib.rs` | 5 |
| 6 | A job that acts on the session's latest revision in place of its own quote | `ordering` | 7 |
| 7 | A job that makes an order for a quote that already has an outcome, with the database's rules removed in the copy | `ordering` | 6 |
| 8 | Expiry compared with "more than" in place of "not less than" | `ordering` | 16 |
| 9 | Expiry judged by a time read before the location's lock, or by the transaction's start | `ordering` | 17 |
| 10 | Expiry not checked by the job, so that a late run accepts | `ordering` | 5 |
| 11 | A recorded `expired` decided again on a repeat, raising the counter twice | `ordering` | 15 and 18 |
| 12 | The change counter not raised by an expiry | `ordering` | 15 |
| 13 | The details change checked before the expiry | `ordering` | 20 |
| 14 | The confirmed details version replaced by the one a retry names | `ordering` | 22 |
| 15 | A details change after the record answered `reconfirm` with no new revision | `ordering` | 21 |
| 16 | The sweep left out of the scheduled call | `backend/src/http.rs` | 10 and 11 |
| 17 | The sweep's attempt allowed to go on past the expiry check, with the function in the copy finding confirmations younger than the limit | `ordering`, and the function in the copy's migration | 12 |
| 18 | The sweep stopping at the first quote it cannot decide | `ordering` | 13 |
| 19 | The function returning a decided or a superseded quote | The copy's migration | 14 |
| 20 | The number's limit applied in the attempt and not in the record | `ordering` | 33 |
| 21 | A recorded confirmation counted again at its outcome | `ordering` | 32 |
| 22 | An allowance used by a repeat or by the job | `ordering` and the handler | 34 |
| 23 | The address's allowance kept after a known rollback of the first transaction. Returned after a failure of the second | The handler, `backend/src/http/limit.rs` | 36 and 31 |
| 24 | `processing` answered before the record is durable | The handler | 28 |
| 25 | `processing` answered for an outcome that is never recorded | The handler | 29 |
| 26 | The request giving up by dropping its work, with no limit in the database | The handler, `backend/src/db.rs` | 25 |
| 27 | The budget given whole to each transaction, so that two waits pass it | The handler | 27 |
| 28 | The pool's wait left outside the budget | `backend/src/db.rs` | 30 |
| 29 | `accepted` answered when the attempt's commit failed | The handler | 31 |
| 30 | C7 working `expired` out from the clock, or writing | The handler | 38 |
| 31 | `staff_callback` shown for a refusal, or kept after a new revision | The handler | 39 |
| 32 | `stopped` written while a run is in flight. A `job_failed` line written for a run cut by a stop | `backend/src/jobs.rs`, `backend/src/lib.rs` | 43 |
| 33 | A sweep or a job opened for another restaurant than its quote's | `ordering` | 51 |
| 34 | The confirmed number written to a log line | The handler | 52 |
| 35 | An expiry written without the check, under the quote's lock, that the quote is still `current` and undecided | `ordering` | 57 |
| 36 | Every sweep starting from the beginning, with no mark kept | The sweep | 58 |
| 37 | A sweep with no time limit of its own. Each of its transactions given the whole limit | The sweep | 59 |
| 38 | The sweep run inside the pass's lock, or skipped when another pass is running | `backend/src/http.rs`, `backend/src/jobs.rs` | 60 |
| 39 | The limit set for the session in place of the one transaction | `backend/src/db.rs` | 61 |
| 40 | A deadline on the record's commit treated as a known rollback, with the allowance returned. A deadline on the attempt's commit answered as an acceptance or a refusal | The handler | 62 |
| 41 | A `sweep_failed` line holding the confirmed number | The sweep | 52 |
| 42 | The check left out, so that the limit is set over a positive one. A positive limit reset to zero in the transaction before the limit is set | `backend/src/db.rs` | 63 |
| 43 | The check made once for a connection, and not in each protected transaction | `backend/src/db.rs` | 64 |
| 44 | An incompatible connection returned to the pool | `backend/src/db.rs` | 64 |

**What each demonstration depends on.**

- **A fault** depends on the source file it changes, on the test file that catches it, and on the inputs that all of them share: this task's migration, `db/schema.sql`, `backend/.sqlx/`, `backend/Cargo.toml`, `backend/Cargo.lock`, `backend/src/config.rs`, `backend/src/db.rs`, the seed files under `dev/` and `backend/tests/support/`. A correction that changes none of a fault's files leaves its record usable. One that changes a shared input means every fault is shown again.
- **The real stops of criteria 41 and 42** depend on `backend/src/lib.rs`, `backend/src/jobs.rs`, `backend/src/jobs/store.rs`, the files under `backend/src/ordering/`, the session group's files under `backend/src/http/`, `backend/src/db.rs` and this task's migration.
- **The stop of criterion 43** depends on `backend/src/lib.rs`, `backend/src/jobs.rs`, `backend/examples/development.rs` and `dev/local.sh`.
- **The run by hand** depends on those and on `backend/src/http.rs`.
- **A feasibility check** is made before implementing and is not repeated, unless the library or the file it examined changes.
- **No observation by the owner is required.** No page confirms an order until M1-10.

## Pending after this task

- **M1-10** has the page confirm, ask again after `processing` at the interval the answer gives, and offer a review after `expired`.
- **M1-11** shows a refused and an expired confirmation of the last 30 minutes in the poll, from the quote's status and `decided_at`.
- **M1-14** records the simulated acceptance text. The staff callback notice exists from this task.
- **M1-16** calls the same function for the telephone, and answers `still_placing_order` for `processing`.
- **[M1-24](M1-24-customer-data-retention-and-deletion.md)** decides how long the confirmed number is kept, with the two numbers M1-08 left.
- **M2** creates the real callback request after a failed confirmation, and the text that tells the customer.
- **Before the first production deployment:** the recovery runbook for a missing ordering-state row, which also unblocks a confirmation the sweep cannot make final, the check of Google's signed token on the scheduled call, without which nothing is swept, and check V1 repeated on Cloud SQL, because it is made locally here, with the prerequisite of T1: that the `transaction_timeout` in force for the application's role in the application's database there is zero. At closure the README says that a development database must set none.

## Carried from earlier closures

- **M1-07's O2, O3 and O4** are taken here, as criteria 44, 45 and 43.
- **M1-07's request that a real stop be evaluated** is met by criteria 41 and 42, with the claim's expiry moved back by a fixture (R10).
- **M1-08's O1, O2 and O4** are taken here, as criteria 46, 47 and 48.
- **What M1-08 leaves:** a `locked` cart or details request records no use of the session; the settings a development command accepts are twenty-seven; and the baseline is 247 backend and 60 frontend tests, 307 in all.

## Completion

**Completed, and accepted by the owner, on 2027-01-01,** on the acceptance review's verdict, "ready with minor issues". This section records the outcome. When the task was closed, the text above this section was changed in two places only: the status line, and the sentence on the sweep's mark under "The expiry sweep", which the owner asked to have aligned with criterion 63.

- **Specification commits:** `4c887e28b01218019fda5f53ef4d1a79f0314a4a`, "docs: approve M1-09 durable confirmation and recovery", and `844e6a2868446bd5d6ee852874ca0be3eeae7866`, "docs: amend M1-09 after V1 to require no inherited transaction timeout". Both were local on `main` and are published with this task's branch.
- **Implementation commit:** `59868c15c3ab8c7df86a2eed5b2176ed9d72a8a4`, "feat(ordering): make confirmations durable with a completion job and an expiry sweep (M1-09)", on the branch above. Forty-seven paths: twenty-three changed, twenty new and four deleted. Its tree is `252ee976d71ff44bbad296fa8899cc88be26b674`, which is the tree that was reviewed, verified and accepted, and its parent is the amendment commit.
- **What was built.**
  - **The migration,** `202612310002_confirmation.sql`: three optional columns on `quote`, all null or all set; the status `confirmation_expired` and the outcome `expired`, under the widened rule; an index for the number's count and one for the sweep; the update grant on the three columns for the application's role; and the function `overdue_confirmations`, owned by the resolver's role, with a read policy and five column grants on `quote` for that role. No delete anywhere.
  - **The decision,** in `backend/src/ordering/acceptance.rs`: one function for the request, the job and the sweep, in the order D1 to D7 and A1 to A5. The record writes the time, the details version, the number and the job under the three locks, after the number's limit. The attempt reads the clock after the location's lock, and expiry is decided before the active check and before a details change.
  - **The request,** in `backend/src/ordering/confirmation.rs` and `backend/src/http/sessions.rs`: the two transactions under one deadline, which is the arrival plus the budget; `processing` only when the record is durable; 503 before that; and a deadline on a commit treated as an unknown result.
  - **The job and the sweep,** in `backend/src/ordering/recovery.rs`. The kind `complete_confirmation` is registered in the shared start-up. The sweep runs in the scheduled call after the pass, outside its lock, takes up to 100 overdue confirmations by turns, can only expire, and has a limit of 30 seconds.
  - **Protected transactions,** in `backend/src/db.rs`. Each first reads the `transaction_timeout` in force on its own connection. Zero lets it set its own limit, once. Anything else is refused as `unavailable` with the detail `timeout_setting`, with nothing written, and the connection is closed. A connection whose transaction was cut, or that was dropped unfinished, is closed and never used again.
  - **Stopping.** The runner is told when the signal arrives. A pass and a sweep in flight are ended and awaited before `stopped` is written, and no failure line is written for what was cut.
  - **C7** gains `expired` in `last_outcome` and the notice `staff_callback`, and stays read-only.
  - **One setting,** `CONFIRMATION_RESPONSE_BUDGET_MS`, in the configuration, the example settings, the script and the tooling test, and four configuration fields. The names a development command accepts are twenty-eight.
  - **The seventh operational event,** `sweep_failed`, and the one new failure detail, `timeout_setting`.
  - **Thirty-eight tests:** twenty-five in the new file `backend/tests/foundation/durable.rs`, twelve unit tests and one tooling test.
  - Nothing under `frontend/`, `backend/src/pricing.rs` or `backend/src/menu/`, no seed change, no new crate or feature, and no workflow. In `backend/src/jobs/store.rs` nothing changed.
- **The carried findings are closed here.** M1-07's O2, O3 and O4 by criteria 44, 45 and 43. M1-08's O1, O2 and O4 by criteria 46, 47 and 48. A real stop of the process is shown by criteria 41 and 42.
- **Independent review, by Claude Code with the `architecture-reviewer`, in three rounds.**
  - **The full static review failed,** on four required findings, none Critical or High. R1, Medium: after a sweep ended on an unavailable or incompatible connection, the next scheduled call skipped the confirmation it had begun. R2, Low: a failed find of the sweep was answered 500 where a failed pass is answered 503. R3, Low: one clause of criterion 64 and one of criterion 23 were executed by no test. R4, Low: deliberate faults 21 and 28 could not fail the tests named for them. Two optional findings, O1 and O2.
  - **The first recheck** found R1 to R4 and O1 corrected, each with a regression test, and raised O3: the recovery test of criterion 63 could fail when the runner's own loop opened a connection before the role's setting was removed.
  - **The second recheck** found O3 corrected, and raised O4. It passed with minor issues: no required finding, and O2 and O4 open, both advisory.
  - Every correction was inspected again independently, as this task requires.
- **Runtime verification by Codex, once,** on 2027-01-01 from 07:25 to 08:15 UTC, on an exact export of the candidate tree, in a cleared environment, with no build output at entry and database projects of its own.
  - **All 64 acceptance criteria, the 21 failure scenarios, the 8 feasibility checks and the 44 deliberate faults were supported. Every one was run, and none was reused.**
  - **The gate,** `make db-up`, `make migrate`, `make prepare` and `make check`, passed once, with 285 backend tests (89 in the library, 11 development, 121 foundation, 13 isolation, 16 menu and 35 tooling) and 60 frontend tests, none failed, ignored, skipped or filtered.
  - **All 307 inherited tests are present by name.** Thirty-eight are new. The inherited differences are the five named assertions and the two named setups, and no other.
  - **The migration** was applied to a database that held an order made by M1-08's program, built from the base commit. Six tables were unchanged, the three new columns were null, and that program answered C4, C5, C6 and C7 before and after. All 251 exported files were byte for byte the same after each generator, the schema snapshot and the query metadata among them.
  - **Check V1, with the real guard:** a transaction that began with no limit was ended at the limit asked for, with `25P04`, for a wait on a held row, a slow statement, an idle transaction and a slow commit. A lost connection gave `57P01`. A positive limit from the session, the database's default and the role's default, each shorter and longer than the one asked for, was refused at entry and left as it was.
  - **By hand,** with `curl` over the local HTTPS and the development program: a confirmation answered `accepted` at the default budget, and its job was marked done by the stand-in's call; a recorded confirmation whose stored time was moved back by 121 seconds was expired by the next call with no request; and C7 then showed `expired` and one `staff_callback` notice.
  - **Twenty confirmations at once** on one quote gave twenty answers of `accepted` and no `processing`, with the budget raised and at its default.
  - **Each fault** failed its named test for its intended reason in a disposable copy, beside a restored passing control. Fault 21 was made as a second count.
  - **The table of D-28's twelve clauses** is in the report, by criterion 56.
- **No observation by the owner was required.**
- **Acceptance review by Claude Code, on 2027-01-01.** It validated the evidence and ran nothing. The report's review digest was the digest of the review on disk. The candidate tree in the report, the tree of the export that was verified and the tree rebuilt from the checkout are one value, the tree above, and the 47 change lines were identical.
- **No gate at closure.** The staged index and then the implementation commit were each required to have the candidate tree, and did. This task completes no plan checkpoint.
- **Failures and retries.** No failure of the gate. Four mistakes of the verification's own harness were corrected and excluded, with no change to the candidate: a probe that the driver refused to compile with dynamic statement text; two wrong inputs in the script of the run by hand; one fault fixture that did not compile; and one fault variant that was too broad.
- **The owner's decisions at acceptance, on 2027-01-01.**
  - **The candidate tree is accepted,** and one message authorized the closure: both commits, the push of the task branch with the two specification commits beneath it, and one pull request. No other task's file gains a note.
  - **The regression baseline for later tasks** is 285 backend and 60 frontend tests, 345 in all.
  - **The two verification limits are accepted.** They are the first two under "Limitations" below.
  - **O2 and O4 are deferred,** as the table below has them.
  - **The four equivalent implementation techniques are recorded here,** and the sentence on the sweep's mark is corrected.
  - **Check V1 repeated on Cloud SQL stays required before the first production deployment,** with the recovery runbook. "Pending after this task" and the plan's section 8 hold both.
- **Limitations.**
  - **Local only.** Every timing, and PostgreSQL's behaviour under the limit, was observed on one Apple Silicon Mac, on macOS, with PostgreSQL 18.7 in Docker. Nothing here establishes the behaviour of Cloud SQL.
  - **The runtime report lists the equivalent verification techniques, and not the implementation's.** The four the review identified are recorded here. A protected transaction is begun, committed and rolled back by statements on a pool connection that the transaction owns, in place of the driver's transaction type. That connection is closed when its guard is dropped unfinished. The request's arrival time is taken in the limit's layer, where the headers are first held. And a transaction that the database ended is recognised by the code `25P04`.
  - **The verification's own equivalents,** each declared by Codex: checks V3 and V7 used the real completion job in place of a disposable kind; stored times and claims were moved by fixtures; and a slow commit was made by a deferred trigger.
  - The timed assertions have margins on the wall clock, of 200 to 250 milliseconds.
  - No browser sent a confirmation. M1-10 observes it when the page first confirms.
  - The verification claims no isolation of the whole environment from the network, and no readiness for a cloud environment.
- **Publication.** On 2027-01-01 the owner authorized pushing this branch, with the two specification commits beneath it, and opening one pull request into `main`. The task is published on its branch by that pull request, and the owner merges it in GitHub.

### Deferred, and when each returns

By the owner's decision of 2027-01-01. Neither blocks this task. Each is an optional, advisory finding of the review.

| Item | What it is | Returns |
|---|---|---|
| O2 | A protected transaction that fails for an ordinary reason, such as `location_inactive` or `cannot_decide`, is dropped without a rollback, so its connection is closed: up to 100 reconnections for each scheduled call while an ordering-state row is missing. Correctness is not affected | If reconnections are seen to matter in operation |
| O4 | The recovery test of criterion 63 asserts that every session it ends was alive when it was signalled. A session of the test's own that was already closing could be gone by then, and fail the test for no fault of the code | If that assertion ever fails |
