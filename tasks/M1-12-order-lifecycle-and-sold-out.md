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

No table. **Corrected on 2026-12-31,** when M1-08 was rewritten and the owner left each column to the task that first needs it: this task's migration also adds to `customer_order` the times an order was acknowledged, made ready and collected, and grants the application's role updating on its `status`, `pickup_at` and those three times, beside the `version` that M1-08 grants. It adds to `order_event` the device as an actor, beside the session M1-08 has, with exactly one of the two on an event, the actions of an order's steps, and what each set. M1-08 creates both tables with the four statuses and without those columns. The exact columns, rules and grants are written at this task's own review. One migration grants the application's role updating on three columns of `menu_item` only: `sold_out_state`, `sold_out_business_date` and `updated_at`, which the data design requires a changed row to maintain. M1-03 leaves the table as reading (added on 2026-12-22, when M1-03 was corrected). The catalogue test's written list of privileges is extended by exactly that.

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

## Carried from M1-08's rewrite, on 2026-12-31

For this task's pre-implementation review. Nothing here changes its status.

- **The notice.** The status line above says that every change of an order's status raises a notice in its own transaction. From the owner's decision of 2026-12-31 this task raises the change counter in that transaction, and the WebSocket notice is M1-13's, with its first listener.
- **The lock.** A step of an order, and a sold-out change, take the location's `location_ordering_state` row, whose table M1-08 creates and acceptance locks. A row is created on genuine first use only, and is never created again with its counters at zero (owner, 2026-12-31). M1-08 creates it when the location has no recorded outcome, and an order refers to it, so that it cannot be removed once the location has an order. A sold-out change can be the first to need one, and it raises the change counter without leaving a recorded outcome, so this task's review decides what counts as the location's history for its own first use, as the owner accepted when approving M1-08 on 2026-12-31, by the same rule: a missing row where history exists stops the request, and nothing is created in silence. The order of locks is the order's row and then the location's state, as the late allergy answer of M1-08 takes them. Nothing takes an order's row after the location's state.
- **The change counter** on that row rises with every step, in the step's own transaction. The WebSocket notice is M1-13's.
- **An order's version** starts at 1 and has already risen by one where an allergy was disclosed after acceptance, so a step is applied at the version the screen was shown.

## Carried from M1-10's split, on 2027-01-01

For this task's pre-implementation review. Nothing here changes its status.

- **The second limit on an order's private link is this task's** (owner, 2027-01-01). The approved rule is that a link ends when its order is resolved and 14 days more, and never more than 60 days after the order's business date. [M1-27](M1-27-order-tracking-and-what-the-page-needs.md) builds the 60 days, because an order has no time of collection until this task adds one.
- **This task adds the rule to the tracking request:** once an order is collected, its link is answered for 14 days from the time it was collected, and then is the same 404 as a wrong link, whichever of the two limits comes first. This task's review fixes the exact boundary, as M1-27 fixes the 60 days by the location's calendar, and whether the 14 days is a configuration field beside M1-27's two.
- **The tracking request already gives the status it finds,** so the statuses this task makes reachable need no change there. Its tests gain a link read at each status.
- **The page stops reading an order again when it is collected** ([M1-10](M1-10-web-ordering-flow.md)), which first happens with this task.
