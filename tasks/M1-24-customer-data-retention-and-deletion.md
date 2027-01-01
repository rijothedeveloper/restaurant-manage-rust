# M1-24: Customer data retention and deletion

Status: Draft. Not authorized for implementation. Created on 2026-12-28, by the owner's decision at the review of M1-06 and M1-23. **It must be complete before any real customer's data is processed.** This file fixes the task's scope and the rules it inherits. Its exact contracts, columns, grants and worked cases are written at its own pre-implementation review, when the tables it cleans exist. On 2026-12-28 the owner approved its place in the sequence, after M1-16 and before M1-17, and its estimate. Its open points stay open for its own review.

| | |
|---|---|
| Depends on | M1-07, for the job that runs it. M1-23, M1-08, M1-14, M1-15 and M1-16, for the tables and the kitchen note that hold what it removes |
| Place | After M1-16 and before M1-17, by the owner's decision of 2026-12-28 |
| Owner's decisions | The task itself, on 2026-12-28. The retention limits it applies are those of the security design's "Retention" section, approved provisionally in Phase 2D with decisions S-9 and S-18, pending legal verification |
| Checkpoint | None |
| Branch | `task/M1-24-customer-data-retention-and-deletion`. Not created |
| Estimate | Approved by the owner on 2026-12-28, as planning figures, and in the plan's totals from that day: founder 12 hours, between 9 and 18. Codex 10 to 14 hours of working time. Review about 4 hours |

## Objective

Remove a customer's personal details when their purpose has ended, on a schedule, without touching the record of what was ordered and paid.

For a customer, a name, a telephone number and an allergy answer are not kept longer than an order needs. For a restaurant, its order history, amounts and tax stay complete and exact. For LogicShades, what is kept and for how long can be shown, not assumed.

## References

- [security design](../docs/security/security-and-operations.md): section F, "Personal information" and "Retention", which holds every limit and rule this task applies; section G, "After a restore: the runbook"; decisions S-9 and S-18; "Outstanding verification", the legal row
- [data design](../docs/database/domain-and-data-design.md): section 5, and the fields each table holds
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 13, "The owner's second review of M1-06 and M1-23, on 2026-12-28"
- `tasks/M1-06-ordering-session-cart-details.md` and `tasks/M1-23-cart-management-and-customer-details.md`: neither gives the application's role a delete, and both leave removal to this task
- `tasks/M1-07-durable-jobs.md`: the jobs this task's work runs as

## What is already decided, and is not reopened here

These are the security design's rules, approved provisionally by the owner in Phase 2D. This task builds them and adds none.

- **The limits are limits, not targets.** Information is removed earlier when its purpose has ended.
- **No period is invented in this task.** Every period is one the security design already holds, each is a named setting, and each stays provisional until it has had legal review. Where the design names no period for something, this file says so under "Open points" and does not choose one.
- **Cleaning up personal details never removes financial evidence.** The cleanup blanks named personal fields on a record and leaves the record, its amounts, its history and its references.
- **The cleanup works from a fixed list of named fields and tables.** Nothing is removed that is not on the list.
- **It is decided by dates on the records,** not by a list of what was removed. Run twice, or run again after a restore, it reaches the same result.
- **A customer's deletion request** is honoured at once, unless something unresolved holds the record.
- **A restore brings removed details back,** so the cleanup is run again before a restored service is connected.

## Scope

### What is removed, and when

The periods are quoted from the security design's section F. The tables are M1's.

| What | Where, in M1 | Limit, approved provisionally | Afterwards |
|---|---|---|---|
| A session that nothing refers to, expired or abandoned, with its quotes and their lines | `ordering_session`, `quote`, `quote_line` | 7 days | Deleted |
| The pickup name and contact number of an order that was not accepted | The session, and the order's record where one exists | 30 days | Blanked. The record stays |
| The pickup name and contact number of an ordinary order, on the order and on its session | `customer_order`, `ordering_session` | 90 days after the order's business date | Blanked. The record stays |
| The caller's number | `call_record` | At most 90 days. What the 90 days are counted from, for a call with no order, is an open point | Blanked. The record stays, as the basis of usage |
| A kitchen note | The quote and the order, from M1-16 | 30 days | Removed. A mark stays that a note existed |
| Finished jobs and provider events | `job`, `provider_event` | 30 days | Deleted |
| Pairing codes and per-call values | `device`, `call_record` | One day after they expire | Removed |

- **The choice about texts.** M1-23 keeps it on the session, with its time, as the record of consent. The design keeps consent evidence, and its number, for 4 years after it ends, as a record of its own, which is M2's. What happens to the session's copy is an open point below, and until it is decided the cleanup does not touch it.
- **An allergy answer.** The design keeps, as part of the financial record, the fact that an allergy was flagged, that the warning was shown and who resolved it. It removes what a customer said about an allergy at 30 days. Which of those governs the one-word answer on a session is an open point below.
- **Not in M1's tables, and so not in this task:** callback requests, catering inquiries, consent evidence, opt-outs and suppressions, payments and their holds. Each arrives in M2 or M3, and the task that adds a table adds it to the fixed list. The design's required test, that no run of the cleanup can remove an opt-out in force, is written when opt-outs exist.

