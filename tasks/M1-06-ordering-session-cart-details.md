# M1-06: Ordering session, cart and details

Status: Draft. Awaiting the owner's approval. Not authorized for implementation. The plan's section 13, "M1-05 reviewed on 2026-12-26", records what this task's own review must settle about pricing. Nothing in this task has changed for it. The plan's section 13, "Architecture changed on 2026-12-27", records what this task's own review must take from the independently released frontend and backend. Nothing in this task has changed for it. The plan's section 13, "M1-19 closed on 2026-12-28", records two points this task's own review must settle about the backend's cross-origin policy: what an empty allowlist means for a changing request, with whether `make run` clears a hand-set allowlist, and that a preliminary request is permitted only for a method its route takes. Nothing in this task has changed for it.

| | |
|---|---|
| Depends on | M1-05 |
| Owner's decisions | P-4 approved as modified. P-8 pending for this task. It is approved for M1-01, and on 2026-12-22 for the parts M1-18 and M1-03 use. P-11 approved, for the simulated M1 demonstration only. Recorded in the plan's section 12. This task cannot be approved until P-8 is settled for the parts it uses |
| Checkpoint | None |
| Estimate | Founder 14 hours. Codex about 4 hours of working time. Review about 1 hour, more for a correction round. The founder's hours already include approving the task and reading the review. Codex's and the review's time are not founder hours and are not added |

## Objective

Let a customer start an order, build a cart that the backend prices, and give the details an order needs, including the answer to the allergy question. The cart is the quote: every change is a new revision, so a confirmation can later name exactly what was agreed.

## References

- [data design](../docs/database/domain-and-data-design.md): section 5, the session, the quote and its revisions (D-12)
- [interface design](../docs/api/interface-design.md): section 1 "Trust boundaries" and "Stale, repeated and out-of-order requests"; section 2, C3, C4, C5 and C7
- [security design](../docs/security/security-and-operations.md): section B, the customer session and the private link; section E
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2; decision P-4 (b)
- [delivery plan](../docs/product/mvp-scope-and-delivery-plan.md): release matrix E2 to E4, B7

## Scope

- Migrations for `ordering_session`, `quote` and `quote_line`, with only the fields M1 uses.
- Module `ordering`: starting a session, replacing the cart, setting details, reading the session. These are the functions the voice operations call in M1-16, so they take values and return outcomes, and know nothing of HTTP.
- C3 `POST /api/v1/o/{code}/sessions`: creates the session, sets its credential as a cookie the page cannot read, and returns the private link. If the request already carries a valid session for this location, that session and its link are returned and no new one is made.
- C4 `PUT /api/v1/o/{code}/session/cart`: the whole cart with `based_on_revision`. It returns the priced quote and its problems.
- C5 `PUT /api/v1/o/{code}/session/details`: any of the pickup name, the contact number, the allergy answer and the texts choice, with `details_version`. A value that is absent is left as it was. The payment choice is always pay at pickup in M1. The web page offers yes and no (E4). The value uncertain exists for the telephone. C5 accepts it too, and treats it as the telephone does.
- C7 `GET /api/v1/o/{code}/session`: the current quote, which details are recorded, the last outcome and `notices`. The last outcome is absent and `notices` is empty until M1-08.
- The credential is the location's public code followed by a long random secret, with a period between them (the plan's section 2, decided by the owner on 2026-12-21). Only its hash is stored. The backend resolves the location from the code, sets the restaurant, and then looks the hash up under the policy.
- The private link has the form in the plan's section 2. Its secret is the session's identifier, a dot, and a keyed hash of that identifier made with one key the backend holds. Nothing about it is stored.
- For every changing request in this group: the header `X-LS-Request: 1` is required, and the request's origin is checked. These checks live in `http` and are reused by every later group.
- The session ends after 2 hours without use, and after 24 hours at most. Both are settings.
- Request limits for an address on C3, C4 and C5, at the plan's default. The lengths in the plan's section 2 are enforced, and a name is stored and shown as text, never interpreted.

## Out of scope

- Confirmation and acceptance (M1-08). The `locked` answer is defined here and first becomes reachable there.
- Reading an order through the private link (M1-10).
- Verification codes, special instructions, a kitchen note from the web, payment choices other than pay at pickup.
- The telephone channel's session. It uses the same functions from M1-15.

## Database changes

- `ordering_session`: channel (web or telephone), credential hash, pickup name, contact number, allergy answer (not answered, no, yes, uncertain; it starts as not answered) and when it was given, payment choice, texts choice, details version, status, last activity. The QR channel arrives in M2.
- `quote`: session, revision, status (current, superseded, accepted, not accepted, confirmation expired), subtotal, tax, total, preparation commitment, kitchen note, first-confirmation time, confirmed details version, and the recorded outcome with its reason and the time it was decided. One current quote for a session. A revision number is not repeated in a session.
- `quote_line`: the priced line's snapshot from M1-05, with a reference to the menu item.
- All location-owned, with composite foreign keys.

## Interface

- The cart rules of the interface design, exactly: a different cart on the current revision makes a new revision; the same cart returns the same revision; an older base with a different cart is `stale`; after acceptance, `locked`.
- The details rules are the same, on `details_version`.
- An unknown item, an unknown option, or an option that does not belong to its item: 400. A cart is priced, with its problems, even when it cannot be confirmed.
- A contact number must be valid by the rule in the plan's section 2, and is stored in its one normalized form.
- A missing or wrong credential: 401. Another restaurant's code with this credential: 404.

## Acceptance criteria

- Each cart rule and each details rule is shown by a test, including that an identical cart sent twice returns one revision.
- A new session's allergy answer is not answered. It is never set by default, and a missing answer is not "no".
- A changing request without the header, or from another origin, is refused with 403, and changes nothing.
- A cart cannot be priced without a session.
- A session unused for longer than its limit, or older than its maximum, is refused, tested by moving its stored times.
- A second C3 with a valid session returns the same session and the same link.
- The cookie cannot be read by a script, is sent only over a secure connection or to localhost, and is not sent on a cross-site change.
- The stored credential is a hash. Nothing secret appears in an address or a log line.
- The private link returned by C3 is the same when asked again, and differs for another session.

## Failure and concurrency scenarios

- Two cart replacements for one session arrive together: they are applied one after the other, and the second, built on the older revision, is `stale` unless it is identical.
- The answer to C4 is lost and the browser sends the same cart again: the same revision, and no second quote.
- A cart refers to an item that was archived after the menu was loaded: a problem the customer must change, not an error.
- A credential of restaurant A is presented under restaurant B's code: nothing is found.

## Required tests

- Integration: every rule above; the cross-site refusals; the lifetimes; the cookie's attributes; isolation.
- Authorization: another session's credential; no credential; a tampered credential.
- Concurrency: the two cart replacements, run repeatedly.
- Integration: the three new tables' constraints, and the catalogue test.

## Verification

`make migrate && make check`, then a session by hand with `curl`, keeping the cookie: C3, C4, C5, C7.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full.
