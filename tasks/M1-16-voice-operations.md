# M1-16: Voice operations and the simulated caller

Status: Draft. Awaiting the owner's approval. Not authorized for implementation. The plan's section 13, "M1-05 reviewed on 2026-12-26", records what this task's own review must settle about pricing. Nothing in this task has changed for it.

| | |
|---|---|
| Depends on | M1-09, M1-13, M1-15 |
| Owner's decisions | P-5 approved provisionally. P-6 approved. P-8 pending for this task. It is approved for M1-01, and on 2026-12-22 for the parts M1-18 and M1-03 use. P-9 deferred, to be decided before M1-15. P-12 approved provisionally. Recorded in the plan's section 12. This task cannot be approved until P-8 and P-9 are settled for the parts it uses |
| Checkpoint | F: the owner places an order through the voice operations, with a simulated caller, and sees it on the order screen |
| Estimate | Founder 14 hours. Codex about 5 hours of working time. Review about 1 hour, more for a correction round. The founder's hours already include approving the task and reading the review. Codex's and the review's time are not founder hours and are not added |

## Objective

Let a voice AI take an order by calling four fixed operations that use exactly the same ordering behaviour as the web page. The AI proposes and asks. The backend decides every price, every total and whether an order exists.

## References

- [interface design](../docs/api/interface-design.md): all of section 5, V1 to V4, and section 8 on the channels sharing one engine
- `docs/adr/0005-voice-ai-integration-boundary.md`
- `docs/product/capabilities-and-requirements.md`: B7, the telephone kitchen note
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2 for the paths; decisions P-5, P-6 and P-9
- [delivery plan](../docs/product/mvp-scope-and-delivery-plan.md): release matrix D1, X2; exit criteria I1

## Scope

- For every request under `/api/v1/voice`: the provider's secret, in the header `X-LS-Provider-Secret`, and the per-call value, in the body field `call_value`, checked by M1-15's function. Either failing is 401. An unknown item, an option that does not belong to its item, or a missing value is a 200 with the outcome `invalid`, as the interface design states.
- V1 `find-items`: words, and optionally a category. Up to five matches, each with its price as text, whether it is available, and its modifier groups.
- Matching is over an item's name and its other spoken names, ignoring case, punctuation and repeated spaces. Items are ranked: the whole phrase equal to a name; then every word present; then any word present. Ties keep the menu's order. No match is an empty list. No search library and no database extension is used.
- V2 `price-cart`: the revision it is based on, the whole cart, and optionally one kitchen note of at most 140 characters. It calls the same function as C4, and stores the note on the quote. **By the owner's decision of 2026-12-28 it applies the bounds M1-23 fixes for a cart:** 9999 as the largest quantity an operation may carry, and one stated answer for a value above it or one that cannot be represented, given in this group's own way, as the outcome `invalid` and never as an error status. The limit on the number of lines is the function's own. The business limit of 50 on a line, and provisional pricing above it, are unchanged. A `sold_out` problem carries its alternatives.
- V3 `set-order-details`: the details version, and any of the name, number, allergy answer (no, yes or uncertain) and texts choice. It calls the same function as C5. Its answer says which details are now recorded and which are missing, and never repeats a value back. After the order is accepted it is `locked`, and an allergy answer of yes or uncertain raises the same warning as on the web. The answer carries `allergy_alert` true and `say` set to `allergy_alert`, on a repeat as well.
- V4 `confirm-order`: it calls the same function as C6, and returns the same seven outcomes, with `say` and `retry_after_seconds` as the plan's section 2 gives them.
- A kitchen note is one short piece of text for the order, shown to the kitchen and never interpreted, except for the word stems of P-5, which send the order to staff at confirmation.
- A simulated caller, `cargo run --example call`, that plays a script from `dev/calls/`: a signed call-start, the operations in order, and a call-end. A few scripts are provided: a plain order, an order with a size and a modifier, an order with a kitchen note, an allergy answer of uncertain, an allergy answer of yes given after the order was confirmed, and a dropped call.
- Each operation's time is logged, without its content.

## Out of scope

- A real voice provider, its configuration, the AI's instructions, and any measurement that needs one.
- V5 to V7: callbacks, information and order status. M2 and M3.
- Transfer to staff, fallback and forwarding (D2, D3). They are not built in M1.
- Interruptions and ambiguous requests. Only a real conversation can show them.
- Any pricing, validation or acceptance rule of its own. If an operation needs a rule the web does not have, that is a finding, not a change to make.

## Database changes

**Corrected on 2026-12-31,** when M1-08 was rewritten and the owner left each column to the task that first needs it. One migration: the kitchen note on `quote` and on `customer_order`, at most 140 characters; the reason `kitchen_note` added to the reasons a quote's outcome may record; and the grants to write the note. "None" stood here until then, while the scope below already stored the note on the quote. The exact columns, rules and grants are written at this task's own review.