### Orders

- An order, its lines, its amounts and tax, its number, its times, its status history and the fact of an allergy warning are financial evidence. They are kept for 7 years (S-9, provisional) and are never edited before then.
- **This task must show that the cleanup leaves all of that byte for byte,** on an order whose personal fields it has just blanked.
- Removing a financial record at the end of its 7 years is not built here. No record can be that old for years. It is recorded under "Open points".

### Deletion and anonymization

- **Blanking** means the named field is set to no value, in place. A blanked order can no longer be tied to a person by LogicShades.
- **Deleting** means the row is removed, with the rows that belong only to it, in the order the references need.
- **A deletion request** for one customer's details is one operation that takes the records it names, blanks or deletes the personal fields at once, and records that it ran. In M1 there is no console, so how it is started is an open point.
- A session that is still within its life is never touched. The cleanup takes the session's lock, as every writer of a session does, so it never meets a request half way.

### Who may delete

- **The application's role is never given a delete on these tables.** The role that serves customers' requests cannot remove a record, whatever fault it has.
- The cleanup therefore needs its own, narrower way to write: delete on the temporary tables it empties, and update on only the named personal columns. The mechanism is an open point, with a recommendation.
- Every run works on one restaurant at a time, in a transaction opened for that restaurant, under its row-level policy. No statement spans restaurants.

### Backups

- A detail removed today can remain in an automated backup, and in the recovery log, for up to 7 days, and in a final backup for up to 30 days after an instance is deleted. Those periods are the security design's.
- Local development has no backup. This task builds the property a deployed environment relies on: the cleanup is decided by dates, so running it on a restored copy removes again whatever the restore brought back.
- Deletion requests are recorded so that they can be applied again after a restore. The record names records, not the details removed.
- The backup settings themselves, and the restore runbook's step, belong to M1-21 and the security design's section G.

### Auditability and verification

- **Every run leaves a record:** when it ran, for which restaurant, which limit it applied, and how many rows of each kind it blanked or deleted. It never holds a value it removed.
- **One check answers "is anything overdue?"** It reports every record that is past its limit and still holds a personal field, and reports none after a run. It is an acceptance criterion here and a step of the restore runbook.
- Nothing the cleanup writes to a log holds a name, a number or an allergy answer.

### Privacy and retention obligations

- **This task does not establish what the law requires.** The security design records that every retention limit, the privacy roles of the restaurant and of LogicShades, and whether allergy wording must ever be kept longer, need professional legal review before the first real order. That review has not happened, and no legal engagement is authorized.
- What this task does is make each period a setting, so that a reviewed period is a change of configuration and not of code.
- The task being built does not make real customer data permissible. The legal review is a separate precondition, and both are required.

## Out of scope

- Any M2 or M3 table: callbacks, consent, opt-outs, payments, holds.
- The privacy notice, the legal review, and any decision about what the law requires.
- Backup configuration, and the restore runbook's own text.
- A console for a restaurant or an administrator to start a deletion.
- Removing a financial record after 7 years.
- Logs. Their 30 days are the logging platform's setting, in M1-21.

## Acceptance criteria

Stated as outcomes. Their exact form, with literal dates and rows, is written at the task's review.

1. Each row of "What is removed, and when" is removed or blanked at its limit and not before, shown with records one day inside the limit and one day past it.
2. An order whose name and number were blanked is otherwise byte for byte what it was: lines, amounts, tax, number, times, history.
3. A session within its life, and one that an order refers to, is never deleted.
4. A second run changes nothing. A run interrupted part way, then run again, reaches the same end as one uninterrupted run.
5. A run for one restaurant changes nothing of another's.
6. The application's role still cannot delete from, or update a personal column of, any of these tables beyond what M1-06 and M1-23 granted.
7. The check for overdue records reports them before a run and none after.
8. A deletion request removes the named customer's details at once, and its record lets it be applied again to a copy of the database from before it ran.
9. Every run's record holds counts and no removed value, and the captured log holds no personal detail.
10. A period changed by its setting takes effect at the next run, and an invalid period stops the start.
11. Every backend and frontend test that passes on `main` when the task starts is present by name and passes.

## Failure scenarios

1. **The cleanup removes financial evidence.** Criterion 2.
2. **It removes a detail too early,** by a mistake about the business date or the time zone. Criterion 1.
3. **It deletes a session a customer is using, or one an order needs.** Criterion 3.
4. **It stops half way.** Criterion 4.
5. **It reaches another restaurant's records.** Criterion 5.
6. **The role that serves customers gains a delete.** Criterion 6.
7. **A restore brings removed details back.** Criteria 4 and 8.
8. **The record of what was removed becomes a copy of it.** Criterion 9.
9. **Nothing runs, and nobody knows.** Criterion 7.

## Required tests

Integration tests against the database, with stored dates moved, for every criterion. A test that the fixed list holds exactly the named fields and tables, so that adding a personal field without a rule fails. Concurrency: a run against a session that is being used.

## Open points, for this task's own review

