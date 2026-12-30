# M1-08: Confirmation and acceptance

Status: Draft. Awaiting the owner's approval. Not authorized for implementation. The plan's section 13, "M1-05 reviewed on 2026-12-26", records what this task's own review must settle about pricing. Nothing in this task has changed for it. The plan's section 13, "Architecture changed on 2026-12-27", records what this task's own review must take from the WebSocket decision: acceptance raises the notice of a new order in the transaction that accepts it, never waits for a screen, and never depends on a notice being delivered. Nothing in this task has changed for it. The plan's section 13, "M1-19 closed on 2026-12-28", records what this task's own review must take from the cross-origin layer before the first route that does not take GET: a preliminary request for GET to a route that takes only POST is 404. Nothing in this task has changed for it.

| | |
|---|---|
| Depends on | M1-23, M1-07. M1-23 is the cart and details half of M1-06, split by the owner on 2026-12-28. The plan's section 13, "M1-06 reviewed and split on 2026-12-28", records what this task now adds to the quote: its statuses beyond current and superseded, the first-confirmation time, the confirmed details version and the recorded outcome |
| Owner's decisions | P-2 approved, for the simulated M1 demonstration only. P-4 approved as modified. P-5 approved provisionally. P-8 pending for this task. It is approved for M1-01, and on 2026-12-22 for the parts M1-18 and M1-03 use. P-10 approved. P-11 approved, for the simulated M1 demonstration only. P-13 approved. Recorded in the plan's section 12. This task cannot be approved until P-8 is settled for the parts it uses |
| Checkpoint | None |
| Estimate | Founder 15 hours. Codex about 5 hours of working time. Review about 1 hour, more for a correction round. The founder's hours already include approving the task and reading the review. Codex's and the review's time are not founder hours and are not added |

## Objective

Turn a confirmed quote into exactly one order, with the right total and the next order number, or say clearly why not. This is the centre of the product: every channel accepts orders through this one function, and it must never create two orders or an order nobody confirmed.

## References

- [data design](../docs/database/domain-and-data-design.md): all of section 5, in particular the acceptance steps and their lock order (D-13), the order number (D-15), and "M1" in its applicability note
- [interface design](../docs/api/interface-design.md): section 2, C6 and its table of outcomes; "Stale, repeated and out-of-order requests"; section 8
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2, all three tables; decisions P-2, P-4 and P-5
- `AGENTS.md`: "Financial correctness"
- [delivery plan](../docs/product/mvp-scope-and-delivery-plan.md): release matrix C1 to C4, ER2, ER3, C12

## Scope

