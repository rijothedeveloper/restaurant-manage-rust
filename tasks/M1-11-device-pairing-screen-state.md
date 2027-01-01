# M1-11: Device pairing and the order screen's state

Status: Draft. Awaiting the owner's approval. Not authorized for implementation. The plan's section 13, "Architecture changed on 2026-12-27", records what this task's own review must take from the independently released frontend and backend. Nothing in this task has changed for it.

| | |
|---|---|
| Depends on | M1-09 |
| Owner's decisions | P-2 approved, for the simulated M1 demonstration only. P-3 approved. P-8 pending for this task. It is approved for M1-01, and on 2026-12-22 for the parts M1-18 and M1-03 use. Recorded in the plan's section 12. This task cannot be approved until P-8 is settled for the parts it uses |
| Checkpoint | None |
| Estimate | Founder 12 hours. Codex about 3 hours of working time. Review about 1 hour, more for a correction round. The founder's hours already include approving the task and reading the review. Codex's and the review's time are not founder hours and are not added |

## Objective

Let a restaurant's tablet prove it belongs to one location, and give it everything it needs to show that location's orders in one request. The order screen is how an accepted order reaches the kitchen.

## References

- [interface design](../docs/api/interface-design.md): section 3, S1 and S2, and its rules for polling and for `alert`
- [data design](../docs/database/domain-and-data-design.md): section 1 for `device`; section 13 for `audit_event`; section 6 for the device's contact and refresh times
- [security design](../docs/security/security-and-operations.md): section B for the device credential and the pairing code; section D
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): decisions P-2 and P-3; the poll headers in section 2
- [delivery plan](../docs/product/mvp-scope-and-delivery-plan.md): release matrix A2, C7

## Scope

- Migrations for `device` and `audit_event`, with their policies. The application's role may insert into and read `audit_event`, and may not update or delete it.
- A development tool, `cargo run --example pair`, that issues a pairing code for one location and one device name, prints it once, and writes an audit event with the actor system. It connects as the migration role, as the seed tool does. The code has the form in the plan's section 2: the location's public code, a hyphen, and eight random digits. Only its hash is held, on a `device` row with the status pending. It lasts ten minutes and works once.
- S1 `POST /api/v1/screen/pairing`: takes the code, finds the location from the public code at its start, and exchanges it for a device credential, set as a cookie the page cannot read. The device becomes active. The first device paired at a location is its primary device. A wrong code is counted on every pending device of that location, and five wrong attempts end them. An audit event is written.
- The credential begins with the location's public code, then a period, then its secret (the plan's section 2, decided by the owner on 2026-12-21). The pairing code keeps its own form, with a hyphen, and its eight digits are read from the end. The backend resolves the location from it, opens the transaction for that location, and then looks the hash up.
- S2 `GET /api/v1/screen/state`: the full answer of the interface design, every time: the counter, the server's time, the minimum page version, which is a setting, `ordering` with the M1 values of the plan's section 2, every active order of the location with its version, its `alert`, its `flags` and the extra fields of the plan's section 2, the location's `code` and `name`, an empty list of callback requests, and `notices` as that section defines them for the poll.
- `alert` is worked out by the backend for each unacknowledged order, from the time it was accepted: `new` for the first minute and `repeat` after it, with `alert_step` rising by one each minute.
- The poll's two headers are read. The device's last contact is its latest poll. Its last confirmed refresh is its latest poll whose applied counter equalled the location's current counter. Each stored time is written only when the stored value is more than ten seconds old, by a conditional update (data design D-18).
- Ready means the location's primary device confirmed a refresh within 60 seconds, which is a setting. It is reported, and it refuses nothing in M1 (P-2).
- A device that is revoked, or has not made contact for 30 days, is refused at its next request.
- The header `X-LS-Request` and the origin check of M1-06 apply to S1, and to every changing screen request.

## Out of scope

- Any action on an order (M1-12). The screen's page (M1-13).
- Pairing from an owner's console, revoking from a console, the readiness check and the owner's alert. All M2.
- Refusing orders when no screen is ready. M2.

## Database changes

