# M1-08: Confirmation and acceptance

Status: Completed. The owner accepted it on 2026-12-31, and "Completion", at the end, holds the record. The owner gave final approval of the specification on 2026-12-31, and it was Draft until then. Rewritten in full on 2026-12-31, after its pre-implementation review returned "changes required before approval" and the owner decided its points that day. Later that day the owner agreed the architecture, the nine steps, the exact values, the estimate and the proposals Q1 to Q8, subject to six final clarifications, which are recorded under "The owner's final clarifications" and applied throughout. The approval is recorded under "The owner's approval".

| | |
|---|---|
| Depends on | M1-23, completed and merged, for the session's lock, the quote, the details and the equivalence of two priced snapshots. M1-07, completed and merged: nothing of it is used here, and M1-09 uses it. M1-05 and M1-03, for pricing and the hours |
| Followed by | M1-09, which adds the durable confirmation, its recovery, `processing` and `expired` |
| Owner's decisions | Decided on 2026-12-31, in three rounds, and approved that day. All are recorded below. P-2, P-4, P-10, P-11 and P-13 as the plan's section 12 has them. P-8 is approved for the values this task uses, which are under "Exact values" |
| Checkpoint | None of the plan's |
| Branch | `task/M1-08-confirmation-and-acceptance` |
| Estimate | Accepted by the owner on 2026-12-31, as planning figures: founder 15 hours. Codex 14 to 20 hours of working time, which covers its feasibility checks, the implementation with focused checks, its static self-review and the one final runtime verification. Review about 4 hours |

## Objective

Turn a quote the customer confirmed into exactly one order, with the right amounts and the next order number, or say clearly why not. This is the centre of the product: every channel accepts orders through this one function.

For a restaurant, an order on its list is always one a customer confirmed, at the prices and the preparation time the customer last saw, and never twice. For a customer, pressing "confirm" twice, a slow connection or a second tab can never make two orders, and an order that was refused never appears later by itself.

Acceptance here is synchronous: one request, one transaction, one answer. Making a confirmation survive a request that dies is M1-09.

## References

- [data design](../docs/database/domain-and-data-design.md): section 5, in particular "Atomic acceptance" and its lock order (D-13), the order number (D-15), "How races are settled" and "Applicability"
- [interface design](../docs/api/interface-design.md): section 1, "Errors"; section 2, C6 and its table of outcomes, and "Stale, repeated and out-of-order requests"; section 8
- [security design](../docs/security/security-and-operations.md): section E
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2; decisions P-2, P-4, P-10, P-11 and P-13; section 13, "M1-08 reviewed and rewritten on 2026-12-31"
- `docs/product/capabilities-and-requirements.md`: the automatic acceptance limit, "the food subtotal, as in J1"
- `tasks/M1-23-cart-management-and-customer-details.md`: "The cart's revisions", "Exact values" and "What later tasks rely on". `tasks/M1-06-ordering-session-cart-details.md`: "The order of the checks", the forged-request check and the rule for a preliminary request
- The merged code: `backend/src/ordering.rs`, `backend/src/ordering/cart.rs`, `backend/src/ordering/details.rs`, `backend/src/http/sessions.rs`, `backend/src/http/changes.rs`, `backend/src/http/cors.rs`, `backend/src/http/limit.rs`, `backend/src/menu/hours.rs`, `backend/src/pricing.rs`

## The owner's decisions

Decided on 2026-12-31, on the pre-implementation review.

| # | Decision |
|---|---|
| A1 | **The sequence of checks** is the nine steps under "The nine steps". The first step that applies decides, and nothing after it is evaluated. An accepted order comes first, then the recorded final outcome of the revision that was named. An older revision with no final outcome is `reconfirm` |
| A2 | **A valid confirmation** is one that passes steps 1 to 5. An empty cart, a problem the customer must change, a missing detail, a stale revision and an allergy answer that is not "no" never start a recovery window |
| A3 | **M1-08 builds synchronous, atomic, idempotent acceptance.** The first-confirmation time, the confirmed details version and the job that completes a confirmation move to M1-09, with `processing` and `expired`. The 120 seconds, the original confirmation time across retries and every guarantee of D-28 are preserved there. The acceptance function is written so that M1-09 reuses it and changes none of its rules |
| A4 | **A column, a value or a behaviour arrives with the task that first needs it.** Each deferred item has a named owner, under "Left to the task that first needs it". The order's statuses that the late allergy rule needs are kept |
| A5 | **Both confirmation limits are kept, provisionally:** 10 distinct confirmations for an address and 5 for a normalized contact number, in ten minutes. The general limit on session requests stays. A repeat of the same confirmation, a future `processing` poll included, never uses another allowance. Counting is atomic, each counter's scope is stated, and the 429 is exact |
| A6 | **A large order** is judged by the food subtotal before tax, on every channel. The plan's text that said "the total" is corrected |
| A7 | **Acceptance raises the location's change counter in its own transaction.** M1-13 adds the WebSocket notice, with its first listener. Acceptance never waits for a screen and never depends on a notice being delivered |
| A8 | The estimate in the header |
| A9 | Every exact value is drafted for the owner's approval: "Exact values" |
| A10 | The latest quote and its recorded outcome are kept after a refusal. A deliberate review makes a new revision. A delayed request never revives a refused checkout |
| A11 | C6 never creates a session |
| A12 | A missing ordering-state row has a stated behaviour, under "The ordering-state row": it is created on genuine first use, a missing one where history exists stops acceptance, and acceptance never proceeds without the lock |
| A13 | The baseline is 218 backend and 60 frontend tests, 278 in all |
| A14 | Both optional improvements of the review are taken: the four cases M1-23 deferred to this task, and one `allergy_disclosed` event for an order held in the data |

**Proposed in the rewrite, and agreed by the owner on 2026-12-31,** subject to the final clarifications below. Q2 and Q3 are as those clarifications changed them.

| # | Proposal | Why, and the alternative |
|---|---|---|
| Q1 | **A distinct confirmation is one that records a final outcome on a revision:** `accepted`, `needs_staff` or `not_accepted`. It is counted at that moment and at no other | It is the one event a repeat can never cause twice, so twenty copies of one confirmation use one allowance by construction. `incomplete` and `reconfirm` record nothing and are bounded by the limit on session requests. The alternative, counting every request that reaches acceptance, would refuse honest repeats |
| Q2 | **The contact number's count is read from the recorded outcomes in PostgreSQL, for the location,** by the number each outcome was recorded with. The address's count is kept in memory, for the instance | The security design counts exactly "in PostgreSQL, on the record they protect". Under row-level security the application sees one restaurant, so a count for the location needs nothing new and one restaurant can never slow another. A count across restaurants would need a function that reads across them, and is not proposed. An address is never stored, so its count stays in memory, as the other address limits do |
| Q3 | **The ordering-state row is created on genuine first use,** by the request that is about to lock it: only when the location has no recorded outcome. Once a location has an order the database refuses to remove its row, and a row that is absent where history exists is a fault that stops acceptance | It needs no trigger, no database function, no row in the seed and no change to a later writer of locations. The independent recheck found that a trigger on `location` would break M1-02's isolation test, which inserts and deletes locations as the application's role. The cost is an insert grant on the one table, which row-level security and the reference to the location confine to the restaurant's own locations |
| Q4 | **`reconfirm` at step 3 issues no revision.** It returns the latest revision and the current details, and says which moved. A new revision is issued only at step 7, when the price, the contents or the preparation time changed | Nothing is stored for a confirmation in this task, so there is nothing a new revision would protect. M1-09 issues one when the details moved after a confirmation was recorded, as the interface design requires |
| Q5 | **The order keeps the pickup name, the contact number and the pickup time** from this task | Acceptance is the only moment they can be copied from what the customer confirmed, and they are the order's own record once M1-24 removes the session's |
| Q6 | **A session has at most one accepted quote, held by the database** | "The accepted order is final for that session" is then a rule of the data, beside "one order for a quote" |
| Q7 | **No browser observation in this task.** The cross-origin answers and the preliminary request are tested automatically, and no page sends a confirmation until M1-10, which observes it | The owner observed the same mechanism for PUT in M1-23 |
| Q8 | **M1-09's estimate is revised at its own review.** It gains two columns, a status, the two-step confirmation and one comparison | The owner's decision A3 moved them. Nothing is changed in the totals for it now |

**The owner's final clarifications,** of 2026-12-31.

| # | Clarification |
|---|---|
| F1 | **The limits.** A rollback that is known returns the address's allowance. Requests at once for different quotes cannot exceed what is left. A 429 uses nothing. A recorded outcome stays counted under the normalized number it was recorded with, whatever the session's number becomes. A repeat uses nothing. The general limit on session requests is untouched. What happens when a commit's result is not known is written down. M1-09 carries the rule that a confirmation refused with 429 can never become an order through a job |
| F2 | **The ordering-state row** is created on genuine first use only. A missing row where history exists is found by that history, and never only by a repeated order number. It is never created again in silence with its change counter at zero. An order refers to its location's state row |
| F3 | **Q4 stands** for a request that is already stale when it arrives. M1-09 keeps its own rule: details changed after a durable confirmation need a new revision and the customer's explicit confirmation |
| F4 | **One reading of the clock,** taken after the location's lock, decides eligibility and is the stored acceptance and pickup commitment. A pickup time exactly at closing is tested |
| F5 | **Every recorded change the order screen will show advances the location's change counter,** a recorded refusal included. A replay never does |
| F6 | The scope and the architecture are kept: no Redis, no added infrastructure, no speculative abstraction, the baseline of 278 tests, and the agreed verification |

**The owner's approval,** of 2026-12-31.

| # | Approved |
|---|---|
| P1 | The task as rewritten and corrected, with Q1 to Q8, the nine steps, and the six clarifications with the corrections that followed them |
| P2 | The exact values of P-8 for this task, and the database values |
| P3 | The confirmation limits, and what happens when a commit's result is not known |
| P4 | The ordering-state row: created on genuine first use, protected by an order's reference, and never created again where history exists |
| P5 | The contact number stored with a recorded outcome, subject to M1-24's requirements for keeping and removing it |
| P6 | The estimate: founder 15 hours, Codex 14 to 20, review about 4 |
| P7 | **Accepted:** the documented limits of verification, which are that a commit whose result is not known is not shown at run time and that no observation by the owner is made; and the decisions left to M1-09 and M1-12, which their files name |
| P8 | **Required before the first production deployment:** a recovery runbook for a location whose ordering-state row is missing where history exists. It says how the fault is recognised, how the row's two counters are worked out again from the stored orders and outcomes, who may put the row back, and how the result is checked. It is recorded in the plan's section 8, and nothing is built for it here |
| P9 | The baseline: 218 backend and 60 frontend tests, 278 in all |

No further independent review is required before implementation. Claude Code made one final consistency check on the approval, of the wording corrections, the cross-references, the task's boundaries, its criteria and the inherited tests, and corrected three slips of wording that it found: a count of the columns added to `quote`, the contact number among what an accepted quote records, and one sentence that still said a state row is created whenever it is needed.

**Latitude.** The contracts, the nine steps, the financial rules, the security rules, the acceptance criteria, the feasibility checks and the stop conditions are fixed. Rust names, the shape of the types, the organisation of modules and tests, and equivalent techniques are Codex's to choose, and each equivalent technique is reported.

## Scope

### The request