Each needs a decision before the task can be approved. None is decided here. The owner required on 2026-12-28 that they stay open for this task's own pre-implementation review. One was answered by the owner that same day, the place in the sequence, and is kept in the table with its answer.

| # | Question | Recommendation |
|---|---|---|
| 1 | How the cleanup writes, since the application's role may not delete | A separate database role, used only by the cleanup, with delete on the temporary tables and update on the named personal columns. The role that serves requests then never gains a delete. It costs a second database credential in the settings and a second small pool. The alternative, functions that run with their owner's rights, changes the fixed list of database functions that M1-02's catalogue test protects |
| 2 | Which limit governs the allergy answer on a session | That it goes with the name and number of the same record, and never later. The security design does not name it, and legal review may say otherwise |
| 3 | The telephone number on a simulated text | The same limit as the order it belongs to |
| 4 | How a deletion request is started in M1, with no console | A development command, as pairing is in M1 (P-3), with the console's action in M2 |
| 5 | Where a run's record is kept | The audit table that M1-11 adds, if its form fits. Otherwise a table of this task's own |
| 6 | Removing a financial record after 7 years | A later task, before the first record can reach that age |
| 7 | The place in the sequence | **Decided by the owner on 2026-12-28:** after M1-16 and before M1-17. The review confirms that the dependencies still hold |
| 8 | What a call's 90 days are counted from when it led to no order | The call's own business date. The design counts from an order's |
| 9 | The session's record of the choice about texts, when the session is otherwise removed | Decided with M2's consent record, which is where the evidence is designed to live. In M1 every text is simulated and no real consent exists |

## Place in the sequence, and effort

**After M1-16 and before M1-17, approved by the owner on 2026-12-28.**

- By then every M1 table that holds a customer's details exists: the session and quote, the order, the simulated text and the call record. Placed earlier, the task would be reopened by each of those.
- M1-07's jobs, which run it, are built.
- M1-17's recovery tests and scenario suite can then include it, so the local milestone is not called complete without it.
- It is before M1-21, and before any environment that could hold a real customer's data.

**The alternatives.** Straight after M1-08, the first task with an order: sooner, and reopened three times. After M1-17, outside the local milestone, as a gate before the pilot: cheaper now, and the easiest to postpone, which is the risk the owner's decision is meant to remove.

**Effort, approved by the owner on 2026-12-28.** Founder 12 hours, between 9 and 18. Codex 10 to 14 hours. Review about 4 hours. It is one migration, one job, a second database role if the first open point is decided as recommended, and tests that move dates across five tables. The plan's realistic total rose by 12 hours, to 264. The task comes after checkpoint F, so no checkpoint moved.

## How this task moves

It is Draft. Its formal pre-implementation review runs when the tasks it depends on are merged, and writes the exact contracts. The owner then decides the open points and approves it. Codex implements on the branch above and reports. Claude Code reviews the changes and the evidence. The owner accepts. With the owner's authorization the branch is pushed, a pull request is opened and merged into `main`, and the task is closed.

## Carried from M1-23's pre-implementation review, on 2026-12-29

Recorded by the owner's decision, for this task's own review. It changes nothing in this task's scope, and nothing is decided here.

- **Superseded quotes accumulate until this task removes them.** M1-23 keeps every revision of a cart: each changed cart writes one `quote` row and its `quote_line` rows, and the application's role cannot delete them. They are part of a session's data. One address at the session limit of 60 requests a minute could write about 86,000 quotes in a day. M1-23 builds no cleanup, and M1-10 measures the requests a realistic order makes. This task's review decides whether superseded quotes need a limit of their own before the session they belong to is removed.

## Carried from M1-08's rewrite, on 2026-12-31

For this task's pre-implementation review. Nothing here changes its scope or its status. [M1-08](M1-08-confirmation-and-acceptance.md) was approved by the owner on 2026-12-31, and this applies once it is built. The owner approved the stored contact number subject to this task's requirements for keeping and removing it.

- **Two more places hold a customer's contact number.** A quote's recorded outcome keeps the normalized number it was recorded with, so that the limit on confirmations counts by it. An order keeps the pickup name and the contact number it was accepted with. This task's review decides how long each is kept, with the session's own.
- **The location's ordering-state row is never removed,** and an order refers to it. Removing an order's data must leave that row, and its counters, as they are.

## Carried from M1-09's rewrite, on 2026-12-31

For this task's pre-implementation review. Nothing here changes its scope or its status. [M1-09](M1-09-completing-a-confirmation.md) is Approved, by the owner on 2026-12-31, and this applies once it is built.

- **A third place holds a customer's contact number** (owner, 2026-12-31). A quote keeps the normalized number its confirmation was recorded with, in `confirmed_contact_number`, so that the limit on confirmations counts each durable confirmation once. It is written when the confirmation is recorded, which is before any outcome, and it stays on a quote that is later superseded or expired. This task's review decides how long it is kept, with the number on a recorded outcome and the name and number on an order.
- **A job row per confirmation.** Each durable confirmation writes one `complete_confirmation` job, whose subject is the quote. Removing a quote must account for it.
