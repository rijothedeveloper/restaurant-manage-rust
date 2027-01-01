# M1-27: Order tracking, the private link and what the ordering page needs

Status: Completed, accepted by the owner on 2027-01-01. "Completion" holds the record. The owner approved the specification that day, with amendments A1 to A4, decisions T10 to T14 and "Exact values". It was Draft until then. Written on 2027-01-01, when the owner split M1-10 in two after its pre-implementation review returned "changes required before approval". This task is the backend half. [M1-10](M1-10-web-ordering-flow.md) is the page, and follows it. Later that day the owner accepted amendments A1 to A4 and decisions T10 to T13 as design directions, and then approved the task, with the clarification recorded as T14.

| | |
|---|---|
| Depends on | M1-09, completed and merged, for the confirmation's record, its outcomes and C7. M1-06, M1-23 and M1-08, completed and merged, for the session, the private link, the cart and the order |
| Followed by | M1-10, whose page uses everything this task builds |
| Owner's decisions | Decided on 2027-01-01, and recorded below. P-8 is settled for this task: the owner approved "Exact values" that day. P-4 and P-10 as the plan's section 12 has them |
| Checkpoint | None of the plan's. Checkpoint C is M1-10's |
| Branch | `task/M1-27-order-tracking-and-what-the-page-needs` |
| Estimate | Provisional, and accepted by the owner as provisional on 2027-01-01: founder 10 to 12 hours. Codex 12 to 16 hours of working time. Review 3 to 4 hours. Estimates, not limits |

## Objective

Give the ordering page what it cannot get today: a read-only view of one order for whoever holds its private link, a way to rebuild the cart the server holds, and a way to tell a confirmation that is recorded and waiting from an ordinary cart.

For a customer, the private link shows the order's number, status, items, total and pickup time, for a limited time, and shows nothing about who ordered. For a restaurant, nothing a link holder can do changes an order, and no link shows another restaurant's order.

## References

- [interface design](../docs/api/interface-design.md): section 2, C3 to C8, and "Tracking"
- [security design](../docs/security/security-and-operations.md): section B, the private link; section E
- [data design](../docs/database/domain-and-data-design.md): section 5
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2, the header `X-LS-Link`; section 13, "M1-10 reviewed and split on 2027-01-01"
- [M1-06](M1-06-ordering-session-cart-details.md): "Two authorities: the cookie and the link", and the private link's form
- [M1-23](M1-23-cart-management-and-customer-details.md): C4, C5 and the quote's body
- [M1-08](M1-08-confirmation-and-acceptance.md) and [M1-09](M1-09-completing-a-confirmation.md): C6, C7, `last_outcome`, `notices`, and "What each answer of C6 means"
- The merged code: `backend/src/ordering.rs`, `backend/src/ordering/cart.rs`, `backend/src/http.rs`, `backend/src/http/sessions.rs`, `backend/src/http/changes.rs`, `backend/src/http/cors.rs`, `backend/src/http/ordering.rs`, `backend/src/http/files.rs`, `backend/src/config.rs`

## The owner's decisions

Decided on 2027-01-01, on M1-10's pre-implementation review.

| # | Decision |
|---|---|
| T1 | **M1-10 is split in two.** This task holds the tracking request, the private link's authorization, the page's route, the cart's restoration fields and the backend contract changes the page needs. M1-10 keeps the page and checkpoint C. Each follows the whole workflow: independent review, one verification, acceptance, closure and a manual merge |
| T2 | **Privacy.** A notice that concerns an allergy is given through C8 in neutral wording. The complete safety warning stays in the authenticated session, on C7. A private link never shows an allergy reason, a customer's contact details or other personal information it does not need |
| T3 | **The tracking request uses the public counter,** provisionally. M1-10 measures the traffic and recommends final limits before any production deployment |
| T4 | **The link's limits are configuration fields,** with no new environment name. The 168-hour rule for a session with no order is kept exactly. The 60-day limit has a precise boundary in the location's time zone. The rule "resolved, and 14 days more" is carried into [M1-12](M1-12-order-lifecycle-and-sold-out.md) by name |
| T5 | **Returned quote lines carry their option identifiers.** The backend stays the authority for a cart's contents and its prices |
| T6 | **An explicit indicator of a pending confirmation in C3 and C7 is to be evaluated.** It is evaluated below, under "Amendments for the owner's approval", and is built only if the owner approves it |
| T7 | **M1-09's durability, idempotency and expiry are preserved.** Any amendment to an approved contract is identified separately for the owner's approval |
| T8 | **The baseline is 285 backend and 60 frontend tests, 345 in all,** and every one is kept by name |
| T9 | **Starting another order is evaluated, and is not in this task's scope** until the owner decides it. The evaluation is under "Proposed, and not in scope" |

Decided later on 2027-01-01, as design directions, and final since the owner approved this task that day.

| # | Decision |
|---|---|
| T10 | **A private link carries nothing that depends on an allergy.** C8 gives no notice for an allergy in any wording, because a notice that is present only when an allergy was disclosed discloses it. The page shows the same general guidance to contact the restaurant on every tracking view. This replaces the neutral notice of T2. The complete warning stays in the authenticated session |
| T11 | **Amendments A1 to A4 are accepted** |
| T12 | **Starting another order is deferred to M2,** with the unpaid-order safeguard, requirement C12. It is not built in M1 |
| T13 | **The first recording is not the customer's press.** `first_confirmed_at` is the moment the backend first recorded a confirmation, which can be later than the customer's press. It lets a page stop reading sooner. It never begins, restarts or lengthens a window of automatic repeats. The rule is M1-10's, and this task only gives the two instants |
| T14 | **The one 404 is for a link's authorization and validity, and for nothing else.** Every failure of "The checks, in order" is the same 404. A 429 from the request limit, and a 500 or a 503 from a failure of the program or of the database, keep the contracts every route has, and are never turned into the 404. The owner's clarification at approval |