| | Request | Does |
|---|---|---|
| C6 | `POST /api/v1/o/{code}/session/confirmation` | Confirms one revision of the session's quote, naming the details version the customer saw. Answers with one of five outcomes |
| C4 | `PUT /api/v1/o/{code}/session/cart` | M1-23 built it. It now answers `locked` after an order, and follows the rows for a refused revision |
| C5 | `PUT /api/v1/o/{code}/session/details` | M1-23 built it. It now answers `locked` after an order, and raises the warning for an allergy disclosed after acceptance |
| C7 | `GET /api/v1/o/{code}/session` | It now returns the latest revision whatever its status, the last outcome and the notices |

C6 joins M1-06's session group: its limiter, its forged-request check, its body limit, its error rows and `Cache-Control: no-store`. Nothing about those is built again.

**The order of the checks, for C6.** M1-06's five steps, then acceptance.

| Step | Check | Refusal |
|---|---|---|
| 1 | The request limit for session requests | 429 `rate_limited` |
| 2 | The forged-request check: `X-LS-Request: 1` and one trusted `Origin` | 403 `forbidden` |
| 3 | The public code's form; then the location is active and its restaurant is active | 404 `not_found` |
| 4 | The body: its size, that it is sent as JSON and is JSON, its two fields, their types and ranges | 400 `validation_failed` |
| 5 | The credential | 401 `unauthorized`, with M1-06's challenge, and the cookie cleared when one was presented |
| 6 | Acceptance, by the nine steps | 200 with an outcome. 429 at a confirmation limit. 404 when the location is no longer active after its lock. 500 when the cart cannot be priced |

- **C6 never creates a session** (A11). Today the handler starts a session for any POST. From this task a session is started by C3's route and by no other. C6 with no cookie, with a cookie that is not valid, with another location's, or for an ended session is 401, and no row of `ordering_session` is written.
- **One transaction.** The credential is checked and the session's use recorded in the same transaction that decides the confirmation. An answer of 200 commits, and records one use. A 400, a 404 after the lock, a 429 from a confirmation limit and a 500 roll back, and record nothing at all.
- **`accepted` is answered only after the commit.** If the commit fails, the answer is the failure, and no order exists.

### The nine steps

Decisions A1 and A2. They are decided in this order, inside the one transaction. **The first step that applies gives the answer, and no later step is evaluated.**

Locks first, always in the data design's order (D-13): the session's row, then the session's latest quote. Steps 1 to 4 are decided under those two. Then the location's `location_ordering_state` row is locked, and **the time is read after that lock is granted.** Every time below is that one reading. Steps 5 to 9 follow.

| Step | When | Outcome | Recorded |
|---|---|---|---|
| 1 | The session has an accepted order | `accepted`, with that order, whatever revision and details version the request names | Nothing new |
| 2 | The revision named has a recorded final outcome: `needs_staff` or `not_accepted` | That outcome and its reason, as recorded, even when a newer revision exists | Nothing new |
| 3 | The session has no quote | `incomplete`, missing `cart` | Nothing |
| 3 | The revision named is not the session's latest, or the details version named is not the session's current one | `reconfirm`, with `changed` holding `revision`, `details` or both. It carries the latest revision and the current details. No revision is issued | Nothing |
| 4 | A prerequisite is missing. Each that applies is listed, in this order: `cart`, the latest revision has no line (P-10); `allergy_answer`, it is `not_answered`; `pickup_name`, there is none; `contact_number`, there is none; `cart_problem`, the revision's stored problems hold one the customer must change, which is any kind but `needs_staff` | `incomplete`, with `missing` | Nothing. It is not final: the same revision can be confirmed once the gap is filled |
| 5 | The allergy answer is `yes` or `uncertain` | `needs_staff`, reason `allergy` | Final |
| 6 | The location cannot take an order at the time read: `menu::availability` says so | `not_accepted`, with C1's own reason: `outside_hours` for a location with hours, `no_hours` for one with none | Final |
| 7 | The same cart, priced again from the menu, the tax rate, the method and the preparation time as they are now, is not equivalent to the stored revision, by M1-23's equivalence | `reconfirm`. A new revision is stored and becomes the current one, and the one named becomes superseded. `changed` holds one or more of `price`, `contents` and `preparation_time` | The new revision. No outcome |
| 8 | The location is not open at the pickup time: the time read plus the revision's preparation minutes is inside no service period's business hours | `not_accepted`, reason `closed_at_pickup` | Final |
| 9 | The revision has a `needs_staff` problem | `needs_staff`, reason `item_needs_staff` | Final |
| 9 | Otherwise, the revision's subtotal is more than the location's `automatic_acceptance_limit_cents` | `needs_staff`, reason `large_order` | Final |
| | None of them | `accepted`. The order is written | Final |

- **A valid confirmation** (A2) is one for which none of steps 1 to 5 applies. M1-09 records a confirmation's time, and writes its job, only for such a one. Nothing in this task stores anything for a confirmation before its outcome.
- **Step 1 is the session's, not the revision's.** After an order exists every C6 of that session returns it. A second order for a session is impossible.
- **Step 3 comes before every refusal that is recorded.** A final outcome is therefore only ever recorded on the session's latest revision, named by a request that also named the current details. A stale request can never mark a revision the customer did not last see.
- **A session with no quote answers `cart` alone.** That is intended: there is nothing to confirm, and the page starts from the cart. An empty cart, which is a quote, lists every gap at step 4.
- **Step 4 before step 5:** a customer who has not answered is asked. A customer who answered yes is sent to staff.
- **Step 7 reads after the location's lock.** The menu, the hours, the location's rate, method, preparation minutes and limit are all read after that lock is granted, so a change that took the same lock first is seen whole. The cart priced is the stored revision's own lines: each line's item, quantity and options, in their stored order.
- **Step 7, the three words.** `preparation_time`: the minutes differ. `price`: any amount differs, which is a line's base price, unit price or total, an option's addition, the subtotal, the taxable subtotal, the tax or the total, or the rate or the method differs. `contents`: any other stored value differs, which is a name, a line's taxable mark, an option's identity or name, or the problems. At least one always applies. They are listed in that order: `price`, `contents`, `preparation_time`.
- **Step 7, a cart that cannot be priced again.** Pricing's "malformed" and "cannot be priced" are both answered 500 `internal`, with the one failure line M1-23's rule R7 gives a bare 500. Nothing is stored. Neither can be caused by a customer: a stored line always names an item on the menu, and the quantity is bounded.
- **Step 8 uses business hours,** and step 6 ordering hours, as the plan's section 2 rules. A pickup time exactly at a period's end is outside it, because a period does not include its end. The hours are read for the pickup time itself, and not only for the time read: a preparation time has no upper bound, and `menu::hours` returns the days around the moment it is given.
- **Step 9, the limit** (A6). The comparison is `subtotal_cents > automatic_acceptance_limit_cents`. A subtotal equal to the limit is accepted. Tax is never part of it.
- **The location or its restaurant is no longer active.** Both are read immediately after the location's lock is granted, before step 5. If either is not active the answer is 404 `not_found`, as M1-23's criterion 47 has it for C4, and nothing is recorded, whatever steps 5 to 9 would have said.
- **No kitchen note is read here.** There is none until M1-16, which adds the note, its check between steps 5 and 6, and the reason `kitchen_note`.
- **What M1 does not check,** by the plan's rulings: number verification (P-11), order screen readiness (P-2), channel modes, pauses, closures, the unpaid-order safeguard and catering. Each is added at the step the data design gives it, in M2.

### Writing the order

After step 9, in the same transaction, in this order:

1. **The contact number's limit** is applied, as "The confirmation limits" below. This is also done before any final refusal of steps 5, 6, 8 and 9 is recorded. The address's limit is the caller's, after acceptance returns and before the commit.
2. **The order number.** The business day is `menu::availability`'s for the time read. If the state row's `order_counter_date` is that day, the number is `order_counter` plus one. Otherwise it is 1. The row then holds the day and the number.
3. **The order,** in `customer_order`: the quote, the location's state row, the number and the business day; status `accepted`; version 1; the pickup name and the contact number as the session holds them; the six stored amounts of the revision, which are the subtotal, the taxable subtotal, the tax, the total, the rate and the method; the time read as `accepted_at`; and `pickup_at`, which is that time plus the revision's preparation minutes.
4. **The lines,** in `order_line`: every stored value of each of the revision's lines, copied. Nothing is read from the menu.
5. **The first event,** in `order_event`: action `accepted`, no status before, `accepted` after, version 1, by the session, at the time read.
6. **The quote** takes the status `accepted`, with the outcome `accepted`, the time read and the contact number.
7. **The location's `change_counter`** rises by one (A7, F5).

A final refusal writes the quote: the status `not_accepted`, the outcome, the reason, the time read and the contact number. It writes no order and takes no number. It raises the location's `change_counter` by one (F5). The counter is raised for every recorded final outcome, whether or not the poll has a notice for it: M1-11 decides what the screen shows, and a rise with nothing new to show costs one idle read.

- **One reading of the clock** (F4). The time read after the location's lock is the one value used for the hours now, for the pickup time that step 8 judges, for the limit's window, and for what is stored: the order's `accepted_at`, its first event's time and the quote's `decided_at` are that reading exactly, and `pickup_at` is that reading plus the revision's preparation minutes. The clock is not read a second time.
- **What moves the change counter, and what never does** (F5). Each recorded final outcome raises it by exactly one: `accepted`, `needs_staff` and `not_accepted`. A late allergy event raises it by one. Nothing else in this task does: not a repeat answered at step 1 or step 2, not `incomplete`, not `reconfirm`, not a repeated late allergy answer, not a 429, and not a request that rolls back.
- **The amounts are copied, never calculated again.** The order's lines and amounts equal the confirmed revision's to the cent. Step 7 has just shown that pricing the cart again gives the same values, so nothing differs. A later change to the menu never alters an order.
- **The first recorded decision is final.** A quote's outcome is written only while its status is `current`. A refused revision never becomes an order: the only way forward is a new revision, deliberately confirmed.
- **If anything fails after the number was taken,** the transaction rolls back: no order, no outcome, and the counter as it was. The next order takes that number.

### The ordering-state row

One row of `location_ordering_state` for each location that has had a use for it: the day's order counter with its business day, and the change counter. It is the row D-13 names as the location's lock. Clarification F2.

- **It is created on genuine first use, and only then.** The request that needs the lock first inserts the row if it is absent and the location has no recorded outcome, which is no quote with an outcome, and so no order. It then locks the row. Each is its own statement, in the request's own transaction. Two requests that find no row at once make one row: the second waits for the first's insert and then locks the same row.
- **A row that is absent where history exists is a fault, and stops acceptance.** If no row can be locked after that, because the location already has a recorded outcome, the request is answered 500 `internal`, with the one failure line of a bare 500, and rolls back. Nothing is created in the row's place, no outcome is recorded, no order is written and no number is taken. The location accepts nothing until the row is put right by hand. The fault is found by the history itself, on any business day, and never by waiting for an order number to repeat.
- **It is never created again with its counters at zero.** That would send the change counter backwards, and the order screen would miss changes.
- **The database protects it too.** An order refers to its location's state row, so the row of a location that has an order cannot be removed. The application's role has no delete on the table at all.
- **Acceptance never proceeds without the lock.**
- **A location with no row has had no recorded outcome and no change.** A reader that finds none reads both counters as zero.
- Only acceptance and the late allergy answer write it here. A late allergy answer never creates it: its order's reference means the row is there, and if it is not, the answer is the same 500. M1-12 takes the same lock for a sold-out change and for an order's steps, and decides at its own review what its first use is.

