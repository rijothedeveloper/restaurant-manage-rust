# M1-09: Completing a confirmation: the job and the 120-second limit

Status: Draft. Awaiting the owner's approval. Not authorized for implementation.

| | |
|---|---|
| Depends on | M1-08 |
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

None. The quote status confirmation expired is added by M1-08, with the quote's other statuses. It was first planned for M1-06, and moved on 2026-12-28, when the owner decided that a column or value only a later task needs is left to that task.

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