**Accepted by the owner with the approval, on 2027-01-01:** the link's two limits; the notices' wording as provisional; the public counter for the tracking request as provisional; the four named inherited assertion changes; the baseline of 285 backend and 60 frontend tests; the estimates as provisional; and that "resolved, and 14 days more" is enforced from M1-12. The owner also accepted, for M1-10, the stated limit when two tabs act in the same moment.

**Latitude.** The contracts, the order of the checks, the limits, the privacy rules, the acceptance criteria, the feasibility checks and the stop conditions are fixed. Rust names, the shape of the types, the organisation of modules and tests, and equivalent techniques are Codex's to choose, and each equivalent technique is reported. One boundary on that latitude: `backend/src/ordering/acceptance.rs` does not change, and its inherited unit tests build a `Quote` field by field, so what `pending_confirmation` needs is read beside that type and not added to it.

## Amendments for the owner's approval

Each changes something an earlier, completed task fixed. **The owner approved all four with this task on 2027-01-01** (T11). None changes how a confirmation is decided.

| # | Amendment | Why, and what it touches |
|---|---|---|
| A1 | **C3 and C7 gain one field, `pending_confirmation`.** It is `null`, or an object, when the session's latest quote holds a recorded confirmation, has no outcome and is still current. The object holds that quote's `revision`, the time the confirmation was first recorded, and the database's clock at the read | Today `last_outcome` is `null` both for an ordinary cart and for a confirmation that is recorded and waiting, so a page that was reloaded, or that lost an answer, cannot tell them apart. With the field, the tab that took the customer's press knows when the record is durable, which is the only time it may repeat C6 by itself, and a page that was reloaded can show "We are placing your order" and read C7 without sending C6. The two instants say how long ago the backend recorded the confirmation, by the backend's own clock, so a page can stop reading once that is 120 seconds, and a reload begins nothing again. They are not the customer's press (T13). Whether the field is present is read from stored values, and C7 still decides nothing from the clock, so it stays as M1-09 has it. Three inherited assertions that compare a whole body gain the field, and are named below. It is small and additive |
| A2 | **Every returned quote line gains `option_ids`,** in C3, C4, C6's `reconfirm` and C7 | A cart is sent with option identifiers, and a quote is returned with option names only, so a page cannot send again a cart it was given. The snapshot already stores them. One inherited assertion gains the field |
| A3 | **The cross-origin layer permits one more preliminary request:** a GET to the tracking route that asks for the header `x-ls-link` alone | M1-19 and M1-06 permit a requested header only on the routes that change something. Without this a browser cannot send the link from the page's origin. No existing route changes |
| A4 | **The link's keyed hash is verified before anything is read from the database,** the location included. M1-06's table says the session is read "and only then is the keyed hash checked" | The result is the same, a link presented at another location finds nothing, and a forged link then never reaches the database |

## Scope

### The tracking request, C8

`GET /api/v1/o/{code}/tracking`. It reads, for whoever holds a private link, the status of that one session's order or checkout. It changes nothing.

**The checks, in order.** The first that fails gives the answer, and every failure here is the same 404.

1. The public code has the form M1-03 fixed. Nothing is looked up for a malformed one.
2. The request carries the header `X-LS-Link` exactly once, with exactly the form under "Exact values".
3. The keyed hash is verified against the session's identifier with the link key, in constant time, before anything is read from the database (A4).
4. The location is found by its code, and it and its restaurant are active, as for C1.
5. In a transaction of that restaurant and location, the session is read by restaurant, location and identifier. A link presented under another location's code, or another restaurant's, therefore finds nothing.
6. The link has not ended, by "The link's limits" below, judged by the database's clock in the same transaction.

- **It never reads a cookie.** A session cookie sent with the request is ignored: it is not checked, not cleared and not refreshed, and no cookie is set.
- **It takes no lock and writes nothing.** It does not record a use of the session, and it waits for no row that a confirmation, a job or a sweep holds. It does not use the read that C7 uses, which locks the latest quote.
- **One consistent view.** Everything an answer holds about the order and the outcome is read in one statement. `order` is not `null` exactly when `last_outcome` is `accepted`: an answer never holds the one without the other.
- **It is never a 401.** A missing or wrong secret is a 404 like every other failure of these checks, with no challenge, so that nothing tells a wrong link from an ended one or from a location that does not exist.
- **The 404 is only for these checks** (T14). A request the limit refuses is the 429 every public route gives. A failure of the program or of the database, while a check runs or after, is the 500 or the 503 every route gives. Neither is answered as a 404, so an outage is never shown to a customer as a link that has ended.
- **A changing request that presents only the link is refused,** as M1-06 and M1-23 already have it. This task keeps their tests.

### What a link shows

| The session | `order` | `last_outcome` | `notices` |
|---|---|---|---|
| Has an accepted order | The order, as "Exact values" has it | `{"outcome":"accepted"}` | None, whatever the session's allergy answer and whenever it was given (T10) |
| Its latest revision was refused as `needs_staff` | `null` | `{"outcome":"needs_staff"}` | `call_restaurant` |
| Its latest revision was refused as `not_accepted` | `null` | `{"outcome":"not_accepted"}` | None |
| Its latest revision is `expired` | `null` | `{"outcome":"expired"}` | `staff_callback` |
| Anything else: no quote, an ordinary cart, or a confirmation recorded and not yet decided | `null` | `null` | None |

- **Never shown** (T2): a reason, the pickup name, the contact number or any part of it, the allergy answer, the details, the details version, a cart that was not accepted, a revision number, an item or option identifier, and whether a confirmation is pending.
- **Nothing about an allergy** (T10). C7 keeps `allergy_alert` and its words for the customer's own session. C8 gives no notice for it, in any wording: an answer for an order is the same whether or not an allergy was disclosed, before or after acceptance. The one sentence of general guidance that a tracking view shows is the page's own, is the same for every order, and is M1-10's.
- **A `needs_staff` refusal has three causes in M1:** an allergy answer, an item that staff must take, and an order above the limit for automatic acceptance. C8 gives the same answer for each, so the refusal and its notice do not say which.
- **The restaurant's name, address and contact number are not in C8.** The page reads them from C1, which is public.