### The confirmation limits

Decision A5, with Q1 and Q2 and clarification F1.

**What is counted.** One allowance is used when a final outcome is recorded on a revision: `accepted`, `needs_staff` or `not_accepted`. Nothing else uses one. A repeat is answered at step 1 or step 2 and never reaches the limits. `incomplete` and `reconfirm` record nothing and use none.

**When.** The contact number's limit is applied by acceptance, after the outcome is known and before anything is written, under the three locks. Acceptance then tells its caller whether it recorded a final outcome just now. If it did, the HTTP caller takes the address's allowance, while the transaction is still open and before the commit. The number therefore comes first, and acceptance itself never sees an address.

| | The contact number | The address |
|---|---|---|
| Counts | Quotes at this location whose final outcome was recorded later than the time read minus the window, with this session's normalized number as the number recorded on them | Final outcomes recorded for requests from this connection's address, since the address's window began |
| Kept | In PostgreSQL. Each recorded outcome stores the normalized number the session held at that moment, on the quote, and the count reads those | In memory, in this instance, in a table bounded by `RATE_LIMIT_MAX_ADDRESSES`, with M1-18's behaviour when the table is full |
| Scope | One location. Another restaurant's outcomes are never counted, and cannot be: row-level security hides them | Every location together, in one instance. Approximate when there are two instances, as the security design accepts |
| Window | The ten minutes before the time read. It slides | Ten minutes from the address's first counted confirmation, as M1-18's limiter counts |
| Atomic because | Every recording at a location holds its state row, so one recording's count and write cannot interleave with another's | The check and the taking are one step under the table's lock, so requests at once for different quotes can never take more than is left |
| Order | First. Past the limit, nothing is taken at the address | Second. An allowance is taken here only when the number's limit allowed the confirmation |

- **Past either limit:** 429 `rate_limited`, in M1-18's one error shape and with its message, exactly as the session limit answers. The transaction rolls back: no outcome is recorded, no order is written, no revision changes, no counter moves, no use of the session is recorded and the cookie is untouched. No `Retry-After` is sent, as none is sent today. It carries `Cache-Control: no-store` and the cross-origin headers, like every answer of the group. It writes no failure line, because it is not a failure.
- **A 429 uses nothing.** Past the number's limit, no allowance is taken at the address. Past the address's limit, the address's count is not raised, and nothing was recorded that the number's count could read.
- **The limit is the count already recorded.** With the default of 5, five final outcomes for a number are recorded and the sixth is refused. With 10, ten for an address.
- **A recorded outcome stays under the number it was recorded with.** The normalized contact number is stored with the outcome. A customer who is refused and then changes the session's number is still counted under the first number, and brings no count to the second.
- **A rollback that is known gives the allowance back.** If, after the address's allowance was taken, the transaction is known not to have committed, the allowance is returned to the address's window: when the code rolls the transaction back itself, and when the database answers the commit with an error that is not one the program already classes as the connection ending, which are class `08`, `57P01`, `57P02` and `57P03`. Every other failure of a commit keeps the allowance. An allowance is returned at most once, and only to the window it was taken from: if that window has ended, a new one begun included, there is nothing to return.
- **A commit whose result is not known keeps the allowance.** If the connection is lost while the commit is in flight, or the database ends it with one of those codes, the backend cannot tell whether the outcome was recorded. The request is answered as the failure it is, by M1-18's rules. The allowance stays taken, because the outcome may be recorded. The number's count is read from what is stored, so it is exact either way. The customer's repeat then finds the truth: a recorded outcome is returned at step 1 or step 2 and uses nothing more, and if nothing was recorded the confirmation is decided afresh and takes a second allowance. At worst one address is counted once too often for one window. Never two orders: the database allows one order for a quote and one accepted quote for a session.
- **A request with no connection address** never reaches acceptance: the session limiter answers it 500 first, as M1-18 has it.
- **The general limit stays, untouched** (M1-06): 60 session requests a minute for an address, counted before anything else, C6 included. No setting, behaviour or assertion of it is changed. Its file gains the address's count for confirmations, and nothing else.
- **Twenty copies of one confirmation use one allowance.** One records the outcome. The other nineteen wait for the session's lock and are answered at step 1.
- **For M1-09:** a confirmation refused with 429 records nothing and writes no job, so it can never become an order later. When a confirmation is first recorded before its outcome, that record becomes what is counted, so that a `processing` poll and the job's own run use nothing. M1-09's review settles the rest.

### After a refusal, and after an order

Decision A10. These are the rows of the interface design's table that M1-23 left to this task.

**The session's latest revision** is the one with the highest number, whatever its status. C4, C6 and C7 all mean that one. A session has at most one revision with the status `current`, and the latest is `current`, `accepted` or `not_accepted`.

Each C4 is now decided in this order, under the session's lock. Rows 2 to 4 are M1-23's, with "current" read as "latest".

| | When | Result |
|---|---|---|
| 1 | The session has an accepted order | `locked`, reason `order_accepted`. Nothing is priced and nothing changes. The answer carries the accepted revision as stored |
| 2 | The latest revision's status is `current`, and the cart and its freshly priced snapshot are equivalent to it | `priced`. That revision is returned. No quote is written |
| 3 | Otherwise, and `based_on_revision` is the latest revision's number, or 0 when the session has no quote | `priced`. A new revision, one higher, with the status `current`. A `current` one before it becomes superseded. A refused one keeps its status and its recorded outcome |
| 4 | Otherwise | `stale`. Nothing changes. The answer carries the latest revision as stored, or null when there is none |

- **A deliberate review:** the same cart, built on the refused revision, is row 3. It is a new revision, priced and checked again, and it must then be confirmed deliberately.
- **A delayed copy of an old request never revives a refused checkout:** the same cart built on an older revision is row 4. Nothing is written, and the refused revision is still the latest. Its recorded outcome is read from C7.
- **A malformed cart on a locked session** is still 400 when the defect is one of the body's form, at step 4 of the request. A defect only pricing can find is not looked for: row 1 comes first.

**C5 after an order** is `locked`, reason `order_accepted`. Nothing in the session changes: no detail, no version and no time. `locked` comes before `saved` and `stale`, and after a 400 for the body's form. C5 after a refusal is not locked: the details can be changed, and the refused revision stays refused.

**C7** returns the latest revision as stored, with its problems, and prices nothing. `last_outcome` is the latest revision's recorded outcome, or `null` when it has none. `notices` is worked out from the data when read:

| Notice | Present |
|---|---|
| `call_restaurant` | Exactly while the latest revision's recorded outcome is `needs_staff` |
| `allergy_alert` | Whenever the session's order has an `allergy_disclosed` event |

Each has the plan's wording as its `text`. Neither is stored.

### An allergy disclosed after acceptance

P-4, as the owner modified it, and the plan's section 2.

When C5 reaches a session that has an accepted order, the answer is `locked` and nothing in the session or in the order's lines, amounts or status changes. Then, in the same transaction and under the session's lock:

1. The order's row is locked, and then the location's state row, in that order, as an order's own steps will take them. The state row is never created here: the order's reference means it exists.
2. **If the request carries an allergy answer of `yes` or `uncertain`, and the order's status is not `collected`:**
   - If the order has no `allergy_disclosed` event, one is appended: the action, the answer given, the order's current status as both the status before and the status after, the order's version plus one as the resulting version, the session, and the time read after the lock. The order's version rises by one, and the location's change counter rises by one.
   - If it already has one, nothing is written.
   - Either way the answer carries `allergy_alert` true. A caller who lost the first answer is still told.
3. **Otherwise** the answer carries `allergy_alert` false and nothing is written: an answer of `no`, no allergy answer in the request, and any answer for a collected order.

- **Once for an order.** `uncertain` and then `yes` leave one event, which records `uncertain`. The database holds the rule: it refuses a second such event for an order (A14).
- **The session's own stored answer is not changed.** It stays the "no" the order was accepted on. The event is the record of what was disclosed and when.
- The order screen's `flags` entry and its warning are M1-11's and M1-13's, worked out from this event.
- Resolving the warning, and refusing Ready or collection while it stands, need `order_flag` and are M2.

### Preliminary requests for the POST route

M1-06's rule, with one more row.

| Route | Method | Request headers approved | Credentials |
|---|---|---|---|
| `/api/v1/o/{code}/session/confirmation` | POST | `content-type`, `x-ls-request` | Yes |

The answer is M1-23's "The answer, exactly", with `Access-Control-Allow-Methods: POST`. A preliminary request for GET or PUT on this route, or one that asks for another header, is 404. This is the check M1-19's finding O3 left for the first route that does not take GET: today the rule approves GET on any route it does not name.

Every answer of C6 to an origin on the allowlist carries `Access-Control-Allow-Origin` with that origin and `Access-Control-Allow-Credentials: true`, and every answer carries `Cache-Control: no-store`. The two lists that name the session routes, in `backend/src/http/cors.rs` and `backend/src/http.rs`, each gain this route.

### Customer data

- The pickup name, the contact number and the allergy answer are never written to a log, an error or a diagnostic. No log event is added by this task.
- The number stored with a recorded outcome is the same personal data. It is read only to count, and is never returned and never logged.
- C6 returns no name and no whole number. `reconfirm` carries the details as C5 returns them, with the number's last four digits.
- A reason is one of the fixed codes. It never says anything about another order or another customer.

### For the tasks that follow

- **Acceptance knows nothing of HTTP** and needs no credential. It is given the restaurant's transaction, the session, the revision, the details version and three values from the settings: the most of one item on a line, the contact number's limit and the window. It takes its own three locks in order, and returns the outcome and whether it recorded a final outcome just now. It never sees an address. M1-09's job and M1-16's `confirm_order` use the same function.
- **The nine steps are decided from values already read,** in one place, so that M1-09 can ask whether a confirmation is valid without deciding it.
- **The time is read by acceptance, after the location's lock.** No caller supplies it. M1-09 reuses this function and changes none of its rules: it adds its own check of the 120 seconds at that reading, and its own recording before it. The one thing its review may move is where the limits are applied, to that recording.

## Left to the task that first needs it

Decision A4. None of these is built here, and each owning task's file says so.

| Item | Owner |
|---|---|
| On `quote`: when a confirmation was first received, the details version it confirmed, and the status `confirmation_expired` | M1-09 |
| The job that completes a confirmation, the outcomes `processing` and `expired`, the notice `staff_callback`, and a new revision when the details moved after a confirmation was recorded | M1-09 |
| On `customer_order`: when it was acknowledged, made ready and collected. The grant to change its status and its pickup time | M1-12 |
| On `order_event`: a device as the actor, the actions of an order's steps and what each set | M1-12, with the `device` table of M1-11 |
| The WebSocket notice of a change, with its first listener | M1-13 |
| On `customer_order`: the channel | M1-15, with the session's channel |
| On `quote` and `customer_order`: the kitchen note. The word stems of P-5, their check between steps 5 and 6, and the reason `kitchen_note` | M1-16 |
| On `customer_order`: the payment mode. C6 answers `pay_at_pickup` as a constant, as C1 answers `payment_options` | M3, with the second mode |
| The cancelled status, its time and its reason. The quote status "sent to review". `order_flag` | M2 |

**Kept, and why.** The four order statuses `accepted`, `acknowledged`, `ready` and `collected` are in the column's rule from this task, because the late allergy rule is decided by whether an order is collected, and its tests place an order in each. Nothing in this task moves an order out of `accepted`: M1-12 does.

