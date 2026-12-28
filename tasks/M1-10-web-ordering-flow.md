# M1-10: Web ordering flow and the confirmation page

Status: Draft. Awaiting the owner's approval. Not authorized for implementation. The plan's section 13, "Architecture changed on 2026-12-27", records what this task's own review must take from the independently released frontend and backend. Nothing in this task has changed for it.

| | |
|---|---|
| Depends on | M1-04, M1-09 |
| Owner's decisions | P-4 approved as modified. P-8 pending for this task. It is approved for M1-01, and on 2026-12-22 for the parts M1-18 and M1-03 use. P-10 approved. Recorded in the plan's section 12. This task cannot be approved until P-8 is settled for the parts it uses |
| Checkpoint | C: the owner places a web order and sees it accepted, on its confirmation page |
| Estimate | Founder 16 hours. Codex about 5 hours of working time. Review about 1 hour, more for a correction round. The founder's hours already include approving the task and reading the review. Codex's and the review's time are not founder hours and are not added |

## Objective

Let a customer go from the menu to an accepted order in a browser, and come back to that order later through a private link. This is the first point at which the product does what it is for.

## References

- [interface design](../docs/api/interface-design.md): section 2, C3 to C8, and every outcome of C6
- [security design](../docs/security/security-and-operations.md): section B, the private link; section E
- [data design](../docs/database/domain-and-data-design.md): section 5
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2, including the header `X-LS-Link`; decision P-4
- [delivery plan](../docs/product/mvp-scope-and-delivery-plan.md): release matrix E1 to E4, E7, E9, B7; exit criteria I1

## Scope

- C8 `GET /api/v1/o/{code}/tracking`: a read-only view of one session's checkout or order, for whoever holds the private link. The link's secret arrives in the header `X-LS-Link`. The backend takes the location from the code, reads the session named in the secret under that restaurant's policy, and compares the keyed hash in constant time. For an accepted order it returns the number, status, lines, totals, pickup time and `notices`. For a checkout with no order it returns the last outcome and `notices`, and no order.
- The link works until the order is resolved and for 14 days after, and never more than 60 days after the order's business date. Both are settings.
- In the ordering page: choosing an item, with its modifier groups enforced as least and most; a cart; the priced quote with its problems; the details form; a review step; and confirmation.
- The allergy question is asked on every order, with the answers yes and no and neither chosen beforehand (E4). The order cannot be confirmed until one is chosen.
- The page handles all seven outcomes of C6: `accepted` leads to the confirmation page; `reconfirm` shows what changed, from the values in the plan's section 2, and asks again; `needs_staff` shows the `call_restaurant` words; `not_accepted` shows its reason; `incomplete` returns the customer to the missing step; `expired` says no order was placed and offers to review it again; `processing` asks again after the stated delay.
- `stale` and `locked` are handled by reading the session again (C7) and showing its current state, including the `allergy_alert` words when a late allergy answer raised the warning. The confirmation page shows that notice too.
- The confirmation page, at the link's address, shows the order number, items, total, pickup time and status, and reads C8 again every 10 seconds. Opening the private link later shows the same page.
- The whole cart is sent on every change, with `based_on_revision`. The browser keeps no price of its own.
- **Moved here from M1-04 by the owner's decision of 2026-12-24:** the calling function gains the header `X-LS-Request: 1` on every changing request, and the handling of `outcome`, each with its tests. The backend gains a route for the page at `/o/{code}/order`, with the headers and the serving rules of M1-04 and its own test of them.
- This task is delivered and reviewed in two parts under one approval: the tracking request first, then the page.

## Out of scope

- Payment, tips, a verification code, special instructions, changing an order after it is accepted, customer accounts, saved carts.
- The order screen (M1-13). Texts (M1-14).
- A browser test runner. The flow is tested by component tests here and by the scenario suite of M1-17 at the request level.

## Database changes

None.

## Interface

- C8 answers 404 for a missing, wrong or expired secret, the same in each case.
- Nothing can be changed through the link. A changing request that presents only the link is refused.

## Acceptance criteria

- **Manual:** in a browser, a customer can build a cart with a sized item and a modifier, answer the allergy question, confirm, and reach a confirmation page showing the right order number and total.
- The total on every screen is the backend's display text, and equals the accepted order's total.
- Each reachable outcome of C6 has its own screen state, shown by a test.
- An order cannot be confirmed with no allergy answer. Answering yes leads to the `needs_staff` message and no order.
- A `locked` answer that raised the allergy warning shows the `allergy_alert` words, and the order shown is unchanged.
- **Manual:** reloading the page at any step shows the session's current state. Opening the private link in another browser shows the confirmation page and offers no way to change anything.
- A link's secret appears only in the part of the address after `#`, which the browser does not send. It is never in a request's address and never in a log line.

## Failure and concurrency scenarios

- The customer has the page open in two tabs and changes the cart in both: one succeeds, and the other shows the current cart without losing the customer's place.
- The network drops during confirmation: the page asks again, and the customer ends with one order or one clear refusal.
- A price changes while the customer is on the review step: the page shows the new total and asks for confirmation again.
- The link is opened after its limit: the same not-found answer as a wrong link.

## Required tests

- Backend integration and authorization: C8 with no secret, a wrong secret, another session's secret, an expired link, and a changing request through the link.
- Frontend unit tests: modifier limits; the allergy question; each outcome's screen; the handling of `stale` and `locked`; totals rendered from the backend's text.

## Verification

`make check`, then `make run`.

**Manual, by the owner:** checkpoint C. Place an order with a sized item and a modifier. Reload during checkout. Answer the allergy question each way. Open the private link in a second browser. Try a closed restaurant.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full.