### The link's limits

Decision T4. Both are configuration fields, as M1-09's four are, and neither is an environment name.

| The session | The link is answered | Field, and value |
|---|---|---|
| Never led to an accepted order | While the database's clock reads less than 168 hours after the session was made. At exactly 168 hours, and after, it is 404 | 168 hours |
| Led to an accepted order | Through the whole of the 60th day after the order's business date, by the calendar of the location's time zone. From the first instant of the 61st day it is 404 | 60 days |

- **Exactly 168 hours.** The comparison is "the reading minus the session's making time is less than the limit". The making time is written once by M1-06, and nothing this task adds can move it. Resuming or reading the session, and reading through the link, change nothing the check uses.
- **The 60 days are counted in dates, not hours.** The current date at the location is the database's clock converted to the location's `time_zone`. The link is answered while that date is not later than the order's `business_date` plus 60 days. A night on which the clocks change therefore moves nothing.
- **It does not depend on a row being deleted.** [M1-24](M1-24-customer-data-retention-and-deletion.md) removes rows at about those ages, and a link is refused at its limit whether or not that has happened.
- **"Resolved, and 14 days more" is M1-12's** (T4). An order has no time of collection until M1-12 adds it, and nothing moves an order out of `accepted` before then. M1-12's file carries the rule, with the field it needs. Until it is built the 60 days are the only limit on an order's link.
- **A change of the link key ends every link at once,** because no hash made with the old key verifies. That is M1-06's only revocation, and this task shows it.

### Cross-origin, caching and the limit

- **One preliminary request is added** (A3). An OPTIONS request to the tracking route, from an allowed origin, that asks for the method GET and for the header `x-ls-link` alone, is answered 204 with the method, the header, the 600 seconds and the `Vary` entries that M1-19's preliminary answers carry. Any other requested header, and any other method, is refused as today.
- **No credentials.** C8's answers never carry `Access-Control-Allow-Credentials`. From an allowed origin they carry `Access-Control-Allow-Origin` and `Vary: Origin`, errors included.
- **`Cache-Control: no-store`** on every answer of C8, errors included. The route joins the list in `backend/src/http.rs`.
- **The public counter** (T3). C8 joins the group that holds C1 and C2, so a preliminary request and a read each count once against `PUBLIC_RATE_LIMIT_REQUESTS`. It is not a session route, and the session counter and the confirmation limits never see it.

### The page's address

`GET /o/{code}/order` serves the built page, exactly as `/o/{code}` does: the same form check of the code, the same file, the same two headers, no database use, no request limit, and 404 when the built files are absent. `/o/{code}/order/` and any longer path stay 404. This is for local use under `make run`: in the planned deployment the hosting platform serves the page, and its configuration is M1-21's.

### What C3, C4, C6 and C7 gain

- **`option_ids` on every quote line** (A2). An array of the line's option identifiers, in the order of `options`, whose names it already gives. It is present on every line, and empty when the line has no option. It is read from the stored snapshot, and nothing is looked up again.
- **`pending_confirmation` on C3 and C7** (A1). It is present on every answer, and `null` unless the session's latest quote holds a recorded confirmation, has no outcome and has the status `current`. Then it holds that quote's `revision`, its `first_confirmed_at` as stored, and `as_of`, the database's clock at the read. Whether it is present is never worked out from the clock: an overdue confirmation that nothing has decided yet still shows it, and the next repeat of C6 records the expiry, as M1-09 has it.
- **Nothing else changes** in those four answers: no field is renamed, removed or moved, `last_outcome` and `notices` are as M1-09 left them, and C7 still writes nothing but the session's last use.

### A shared file of examples

One new file, `backend/tests/support/ordering-examples.json`, holds one example body for each answer the page handles: C3 and C7 for an empty session, a priced cart, a cart with a problem and its alternatives, a pending confirmation, an accepted order with and without `allergy_alert`, and each of the three refusals with its notice; C4 `priced`, `stale` and `locked`; C5 `saved`, `stale`, and `locked` with and without the warning; each of C6's seven outcomes; C8 for an order, for each refused checkout, for a session with no outcome, and for a 404; and the error bodies a session request gives for 400, 401, 403 and 429. A backend test makes each answer with real requests and compares it with its example, with the values that change between runs replaced by fixed values, each a well-formed value of its field. M1-10's component tests read the same file, so a body the page was tested against cannot drift from the one the backend gives. The existing `examples.json` is not changed: two inherited tests depend on its length and its order.

### For the tasks that follow

- **M1-10** uses C8, the page's address, `option_ids`, `pending_confirmation` and the examples.
- **M1-12** adds an order's later statuses and times. C8 already gives the `status` it finds, so it needs no change for them. M1-12 adds the second limit on an order's link.
- **M1-14** adds the simulated acceptance text to `notices`. C8's notices are a fixed list here, and M1-14 decides whether its notice is shown through a link.

## Proposed, and not in scope

**Starting another order** (T9). **Decided on 2027-01-01, by T12: deferred to M2,** with the unpaid-order safeguard. Nothing of it is built in M1, and the evaluation below is the record M2 starts from. Today one session takes one order. C3 returns the session the cookie names for as long as it lives, which is up to 24 hours, and a cart sent to it is answered `locked`. So a customer who has ordered cannot order again from the same browser until the session ends.