## Exact values

These are P-8's values for this task. **The owner approved them on 2026-12-31** (A9, P2). Money, text, identifiers and instants follow the rules C1, C2 and C4 already use. For a given case no field is ever absent, a list is always a list, and only a field named as nullable is ever `null`.

**Settings.** A missing one takes its default, and a value outside its range stops the start.

| Setting | Default | Range | Meaning |
|---|---|---|---|
| `CONFIRMATION_ADDRESS_LIMIT` | `10` | 1 to 100000 | Most final outcomes recorded for one address in one window |
| `CONFIRMATION_NUMBER_LIMIT` | `5` | 1 to 100000 | Most final outcomes recorded for one contact number at one location in one window |
| `CONFIRMATION_LIMIT_WINDOW_MS` | `600000` | 1 to 3600000 | The window's length, for both |

The names a development command accepts become twenty-seven. Each is added in `dev/local.sh`, in `NAMES` in `backend/tests/tooling.rs` and, at closure, in the README, by the rule M1-26 set.

**C6, the request.** Sent as JSON, as M1-23 defines it.

| Field | Type | Rule |
|---|---|---|
| `revision` | Whole number | Required. 1 to 2147483647 |
| `details_version` | Whole number | Required. 0 to 2147483647 |

**What a 400 says,** by M1-23's rules and codes, with one entry in `fields`. The first defect, in this order: `body` with `unreadable`; `body` with `too_large`, which is found before the body is read; `revision`, with `missing` or `invalid`; `details_version`, with `missing` or `invalid`; and last a field the contract does not name, at `body` with `unknown_field`. A value outside its range, a number with a fraction or an exponent, text, `null`, true and false are each `invalid`.

**C6, the answers,** each with status 200.

| Outcome | Body |
|---|---|
| `accepted` | `outcome`; `order` |
| `reconfirm` | `outcome`; `changed`, a list; `quote` and `problems`, the latest revision in C4's shape; `details`, in C5's shape |
| `needs_staff` | `outcome`; `reason`, one of `allergy`, `item_needs_staff`, `large_order` |
| `not_accepted` | `outcome`; `reason`, one of `outside_hours`, `no_hours`, `closed_at_pickup` |
| `incomplete` | `outcome`; `missing`, a list |

| Field | Values |
|---|---|
| `order.number` | Text. The day's number for the location, with at least three digits: `001`, `042`, `1204` |
| `order.total_cents`, `order.total_text` | The order's total, and its text |
| `order.pickup_estimate_minutes` | The confirmed revision's preparation minutes |
| `order.payment` | `pay_at_pickup` |
| `changed` | Never empty. In this order, each at most once: `revision`, `details`, `price`, `contents`, `preparation_time`. The first two come only from step 3, and the last three only from step 7 |
| `missing` | Never empty. In this order, each at most once: `cart`, `allergy_answer`, `pickup_name`, `contact_number`, `cart_problem` |

**C4 and C5, `locked`,** with status 200.

| Case | Body |
|---|---|
| C4, locked | `outcome`; `reason`, which is `order_accepted`; `quote`, the accepted revision as stored; `problems`, that revision's |
| C5, locked | `outcome`; `reason`, which is `order_accepted`; `details`, the stored details; `allergy_alert`, true or false |

The answers M1-23 defined for `priced`, `stale` and `saved` are unchanged, field for field.

**C3 and C7.** The seven fields M1-23 defined, with these three now filled.

| Field | Value |
|---|---|
| `quote`, `problems` | The latest revision as stored, whatever its status, and its problems. `null` and `[]` when the session has no quote |
| `last_outcome` | `null`, or an object of four fields: `outcome`, which is `accepted`, `needs_staff` or `not_accepted`; `revision`, the revision it was recorded on; `reason`, the recorded reason, and `null` for `accepted`; `order`, C6's `order` object for `accepted`, and `null` otherwise |
| `notices` | A list of `{ "kind", "text" }`, in this order when both could be present: `call_restaurant`, `allergy_alert`. The text is the plan's |

**Database values.**

| Where | Values |
|---|---|
| `quote.status` | `current`, `superseded`, `accepted`, `not_accepted` |
| `quote.outcome` | `accepted`, `needs_staff`, `not_accepted`, or null |
| `quote.outcome_reason` | `allergy`, `item_needs_staff`, `large_order`, `outside_hours`, `no_hours`, `closed_at_pickup`, or null |
| `customer_order.status` | `accepted`, `acknowledged`, `ready`, `collected` |
| `order_event.action` | `accepted`, `allergy_disclosed` |
| `order_event.allergy_answer` | `yes`, `uncertain`, or null |

### Worked examples

Every amount below is a literal in a test. The seed gives `all-hours` a rate of 9375, 15 minutes and a limit of 5000 cents, and it is always open. `closed-cafe` has no hours. A is M1-23's first cart, two Idli with Tomato and one Bottled Water: subtotal 1248, tax 103, total 1351. B is one Chana Masala and C is one Dal Tadka: each has a subtotal of 999, a tax of 94 and a total of 1093. T is one Wedding Tea, which is marked as needing staff: subtotal 249.

**An order.** On a new session at `all-hours`, with cart A as revision 1, and a name, a number and an allergy answer of `no`, which make details version 1.

```
POST /api/v1/o/all-hours/session/confirmation
{ "revision": 1, "details_version": 1 }
```

```
{ "outcome": "accepted",
  "order": { "number": "001", "total_cents": 1351, "total_text": "$13.51",
             "pickup_estimate_minutes": 15, "payment": "pay_at_pickup" } }
```

The stored order has the number 1, status `accepted`, version 1, a subtotal of 1248, a taxable subtotal of 1098, a tax of 103, a total of 1351, the rate 9375 and the method `subtotal_half_up`, two lines equal to the quote's, and one event. Its `pickup_at` is its `accepted_at` plus 15 minutes.

**The outcomes, each from a session otherwise complete,** at `all-hours` unless the row says.

| Case | Outcome |
|---|---|
| The same request again, and again with `{ "revision": 9, "details_version": 0 }` | `accepted`, the same order, number `001`. Still one order |
| Allergy answer `yes`, and again with `uncertain` on another session | `needs_staff`, `allergy` |
| Allergy `not_answered`, no name, an empty cart | `incomplete`, missing `cart`, `allergy_answer`, `pickup_name`, in that order |
| A cart with a `sold_out` problem | `incomplete`, missing `cart_problem` |
| A session with no quote | `incomplete`, missing `cart` |
| Revision 1 confirmed when the latest is 2 | `reconfirm`, changed `revision`, carrying revision 2 |
| Details version 1 confirmed when the current is 2 | `reconfirm`, changed `details`, carrying the same revision and the current details |
| Both stale | `reconfirm`, changed `revision`, `details` |
| A stale revision and an allergy answer of `yes` | `reconfirm`, changed `revision`. Nothing is recorded |
| At `closed-cafe` | `not_accepted`, `no_hours` |
| At a location with hours, outside them | `not_accepted`, `outside_hours` |
| Cart C, after Dal Tadka's price is changed to 1099 | `reconfirm`, changed `price`, with a new revision whose total is 1202. No order |
| Cart C, after Dal Tadka is marked sold out | `reconfirm`, changed `contents`, with a new revision that carries `sold_out`. Confirming that one is `incomplete`, missing `cart_problem` |
| Cart C, after the preparation time is changed to 25 | `reconfirm`, changed `preparation_time`, with a new revision of 25 minutes |
| Cart C, after both the price and the preparation time are changed | `reconfirm`, changed `price`, `preparation_time` |
| At a location open now and closed at the pickup time | `not_accepted`, `closed_at_pickup` |
| Cart T | `needs_staff`, `item_needs_staff` |
| Cart T, with the limit set to 100 | `needs_staff`, `item_needs_staff` |
| Cart B, with the limit set to 998 | `needs_staff`, `large_order` |
| Cart B, with the limit set to 999. The total, 1093, is over it and the subtotal is not | `accepted` |
| Cart B, with the limit set to 1000 | `accepted` |

**After a refusal,** on one session at `all-hours`, with cart B as revision 1 and an allergy answer of `yes`.

| Step | Sent | Result |
|---|---|---|
| 1 | C6, revision 1 | `needs_staff`, `allergy`. Revision 1 is `not_accepted` |
| 2 | C7 | Revision 1, `last_outcome` `needs_staff` with `allergy` and revision 1, and the notice `call_restaurant` |
| 3 | C5, allergy `no` | `saved`. The details are not locked |
| 4 | C6, revision 1, the new details version | `needs_staff`, `allergy`, as recorded. Nothing is decided again |
| 5 | C4, cart B, built on 0, from an old tab | `stale`, carrying revision 1. One quote |
| 6 | C4, cart B, built on 1 | `priced`, revision 2. Revision 1 is still `not_accepted` |
| 7 | C7 | Revision 2, `last_outcome` `null`, no notice |
| 8 | C6, revision 1 | `needs_staff`, `allergy`, as recorded. No order |
| 9 | C6, revision 2 | `accepted`, order `001` |
| 10 | C4, any cart, and C5, any detail | `locked`, `order_accepted` |
| 11 | C5, allergy `yes` | `locked`, `allergy_alert` true. One event, the order at version 2 |
| 12 | C5, allergy `yes` again, and then `uncertain` | `locked`, `allergy_alert` true. Still one event, version 2 |
| 13 | C7 | Revision 2, `last_outcome` `accepted` with the order, and the notice `allergy_alert` |

### Time in tests

The time is read from the database after the location's lock, and no request, setting or caller can supply it. Tests therefore do not depend on the hour they run at, in one of two ways.

- **A pure rule is tested with moments passed as values:** the business day and the next number, whether a pickup time is inside business hours, and the nine steps over values already read. These are unit tests, and they are where an exact minute is shown: a pickup time one minute before a period's end and exactly at it, an order twenty minutes after midnight that belongs to the business day before, and the counter on the same day and on the next.
- **A request is tested against stored data arranged around the database's own time:** `all-hours` for open, `closed-cafe` for no hours, a fixture location whose only period is on the weekday three days after its local date for `outside_hours`, and a fixture location with whole-day periods today and tomorrow and a preparation time of 2940 minutes for `closed_at_pickup`. For a second restaurant that is open at any hour, a fixture gives `night-owl` a whole-day period on every weekday. For the next business day, the state row's stored day is moved back.
- **A run across midnight** changes the business day, and so the counter. A test of order numbers therefore reads each order's business date and judges the numbers within it.

## Database changes

One migration, with the schema snapshot and the query metadata regenerated and committed. On the existing table it widens one rule and adds four optional columns, so the program M1-07 leaves keeps working while it is applied. Check V5.

**`quote`, changed**

| Column | Type | Rule |
|---|---|---|
| `status` | `text` | The rule now allows `current`, `superseded`, `accepted` and `not_accepted` |
| `outcome` | `text` | Null, or `accepted`, `needs_staff` or `not_accepted` |
| `outcome_reason` | `text` | Null, or one of the six reasons |
| `decided_at` | `timestamptz` | Null, or when the outcome was recorded |
| `decided_contact_number` | `text` | Null, or the normalized contact number the session held when the outcome was recorded, in the session's form |

