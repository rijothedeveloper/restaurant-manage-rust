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
- **A link whose session never led to an accepted order ends exactly 168 hours after the session was made** (owner, 2026-12-28).
  - C8 checks it on every read, against the database's clock and the session's making time. At 168 hours and after, the answer is the same 404 as for a wrong link.
  - It does not depend on the session's row being deleted. M1-24's cleanup removes the row at about the same age, and a link is refused at 168 hours whether or not that has happened.
  - Nothing extends it. Resuming the session with C3, reading it with C7, and reading through the link change nothing the check uses: the making time is written once, by M1-06, and the application's role cannot change it.
  - A session that has an accepted order follows the line above, not this one. That policy, and everything the link may not do, are unchanged.
- **For privacy review in this task** (owner, 2026-12-28). After an order is accepted, the `allergy_alert` notice says that an allergy was disclosed, and C8 carries the session's notices. A holder of the link, who may not be the customer, would learn that much. This task's review decides whether C8 shows that notice to a link at all, shows it only for a limited time, or shows a neutral wording, before C8 is built.
- In the ordering page: choosing an item, with its modifier groups enforced as least and most; a cart; the priced quote with its problems; the details form; a review step; and confirmation.
- The allergy question is asked on every order, with the answers yes and no and neither chosen beforehand (E4). The order cannot be confirmed until one is chosen.
- The page handles all seven outcomes of C6: `accepted` leads to the confirmation page; `reconfirm` shows what changed, from the values in the plan's section 2, and asks again; `needs_staff` shows the `call_restaurant` words; `not_accepted` shows its reason; `incomplete` returns the customer to the missing step; `expired` says no order was placed and offers to review it again; `processing` asks again after the stated delay.
- `stale` and `locked` are handled by reading the session again (C7) and showing its current state, including the `allergy_alert` words when a late allergy answer raised the warning. The confirmation page shows that notice too.
- The confirmation page, at the link's address, shows the order number, items, total, pickup time and status, and reads C8 again every 10 seconds. Opening the private link later shows the same page.
- The whole cart is sent on every change, with `based_on_revision`. The browser keeps no price of its own.
- **Moved here from M1-04 by the owner's decision of 2026-12-24:** the calling function gains the header `X-LS-Request: 1` on every changing request, and the handling of `outcome`, each with its tests. The backend gains a route for the page at `/o/{code}/order`, with the headers and the serving rules of M1-04 and its own test of them.
- This task is delivered and reviewed in two parts under one approval: the tracking request first, then the page.
- **Required by the owner on 2026-12-28, at the review of M1-06 and M1-23.** This task's own review writes each into its criteria.
  - **The session limit is measured.** 60 session requests a minute for an address is approved provisionally. This task counts the requests a realistic order makes, preliminary requests included, from the first page to the confirmation page, and assesses an address that many customers share, such as one restaurant's own network. The limit is confirmed or changed before any production deployment.
  - **The private link has the authority M1-06 fixes and no more:** it reads one order's status through C8, and changes nothing. The page sends the link's secret only in the header `X-LS-Link`, only to the API's origin, and never in a path or a query. This task builds the link's limits, and what C8 answers for a session that has ended, for one with no order, and after the key has changed.
  - **The page sends a cart as JSON with no spaces,** so that the largest supported cart fits M1-06's body limit, and shows the one answer for a cart refused for its size.
  - **A session that has ended is replaced without an error:** the page starts every visit with C3, sends the cart it holds again, and asks the allergy question again, because a new session starts empty.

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
- **A link with no accepted order, at its 168 hours.** With the session's row still in the database and its making time moved: one second before 168 hours C8 answers as before; at exactly 168 hours, and one second after, it answers 404. A session resumed and read an hour before the limit is refused at the same moment. A session with an accepted order is still answered at 168 hours, by its own policy.

## Required tests

- Backend integration and authorization: C8 with no secret, a wrong secret, another session's secret, an expired link, and a changing request through the link.
- Frontend unit tests: modifier limits; the allergy question; each outcome's screen; the handling of `stale` and `locked`; totals rendered from the backend's text.

## Verification

`make check`, then `make run`.

**Manual, by the owner:** checkpoint C. Place an order with a sized item and a modifier. Reload during checkout. Answer the allergy question each way. Open the private link in a second browser. Try a closed restaurant.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full.

## Carried from M1-09's rewrite, on 2026-12-31

For this task's pre-implementation review. Nothing here changes its scope or its status. [M1-09](M1-09-completing-a-confirmation.md) is Approved, by the owner on 2026-12-31, and this applies once it is built.

- **`processing`** means the confirmation is durably recorded and not yet decided. The page asks again with the same request after the `retry_after_seconds` the answer gives, which is 2, and this review decides when it stops asking: a confirmation expires at 120 seconds, and a repeat then answers `expired`.
- **A 500 or a 503 on C6 is never proof that no confirmation or order exists** (owner, 2026-12-31). The confirmation may have been recorded, and an order may follow. The page never says that no order was placed after one: it asks again with the same request, and reads C7, and the answer it then gets is the truth.
- **A retry is the same request:** the same session, by its credential, and the same revision and details version. The page adds no key of its own. M1-09's table "What each answer of C6 means" has the five states, and this task's page keeps them apart.
- **`expired`** is final for that revision. The page says that no order was placed and offers to review the order, which sends the cart again and makes a new revision.
- **This task is the first to observe a confirmation in a browser,** with its preliminary request, by M1-08's decision Q7.