| | |
|---|---|
| The proposal | C3 accepts an explicit request for a fresh session. It is honoured only when the session presented has an accepted order. It then makes a new session, with a new credential and a new private link, and the cookie is replaced. The earlier session, its order and its link are untouched |
| Security | It adds no capability. Anyone can already start a fresh session by opening a private window, and the new credential is random and made by the server, so nothing is fixed by a caller. The condition that an order exists protects a cart from being thrown away by mistake, and is not a security control. The session limiter, the confirmation limits by address and by number, and the address table's bound all still apply. The earlier order stays readable through its link, which the page must show before the customer moves on |
| One consequence for safety | The browser no longer holds the earlier session's cookie. A late allergy answer for the earlier order, which today is recorded through C5 and raises the warning for staff, can then be given only by calling the restaurant. The page would have to say so before the customer starts again |
| A rule that is not built yet | The approved unpaid-order safeguard (requirement C12) is M2's: a further unpaid order from the same contact number, at the same location and in the same service period, while an earlier one is open, is not accepted automatically and goes to staff. So in M2 most second orders of an evening would be sent to staff anyway, and what "Start another order" should lead to depends on that rule |
| Cost | Backend: a way to ask, which is a body or a header on C3 and therefore one more permitted preliminary request, a fifth amendment; one branch in C3; and about eight tests: about 4 to 6 hours of Codex's time. Page: one control on the order-placed view and the warning above: about 1 to 2 hours. Review: about an hour more |
| Recommended placement | **M2, with the unpaid-order safeguard,** so that the entry point and the rule that governs a second order are designed together. M1 is a local demonstration with no real customer, and checkpoint C orders twice by using a private window or a second browser |
| If the owner wants it in M1 | The backend part here, in M1-27, with the fifth amendment, and the control in M1-10. It would then lead to an ordinary second order, which M2 later changes |

## Exact values

These are P-8's values for this task. The owner approved them with the task on 2027-01-01.

**The header.** `X-LS-Link`, exactly once. Its value is 80 characters: the session's identifier in its canonical form, which is 36 characters of lower-case hexadecimal digits and hyphens; a period; and 43 characters of URL-safe base64 with no padding, which encode the 32 bytes of HMAC-SHA-256 over the identifier's canonical text with the link key. It is the part of `private_link` after `#`. Any other length, a second header of that name, an identifier in another spelling, and a hash in another spelling are each the 404.

**C8's statuses.** 200. 404 `not_found` for every failure of "The checks, in order", which are a link's authorization and validity, and for nothing else (T14). 429 `rate_limited` from the public counter. 500 `internal` and 503 `unavailable` as every route has them. Never 401, and never 403. Every error is in the one error shape.

**C8's body,** with status 200. Every field is present on every answer. Only `order` and `last_outcome` can be `null`, and only `notices` and a line's `options` can be empty.

| Field | Value |
|---|---|
| `order` | `null`, or the object below |
| `last_outcome` | `null`, or `{"outcome": …}` with one of `accepted`, `needs_staff`, `not_accepted` and `expired`, and no other field |
| `notices` | An array of `{"kind", "text"}`. It holds `call_restaurant`, or `staff_callback`, or nothing, and never an entry that depends on an allergy |
| `as_of` | The database's clock at the read, as every instant is written |

**`order`.**

| Field | Value |
|---|---|
| `number` | The order's number for its business day, three digits, as C6 gives it |
| `status` | The order's status as stored: `accepted`, and from M1-12 `acknowledged`, `ready` or `collected` |
| `accepted_at`, `pickup_at` | Instants, as stored |
| `lines` | In the order's own order. Each has `name`, `options` (names), `quantity`, `line_total_cents` and `line_total_text`, and nothing else |
| `subtotal_cents`, `subtotal_text`, `tax_cents`, `tax_text`, `total_cents`, `total_text` | As stored on the order, with the display text the backend makes for every amount |
| `payment` | `pay_at_pickup`, as C6 gives it |

**Notices through C8.** Provisional wording, under P-10.

| Kind | Text | Present when |
|---|---|---|
| `call_restaurant` | C7's words: "No order was placed. Please call the restaurant to place this order." | The latest revision's outcome is `needs_staff` |
| `staff_callback` | C7's words: "Simulated: staff would be asked to call the customer. Nothing was created." | The latest revision's outcome is `expired` |

**The preliminary answer for C8.** 204, `Access-Control-Allow-Methods: GET`, `Access-Control-Allow-Headers: x-ls-link`, `Access-Control-Max-Age: 600`, `Access-Control-Allow-Origin` with the origin, and the `Vary` entries M1-19's preliminary answers carry. No `Access-Control-Allow-Credentials`.

**Configuration fields, not environment names.**

| Field | Value |
|---|---|
| The life of a link whose session has no accepted order | 168 hours |
| The life of an order's link, after its business date | 60 days |

The names a development command accepts stay twenty-eight.

**`pending_confirmation`** (A1). `null`, or an object with `revision`, a whole number of 1 or more, and `first_confirmed_at` and `as_of`, two instants written as every instant is.

**`option_ids`** (A2). An array of identifiers in their canonical text, one for each entry of `options`, in the same order.

**Never in a log:** the header's value, the session's identifier, the keyed hash and the link key. C8 writes only the `request` line every request has, with the route's pattern.

## Database changes

None. No migration, no grant and no change to the schema snapshot. The application's role already reads `ordering_session`, `quote`, `customer_order` and `order_line` under its policy. C8 reads no `order_event`: since T10 nothing it returns depends on one. The query metadata is regenerated and committed for the new reads.

## Inherited assertions that change

Four, and no other. Check V2 shows it before anything is built.

1. `backend/tests/foundation/carts/quotes.rs`, `revision_history`: the literal body `first` gains `option_ids` on each of its lines (A2).
2. `backend/tests/foundation/carts.rs`, the literal body of an empty session compared at line 118: it gains `"pending_confirmation":null` (A1).
3. `backend/tests/foundation/sessions.rs`, the literal body compared at line 69: the same (A1).
4. `backend/tests/foundation/carts/details.rs`, the literal body compared at line 127: the same (A1).

Every other inherited test keeps its assertions. In particular, the tests that compare one answer's quote with another's stay true, the cross-origin tests keep their refusals because no existing route changes, and the page's tests in `backend/tests/foundation/files.rs` keep theirs for `/o/{code}`. All four follow from amendments the owner accepted on 2027-01-01.

## Files this task may change