- A `current` or `superseded` quote has no outcome, no reason, no time and no number. A quote with an outcome has a time and a number.
- An `accepted` quote has the outcome `accepted`, no reason and a time.
- A `not_accepted` quote has the outcome `needs_staff` or `not_accepted`, a reason that belongs to that outcome, and a time.
- At most one `accepted` quote for a session (Q6), beside M1-23's at most one `current`.
- An index on the location, `decided_contact_number` and `decided_at`, over the rows that have an outcome, for the contact number's count and for the check of a location's history.

**`location_ordering_state`**

| Column | Type | Rule |
|---|---|---|
| `location_id` | `uuid` | Primary key |
| `restaurant_id` | `uuid` | Not null. With `location_id`, it refers to the location, and the pair is unique, for the order's reference |
| `order_counter_date` | `date` | Null until the first order |
| `order_counter` | `integer` | Not null. Default 0. Not below 0. It is 0 exactly when the date is null |
| `change_counter` | `bigint` | Not null. Default 0. Not below 0 |

No row is added by the migration, by a trigger or by the seed. A row is created on genuine first use (Q3, F2).

**`customer_order`**

| Column | Type | Rule |
|---|---|---|
| `id` | `uuid` | Primary key |
| `restaurant_id`, `location_id`, `quote_id` | `uuid` | Not null. Together they refer to the quote. **At most one order for a quote.** `restaurant_id` and `location_id` together also refer to the location's row of `location_ordering_state`, which therefore cannot be removed while the location has an order (F2) |
| `order_number` | `integer` | Not null. From 1. **Unique for a restaurant, a location and a business date** |
| `business_date` | `date` | Not null |
| `status` | `text` | Not null. One of the four |
| `version` | `integer` | Not null. From 1 |
| `pickup_name` | `text` | Not null. 1 to 60 characters |
| `contact_number` | `text` | Not null. `+1` and ten digits, in the session's form |
| `subtotal_cents`, `taxable_subtotal_cents`, `tax_cents`, `total_cents` | `bigint` | Not null, with the quote's own rules: none below 0, the taxable subtotal no more than the subtotal, the total the subtotal plus the tax |
| `tax_rate_thousandths`, `tax_method` | `integer`, `text` | Not null, with the quote's own rules |
| `accepted_at`, `pickup_at` | `timestamptz` | Not null. The pickup time is not before the acceptance |

Unique on `(restaurant_id, location_id, id)`, for its lines and events.

**`order_line`.** The columns and rules of `quote_line`, with `order_id` in place of `quote_id`: the position, unique within an order; the menu item, kept for reporting; the item's name; the quantity; the base price, the unit price and the line total; the taxable mark; and the options.

**`order_event`**

| Column | Type | Rule |
|---|---|---|
| `id` | `uuid` | Primary key |
| `restaurant_id`, `location_id`, `order_id` | `uuid` | Not null. Together they refer to the order |
| `action` | `text` | Not null. `accepted` or `allergy_disclosed` |
| `from_status` | `text` | Null exactly for `accepted`. Otherwise one of the four statuses |
| `to_status` | `text` | Not null. One of the four. `accepted` for the action `accepted`. Equal to `from_status` for `allergy_disclosed` |
| `allergy_answer` | `text` | `yes` or `uncertain` for `allergy_disclosed`. Null otherwise |
| `order_version` | `integer` | Not null. From 1. Unique within an order. 1 for `accepted` |
| `ordering_session_id` | `uuid` | Not null. With the restaurant and the location, it refers to the session |
| `occurred_at` | `timestamptz` | Not null |

At most one `allergy_disclosed` event for an order (A14).

- Row-level security with the standard policy, on all four new tables.
- The two structured columns of `order_line` are read and written as text through a cast, as M1-23's are.
- The migration adds no database function and no trigger.

**What the application's role may do.**

| Table | Granted |
|---|---|
| `quote` | Beside M1-23's: update on `outcome`, `outcome_reason`, `decided_at` and `decided_contact_number` |
| `location_ordering_state` | Select and insert. Update on `order_counter_date`, `order_counter` and `change_counter` |
| `customer_order` | Select and insert. Update on the one column `version` |
| `order_line` | Select and insert |
| `order_event` | Select and insert |

No delete anywhere. A stored line and a stored event can never be changed. Of a stored order only its version can, until M1-12.

**Inherited assertions that change.** Five, and no other. Four are in `backend/tests/isolation/catalogue.rs`:

1. The list of tables that must exist gains the four.
2. The list of expected unique rules gains theirs.
3. The list of tables the application's role may select from gains the four.
4. The exact assertion of what the application's role may update on `quote` gains the four columns, and the same exact assertion is written for each of the four new tables: precisely the grants in the table above, nothing further for the application's role, and nothing for the resolver's. For every other table and column the assertion is unchanged.

The fifth is the list of accepted names:

5. `NAMES` in `backend/tests/tooling.rs` gains the three settings. No assertion in that file changes.

Nothing else inherited changes. In particular the seed files, the count the seed prints, the exact list of database functions, M1-02's test that inserts and deletes a location as the application's role, and every assertion of M1-23's and M1-06's tests stay as they are: a session with no recorded outcome has `last_outcome` `null` and `notices` `[]`, and its latest revision is its current one.

**Transactions and locks.** Each request is one transaction. The order of locks is D-13's: the session, then the quote, then the location's state. The late allergy answer takes the session, then the order, then the location's state. No request takes them in another order, and none takes an order's row after the location's state.

| Request | In the transaction |
|---|---|
| C6 | Lock the session's row, and check and record its use, as M1-06 does. Lock the session's latest quote. Steps 1 to 4. Lock the location's state row, and read the time. Steps 5 to 9. The number's limit. Write. The address's limit, by the caller. Commit |
| C4 | As M1-23 has it, with the latest quote locked whatever its status, and row 1 decided before anything is priced |
| C5 | Lock the session's row. If the session has an accepted order: lock the order, then the location's state, and decide by "An allergy disclosed after acceptance". Otherwise as M1-23 has it |
| C7 | As M1-23 has it, with the latest quote, its outcome, and the order and its event where there is one |

## Files this task may change

| File | Change |
|---|---|
| One new file in `db/migrations/`, `db/schema.sql`, `backend/.sqlx/` | The four tables, the changes to `quote`, the snapshot and the metadata |
| `backend/src/ordering.rs` and the files under `backend/src/ordering/`, with new files beside them | Acceptance, the late allergy answer, the latest revision in `cart.rs`, and `locked` |
| The session group's files under `backend/src/http/`, new files beside them, `backend/src/http/cors.rs` and `backend/src/http/limit.rs` | The route, its body, its answers, C7's three fields, the row for a preliminary request, the credentials header, a session started by C3's route alone, and the address's count |
| `backend/src/config.rs` | The three settings |
| `backend/src/http.rs` | Only what the new route needs: its place among those answered with `Cache-Control: no-store`, and a line that declares a new file |
| New test files under `backend/tests/`, and unit tests in the files above | This task's tests |
| `backend/tests/isolation/catalogue.rs` | The four named changes |
| `backend/tests/tooling.rs`, `dev/local.sh`, `.env.example` | The three names, and their placeholders. Nothing else |
| `backend/tests/support/`, and the existing test roots | Additions only, and a line that declares a new test module. A test's setup may change. Its assertions may not |

Nothing else. In particular: no change to `backend/src/pricing.rs`, `backend/src/menu/` or `backend/src/jobs/`, no new crate or crate feature, no seed change, nothing under `frontend/`, and no workflow. A new source file is allowed only where it keeps a file to one purpose. `README.md` and the design documents are updated by Claude Code at closure, from Codex's report.

## Out of scope

- The durable confirmation: the first-confirmation time, the job, the 120 seconds, `processing` and `expired` (M1-09).
- Refusing an order because no order screen is ready (P-2), number verification (P-11), channel modes, pauses, the unpaid-order safeguard, catering, the review route, payments and texts.
- A kitchen note (M1-16). The telephone grace of D-14 (P-4 d).
- An order's steps after acceptance, and a sold-out change (M1-12). The order screen (M1-11, M1-13) and the WebSocket notice (M1-13).
- The page. It first sends a confirmation in M1-10.
- `order_flag`, resolving an allergy warning, and refusing Ready or collection while one stands (M2).
- Removing an order's or a session's data (M1-24).

## Acceptance criteria

**An order**

1. The worked example "An order" gives exactly its answer, field for field, and the stored order, its two lines and its one event hold exactly the values stated. The quote is `accepted`, with its outcome and its time. The location's change counter is exactly one higher than it was.
2. An order's lines and amounts equal the confirmed revision's stored values, one for one and to the cent. After the menu's prices, names and rate are then changed, the order and its lines are byte for byte what they were.
3. Every row of "The outcomes" gives its outcome, its reason, its lists in their stated order, and every other value its row states. None but `accepted` leaves an order, an order line, an order event or a moved order counter. `incomplete` and `reconfirm` leave the change counter where it was, and each recorded refusal raises it by exactly one.
4. Each reason and each entry of `changed` and of `missing` is produced by its own condition and by no other, with a test for each that also shows a nearby case that does not produce it.

**The nine steps**

5. **First match.** With several steps applying at once, the answer is the earliest: a stale revision with an allergy answer of `yes` is `reconfirm` and records nothing; `not_answered` with no hours is `incomplete`; `yes` with no hours is `needs_staff` with `allergy`; outside hours with a changed price is `not_accepted`; a changed price at a location closed at the pickup time is `reconfirm`; a staff item over the limit is `item_needs_staff`.
6. **Step 1.** After an order, C6 naming any revision and any details version, a revision that does not exist included, returns the same order. One order, one number, and the change counter is not moved by any of them.
7. **Step 2.** A final refusal is returned as recorded after its cause is removed. For each of the six reasons, the cause is removed after the refusal: for `allergy`, the answer changed to `no`; for `item_needs_staff`, the item's staff mark cleared; for `large_order`, the limit raised; for `outside_hours` and for `no_hours`, a period added that holds the present moment; for `closed_at_pickup`, a period added that holds the pickup time. The same request, and one naming the new details version, is then still refused with the same reason, no order exists, and `decided_at` is what it was.
8. **Step 3.** Every stale case of "The outcomes" records nothing: no outcome, no revision, and the quote rows byte for byte what they were.
9. **Step 4.** `incomplete` records nothing, and the same revision is accepted once the gap is filled and the new details version is named.
10. **Step 7.** A reprice that changes nothing issues no revision. Each of a price, a name, a sold-out mark, the rate, the preparation time and an item's taxable mark, changed between pricing and confirming, gives `reconfirm` with a new revision that holds the new values, the right words in `changed`, and no order. The revision that was named is superseded.
11. **Step 9.** The three limit rows of "The outcomes" hold, with the limit read from the location at confirmation: 998, 999 and 1000 against a subtotal of 999 and a total of 1093.
12. **Hours.** `no_hours` at `closed-cafe`, `outside_hours` and `closed_at_pickup` at the fixture locations of "Time in tests", and the unit tests of the exact minutes named there. **A pickup time exactly at closing** is `closed_at_pickup`, and one minute before it is accepted, by those unit tests with the moments passed as values (F4).

**Order numbers**

13. Orders for one location run 1, 2, 3 within a business day with no gap and no repeat: for each business date the orders carry, their numbers start at 1 and none is missing or repeated, so that a run across midnight still passes. With the state row's stored day moved back, the next is 1. The unit tests show the business day of a moment after midnight in an overnight period.
14. A failure after the number was taken leaves nothing: with a rule added to the test's own database that refuses the first event, the answer is 500 with one failure line, there is no order, no outcome and no line, and the counter is what it was. With the rule removed, the same request is `accepted` with that number.

