# M1-15: Call sessions

Status: Draft. Awaiting the owner's approval. Not authorized for implementation.

| | |
|---|---|
| Depends on | M1-23, M1-07. M1-23 is the cart and details half of M1-06, split by the owner on 2026-12-28. From M1-07 it needs only the `jobs` module, which owns `provider_event` |
| Owner's decisions | P-8 pending for this task. It is approved for M1-01, and on 2026-12-22 for the parts M1-18 and M1-03 use. P-9 deferred, to be decided before M1-15. Recorded in the plan's section 12. This task cannot be approved until P-8 and P-9 are settled for the parts it uses |
| Checkpoint | None |
| Estimate | Founder 9 hours. Codex about 3 hours of working time. Review about 1 hour, more for a correction round. The founder's hours already include approving the task and reading the review. Codex's and the review's time are not founder hours and are not added |

## Objective

Recognize an incoming telephone call, tie it to the right restaurant from the number called and nothing the caller or the AI says, and open an ordering session for it. The restaurant is decided here, once, by the backend.

## References

- [interface design](../docs/api/interface-design.md): section 5, how a call's operations are authenticated; section 6, H1 and H2, and its rules for notifications
- [data design](../docs/database/domain-and-data-design.md): section 9 for `call_record`; section 6 for `provider_event`; section 3 for the lookup by number called
- `docs/adr/0005-voice-ai-integration-boundary.md`
- [security design](../docs/security/security-and-operations.md): section B, the per-call value and provider notification credentials; section E
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): decision P-9; section 10, risk 5

## Scope

- Migrations for `call_record` and `provider_event`, with their policies, and the lookup function location by number called.
- H1 `POST /hooks/telnyx/call-start`: checks the provider's signature against a public key from settings, and that the notification is no more than five minutes old; finds the location by the number called; records the notification as seen; and in one transaction creates the call record and a telephone ordering session.
- H1's answer, in the provider's `dynamic_variables`, carries for M1: the restaurant's name; the channel state, which is `ordering` when the location can take an order now and `disabled` with the reason `outside_hours` otherwise; that no callback can be taken and that catering inquiries are not taken; and the per-call value. The staff number and the callback identifier arrive in M2. It contains nothing about another restaurant.
- The per-call value begins with the location's public code, followed by a long random secret, with a period between them (the plan's section 2, decided by the owner on 2026-12-21). Only its hash is kept, on the call record. It stops working when the call ends, and after two hours at most.
- H2 `POST /hooks/telnyx/calls`: the same checks. It records that the call was answered and that it ended, and ends the per-call value. The call's outcome is not stored in M1. A function in `calls` works it out when asked, by the rule in the plan's section 2, so that an order accepted after the caller hung up is counted. A confirmation already received continues without the caller (M1-09).
- In `calls`: the one function that checks a per-call value and returns its session, for M1-16 to use.
- Everything that knows the provider's message format is in `http`, under the hooks for that provider. `calls` receives plain values.
- The M1 fields only. A notification whose identifier was seen before is acknowledged with a 200, changes nothing and returns no per-call value. A call-start with a new identifier for a call that already has a record creates nothing new, and replaces the per-call value, because only a hash was kept and the first answer may never have arrived. How the provider repeats a call-start is unverified (P-9).

## Out of scope

- The voice operations (M1-16).
- A real call, a provider account, recordings, transcripts, transfer, the OpenAI candidate (H4).
- Usage and billing fields, and the job that completes a record when the end of a call is lost. M2.
- The callback submission identifier in H1's answer. Callbacks are M2.

## Database changes

- `call_record`: location, the provider's call reference (unique for a location), the hash of the per-call value, when the call started, was answered and ended, the caller's number, and the business date. The stored outcome arrives in M2.
- `provider_event`: the provider, the provider's identifier, and when it arrived. Unique for a provider and a restaurant.
- The ordering session of M1-06 gains its reference to the call, and its channel. M1-06 requires a credential hash on every session, because every session it makes is a web session. This task makes the hash optional, required exactly when the session has no call. **Added on 2026-12-31,** when M1-08 was rewritten and the owner left each column to the task that first needs it: `customer_order` gains its channel here too, with the value `web` for every order that exists, because M1-08 creates the table without one. Acceptance copies the session's channel to the order from this task.

## Interface

- A notification with a bad signature, or older than five minutes: 401, and nothing is recorded.
- A number that belongs to no active location: a 200 whose variables say the channel is `disabled`, with no per-call value. Nothing is created.

## Acceptance criteria

- A correctly signed call-start for a seeded number creates one call record and one telephone session for that restaurant, and returns a per-call value that the checking function accepts.
- A second call-start for the same call, with a new identifier, creates no second record or session. Its answer carries a new per-call value, which replaces the first. The same notification delivered again, with the identifier already seen, changes nothing and returns no per-call value.
- The outcome function gives `order_accepted` for a call whose session has an accepted order, also when the order was accepted after the call ended, and `customer_abandoned` otherwise.
- A call-start for restaurant B's number never touches restaurant A.
- After the call's end is recorded, the per-call value is refused. It is also refused two hours after the start, tested by moving the stored time.
- A forged signature and a stale time are each refused with 401. A replayed identifier is acknowledged and changes nothing. Each is tested.
- The caller's number is stored on the call record and appears in no log line.
- No module outside the provider's hooks refers to the provider's field names.

## Failure and concurrency scenarios

- The call-start arrives twice at the same instant: one record.
- The end of a call arrives for a call that has no record: it is acknowledged with a 200 and nothing is created.
- The database is unavailable when a call starts: the answer is an error within the provider's time limit, and nothing is half-created.

## Required tests

- Integration: each acceptance criterion, with notifications signed by a test key.
- Authorization: a per-call value of another call, of another restaurant, tampered, and expired.
- Concurrency: the doubled call-start, run repeatedly.
- Integration: the two tables' constraints, the function's privileges, and the catalogue test.

## Verification

`make migrate && make check`. The report shows a signed call-start and call-end sent by a test, and the stored records without the caller's number.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full.