| File | Change |
|---|---|
| `backend/src/ordering.rs`, and the files under `backend/src/ordering/`, with new files beside them | Verifying a link, the read for C8, the link's limits, and the two added fields |
| `backend/src/http/ordering.rs`, `backend/src/http/sessions.rs`, `backend/src/http/changes.rs`, and new files beside them | The tracking route and its body, `option_ids`, `pending_confirmation` |
| `backend/src/http.rs` | The route in the public group, and the `no-store` list. Nothing else |
| `backend/src/http/cors.rs` | The one preliminary request, and C8's answers carrying no credentials header |
| `backend/src/http/files.rs` | The page's second address |
| `backend/src/config.rs` | The two fields, with their test |
| `backend/.sqlx/` | The regenerated query metadata |
| New test files under `backend/tests/`, unit tests in the files above, and `backend/tests/support/ordering-examples.json` | This task's tests and the shared examples |
| `backend/tests/foundation/carts/quotes.rs`, `backend/tests/foundation/carts.rs`, `backend/tests/foundation/sessions.rs`, `backend/tests/foundation/carts/details.rs` | The four named changes |
| `backend/tests/foundation/files.rs`, and the existing test roots | Additions only, and a line that declares a new test module |

Nothing else. In particular: nothing under `frontend/`, no migration, no change to `db/schema.sql`, `backend/src/ordering/acceptance.rs`, `backend/src/ordering/confirmation.rs`, `backend/src/ordering/recovery.rs`, `backend/src/pricing.rs`, `backend/src/menu/` or `backend/src/jobs/`, no new crate or crate feature, no new setting in `dev/local.sh` or `.env.example`, no seed change and no workflow. `README.md` and the design documents are updated by Claude Code at closure, from Codex's report.

## Out of scope

- The page, its screens and everything a browser does. M1-10.
- "Resolved, and 14 days more", an order's later statuses and its times. M1-12.
- Ending one link by itself. M1-06 names it, and the first task that needs it adds it.
- A `Retry-After` header on a 429. M1-18 left it out, and the page's own waiting is M1-10's.
- Starting another order. Deferred to M2 by decision T12.
- Any change to how a confirmation is recorded, decided, expired or swept.
- The hosting platform's configuration for the page's address. M1-21.

## Acceptance criteria

**The tracking request**

1. With a session that has an accepted order, C8 with that session's link answers 200 with the order: its number, its status `accepted`, both instants, each line's name, options, quantity and total, the six amounts with their display text, and `payment`. `last_outcome` is `{"outcome":"accepted"}`, and the amounts equal the ones C6 gave.
2. For a session refused as `needs_staff`, as `not_accepted` and as `expired`, C8 answers 200 with `order` `null`, the outcome alone, and the notices of the table. For `needs_staff` by an allergy answer, nothing in the body holds the word `allergy`, and the body equals the one for `needs_staff` by a large order in every field but `as_of`.
3. For a session with no quote, with an ordinary cart, and with a confirmation recorded and not yet decided, C8 answers 200 with `order` `null`, `last_outcome` `null` and no notice.
4. **Nothing personal** (T2). With a session whose details hold a name, a number and an allergy answer, no answer of C8 holds the name, any four consecutive digits of the number, the allergy answer, a reason, a revision number or an identifier. The test searches the whole body.
5. **Nothing about an allergy** (T10). C8 is read for an accepted order, a late allergy answer then raises the warning, and C8 is read again. C7 now shows `allergy_alert` with its words. C8's second body equals its first in every field but `as_of`: it has no notice, and the word `allergy` is nowhere in it. An order with no late answer gives the same fields and no notice.
6. **It changes nothing.** After any C8, answered or refused, every row of every table is what it was, the session's last use included.
7. **It waits for nothing, and it is one view.** With the session's row, its latest quote and its order each held by another transaction, C8 answers at once with the committed state. Read repeatedly while a confirmation is being accepted, no answer holds the outcome `accepted` with a `null` order, or an order with another outcome. That the order and the outcome are read in one statement is confirmed by the static review, and the repeated read is supporting evidence.

**Authorization and isolation**

8. Each of these is the same 404, byte for byte but for the request identifier: no header; an empty header; the header twice; a value of 79 and of 81 characters; an identifier in upper case; a hash with one character changed; another session's identifier with this session's hash; and a well-formed link for a session that does not exist.
8a. **Operational failures keep their own contracts** (T14). With a valid link, and the database made unavailable and then a privilege of a table C8 reads revoked, by the fixtures the cross-origin tests already use for C2, C8 answers 503 `unavailable` and 500 `internal`, each in the one error shape with `Cache-Control: no-store`, and neither is the 404. With the public limit spent, a valid link and a malformed one are both the 429.
9. **A valid link opens only its own location.** A link made at one location is the 404 under another restaurant's code. It is also the 404 under the code of another location of the same restaurant, with that other location made the restaurant's active one by a fixture and the first made inactive, because a restaurant has one active location at a time.
10. A location that is not active, and a malformed public code, are the 404, and for the malformed code nothing is looked up.
11. **The cookie is not an authority here.** C8 with a valid session cookie and no link is the 404. C8 with a valid link and another session's cookie shows the link's session. No answer of C8 sets or clears a cookie, and none is a 401.
12. **The link changes nothing** elsewhere. C3, C4, C5, C6 and C7 sent with the link in the header and no cookie answer exactly as they do with no credential at all.
13. **The key.** With the program started again under another link key, on the same database: a link made before is the 404, and the link C3 now returns for the same session, whose cookie still works, is answered.

**The limits**

14. **168 hours.** The boundary is a pure function of two instants and the limit, unit-tested one microsecond below 168 hours, exactly at it and one microsecond above. Through the request, with the session's row still present and its making time moved back by a fixture: at 167 hours C8 answers 200, and at 169 hours it is the 404. A session used by its cookie before its making time is moved back, so that its last use is recent, is still refused at 169 hours.
15. **A session with an order is not judged by the 168 hours.** Its link is answered at 168 hours and after.
16. **60 days, by the location's calendar.** The boundary is a pure function of an instant, a business date and a time zone, unit-tested at the last microsecond of the 60th day and the first of the 61st, in two time zones, with one instant at which the two zones give different answers, and across a night on which the clocks change. Through the request, with the order's business date moved by a fixture to 59 days and then to 61 days before the location's own current date: C8 answers 200, and then the 404.
17. The two fields have the values of "Exact values", shown by the configuration's own test, and no environment name sets either.