**After a refusal, and after an order**

15. Every step of "After a refusal" gives its result, and the rows of `quote`, `customer_order` and `order_event` are those stated after each.
16. A delayed request never revives a refused checkout: step 5 writes nothing, and after it the latest revision is still the refused one.
17. After an order, C4 with any cart, a malformed-for-pricing one included, and C5 with any detail are `locked`, and the session's quotes and details are byte for byte what they were.
18. C7 gives the latest revision, `last_outcome` and `notices` exactly as "Exact values" has them: for a new session, after `incomplete`, after each kind of refusal, after a deliberate review and after an order.

**An allergy disclosed after acceptance**

19. Steps 11 to 13 of "After a refusal" hold. The order's lines, amounts and status and the session's stored answer are what they were. The event holds the answer given, the order's status as both statuses, version 2 and the session. The location's change counter is exactly one higher after step 11, and is not moved by step 12.
20. C5 with an answer of `no`, and with no allergy answer, after an order: `locked`, `allergy_alert` false, no event, the same version and the same change counter.
21. For an order whose status a fixture has set to `acknowledged` and to `ready`, a late `yes` raises the event, with that status on both sides. For one set to `collected`, the answer is `locked` with `allergy_alert` false and nothing is written.
22. The database itself refuses a second `allergy_disclosed` event for an order.

**The confirmation limits**

23. **Twenty at once, with both limits at their defaults.** Twenty C6 for one quote, held on the session's row until `pg_locks` shows as many waiting as the pool allows, and then released: twenty answers of `accepted` with one order and one number. Then, from the same address, nine more sessions with nine other numbers are each `accepted`, and a tenth is 429. So the twenty used one allowance at the address.
24. **The same for the number.** After twenty C6 for one quote whose session holds a number, four more sessions with that number are each `accepted`, the next is 429, and a session with another number is still `accepted`.
25. **Each limit by itself.** With the address's limit raised, the sixth final outcome for one number is 429. With the number's limit raised, the eleventh for one address is 429. A refusal counts as an acceptance does: five `needs_staff` for a number, and the next confirmation is 429.
26. **What is not counted.** A repeat of an accepted confirmation, a repeat of a refusal, `incomplete` and `reconfirm` are each sent twenty times and use nothing.
27. **Scope and window.** Five final outcomes for a number at another location, placed by a fixture, do not count here. With the five here moved back by more than the window, the next confirmation is not refused.
28. **The 429, exactly.** The status, the body and the headers are those of "The confirmation limits". The quote, the order tables, the session's last use and the counters are what they were, and no failure line is written.

**Authorization and isolation**

29. C6 without a credential, with one that is not valid, with another location's, and for an ended session is 401 with the challenge. The count of `ordering_session` rows is what it was, and no `Set-Cookie` but the clearing one is sent.
30. C6 without `X-LS-Request`, or from an origin that is not trusted, is 403. C6 that presents only a valid private link in `X-LS-Link` is 401. Nothing is written.
31. One session's credential never confirms, reads or locks another session's quote at the same location: a revision number that exists only for the other session is `reconfirm` or `incomplete` for this one, and the other's rows are untouched.
32. A session at one restaurant never reaches another's: with orders at `all-hours` and at the second restaurant's fixture location of "Time in tests", each sees its own, the numbers of each run from 1, and the application's role reads no row of the other's four tables.
33. Each defect of "What a 400 says" gives its entry, in the stated order whichever was written first. A body one byte over the limit is 400 before the credential is looked at.
34. Every answer of C6, an error included, carries `Cache-Control: no-store`. From the allowed origin, a 200 of each outcome and a 400, 401, 403, 404 and 429 carry the two cross-origin headers, and from any other origin neither.
35. A preliminary request for POST to the route, asking for both headers in either order and any letter case, for one or for none, is 204 with exactly the stated headers. One asking for GET, for PUT or for a third header is 404.
36. With a name and a number saved and an order placed, refused, repeated and limited, the captured log holds neither, no allergy answer and no body.
37. A use of the session: `last_used_at` has moved after a C6 answered 200 with each outcome, and is exactly what it was after a 400, a 429 from a confirmation limit and a 500.

**Concurrency**

Each of 38 to 43 holds the row its requests must wait for from a second connection, waits with a deadline and no fixed delay until `pg_locks` shows them waiting, and then releases it, so that with the lock removed from the code the requests are never both seen waiting and the test fails. Each runs its race ten times in one run of the gate, on fresh sessions. Afterwards `pg_locks` shows no lock on the tables of this task, every request has been answered, and none with a 5xx. Each runs by "Limits in tests", so that no limit decides its result.

38. **A cart change against a confirmation.** Either the order holds the confirmed revision and the change is `locked`, or the change is a new revision, the confirmation is `reconfirm` with `revision`, and there is no order. There is never an order whose lines differ from the revision that was confirmed.
39. **A detail against a confirmation.** Either the order holds the name and the number the confirmation named and the change is `locked`, or the change is `saved`, the confirmation is `reconfirm` with `details`, and there is no order.
40. **An allergy answer of yes against a confirmation.** If the answer is first, the confirmation is `reconfirm` with `details`, and nothing is accepted. If acceptance is first, the answer is `locked` with `allergy_alert` true and the order carries the event. There is never an accepted order with a stored answer of yes and no event.
41. **Two late allergy answers together:** one event, version 2, both answers `allergy_alert` true.
42. **Many sessions at one location.** Eight confirmations from eight sessions, held on the location's state row: eight orders, numbered without a gap or a repeat by criterion 13's rule.
43. **A location that stops being active while a confirmation waits** for the location's state row: 404, and nothing is recorded.

**The database**

44. The grants are exactly the table's. An update of a stored order's amount or status, of a line, of an event, and any delete are each refused with PostgreSQL's code `42501`.
45. The database itself refuses: a second order for a quote; a repeated number for a location and a business date; a second accepted quote for a session; an `accepted` quote with a reason; a `not_accepted` quote with no reason, or with a reason of the other outcome; a `current` quote with an outcome; an order whose total is not its subtotal plus its tax; an event whose version repeats within its order.
46. **The state row is created once.** The first confirmation at a location with no row creates it. With a second connection that has inserted the row and not committed, two first confirmations from two sessions are sent, both are seen waiting, and after the commit there is one row and two orders with the numbers 1 and 2. A rejected confirmation at a location with no row, such as `incomplete`, creates none.
47. **A state row that is missing where history exists** (F2). (a) After a recorded refusal and no order, the row is removed by a fixture: the next confirmation that reaches step 5 is 500 with one failure line, no row is created, and nothing is recorded. (b) With one order accepted, removing the row is refused by the database itself, with PostgreSQL's code `23503`. (c) Across a business day: with one order whose stored business date, and the state row's stored day, are moved back to the day before, the reference is dropped in the test's own database and the row removed. The next confirmation, on the new business day, is 500: no order with the number 1, no row with its counters at zero, nothing recorded. (d) In case (c), a late allergy answer for the order whose row is gone is 500 and writes nothing. With the row and the reference put back as they were, the same confirmation is `accepted` with the next number.
48. The four named catalogue changes and the one named change in `backend/tests/tooling.rs` are the only changes to an inherited assertion, and the catalogue test fails if the application's role is given any privilege on the five tables beyond those named.

**Earlier work**

49. Every one of the 218 backend and 60 frontend tests that pass on `main`, 278 in all, is present by name and passes, with no assertion changed but the five named.
50. `backend/src/pricing.rs`, `backend/src/menu/`, `backend/src/jobs/` and the seed files are unchanged.
51. **From M1-23's review, O1.** `contract_order` gains four cases through `parse`, with no change to the reading of a cart: a line's defective named field before that line's unnamed field; an unnamed field on line 0 before a defect on line 1; a line's defect before an unnamed field of the root; and `too_many` at `lines` before a defective first line.
52. **The report states,** for each of the ten acceptance steps of the data design's section 5, whether M1 implements it, and where.

**Added by the owner's final clarifications of 2026-12-31**

53. **One reading of the clock** (F4). For an accepted order, `accepted_at`, the first event's time and the quote's `decided_at` are the same instant, to the microsecond, and `pickup_at` is exactly that instant plus the revision's preparation minutes. For a refusal, `decided_at` is the one reading too. **And it is read after the lock:** in criterion 42's race, every order's `accepted_at` is later than the database's time that the holding connection read immediately before it released the state row.
54. **The change counter** (F5). It is exactly one higher after each recorded final outcome: an acceptance, and a refusal of each of the six reasons. It is not moved by a repeat of any of them, by `incomplete`, by `reconfirm`, by a 429 from either confirmation limit, by a 500, or by a repeated late allergy answer.
55. **A known rollback gives the address's allowance back** (F1). With the address's limit at 1 and a rule added to the test's own database that makes the commit fail, a confirmation is answered 500 and nothing is recorded. With the rule removed, the same confirmation is `accepted`, and is not 429. A control with no failing rule shows the second confirmation of another session refused with 429.
56. **Requests at once cannot exceed what is left** (F1). Eight confirmations from eight sessions with eight numbers, held on the location's state row until all are seen waiting, with the address's limit at 5: exactly five are `accepted` and three are 429, there are five orders, and their numbers have no gap. Then eight sessions that hold one number, with the number's limit at its default and the address's raised: exactly five are recorded and three are 429.
57. **A 429 uses nothing** (F1). After the five of criterion 56 are recorded for a number, ten more confirmations with that number are each 429, and the count the limit reads is still five: with one of the five moved back past the window, the next is recorded. The unit tests of the address's count show that a refused attempt leaves the count as it was, that a returned allowance lowers it by one, and that one returned after its window ended changes nothing. With the address's limit at 6, after those five and those ten, a session with another number is `accepted`: the ten refused took nothing at the address. A returned allowance is returned once, and one returned after a new window has begun changes nothing.
58. **A recorded outcome stays under the number it was recorded with** (F1). Five sessions with one number are each refused with `needs_staff`, and each then changes its number to a second one. A sixth session with the first number is 429. A session with the second number is not refused. The stored `decided_contact_number` of each of the five is the first number.
59. **The general limit on session requests is intact** (F1). With `SESSION_RATE_LIMIT_REQUESTS` at its default and both confirmation limits raised, the sixty-first session request in a window is 429 when it is a C6, exactly as M1-06 has it for C7, and reaches no handler: nothing is read or written for it. No setting, behaviour or assertion of that limiter is changed: `backend/src/http/limit.rs` gains only the address's count for confirmations, and the limiter's own tests keep their assertions.

## Failure scenarios

