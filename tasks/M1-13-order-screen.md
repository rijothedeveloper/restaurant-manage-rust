# M1-13: Order screen

Status: Draft. Awaiting the owner's approval. Not authorized for implementation. The plan's section 13, "Architecture changed on 2026-12-27", records what this task's own review must take from the independently released frontend and backend. Nothing in this task has changed for it. Where the body below describes polling as the screen's primary means of updates, the owner's decision of 2026-12-27 replaces it with a WebSocket, with polling as the fallback. The body is rewritten when this task is reviewed.

| | |
|---|---|
| Depends on | M1-10, M1-12 |
| Owner's decisions | P-8 pending for this task. It is approved for M1-01, and on 2026-12-22 for the parts M1-18 and M1-03 use. Recorded in the plan's section 12. This task cannot be approved until P-8 is settled for the parts it uses |
| Checkpoint | D and E: the owner sees a web order on the restaurant's order screen, and takes it through to collected |
| Estimate | Founder 13 hours. Codex about 4 hours of working time. Review about 1 hour, more for a correction round. The founder's hours already include approving the task and reading the review. Codex's and the review's time are not founder hours and are not added |

## Objective

Give the restaurant a screen that shows each new order within seconds, sounds for it, and lets staff acknowledge it, mark it ready and hand it over. This completes the delivery plan's "first web order".

## References

- [interface design](../docs/api/interface-design.md): section 3, all of its rules for the poll, and S1 to S5 and S10
- [security design](../docs/security/security-and-operations.md): section D, including the telephone number shown only when tapped (S-7)
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2 for the poll headers; section 9
- [delivery plan](../docs/product/mvp-scope-and-delivery-plan.md): release matrix A2, C7; exit criteria I1, the five-second objective

## Scope

- A second entry point in the Vite project, served at `/screen`. The backend gains a route for it, with the headers and the serving rules of M1-04 (corrected on 2026-12-24, after M1-04's review).
- A pairing page that takes the code and calls S1.
- The poll, exactly as the interface design states it: every 2 seconds while the page is in front; one poll outstanding at a time; each poll numbered; a poll with no answer after 2 seconds is abandoned; only the latest answer is applied; an answer to a poll sent before the last action is dropped; an order's version is never lowered. The two headers of the plan's section 2 are sent.
- The rules above are one pure function from the screen's state and an event to its next state, so that they can be tested without a browser.
- Each order as a card: its number, the customer's name, the items with their options, the kitchen note, the total, the pickup time and its status. The telephone number is shown only after a tap.
- An order whose `flags` holds an entry of the kind `allergy` shows the plan's warning words on its card, prominently, for as long as the order is on the screen. Staff cannot dismiss it. It does not block an action in M1 and has no sound of its own. Resolving it is M2.
- The actions acknowledge, with the choices of minutes in the plan's section 2, ready and collected, each sent with `expected_version`, and each answer handled: `stale` and `already_done` simply show the current order, and a 409 shows the current order with a plain message.
- A sound, played once for each `alert_step` of each unacknowledged order that the screen has not yet sounded. The screen sounds only what the backend tells it. Browsers allow sound only after a touch, so the page asks for one tap when it opens, and says plainly when sound is not enabled.
- A banner when polls have failed for longer than a set time, and its removal when they succeed.
- The poll's `notices`, shown as a plain list: what would have been sent or raised, such as the simulated staff callback after a confirmation expired. They are shown and nothing is sent.
- A list of the location's items with the sold-out control. The list is read from the public menu, C2, because no screen request returns items. The page takes the location's public code from the poll's `location`. The change is made with S10.
- When the answer's minimum page version is above the page's own, the page asks staff to reload it. It does not reload itself, because a browser may then refuse to play sound.

## Out of scope

- Cancelling, corrections, pause and rush controls, callbacks, the readiness check, an owner's console. All M2.
- A browser test runner.
- Testing on a real tablet. It is listed in the manual checklist as deferred.

## Database changes

None.

## Interface

No new request.

## Acceptance criteria

- **Manual:** after pairing, an order placed on the ordering page appears on the screen within 5 seconds, and sounds once sound is enabled.
- **Manual:** an order can be taken from accepted to collected on the screen, and the ordering page's confirmation page shows each new status.
- **Manual:** with two screens paired to one location, an action on one appears on the other at its next poll, and pressing the same action on both leaves one result.
- The poll function's tests cover each rule in the scope by name.
- A stopped backend raises the banner, and a restarted one clears it without a reload.
- A notice in the poll is shown on the screen, and one no longer in the poll is no longer shown.
- The customer's telephone number is not in the page until tapped.
- A card whose order has an `allergy` flag shows the warning, and offers no way to remove it. **Manual:** a late allergy answer of yes, sent for an accepted order, shows the warning on the screen at its next poll.

## Failure and concurrency scenarios

- An answer arrives after a newer one: it is dropped.
- Staff press an action just as an allergy warning arrives for that order: the action is `stale`, because the warning raised the order's version, and the card then shows the warning. Staff decide again with the warning in front of them.
- An action is in flight when a poll answer arrives that predates it: that answer is dropped, and the order does not flicker back.
- The page is reloaded by staff: it shows current orders at once, and asks again for the tap that enables sound.
- The device is revoked: the page returns to the pairing page.

## Required tests

- Frontend unit tests: the poll function, one test for each rule; the cards, with and without the allergy warning; the notices list; each action's outcomes; the banner; the sound gate.
- Backend integration: `/screen` returns the page, with the headers of M1-04. No other new backend test.

## Verification

`make check`, then `make run`, pair a browser window as a device, and place an order from another window.

**Manual, by the owner:** checkpoints D and E. Two browser windows as two devices. Place three orders and take each to collected. Stop and start the backend. Mark an item sold out and see it on the ordering page. The checks on a real tablet, locked, muted, offline and reloaded, are recorded as not done.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full.

## Carried from M1-08's rewrite, on 2026-12-31

For this task's pre-implementation review. Nothing here changes its status. Its scope gains the raising of the notice, which the plan's record of 2026-12-27 had given to M1-08 and M1-12, so "Database changes: None" and "No other new backend test", in the body above, are settled again at that review.

- **The WebSocket notice is introduced here, with its first listener** (owner, 2026-12-31). M1-08's acceptance and its late allergy answer raise the location's change counter, in their own transactions, and send no notice. M1-12's steps do the same. This task adds the notice of a change, raised in the transaction that raises the counter so that it is delivered only on commit, and decides how: in the code that raises the counter, or by the database when the counter's row changes. Acceptance never waits for a screen and never depends on a notice being delivered, and no message decides whether an order is accepted.
- **The warning for an allergy disclosed after acceptance** is worked out from the `allergy_disclosed` event that M1-08 writes, at most one for an order.