**Cross-origin, caching and the limit**

18. From an allowed origin, the preliminary request of "Exact values" is answered 204 with exactly those headers. One that also asks for `x-ls-request`, or for `content-type`, or for the method POST, is refused as today. From an origin that is not allowed, and with the allowlist empty, it is refused as today.
19. Every answer of C8, the 200, the 404 and a 429 among them, carries `Cache-Control: no-store`, and from an allowed origin `Access-Control-Allow-Origin` and no `Access-Control-Allow-Credentials`.
20. **The public counter.** With the public limit at a small number, that many requests to C8, preliminary requests among them, are answered, and the next is 429. A request to C1 is then 429 too, and a session request is not.
21. No line of the captured log holds the header's value, a session's identifier or a hash, for an answered request, a refused one and a failed one.

**The page's address**

22. `GET /o/{code}/order` answers as `/o/{code}` does: 200 with the page and the two headers for a well-formed code; 404 for a malformed one; 404 when the built files are absent, with the application still healthy; and it spends no request limit. `/o/{code}/order/` is 404.

**What the four answers gain**

23. **`option_ids`.** For a cart with a sized item and an addition, every quote line of C4, C7 and C3 carries `option_ids` in the order of `options`, and a line with no option carries an empty array. The same cart sent again from those identifiers is `priced` at the same revision.
24. The quote in C6's `reconfirm` carries them too.
25. **`pending_confirmation`** (A1). It is `null` for a new session, for a priced cart, and after each final outcome. With the record made and the attempt held, C7 and C3 give the revision 1, the stored first-confirmation time, and a reading of the clock that is not before it. After the decision it is `null` again. For an overdue confirmation that nothing has decided, it is still given, `last_outcome` is still `null`, and a C7 writes nothing but the session's last use.
26. Nothing else in C3, C4, C6 or C7 changed: every inherited test that reads those answers passes with no change but the four named.

**The shared examples**

27. Every example of `ordering-examples.json` equals the answer of a real request, with only the listed changing values replaced. The test fails when an example has a field the answer lacks, and the other way round.

**Earlier work**

28. Every one of the 285 backend and 60 frontend tests that pass on `main`, 345 in all, is present by name and passes, with no assertion changed but the four named.
29. Nothing under `frontend/`, no migration and no schema snapshot changed. The files named under "Nothing else" are byte for byte those of `main`.
30. Every guarantee of M1-09 stands: its 38 tests pass unchanged, and no file under `backend/src/ordering/` that decides a confirmation changed.

## Failure scenarios

1. **A link shows another restaurant's order, or another session's.** Criteria 8 and 9.
2. **A link holder learns who ordered, or that an allergy was disclosed.** Criteria 2, 4 and 5.
3. **A link lives for ever,** or ends a day early or late where the clocks change. Criteria 14 to 16.
4. **A tracking read blocks a confirmation, or is blocked by one.** Criterion 7.
5. **A tracking read keeps a session alive,** or changes anything. Criterion 6.
6. **The secret reaches a log, a cache or another origin.** Criteria 19 and 21.
7. **Polling by many customers behind one address stops them confirming.** Criterion 20: the tracking request never spends the session counter.
8. **A page cannot send the cart it was given.** Criteria 23 and 24.
9. **A page repeats a confirmation that was never recorded.** Criterion 25 gives the page the fact it needs. The rule itself is M1-10's.
10. **A wrong link is told apart from an ended one.** Criteria 8, 10 and 14.
11. **The browser refuses the request before it is sent.** Criterion 18, and check V1.

## Feasibility checks

Codex runs these before implementing, in disposable copies with their own database, and removes them afterwards. A check that meets its stop condition stops the work and is reported.

| # | Check | Expected | Stop if |
|---|---|---|---|
| V1 | With a disposable prototype of the preliminary answer: from the page's origin under `make dev`, in Chrome and in Safari, a GET to the tracking route with the header `X-LS-Link` and credentials omitted | A preliminary request answered 204 that names `x-ls-link`, then the GET. No cookie is sent. No address of any request holds the part after `#` | Either browser sends the cookie, or sends the fragment, or does not send the header |
| V2 | A prototype of C8, the preliminary answer, the page's address and the two added fields, run against the 285 backend tests | Only the four named assertions differ | Any other inherited assertion fails |
| V3 | The spellings of a link: an identifier in upper case and with braces; a hash with its last character replaced by another that decodes to the same bytes, if the base64 form has one | One spelling verifies | A second spelling of the same link verifies |
| V4 | C8's read, as the application's role, while another transaction holds the session's row, the latest quote and the order with row locks | It answers at once | It waits |
| V5 | The session's making time and the order's business date moved by the migration's role, with the request tests at 167 and 169 hours and at day 59 and day 61 | Each answers as criteria 14 and 16 say, at any time of day, and no rule of the data is broken | A fixture breaks a rule, or a request test depends on the time of day it runs |
| V6 | The constant-time verification the `hmac` crate gives, on the 32 decoded bytes | It compiles with the crate and features already in the lock file | A crate or a feature must be added |

## Required tests

- **Integration, with the database and the built program:** every criterion of the tracking request, authorization, the limits, the cross-origin answers, the counter, the log, the page's address and the added fields.
- **Unit:** the link's form, with a case for each refusal of criterion 8; the two boundaries as pure functions of instants, a date and a time zone; the two fields.
- **The shared examples,** by criterion 27.
- **Concurrency:** criterion 7, by holding rows until the read has answered, with a deadline and never a fixed delay.
- **Inherited tests** keep their names and their assertions, but for the four named changes.

**Time in tests.** No request, setting or caller supplies the time. The exact boundaries are pure functions, tested with instants the test supplies. Through a request a limit is tested by moving the stored making time or business date by a fixture, with an hour or a day to spare, so that no test depends on a second passing or not passing.

## Verification

The steps are those of `AGENTS.md`, "Development workflow".