1. **Two confirmations of one quote make two orders.** Criteria 6 and 23.
2. **An answer is lost and the customer confirms again.** The same order, or the same refusal. Criteria 6 and 7.
3. **A cart is changed while it is being confirmed.** Never an order whose lines differ from what was confirmed. Criterion 38.
4. **A detail or the allergy answer changes while a confirmation is decided.** Criteria 39 and 40.
5. **A price, an item's availability or the preparation time changed after the customer last saw the cart.** Nothing is accepted, and the customer is shown the change. Criterion 10.
6. **An empty cart, or a customer who never answered the allergy question, becomes an order.** Criteria 3 and 9.
7. **A refused order appears later,** from a delayed request, a repeat or a second tab. Criteria 7 and 16.
8. **Two orders at one location take the same number, or a number is skipped.** Criteria 13, 14 and 42.
9. **The transaction fails part of the way.** Nothing is kept. Criterion 14.
10. **A late allergy answer is lost, or raises two warnings.** Criteria 19, 21, 22 and 41.
11. **A confirmation with no valid credential makes a session, or reaches another session's quote.** Criteria 29 and 31.
12. **One restaurant's orders, numbers or limits touch another's.** Criteria 27 and 32.
13. **An honest repeat is refused by a limit,** or twenty copies use twenty allowances. Criteria 23, 24 and 26.
14. **The location has no state row, or loses it.** On genuine first use one is created. Where history exists nothing is accepted and nothing is created in silence, on the same business day or a later one. Criteria 46 and 47.
15. **A customer's name, number or allergy answer reaches a log.** Criterion 36.
16. **The page cannot read a confirmation's answer,** because a list of session routes was not extended. Criteria 34 and 35.
17. **An honest customer is refused for a failure that was the backend's.** A known rollback gives the allowance back. Criterion 55.
18. **A customer escapes a limit by changing the session's number,** or a refusal follows them to a number that is not theirs. Criterion 58.
19. **The order screen misses a refusal, or is told of a change that did not happen.** Criterion 54.

## Feasibility checks

Codex runs these before implementing, in disposable copies with their own database, and removes them afterwards. Each can be run on `main` as it is, with a disposable prototype where the table says so. A check that meets its stop condition stops the work and is reported.

| # | Check | Expected | Stop if |
|---|---|---|---|
| V1 | With today's code and no new table: for every quote of M1-23's worked examples, a cart with a problem and one with an archived option among them, rebuild the cart from the stored lines, price it again with nothing changed, and compare by M1-23's equivalence | Equivalent every time | Any cart prices unequal to its own stored revision. That would be an endless `reconfirm`, and the owner decides |
| V2 | A disposable handler that locks one session's row and holds it briefly, behind the real session group, with the pool at 10 and the acquire time at 3000 ms: twenty requests at once on one session | Twenty answers of 200. The time the last one took is recorded | Any 503, 500 or pool timeout. The owner then decides between a larger pool for the test and a smaller count |
| V3 | In a disposable database, a table with the standard policy and an update grant on one column only: `SELECT ... FOR UPDATE` on a row as the application's role, for a table shaped like `location_ordering_state` and one like `customer_order` | The lock is granted, and a second connection is seen waiting in `pg_locks` | A table-level update grant is needed |
| V4 | In the same database, three rows locked in the order session, quote, state by eight connections at once, with the state row held until all eight are seen waiting. Ten times | All eight are seen waiting each time, then each completes. No deadlock | A deadlock, or the waiting cannot be seen |
| V5 | A prototype of the migration applied to a database that holds M1-23's sessions and quotes, and then M1-07's program run against it: C4, C5 and C7 | Existing quotes are unchanged and every request answers as before | A row is refused by the new rules, or the program fails |
| V6 | A disposable copy of the route rule with the POST route added: preliminary requests for POST, GET and PUT, asking for both headers, one, none and a third | 204 for POST with exactly the stated headers. 404 for each of the others | The rule cannot name the route's method without restructuring what M1-06 and M1-23 built |
| V7 | With today's `menu::hours` and `menu::availability` and the two fixture locations of "Time in tests", evaluated at the database's time and, as a pure call, at 00:05, 12:00 and 23:55 local | `outside_hours` at the first and open-now-closed-at-pickup at the second, at every one of those moments | Either fixture's result depends on the hour |
| V8 | With a prototype of the migration, as the application's role under the policy: on a location with no state row, insert-if-absent and then lock, from two connections at once, the second sent while the first has inserted and not committed. Then all of `backend/tests/isolation` run against the prototype migration | The second is seen waiting, and after the commit there is one row, locked by each in turn. `backend/tests/isolation.rs` and `backend/tests/isolation/writes.rs` pass with no change at all, the test that inserts and deletes a location as the application's role among them, and `backend/tests/isolation/catalogue.rs` passes with only the four named changes. With the order's reference in the prototype, removing the state row of a location that has an order is refused with `23503` | Two rows, an error in either connection, or any other inherited isolation assertion that fails. The owner then decides |
| V9 | In a disposable database: a rule, such as a deferred constraint trigger, that makes `COMMIT` fail with a server error after every statement has succeeded. Then a commit on a connection whose server process is ended from a second connection while it waits | The first is reported by the driver as a database error with PostgreSQL's code, and the transaction is rolled back. The second is reported as an input or output error, or as a database error with one of the codes the program classes as the connection ending. Either is told apart from the first by its code, with the approved driver and no added feature. What the driver reports is recorded | They cannot be told apart, or the rule cannot be added to a test's own database without changing an inherited fixture. The owner then decides |

## Required tests

- **Integration, with the database and the built program:** every worked example and table above, the authorization and isolation criteria, the limits, the grants and constraints, and the log.
- **Unit:** the address's count, with its taking, its refusal and its return; the nine steps over values, with a case for each step and for each pair of the "first match" criterion; the three words of `changed`, with a case for each stored value; the business day and the next number; a pickup time against business hours; the body's entries; and M1-23's four cases.
- **Concurrency:** criteria 23, 24, 38 to 43, 46 and 56, by holding a row until the requests are seen waiting.
- **Inherited tests** keep their names and their assertions, but for the five named changes.

**Limits in tests.** Every request of a test comes from one address, and the 429 of each limit is the same answer, so a test says which limits it sets.

- A test that is not about a limit starts the program with the session limit and both confirmation limits high enough that none can be reached.
- Criteria 23 and 24 keep both confirmation limits at their defaults, and raise only `SESSION_RATE_LIMIT_REQUESTS`, because their own setup makes more than 60 requests in a minute.
- Criterion 25 raises the one limit it is not about. Criteria 55 to 58 set the one limit each names and raise the others, and criterion 59 keeps the session limit at its default and raises both confirmation limits.
- Criteria 26 to 28 keep the confirmation limit each is about at its default, raise the other, and raise the session limit. Criterion 26 then shows that the limit is reached exactly where it would be without the repeats.
- **A 429 is attributed.** Wherever a criterion expects a 429 from one limit, a control beside it repeats the same requests with that one limit raised and gets no 429.
- A race that is repeated uses a fresh session and a different contact number each time.

## Verification

The steps are those of `AGENTS.md`, "Development workflow".

- **While implementing,** Codex runs the feasibility checks, focused tests as it builds, and `make check` once before it hands off. It does not run the final verification.
- **The final verification, once,** by `$verify-task M1-08`, after Claude Code's static review has passed: on an exact export of the reviewed candidate, in a cleared environment with a disposable database, `make db-up`, `make migrate`, `make prepare` and `make check`. Then one order by hand with `curl`, over the local HTTPS, sending both headers and keeping the cookie: C3, C4, C5, C6, C7, the same C6 again, a C4 that is `locked`, and a late allergy answer. Its report gives the candidate's tree, the commands and their real output, the table of cases with each expected and actual value, the result of each feasibility check, each equivalent technique, the count of tests by program against the 218 and 60 inherited, and for every row whether it was run or reused.
- **Four kinds of evidence, kept apart in every report:** the inherited tests; the tests this task adds; the feasibility checks; and the deliberate faults.
- **The gate is not run again** by the review, by the acceptance review or by the closure. The closure requires the implementation commit's tree to equal the verified tree. This task completes no plan checkpoint, so no independent gate is owed.
- **After a correction,** Codex runs focused regression tests and the checks the correction affects, Claude Code rechecks, with independent reinspection because every part of this task is a sensitive boundary, and the final verification is run on the corrected candidate.
- **Evidence is used again only while what it depends on is unchanged,** by the rule in `AGENTS.md`. "Definition of done" names what each demonstration depends on.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition:

- **No floating point on an amount.** In the files this task changes, an amount, a quantity, a rate, a limit and a count are whole numbers from the request to the database and back.
- **Criterion 52's table** is in the report.
- **Each fault below is shown once,** in a disposable copy with that one change, to fail a named test, beside a passing control. None is committed. Each is owed by the final verification. Codex may show one earlier, while it implements, and then records it in its implementation record with the SHA-256 of every file it depends on.

| # | Fault | Where the change is made | Caught by criterion |
|---|---|---|---|
| 1 | The session's existing order not looked for first, so a second confirmation tries to write a second order | `ordering` | 6 and 23 |
| 2 | The session's row not locked by a confirmation: neither the `FOR UPDATE` nor the update of the last use, which locks the row too. Removing one of the two alone changes nothing, as M1-23's fault 7 records | `ordering` and the handler | 23 and 38 |
| 3 | A recorded refusal decided again on a repeat | `ordering` | 7 |
| 4 | A revision that is not the latest accepted | `ordering` | 3 and 38 |
| 5 | The details version not compared | `ordering` | 3, 39 and 40 |
| 6 | A stale request with an allergy answer of yes recorded as `needs_staff` | `ordering` | 5 and 8 |
| 7 | An empty cart accepted | `ordering` | 3 |
| 8 | `not_answered` read as "no". An answer of `uncertain` accepted | `ordering` | 3 |
| 9 | The hours not checked at confirmation | `ordering` | 12 |
| 10 | The cart not priced again, so that the stored amounts are accepted after a price change | `ordering` | 10 |
| 11 | The reprice compared by total alone, so that a sold-out mark is accepted | `ordering` | 10 |
| 12 | The pickup time not checked against business hours | `ordering` | 12 |
| 13 | The limit compared with the total | `ordering` | 11 |
| 14 | A subtotal equal to the limit sent to staff | `ordering` | 11 |
| 15 | An item that needs staff accepted | `ordering` | 3 |
| 16 | The location's state row read without its lock, and the next number worked out from that read. The update of the counter still waits for the row, so removing the lock alone changes nothing | `ordering` | 42 |
| 17 | The counter not started again on a new business day. The counter raised outside the transaction | `ordering` | 13 and 14 |
| 18 | The order's amounts calculated again from the menu after acceptance | `ordering` | 2 |
| 19 | The quote left `current` after its order was written | `ordering` | 1 and 17 |
| 20 | A refused revision returned as `priced` to the same cart built on it. A new revision made for the same cart built on an older one | `ordering` | 15 and 16 |
| 21 | A second `allergy_disclosed` event written on a repeat, with the database's rule removed in the copy. A collected order alerted | `ordering` | 19, 21 and 22 |
| 22 | The change counter not raised by an acceptance. The order's version or the change counter not raised by a late allergy answer | `ordering` | 1 and 19 |
| 23 | A session started by C6 when no credential is valid | The handler | 29 |
| 24 | A preliminary request for GET approved on the POST route | `backend/src/http/cors.rs` | 35 |
| 25 | `Cache-Control: no-store` or the credentials header left off C6's answers | `backend/src/http.rs`, `backend/src/http/cors.rs` | 34 |
| 26 | An allowance used by every request that reaches acceptance | `ordering` and the handler | 23, 24 and 26 |
| 27 | The number's count not limited to the window. The count taken across locations | `ordering` | 27 |
| 28 | An outcome recorded and then 429 answered without rolling back | The handler | 28 |
| 29 | The state row locked without being created first, so that the first order at a location fails | `ordering` | 46 |
| 30 | A name, a number or an allergy answer written to a log line | The handler | 36 |
| 31 | The address's allowance kept after a known rollback | The handler, `backend/src/http/limit.rs` | 55 |
| 32 | The address's count checked before acceptance and raised only after the commit, so that requests at once all pass the check | The handler, `backend/src/http/limit.rs` | 56 |
| 33 | The number's count read from the sessions' present numbers, and not from the number stored with each outcome | `ordering` | 58 |
| 34 | A state row created again where the location has a recorded outcome | `ordering` | 47 |
| 35 | A recorded refusal not raising the change counter. A repeat raising it | `ordering` | 54 |
| 36 | The clock read a second time for `pickup_at` or for `accepted_at`. The time read before the location's lock, or taken from the transaction's start | `ordering` | 53 |

