# M1-17: Recovery tests, scenario suite and demonstration

Status: Draft. Awaiting the owner's approval. Not authorized for implementation. The plan's section 13, "Architecture changed on 2026-12-27", records what this task's own review must take from the WebSocket decision: its recovery scenarios gain a lost connection, a restarted backend, a missed and a duplicate notice, an order accepted while a screen connects, and two screens at one location. Nothing in this task has changed for it.

| | |
|---|---|
| Depends on | M1-14, M1-16 |
| Owner's decisions | P-6 approved. Recorded in the plan's section 12. |
| Checkpoint | M1 is built and demonstrated locally |
| Estimate | Founder 16 hours. Codex about 4 hours of working time. Review about 1 hour, more for a correction round. The founder's hours already include approving the task and reading the review. Codex's and the review's time are not founder hours and are not added |

## Objective

Show, with repeatable evidence, that the whole of M1 works together and survives a restart, and give the owner a short, reliable way to demonstrate it. This is where the parts are proved as one product.

## References

- [delivery plan](../docs/product/mvp-scope-and-delivery-plan.md): exit criteria I1, and scope of M1
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): sections 1, 8 and 9; decision P-6
- [data design](../docs/database/domain-and-data-design.md): "Outstanding verification", the M1 rows
- [interface design](../docs/api/interface-design.md): section 9, failure scenarios

## Scope

- A scenario suite that uses only the public requests, the pairing tool and the simulated caller, from a menu to a collected order. At least ten scenarios by web, and at least ten by the voice operations.
- Between them the scenarios cover what the exit criteria name and a simulator can show: difficult dish names, modifiers, an unavailable item, the allergy question answered each way, an allergy disclosed after acceptance by web and by telephone, an order that is not accepted, a dropped call, and correct totals. They use the always-open and the always-closed restaurant, so that no result depends on the hour.
- Every scenario asserts the exit criteria that can be asserted locally: an accepted order holds exactly the confirmed items and options; its total is right to the cent; the same order by web and by telephone has the same items and total; no unsuccessful interaction leaves an order; and the allergy question was answered on every accepted order.
- A scenario with two restaurants active at once, asserting that neither sees the other's menu, sessions, orders or devices at any step.
- Restart tests: the application is stopped and started between a confirmation's two steps, while a job is claimed, and while a text is attempted. Each ends with exactly one order and at most one text.
- The commands and a script of about ten minutes that walks through checkpoints B to F, given in Codex's report. Claude Code adds them to `README.md` as "Demonstrating M1" during review.
- A list of the exit criteria, in the report: which are met locally, and which stay open because they need a real voice candidate or a real tablet. Claude Code records it in `HANDOFF.md` when M1 is accepted.

## Out of scope

- New behaviour of any kind.
- Fixing a defect found here inside this task. A defect is reported as a finding against the task that owns the behaviour, and fixed there.
- Load testing, measurement on a real tablet, interruptions and ambiguous requests, and anything else needing a provider.
- Declaring the delivery plan's M1 exit met. It is not, until real voice testing and the tablet test are authorized and done (P-6).

## Database changes

None.

## Interface

None.

## Acceptance criteria

- The suite runs inside `make check`, needs nothing outside the local machine, and passes three times in a row.
- Each of the twenty or more scenarios is named for what it shows, and the report lists them.
- Each restart test passes when run repeatedly.
- **Manual:** the owner can follow the script on a clean checkout and reach every checkpoint.
- The list of open exit criteria is explicit, and matches the plan's section 8.

## Failure and concurrency scenarios

- A scenario fails only sometimes: it is treated as a defect in the product or the test, investigated, and reported. It is not retried until it passes.
- A restart test shows two orders or two texts: a Critical finding against the owning task.

## Required tests

- End to end: the scenario suite, and the two-restaurant scenario.
- Integration: the three restart tests.

## Verification

`make check`, three times.

**Manual, by the owner:** the demonstration script from the README, start to finish, as the acceptance of M1's local build.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full.