- **While implementing,** Codex runs the feasibility checks, focused tests as it builds, and `make check` once before it hands off.
- **The final verification, once,** by `$verify-task M1-27`, after Claude Code's static review has passed: on an exact export of the reviewed candidate, `make db-up`, `make migrate`, `make prepare` and `make check`. Then, by hand with `curl` over the local HTTPS: an order placed, its link read through C8, and the same link refused under another location's code.
- **No observation by the owner is required.** The browser observation of check V1 is Codex's, and M1-10's checkpoint C is the owner's.
- **After a correction,** Claude Code rechecks, with independent reinspection, because this task is an authorization boundary.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition, each fault below is shown once, in a disposable copy with that one change, to fail a named test beside a passing control. None is committed.

| # | Fault | Caught by criterion |
|---|---|---|
| 1 | The session read by identifier alone, without the restaurant and the location | 9 |
| 2 | The keyed hash not checked | 8 |
| 3 | A reason returned with an outcome | 2 and 4 |
| 4 | A notice, in any wording, returned through C8 when an allergy was disclosed | 5 |
| 5 | The pickup name or the number's last four digits returned with the order | 4 |
| 6 | The 168 hours compared with "not more than" in place of "less than" | 14 |
| 7 | The 168 hours counted from the session's last use | 14 |
| 8 | The 60 days counted in UTC, or as hours from `accepted_at` | 16 |
| 9 | C8 recording a use of the session | 6 |
| 10 | C8 reading the latest quote with a row lock | 7 |
| 11 | C8 behind the session counter | 20 |
| 12 | The credentials header sent on C8 | 19 |
| 13 | The header's value written to a log line | 21 |

**What each demonstration depends on.**

- **A fault** depends on the source file it changes, on the test file that catches it, and on the inputs they share: `db/schema.sql`, `backend/.sqlx/`, `backend/Cargo.toml`, `backend/Cargo.lock`, `backend/src/config.rs`, `backend/src/db.rs`, the seed files under `dev/` and `backend/tests/support/`.
- **Check V1's browser observation** depends on `backend/src/http/cors.rs`, `backend/src/http.rs`, `backend/src/http/ordering.rs`, `backend/examples/development.rs` and `dev/local.sh`.
- **The run by hand** depends on those and on the files under `backend/src/ordering/`.

## Pending after this task

- **M1-10** builds the page on these contracts, and measures the traffic against the two counters.
- **M1-12** adds an order's later statuses, the time it was collected, and the limit "resolved, and 14 days more" on its link.
- **M1-14** decides whether its simulated text is shown through a link.
- **M1-21** serves the page's address from the hosting platform, and decides the final request limits from M1-10's measurement.
- **M1-24** removes the rows a link reads, at the ages the retention design gives.

## Completion

**Completed, and accepted by the owner, on 2027-01-01,** on the acceptance review's verdict, "ready with minor issues". This section records the outcome. When the task was closed, the text above this section was changed in one place only: the status line.

- **Specification commit:** `b86e43dabc8bc4f939461469df4c4b2c976aad71`, "docs: approve M1-27 order tracking, and record M1-10's split and Draft rewrite". It was local on `main` and is published with this task's branch.
- **Implementation commit:** `cc0a8a5522f0f1a4749a6f59c8a08d67a44f8113`, "feat(ordering): add order tracking by private link, and what the ordering page needs (M1-27)", on the branch above. Nineteen paths: thirteen changed, six new and none deleted. Its tree is `13b312cb400f5cabaad8e379b073e51c467fe9a7`, which is the tree that was reviewed, verified and accepted, and its parent is the specification commit.
- **What was built.**
  - **The tracking request,** `GET /api/v1/o/{code}/tracking`, in `backend/src/http/ordering.rs` and the new `backend/src/ordering/tracking.rs`. The handler checks the code's form, then verifies the link, then finds the location, and only then reads. The link's keyed hash is verified in constant time on the 32 decoded bytes, and only the one canonical spelling of a link verifies.
  - **The read** is one statement for the session, its latest quote, its order and the order's lines. It takes no row lock, writes nothing, reads no cookie and reads no `order_event`.
  - **The body** holds `order`, `last_outcome`, `notices` and `as_of`, as "Exact values" has them. It holds no name, number, reason, revision or identifier, and no notice that depends on an allergy.
  - **The two limits,** as configuration fields with no environment name: 168 hours for a session with no accepted order, counted from its making time, and 60 days after the order's business date, by the location's calendar. The date at the location comes from the offset PostgreSQL gives for the statement's own instant.
  - **Every failure of a link's authorization or validity is the one 404.** A request the limit refuses is the 429, and a failure of the program or of the database is the 500 or the 503, as T14 has it.
  - **The cross-origin layer** permits one more preliminary request, for the tracking route with `x-ls-link` alone. The route's answers carry no credentials header, and carry `Cache-Control: no-store` on everything but the preliminary answer. The route is in the public group and spends the public counter.
  - **The page's address,** `GET /o/{code}/order`, in `backend/src/http/files.rs`.
  - **`option_ids`** on every quote line, in `backend/src/http/changes.rs`, and **`pending_confirmation`** on C3 and C7, in `backend/src/http/sessions.rs`, read beside the quote's type and not added to it.
  - **The shared examples,** `backend/tests/support/ordering-examples.json`: 42 bodies, each compared whole with the answer of a real request.
  - **Fifteen tests:** ten in the new files `backend/tests/foundation/carts/tracking.rs` and `tracking_examples.rs`, one in `backend/tests/foundation/files.rs`, and four unit tests.
  - Nothing under `frontend/`, no migration and no schema change, no change to the files that decide a confirmation, no new crate, feature or setting, no seed change and no workflow. The names a development command accepts stay twenty-eight.