- Migrations for `customer_order`, `order_line`, `order_event` and `location_ordering_state`, with only the fields M1 uses. The last creates its row for every existing location, and M1-02's seed and test data gain it.
- In `ordering`: confirming a quote. A valid confirmation first records the first-confirmation time, once, with a job to complete it, in one short transaction. The request then attempts acceptance.
- Acceptance is one transaction, in the data design's order. Lock the session. Lock the quote: an existing order is returned, and a superseded quote is refused. Lock the location's ordering state, and read the time after that lock.
- Then the checks M1 has, each with the outcome and reason of the plan's section 2. The cart must have at least one line, or the outcome is `incomplete` (P-10). The allergy answer must be "no": yes or uncertain is `needs_staff`, and not answered is `incomplete`. A name and a number must be present, or `incomplete`. The confirmation must name the current revision and the current details version, or `reconfirm` saying which moved. A quote with a problem the customer must change is `incomplete`. A kitchen note containing one of the word stems of P-5 is `needs_staff`. The ordering window must be open now, and the location open at the pickup time, or `not_accepted`. The quote is priced again from the current menu, and any difference in price, contents or preparation time, including an item that has since sold out, makes a new revision and the outcome `reconfirm` (P-13). The total must not exceed the automatic acceptance limit, and no item may need staff, or `needs_staff`.
- The details version named by the confirmation is stored with it. Acceptance compares it with the session's details at the moment it decides. If they changed while the confirmation was being processed, nothing is accepted, a new revision of the same cart is issued, and the outcome is `reconfirm`.
- Then: take the next order number for the location's business day, write the order, its lines and its first event, mark the quote accepted, raise the location's change counter, and commit.
- C6 `POST /api/v1/o/{code}/session/confirmation`, with the five outcomes of the interface design that this task can reach: `accepted`, `reconfirm`, `needs_staff`, `not_accepted` and `incomplete`. The interface design gives C6 no others, apart from the two of M1-09.
- `accepted`, `needs_staff` and `not_accepted` are recorded on the quote, with the reason and the time, and are final for that revision: a repeat returns the recorded outcome. A quote refused with `needs_staff` or `not_accepted` takes the status not accepted. `incomplete` records nothing and is not final. `reconfirm` always comes with a new revision.
- `notices` on C7 gains the `call_restaurant` entry after `needs_staff`, with the plan's wording.
- **An allergy disclosed after acceptance** (P-4, as modified; the plan's section 2). When C5 carries an allergy answer of yes or uncertain for a session whose order is already accepted, the answer is `locked` and nothing in the session or the order's contents changes. In the same transaction, under the session's lock, the backend takes the order and then the location's state. If the order is not yet collected and has no such event, it appends an `order_event` with the action `allergy_disclosed` and the answer given, with from and to both the order's current status, raises the order's version by one, and raises the location's change counter. `notices` gains the `allergy_alert` entry, with the plan's wording. The `locked` answer carries `allergy_alert` true. A repeat writes nothing more, and its answer is the same. For a collected order the answer is `locked` with `allergy_alert` false, and nothing is written.
- A kitchen-note stem only ever adds `needs_staff`. No outcome depends on a stem being absent, and a note without one changes nothing about the allergy question (P-5).
- Limits on confirmations, for an address and for a contact number, at the plan's defaults.

## Out of scope

- Running the completion job, the 120-second limit, and the outcomes `processing` and `expired`. Those are M1-09. This task only writes the job.
- Refusing an order because no order screen is ready. Readiness is shown from M1-11 and enforced in M2 (P-2).
- Number verification, channel modes, pauses, the unpaid-order safeguard, catering, the review route, payments, texts.
- The table `order_flag`, resolving an allergy warning, and refusing Ready or collection while one stands. All M2. In M1 the warning is an event that the order screen shows.
- The telephone grace of D-14 (P-4 d).

## Database changes

- `customer_order`: quote, order number, business date, channel, status, pickup name and number, the totals with the rate and method they were calculated at, payment mode, version, the times it was accepted, acknowledged, ready and collected, pickup time, kitchen note. At most one order for a quote. A number is unique for a location and business date.
- `order_line`: the same snapshot as a quote line. `order_event`: appended only; from, to, the action and what it set, the resulting version, when, and who. The actor is a device, or the customer's session for acceptance and for `allergy_disclosed`.
- `location_ordering_state`: one row for a location; the day's order counter with its business date; the change counter.

## Interface

C6 takes `{revision, details_version}`. Each outcome, its meaning and what the customer is told are those of the interface design's table. This task adds no outcome and no reason of its own.

## Acceptance criteria

- A valid confirmation produces one order whose lines and totals equal the confirmed quote's to the cent, with status accepted and version 1.
- Each outcome and each reason is produced by exactly its condition, with a test for each, and none of them except `accepted` leaves an order.
- An allergy answer of yes or uncertain is `needs_staff`. Not answered is `incomplete`. Neither is ever accepted.
- A repeat of an accepted confirmation returns the same order. A repeat of a final refusal returns the same refusal.
- After acceptance, C4 and C5 answer `locked`.
- After acceptance, C5 with an allergy answer of yes, and with uncertain, is `locked`, leaves the order's lines, totals and status as they were, and leaves exactly one `allergy_disclosed` event, a version one higher and a moved change counter. Each answer carries `allergy_alert` true. Sent again, it leaves no second event and the same version, and still answers `allergy_alert` true. For a collected order it leaves no event. C5 with an answer of no, or with no allergy answer, leaves no event.
- An allergy answer of yes with a kitchen note that holds no stem is still `needs_staff`. An allergy answer of no with a note that holds a stem is `needs_staff`. Not answered with any note is `incomplete`.
- A menu price changed after the quote was priced: `reconfirm` with a new revision, and no order.
- An item sold out after the quote was priced gives `reconfirm` with a new revision that carries the `sold_out` problem, and no order. A confirmation outside the ordering window gives `not_accepted` with the reason C1 gives for the location (owner, 2026-12-22, for one set of codes): `no_hours` for a location with no hours, tested with the always-closed restaurant, and `outside_hours` for a location with hours, tested by passing a moment outside them.
- Order numbers for a location run 1, 2, 3 within a business day without a gap or a repeat, and start again on the next business day.
- A later change to the menu does not alter an accepted order's lines or totals.

## Failure and concurrency scenarios

- Twenty confirmations of the same quote arrive together: one order, one order number, and every caller is told `accepted` with that order.
- A cart change and a confirmation race: either the confirmation wins and the change is `locked`, or the change wins and the confirmation is refused. There is never an order whose lines differ from the revision that was confirmed.
- A cart with no lines is confirmed: `incomplete`, and no order.
- A detail is changed while a confirmation is being processed: nothing is accepted, and the outcome is `reconfirm` with a new revision.
- A confirmation and an allergy answer of yes arrive together: the session's lock orders them. If the answer is first, nothing is accepted. If acceptance is first, the answer is `locked` and the order carries the `allergy_disclosed` event. In neither case is there an accepted order without either a refusal or a warning.
- Confirmations for many sessions at one location arrive together: every order gets a distinct number, and nothing deadlocks.
- The transaction fails after the order number was taken: nothing is kept, and the number is used by the next order.
- The answer to C6 is lost: the same request again returns the recorded outcome.
- Two late allergy answers of yes arrive together: one event.

## Required tests

- Integration: each outcome; each acceptance criterion; the four tables' constraints; isolation and the catalogue test.
- Concurrency, each run repeatedly: the twenty confirmations; the race with a cart change; the race with an allergy answer, asserting the warning when acceptance is first; two late allergy answers; the changed detail; many sessions at one location.
- Integration: the lost response; the order numbers across two business days, by passing the moment as a value.

## Verification

`make migrate && make check`, then a full order by hand with `curl`: C3, C4, C5, C6, C7.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition: the report states, for each acceptance step of the data design, whether M1 implements it, and where.

## Carried from M1-23's closure, on 2026-12-30

For this task's pre-implementation review. Nothing here changes its scope or its status.

- **Deferred to this task by the owner, from M1-23's review (O1).** The order in which a cart's defects are reported is right, and is tested for one pair only. `backend/src/http/changes.rs` reports `based_on_revision`, then `lines` and its count, then each line's named fields, then a field of that line that the contract does not name, and last such a field of the root. No test sends a cart with a defective line together with a field the contract does not name, or more lines than the limit together with a defective line, and the unit test `contract_order` covers the details' reader only. **It returns when this task next changes the reading of a request body.** The proposed correction is four cases added to `contract_order` through `parse`, with no change to production code: a line's defective named field before that line's unnamed field; an unnamed field on line 0 before a defect on line 1; a line's defect before an unnamed field of the root; and `too_many` at `lines` before a defective first line. The review decides whether it is done here.
- **What M1-23 leaves for this task** is under "What later tasks rely on" in [M1-23](M1-23-cart-management-and-customer-details.md): the functions and their lock, equivalence by the whole priced snapshot, and a baseline of 169 backend and 60 frontend tests.
