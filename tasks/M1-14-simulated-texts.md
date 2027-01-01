# M1-14: Simulated texts

Status: Draft. Awaiting the owner's approval. Not authorized for implementation.

| | |
|---|---|
| Depends on | M1-10, M1-11 |
| Owner's decisions | P-4 approved as modified. P-8 pending for this task. It is approved for M1-01, and on 2026-12-22 for the parts M1-18 and M1-03 use. P-10 approved. Recorded in the plan's section 12. This task cannot be approved until P-8 is settled for the parts it uses |
| Checkpoint | None |
| Estimate | Founder 7 hours. Codex about 2 hours of working time. Review about 1 hour, more for a correction round. The founder's hours already include approving the task and reading the review. Codex's and the review's time are not founder hours and are not added |

## Objective

Record the text a customer would receive when an order is accepted, and show it instead of sending it. The value is the path, not the message: a text is recorded before it is attempted and is never sent twice, and M2 replaces only the sender.

## References

- [data design](../docs/database/domain-and-data-design.md): section 7 for `text_message` and decision D-20; section 6 for the five facts and the rule that nothing is sent again
- [interface design](../docs/api/interface-design.md): section 2, the paragraph on M1's `notices`
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2 for `notices`; decision P-4 (e)
- [delivery plan](../docs/product/mvp-scope-and-delivery-plan.md): release matrix C8, C9

## Scope

- A migration for `text_message`, with its policy.
- Module `messaging`: one sender, as a single trait, with one implementation, the simulator. It sends nothing and returns a made-up reference.
- When an order is accepted and the customer chose to receive texts, the text and its job are written in the same transaction as the order.
- The job moves the text from recorded to attempted with a conditional update, committed before the sender is called. It then records the sender's answer: confirmed with the sender's reference, failed for a definite refusal, or unknown when the outcome is uncertain.
- A text that is attempted or unknown is never handed to the sender again, by a job, a restart or anything else.
- `notices` gains an `acceptance_text` entry for each such text, in C7, C8 and the order screen's poll, with the plan's wording, filled in when it is read. No message body is stored.

## Out of scope

- Telnyx, real sending, delivery reports, consent records, opt-outs. All M2.
- Any other kind of text, such as one when an order is ready. M2.
- The simulated staff callback notice. It already exists from M1-09. Corrected on 2026-12-31: M1-08 has `call_restaurant` and `allergy_alert`, and no staff callback.

## Database changes

`text_message`: kind, recipient, subject (a kind and an identifier), occurrence, template version, our reference, state (recorded, attempted, confirmed, failed, unknown), when it was attempted, the sender's reference, and when it was verified. One text for a kind, subject and occurrence. The delivery report arrives in M2, with real sending.

## Interface

No new request. `notices` gains the acceptance text.

## Acceptance criteria

- An accepted order whose customer chose texts has exactly one text, which ends as confirmed, and a notice in all three places.
- An accepted order whose customer did not choose texts has none.
- If acceptance rolls back, no text exists.
- With a sender made to fail after it was called, the text is unknown, and the sender is called exactly once however many times the job runs.
- With a sender made to refuse outright, the text is failed.
- A second acceptance attempt for the same order cannot create a second text.

## Failure and concurrency scenarios

- The application stops after the text was marked attempted and before the answer was recorded: after a restart the text is unknown and is not sent again.
- Two runners take the text's job: the sender is called once.

## Required tests

- Integration: each acceptance criterion, with a test sender that counts its calls and can be made to fail or refuse.
- Concurrency: two runners, run repeatedly.
- Integration: the table's constraint and the catalogue test.

## Verification

`make migrate && make check`, then accept an order with texts chosen and read C7, C8 and the screen's state.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full.

## Carried from M1-27's closure, on 2027-01-01

For this task's review. By the owner's decision of 2027-01-01, one advisory finding of M1-27's review is deferred to here.

- **The two notice texts exist twice** (M1-27's O4). The texts of `call_restaurant` and `staff_callback` are literals in `backend/src/ordering/tracking.rs` and again in `backend/src/http/sessions.rs`. Each copy is fixed by the shared examples, so one copy and its example can be changed without the other. This task adds a notice and decides whether a link shows it, so it is the point to hold each text once, used by both.
- **A link carries nothing that depends on an allergy** (M1-27's T10). Whatever this task shows through C8 must not be present only for some sessions in a way that discloses an answer.