- **The four named inherited assertions changed, and no other:** `revision_history`'s first quote gained `option_ids`, and the three literal bodies of an empty session gained `"pending_confirmation":null`.
- **Independent review, by Claude Code with the `architecture-reviewer`, in two rounds.**
  - **The full static review failed,** on one required finding, of Low severity. R1: the tracking route's preliminary answer carried `Cache-Control: no-store`, which its exact values do not list, because the route was joined to the condition outside the list that exempts a 204. It raised four optional findings, O1 to O4.
  - **The recheck** found R1 corrected with a regression test, and O2 corrected: a well-formed link with a changed hash, sent with the database disabled, is now required to answer 404, which protects amendment A4. It passed with minor issues: no required finding, and O1, O3 and O4 open.
  - The corrections were inspected again independently, as this task requires.
- **Runtime verification by Codex, once,** on 2027-01-01 from 20:14 to 20:23 UTC, on an exact export of the candidate tree, in a cleared environment, with no build output at entry and a database project of its own.
  - **All 31 acceptance criteria, the 11 failure scenarios, the 6 feasibility checks and the 13 deliberate faults were supported. Every one was run, and none was reused.**
  - **The gate,** `make db-up`, `make migrate`, `make prepare` and `make check`, passed once, with 300 backend tests (93 in the library, 11 development, 132 foundation, 13 isolation, 16 menu and 35 tooling) and 60 frontend tests, none failed, ignored, skipped or filtered.
  - **All 345 inherited tests are present by name.** Fifteen are new. The schema snapshot and the query metadata were unchanged after each generator.
  - **By hand,** with `curl` over the local HTTPS and the development program: an order was accepted; its link read it through C8, with the number and total C6 gave; the same link was the 404 under another restaurant's code and under the code of the restaurant's inactive location; and the preliminary request was answered 204 with no `Cache-Control` and no credentials header.
  - **Check V1, in Chrome 157 and Safari 27.3:** a preliminary request answered 204 for `x-ls-link`, then the GET with the header, no cookie sent, and no address holding the part after `#`.
  - **Each fault** failed its named test in a disposable copy, beside a restored passing control. Fault 8 was made twice, in the Rust comparison and in the SQL's zone expression, and each was caught by its own test.
- **No observation by the owner was required.**
- **Acceptance review by Claude Code, on 2027-01-01.** It validated the evidence and ran nothing. The report's review digest was the digest of the review on disk. The candidate tree in the report, the tree of the export that was verified and the tree rebuilt from the checkout are one value, the tree above, and the 19 change lines were identical.
- **No gate at closure.** The staged index and then the implementation commit were each required to have the candidate tree, and did. This task completes no plan checkpoint.
- **Failures and retries.** No failure of the gate, and none in the candidate. Two were in the verification's own harness. The first run of the faults was invalid: files were restored with their old modification times, Cargo reused the faulty build, and the controls of faults 1 to 4 failed as the faults had. The restoration was changed, a digest of each built program was recorded, and all fourteen pairs were run again. The browser check took three runs: the first verdict was discarded for an error in the observer's own reporting code; on the second, Chrome sent no preliminary request because it still held the first; and the third, at another location's code so that the addresses were fresh, passed in both browsers.
- **The owner's decisions at acceptance, on 2027-01-01.**
  - **The candidate tree is accepted,** and one message authorized the closure: both commits, the two deferral notes, the push of the task branch with the specification commit beneath it, and one pull request.
  - **The regression baseline for later tasks** is 300 backend and 60 frontend tests, 360 in all.
  - **O1 is accepted,** with both equivalent techniques for criterion 16 and the assumption about the database role, as "Limitations" has them.
  - **O2's correction is accepted** as part of the candidate.
  - **The limit of the browser check is accepted,** provided the production tracking and cross-origin behaviour was unchanged in that run. **The limit of fault 12 is accepted.**
  - **O3 is deferred to M1-21, and O4 to M1-14,** each with a note in that task's file.
- **Limitations.**
  - **Local only.** Everything was observed on one Apple Silicon Mac, on macOS, with PostgreSQL 18.7 in Docker. Nothing here establishes behaviour in a cloud environment, and the final request limits are M1-21's.
  - **Criterion 16 rests on two equivalent techniques** (O1). The boundary function takes the offset in force at the read, which PostgreSQL works out from the location's time zone, and not a time zone: the project has no time-zone data in Rust and the task forbids a new crate. And the test of the clock change replaces `statement_timestamp()` in its own database copy, with a search path set on that test's own connection, where "Time in tests" says that stored values are moved. It is the only test that exercises the SQL's zone step. It assumes that the application's role cannot create a function in the `public` schema. Nothing in the application accepts a clock.
  - **The browser check ran on a derivative of the candidate.** Three files differed for the observer: `backend/examples/development.rs`, a probe page and `frontend/vite.config.js`. The runtime report states that list, and by it the tracking and cross-origin code was the candidate's own. The observer's changes were not kept and were not inspected by the review. The browsers read a session that had no order.
  - **Fault 12 was caught at the preliminary answer's assertion.** The assertion that an actual answer carries no credentials header exists, and was not the one reached.
  - **The faults shared a build directory** seeded from the gate, with one fault in each copy.
  - **The shared examples' pending confirmation** stays pending because no job runs in a test without a scheduled call.
  - **Codex's implementation report predates the corrections and one test.** The runtime report supersedes it, and nothing was credited from it.
  - No browser placed an order, and no page uses the tracking request yet. M1-10 builds and observes both.
- **Publication.** On 2027-01-01 the owner authorized pushing this branch, with the specification commit beneath it, and opening one pull request into `main`. The task is published on its branch by that pull request, and the owner merges it in GitHub.

### Deferred, and when each returns

By the owner's decision of 2027-01-01. Neither blocks this task. Each is an optional, advisory finding of the review.

| Item | What it is | Returns |
|---|---|---|
| O3 | The test of the page's address at `/o/{code}/order` passes the other address's route pattern and skips the log checks the other file tests make | M1-21, which serves the page's address from the hosting platform. Its file carries the note |
| O4 | The texts of `call_restaurant` and `staff_callback` are literals in both `backend/src/ordering/tracking.rs` and `backend/src/http/sessions.rs` | M1-14, which adds a notice and decides what a link shows of it. Its file carries the note |