## Interface

The four operations, with the request and answer fields of the interface design. This task adds none.

## Acceptance criteria

- The same cart, built through C4 to C6 and through V2 to V4, produces orders with identical lines and identical totals.
- An order placed by the simulated caller appears in the order screen's poll like any other, with the channel telephone and its kitchen note.
- Each operation repeated after a lost answer gives the same result: no second revision for the same cart, no second order.
- An operation with a wrong secret, or with a per-call value that is wrong, ended or belongs to another call, is refused with 401, and can reach no other session.
- An allergy answer of yes or uncertain, and a kitchen note containing one of the stems, each give `needs_staff` and no order. A note without a stem never changes an outcome.
- In a call whose order is already accepted, `set-order-details` with an allergy answer of yes is `locked`, with `say` set to `allergy_alert`, and the order shows the `allergy` flag in the order screen's poll. The same request repeated gives the same answer and no second event.
- `find-items` finds seeded dishes by their spoken names and returns at most five, with an unavailable item marked.
- Malformed input gives `invalid` and changes nothing.
- After the call has ended, every operation is refused.

## Failure and concurrency scenarios

- The AI sends `confirm-order` twice at once: one order.
- The AI sends `price-cart` with an older base and a different cart: `stale`, as on the web.
- The call drops after details were given and before confirmation: no order exists.
- The call ends after `confirm-order` was received and before it was decided: the per-call value has ended, the confirmation continues by the rules of M1-09, and the order is accepted or not within 120 seconds. The call's outcome, worked out when read, is then `order_accepted` if it was.
- A price changes during the call: `reconfirm`, with the new total for the AI to read out.

## Required tests

- Integration: each acceptance criterion.
- Integration: one test that builds the same order by both channels and compares them field by field.
- Authorization: the cases above.
- Concurrency: the doubled confirmation, run repeatedly.
- Unit: the matching and ranking rule, with the seeded names.

## Verification

`make check`, then `make run` and `cargo run --example call -- dev/calls/<script>` for each script.

**Manual, by the owner:** checkpoint F. Play the plain order and watch it arrive on the order screen. Play the allergy script and see that no order arrives.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full.

## Carried from M1-23's closure, on 2026-12-30

For this task's pre-implementation review. Nothing here changes its scope or its status.

- **A reminder, by the owner's decision of 2026-12-30: the allergy answer's values need this task's own check.** M1-23 checks that an allergy answer is `no`, `yes` or `uncertain` where the HTTP body is read, in `backend/src/http/changes.rs`. `ordering::details::save`, which V3 calls, takes the value it is given. A value outside the three would reach the database's check and be answered as a failure, never stored. V3 therefore validates the value itself and answers the outcome `invalid`, as this group answers every malformed value. The same holds for the other bounds M1-23 applies where the body is read: the 9999 quantity, which the scope above already names, the number of lines, and the canonical form of an identifier.

## Carried from M1-08's rewrite, on 2026-12-31

For this task's pre-implementation review. Nothing here changes its status.

- **The kitchen note's check is built here, whole** (owner, 2026-12-31): the word stems of P-5, compared without regard to case; their place among M1-08's nine steps, which is after the allergy answer, step 5, and before the hours, step 6; the outcome `needs_staff` with the reason `kitchen_note`; and the copy of the note to the order at acceptance. M1-08 has no note, reads none, and has no such reason. A stem only ever adds `needs_staff`, and a note without one changes nothing. This is the one exception to "any acceptance rule of its own", under "Out of scope" above, and it is the owner's.
- **Whether a kitchen note is part of what makes two revisions equivalent** is settled here, with the note's place in the priced snapshot.
- **`confirm_order` calls M1-08's acceptance,** with M1-09's durable confirmation around it. It adds no rule of its own, and its outcomes are C6's.
- **The large-order check uses the food subtotal before tax,** on the telephone as on the web (owner, 2026-12-31).
- **M1-03's deferred finding O1,** the public menu's filter and the read of the current moment in the HTTP module, was not needed by M1-08 and returns here, if `find-items` needs the shared logic.

## Carried from M1-09's rewrite, on 2026-12-31

For this task's pre-implementation review. Nothing here changes its status. [M1-09](M1-09-completing-a-confirmation.md) is Approved, by the owner on 2026-12-31, and this applies once it is built.

- **`confirm_order` calls one function in `ordering`** that makes the record, the attempt and the response budget, and knows nothing of HTTP. The caller supplies the deadline and takes the address's allowance, and this review decides what stands for the address on a call.
- **`still_placing_order` is M1-09's `processing`:** the confirmation is durably recorded and not yet decided. A dropped call after it changes nothing: the job completes the confirmation, or it expires at 120 seconds.
- **The kitchen note's check** takes its place in M1-09's attempt, after the expiry and the details comparison and with M1-08's step 5.