- `device`: location, name, credential hash, status (pending, active, revoked), whether it is the primary device, last contact, last confirmed refresh, and for a pending device the code's hash, its expiry and the count of failed attempts. At most one primary device for a location. The pending status and the three code fields are the addition of P-3.
- `audit_event`: the actor (owner, device, administrator or system), the action, what it concerned, a short before and after, the reason where one is required, and when. Appended only.

## Interface

- S1: `{code}`. A wrong, used or expired code gives one answer that does not say which: 401 with `unauthorized`.
- S2: requires the device credential. Another location's data is never in the answer.

## Acceptance criteria

- A code issued by the tool pairs one device, once. A second use, a use after ten minutes, and a use after five wrong attempts all fail with the same answer.
- An order accepted at the location appears in the next poll, with `alert` new, and the counter has moved.
- `alert` moves from new to repeat at one minute, tested by moving the order's accepted time.
- An order with an `allergy_disclosed` event has one `flags` entry of the kind `allergy` in the next poll, the counter has moved, and the order's version is the event's. Every other order's `flags` is empty.
- The poll's `notices` never holds an `allergy_alert`.
- A device paired at one location sees no order, and no other row, of the restaurant's other location.
- A credential that carries another location's code finds nothing.
- A revoked device is refused at its next request. A device unused for 30 days is refused, tested by moving its last contact.
- `ordering.ready` is true after the primary device confirms a refresh, and false when its stored confirmed refresh is more than 60 seconds old, tested by moving the stored time. `banner` is then `screen_not_ready`.
- S1 without the header, or from another origin, is refused with 403.
- A confirmation that expired or was refused in the last 30 minutes at this location appears in the poll's `notices`, and one older than that does not.
- Two polls one second apart write the stored contact time once.
- An audit event cannot be updated or deleted by the application's role.
- The stored credential and the stored code are hashes.

## Failure and concurrency scenarios

- Two devices try the same code at the same moment: one is paired.
- A poll arrives while an order is being accepted: it shows the order entirely or not at all.
- A device is revoked while its poll is in flight: that poll may complete, and the next is refused.

## Required tests

- Integration: pairing and each way it fails; the poll's content; the alert; readiness; revocation and the 30 days; the audit table's protection; constraints and the catalogue test.
- Authorization: no credential; another location's code; another restaurant's device.
- Concurrency: two devices and one code, run repeatedly.

## Verification

`make migrate && make check`, then issue a code with the tool, pair with `curl`, accept an order as in M1-08, and read the state.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full.

## Carried from M1-08's rewrite, on 2026-12-31

For this task's pre-implementation review. Nothing here changes its scope or its status.

- **What M1-08 leaves for the poll.** An order has its number, business date, status, version, pickup name, contact number, amounts, `accepted_at` and `pickup_at`. `flags` is worked out from its `allergy_disclosed` event, of which there is at most one. A refused confirmation is a quote with the status `not_accepted`, its outcome, its reason and `decided_at`, which is what "refused in the last 30 minutes" reads. An expired one arrives with M1-09.
- **Not there yet:** the kitchen note, which arrives with M1-16, and the channel, with M1-15. Until then the poll's `kitchen_note` is null.
- **The location's counter** is `change_counter` on `location_ordering_state`. A location's row is created on genuine first use, so a location with no row has had no recorded outcome and no change, and its counter reads as zero. **It rises by one for every recorded final outcome,** a refusal included, and for a late allergy event, and never for a replay (owner, 2026-12-31): the poll's notices of refused confirmations therefore always come with a moved counter.

## Carried from M1-09's rewrite, on 2026-12-31

For this task's pre-implementation review. Nothing here changes its scope or its status. [M1-09](M1-09-completing-a-confirmation.md) is Approved, by the owner on 2026-12-31, and this applies once it is built.

- **An expired confirmation** is a quote with the status `confirmation_expired`, the outcome `expired` and its `decided_at`, which is what "expired in the last 30 minutes" reads. Its expiry raises the location's change counter by one, once.
- **An expiry may be recorded with no request from the customer,** by the completion job or by the sweep on the scheduled call, so the poll can gain such a notice at any time.
