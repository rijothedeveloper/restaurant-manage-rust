# M1-12: Order lifecycle and sold-out

Status: Draft. Awaiting the owner's approval. Not authorized for implementation. The plan's section 13, "Architecture changed on 2026-12-27", records what this task's own review must take from the WebSocket decision: every change of an order's status, and a cancellation, raises a notice in its own transaction. Nothing in this task has changed for it.

| | |
|---|---|
| Depends on | M1-11 |
| Owner's decisions | P-8 pending for this task. It is approved for M1-01, and on 2026-12-22 for the parts M1-18 and M1-03 use. Recorded in the plan's section 12. This task cannot be approved until P-8 is settled for the parts it uses |
| Checkpoint | None |
| Estimate | Founder 10 hours. Codex about 3 hours of working time. Review about 1 hour, more for a correction round. The founder's hours already include approving the task and reading the review. Codex's and the review's time are not founder hours and are not added |

## Objective

Let staff move an order from accepted to collected, one deliberate step at a time, and mark an item sold out, with two tablets never able to overwrite each other.

## References

- [interface design](../docs/api/interface-design.md): section 3, S3, S4, S5 and S10; its rules for `version`, `expected_version` and the four outcomes
- [data design](../docs/database/domain-and-data-design.md): section 5, the order's states and events; section 4, sold-out state
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2, the audit event for a sold-out change
- [delivery plan](../docs/product/mvp-scope-and-delivery-plan.md): release matrix C7, F4, B5

## Scope

- In `ordering`: the order's transitions as one function. Accepted to acknowledged; acknowledged to ready; ready to collected; and acknowledged to collected directly. Nothing else.
- S3 `POST /api/v1/screen/orders/{id}/acknowledge`, with an optional `pickup_minutes` of 5 to 180, counted from the moment of acknowledgement. Without it the pickup time stays the one the quote promised. S4 `.../ready`. S5 `.../collect`.
- Every action carries `expected_version`. The outcomes are `done`, `already_done` and `stale`, by the interface design's rule: when the order's last change was this same action, with the same values, from this same version, the answer is `already_done`; any other mismatch of version is `stale`, and carries the order as it now is. `blocked` is not reachable in M1.
- An action at the order's current version that is not a permitted step from its status is answered 409 with `invalid_transition`, and changes nothing.
- Each change appends an order event with the resulting version, raises the order's version by one, and raises the location's change counter, in one transaction.
- No status ever changes by itself.
- S10 `PUT /api/v1/screen/items/{id}/availability`, with `state` one of `available`, `sold_out_today` or `sold_out_until_restored`. In one transaction it takes the location's lock, makes the change, writes an audit event naming the device, and raises the change counter.
- Sold-out state takes effect everywhere at once: the menu marks the item (C2), a cart holding it has a problem (C4), and a quote holding it is not accepted (M1-08).

## Out of scope

- Cancelling an order, correcting a status, changing a pickup time afterwards, payment at collection, flags. All M2.
- Pausing ordering, rush levels, the readiness check. M2.
- The screen's page (M1-13).

## Database changes

No table. One migration grants the application's role updating on three columns of `menu_item` only: `sold_out_state`, `sold_out_business_date` and `updated_at`, which the data design requires a changed row to maintain. M1-03 leaves the table as reading (added on 2026-12-22, when M1-03 was corrected). The catalogue test's written list of privileges is extended by exactly that.

## Interface

Each request acts on an order or item of the device's own location. Anything else is 404.

## Acceptance criteria

- Each permitted transition succeeds with `done`, sets its time, and leaves one event with the right version.
- Every step not listed is refused with 409 and `invalid_transition`, and changes nothing.
- The same action sent twice with the same `expected_version` gives `done` and then `already_done`, and one event.
- An action with an older `expected_version` than the order's gives `stale`, and changes nothing.
- `pickup_minutes` on acknowledge sets the order's pickup time, a value outside 5 to 180 is a 400, and nothing else can set the pickup time in M1.
- An item marked sold out for today is available again after the business day ends, tested by passing the moment as a value.
- A sold-out change leaves an audit event, and an order action leaves an order event. Neither leaves the other.
- An order or item of the other location, or of another restaurant, gives 404.
- A second device that acknowledges with different pickup minutes is told `stale`, not `already_done`.
- Each changing request without the header `X-LS-Request`, or from another origin, is refused with 403.

## Failure and concurrency scenarios

- Two devices acknowledge the same order at the same moment: one `done`, one `already_done`, one event.
- One device marks an order ready while another collects it: the result is one of the permitted sequences, and the version never goes backwards.
- An item is marked sold out while a customer's confirmation is in progress: both take the location's lock. If acceptance is first, the order stands. If the change is first, the confirmation gives `reconfirm` with the `sold_out` problem.
- The answer to an action is lost and the screen sends it again: `already_done`.

## Required tests

- Unit: the table of transitions, every pair of states.
- Integration: each action and outcome; the pickup time; the sold-out effects on C2, C4 and confirmation; the two kinds of record; the 404s.
- Concurrency, each run repeatedly: two acknowledgements; ready against collect; sold-out against confirmation.

## Verification

`make check`, then take one order through to collected with `curl`, and mark an item sold out and back.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full.