**What each demonstration depends on.**

- **A fault** depends on the source file it changes, on the test file that catches it, and on the inputs that all of them share: this task's migration, `db/schema.sql`, `backend/.sqlx/`, `backend/Cargo.toml`, `backend/Cargo.lock`, `backend/src/pricing.rs`, `backend/src/menu/`, `backend/src/config.rs`, the seed files under `dev/` and `backend/tests/support/`. A correction that changes none of a fault's files leaves its record usable. One that changes a shared input means every fault is shown again.
- **The order by hand** depends on the session group's files under `backend/src/http/`, `backend/src/http.rs`, the files under `backend/src/ordering/`, this task's migration, `backend/examples/development.rs` and `dev/local.sh`.
- **Not shown at run time, and accepted by the owner (P7): a commit whose result is not known.** Its rule is written under "The confirmation limits" and its two halves are shown apart: check V9 shows that the driver tells a refused commit from a lost connection, and the unit tests show that only the first returns an allowance. Losing a connection during a real commit inside a test of the program is not required.
- **A feasibility check** is made before implementing and is not repeated, unless the library or the file it examined changes.
- **No observation by the owner is required** (Q7).

## Pending after this task

- **M1-09** keeps two rules the owner set on 2026-12-31: a confirmation refused with 429 can never become an order through a job, and details changed after a durable confirmation need a new revision and the customer's explicit confirmation. It adds the durable confirmation: the first-confirmation time and the confirmed details version on the quote, the job, the 120 seconds read at acceptance's own reading of the time, `processing`, `expired` and `staff_callback`. It reuses this task's acceptance and changes none of its rules, records a time only for a valid confirmation, and makes the recorded confirmation what a limit counts.
- **M1-10** has the page confirm, and handles each outcome, `locked` and the notices.
- **M1-11** reads an order's number, name, number and pickup time, works out `flags` from the `allergy_disclosed` event, and reads a location with no state row as a counter of zero.
- **M1-12** adds the order's steps, their times, the device as an actor, and its grants. It takes the same location lock.
- **M1-13** adds the WebSocket notice of a change, raised with the change counter.
- **M1-15 and M1-16** add the channel and the kitchen note, with the stems and the reason `kitchen_note`, and call the same acceptance for the telephone.
- **[M1-24](M1-24-customer-data-retention-and-deletion.md)** decides how long an order's name and number are kept, and the number stored with a quote's recorded outcome.
- **Before the first production deployment,** the recovery runbook for a missing ordering-state row is written (P8). The plan's section 8 holds it.
- **M2** adds verification, readiness, modes, pauses, the unpaid-order safeguard, the review route and `order_flag`.

## Carried from earlier closures

- **M1-23's O1** is taken here, as criterion 51 (A14).
- **M1-03's O1,** the public menu's filter and the read of the current moment in the HTTP module, is not needed here: acceptance reads the menu and the hours through `menu`, as M1-23's cart does. It stays deferred to M1-16.
- **M1-19's O3,** a preliminary request permitted only for a method its route takes, is closed for this route by criterion 35.

## Completion

**Completed, and accepted by the owner, on 2026-12-31,** on the acceptance review's verdict, "ready with minor issues". This section records the outcome. When the task was closed, the text above this section was changed in one place only: the status line.

- **Specification commit:** `ab0c7d1036ba2397346d153557e0aa63afc99025`, "docs: approve M1-08 confirmation and acceptance". It was local on `main` and is published with this task's branch.
- **Implementation commit:** `2aec694d2543429cc483fe184cf636a2a77f7007`, "feat(ordering): add confirmation and atomic order acceptance (M1-08)", on the branch above. Forty-two paths: fifteen changed, twenty-four new and three deleted. Its tree is `1e2adf2ed6f291245a2cfe234e490797cf03964a`, which is the tree that was reviewed, verified and accepted, and its parent is the specification commit.
- **What was built.**
  - **The migration,** `202612310001_acceptance.sql`: the four tables, each with row-level security and the standard policy; on `quote`, the two added statuses and the recorded outcome with its reason, its time and its contact number, under one rule that ties them together; one accepted quote for a session and one `allergy_disclosed` event for an order, each held by an index; and an order's reference to its location's state row. No function and no trigger. The application's role cannot delete from any of them.
  - **Acceptance,** in `backend/src/ordering/acceptance.rs`. Steps 1 to 4 are one function of values already read, and steps 5 to 9 another, which asks for the hours, the reprice and the pickup hours only when an earlier step has not already decided. The time is read once, with the location, in the statement after the state row's lock.
  - **The state row** is inserted only when the location has no quote with an outcome, and then locked. A row that cannot be locked is a 500.
  - **The limits.** The number's count runs under the three locks before anything is written. The handler takes the address's allowance after acceptance returns and before the commit, rolls back to 429 when there is none, and returns it when the database refuses the commit with a code that is not a connection ending.
  - **The cart and the details.** `cart::latest` replaces `cart::current`, and reads the highest revision whatever its status. A cart sent after an order is `locked` before anything is priced. The details' read now locks the session's row, so acceptance takes its own three locks.
  - **The handler,** in `backend/src/http/sessions.rs`: the route, its body, its answers, `last_outcome` and `notices` on C7, and a session started by the start route alone. The two lists of session routes, in `cors.rs` and `http.rs`, and the row for a preliminary request, each gained the route.
  - **A locked cart or details request records no use of the session.** It follows "nothing in the session changes". The owner accepted it, as O3 below.
  - **Three settings,** in the configuration, the example settings, the script and the tooling test.
  - **Twenty-nine tests:** twenty-four in three new files under `backend/tests/foundation/carts/`, and five unit tests.
  - Nothing under `frontend/`, `backend/src/pricing.rs`, `backend/src/menu/` or `backend/src/jobs/`, no seed change, no new crate or feature, and no workflow.
- **Independent review, by Claude Code with the `architecture-reviewer`.** One full static review, which passed with minor issues: no required finding, and four optional ones, O1 to O4, below. The owner asked for no correction and no recheck. Codex's own gate while implementing predated four of the tests. The final verification ran on the reviewed tree and supersedes it.
- **Runtime verification by Codex, once,** on 2026-12-31 from 20:10 to 20:24 UTC, on an exact export of the candidate tree, with an empty home folder, a build from nothing, offline, and a database project of its own.
  - **All 59 acceptance criteria, the 19 failure scenarios, the 9 feasibility checks and the 36 deliberate faults were supported. Every one was run, and none was reused.**
  - **The gate,** `make db-up`, `make migrate`, `make prepare` and `make check`, passed once, with 247 backend tests (77 in the library, 11 development, 96 foundation, 13 isolation, 16 menu and 34 tooling) and 60 frontend tests, none failed, ignored, skipped or filtered.
  - **All 278 inherited tests are present by name.** Twenty-nine are new.
  - **The migration** was applied to a database that held the previous version's sessions and quotes, and the previous program kept answering C4, C5 and C7. All 235 exported files were byte for byte the same after each generator, the schema snapshot and the query metadata among them, and the seed printed the count it printed before.
  - **By hand,** with `curl` over the local HTTPS: a session, a cart, the details and a confirmation gave order `001` at $13.51; the same confirmation again gave the same order; a cart and the details were then `locked`; a late allergy answer of yes gave `allergy_alert` true; and a link alone, and another location's cookie, were each 401 with no cookie set.
  - **Each fault** failed its named test in a fresh copy, beside a passing control.
  - **The table of the data design's ten acceptance steps** is in the report, by criterion 52.
- **No observation by the owner was required,** by decision Q7.
- **Acceptance review by Claude Code, on 2026-12-31.** It validated the evidence and ran nothing. Two comparisons establish identity, and the owner asked that they be stated apart. The base tree in the runtime report is the tree of the commit the work started from, `21d0c738e1698acd926e2947b77bb8e123ab4c17`. The candidate tree in the report, the tree of the export that was verified, and the tree rebuilt from the checkout are one value, the tree above. The report's review digest was the digest of the review on disk.
- **No gate at closure.** The staged index and then the implementation commit were each required to have the candidate tree, and did. This task completes no plan checkpoint.
- **Failures and retries.**
  - No failure of the gate.
  - **Two supplemental fault controls failed at first.** A source file restored with its old timestamp was not compiled again, so the faulty program ran a second time. Codex showed the identical executable, forced the build, and both controls then passed. The 36 required faults did not use that mechanism.
  - **The frontend's 60 names were not recognised at first,** because of the terminal's colour codes. The same transcript was read again, and the gate was not run again.
- **The owner's decisions at acceptance, on 2026-12-31.**
  - **The candidate tree is accepted,** and one message authorized the closure: both commits, the deferrals in M1-09, the reconciliation in M1-06, the push of the task branch and one pull request.
  - **The five recorded limits are accepted.** They are under "Limitations" below.
  - **O3 is accepted as built,** with M1-06's wording reconciled and the late allergy answer unchanged. **O1, O2 and O4 are deferred to M1-09,** as the table below has them.
  - **The recovery runbook for a missing ordering-state row stays required before the first production deployment.** The plan's section 8 holds it.
  - **The regression baseline for later tasks** is 247 backend and 60 frontend tests, 307 in all.
- **Limitations.**
  - A commit whose result is not known was not shown at run time. Check V9 showed that the driver reports a refused commit with `P0001` and an ended session with `57P01`, and a unit test shows that only the first returns an allowance.
  - Verified on one Apple Silicon Mac, on macOS only.
  - No browser sent a confirmation. M1-10 observes it when the page first confirms.
  - Three equivalent techniques, each declared by Codex: outcomes at another location were placed by real requests through `annex`, made active for the test; the `outside_hours` and `closed_at_pickup` cases rewrite the periods of `all-hours`; and in the race of twenty copies ten requests wait for the row while ten wait for a connection.
  - The verification claims no isolation of the whole environment from the network.
- **Publication.** On 2026-12-31 the owner authorized pushing this branch, with the specification commit beneath it, and opening one pull request into `main`. The task is published on its branch by that pull request, and the owner merges it in GitHub.

### Deferred, and when each returns

By the owner's decision of 2026-12-31. None blocks this task. Each is an optional finding of the review.

| Item | What it is | Returns |
|---|---|---|
| O1 | No committed test compares a refusal's `decided_at` with the release of the location's row. The code stores the one reading for both outcomes, the comparison is tested for orders, and a held refusal passed once in the verification | M1-09, which adds its 120-second check at the same reading |
| O2 | The three new settings have no unit test of their ranges. Six starts with a value outside a range were refused once in the verification | M1-09, which adds the next settings |
| O3 | A `locked` cart or details request records no use of the session, where M1-06's table said that C4 and C5 answered 200 refresh the idle time. **Accepted as built.** M1-06's table now states the exception | Closed |
| O4 | Two 401 answers, for no cookie and for another location's cookie, are not asserted to carry no `Set-Cookie`. The code clears a cookie only when one was presented, and both cases passed once over HTTPS in the verification | M1-09, the next task to add tests of C6 |
