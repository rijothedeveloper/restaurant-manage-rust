# Requirements review: Groups A, B and C

- Reviewed document: [docs/product/capabilities-and-requirements.md](../docs/product/capabilities-and-requirements.md)
- Review date: 2026-12-19
- Reviewers: Claude Code, with the `requirements-analyst` subagent as an independent reviewer
- Scope: Groups A (platform foundation), B (menu, hours, availability and restaurant knowledge) and C (orders and the order screen)
- Result: 14 findings. Four High, eight Medium, one Low, one Advisory. No Critical findings.

The findings below are as reported on 2026-12-19, against the document as it stood then. Section numbers in "Evidence" are the numbers at the time of the review. Section numbers in "Resolution" are the current ones.

Legal points were not checked against current sources and are unverified.

## Resolution status

There were two review rounds of Groups A, B and C on 2026-12-19. The first produced findings 1 to 14. The second verified those and produced findings R2-1 to R2-14, recorded under "Second review round". A separate focused review of Group D on the same day produced findings GD-1 to GD-10, recorded under "Group D review". A combined review of Groups E and F on the same day produced findings EF-1 to EF-12, recorded under "Groups E and F review". A final consolidated review of Groups A to J produced findings FR-01 to FR-14, recorded under "Final consolidated review" at the end of this file. A consolidated review of the Phase 1D user journeys produced findings JR-01 to JR-20, recorded under "Phase 1D consolidated review" at the end of this file. A final review of the Phase 1F scope and delivery plan produced findings PF-01 to PF-13, recorded under "Phase 1F final review" at the end of this file. The file keeps its original name, although it now covers all ten groups, the journeys and the delivery plan.

Statuses:

- **Addressed:** the requirements were revised and the revision was checked against the finding.
- **Partly addressed:** revised, with a named part still open.
- **Deferred:** assigned to a named later phase or group.
- **Closed:** not used. The owner decided on 2026-12-19 not to run a further exhaustive review of Groups A, B and C at this point.

Three statuses recorded after the first round were overstated, and the second round corrected them:

- Finding 1 was recorded as "Addressed; residual risk accepted". The owner had only retained the timings as provisional. Corrected to "Partly addressed".
- Finding 8 was recorded as "Addressed". The readiness rule contradicted itself. Corrected to "Partly addressed".
- Finding 13 was recorded as "Addressed". The decision table omitted several proposals. Corrected to "Partly addressed".

| # | Finding | Severity | After round 1 (corrected) | After round 2 revision | Where now |
|---|---|---|---|---|---|
| 1 | Safety pause may switch ordering off during the rush | High | Partly addressed | Addressed; the 2-minute value stays provisional | A4, C7 |
| 2 | Transfer and callback paths unspecified | High | Partly addressed | Addressed; telephone details proposed in Group D | C4, C5, D2, D3 |
| 3 | Exact agreed total on an unintegrated POS | High | Partly addressed | Addressed; tax detail deferred to Group F | C1, B2, B3 |
| 4 | Consent, disclosure and retention absent | High | Partly addressed | Addressed in requirements; external verification outstanding | C8, C9, X2, Launch preconditions |
| 5 | Unpaid orders have one safeguard | Medium | Addressed, with a new problem (R2-11) | Addressed; the safeguard was decided after the final review (FR-04) | C12, ER2 |
| 6 | Status taps are fragile | Medium | Partly addressed | Addressed, simplified; proposals pending | C10, C9 |
| 7 | Common ordering cases unspecified | Medium | Partly addressed | Addressed; one limitation stated | C3, B4, ER2 |
| 8 | Ordering controls inconsistent | Medium | Partly addressed | Addressed | ER1 to ER3 |
| 9 | Named exceptions have no handling | Medium | Partly addressed | Partly addressed; behaviour is proposed and fallback is to verify | X1, D2 |
| 10 | Roles and shared device ambiguous | Medium | Addressed | Addressed | A2, A6 |
| 11 | First-release scope risks | Medium | Addressed by owner decision | Superseded; scope has grown since, see FR-11 | MVP direction, Scope review for Phase 1F |
| 12 | Requirements that cannot be verified | Medium | Partly addressed | Partly addressed | X3 and throughout |
| 13 | Proposed items outnumber the open-decision list | Low | Partly addressed | Addressed | How to read this document, Decision status |
| 14 | No nonfunctional requirements | Advisory | Deferred | Deferred to named phases | X4 |

## First review round: findings

### 1. The safety pause is likely to switch ordering off during the rush

- **Severity:** High
- **Type:** Defect; a risk created by a decided item
- **Finding:** one order unacknowledged for 2 minutes stops ordering for the whole location until someone explicitly resumes it.
- **Evidence:** C5, "After 2 minutes … a safety pause stops new automatic acceptance". A3, "It does not lift by itself." A3 listed a forgotten pause as an exception with no handling.
- **Rationale:** staff who cannot reach a ringing phone at 7 pm on a Friday will often not reach a tablet within 2 minutes. The product would then turn itself off when it is meant to capture missed orders. The owner alert goes to someone who is probably cooking. This is an assumption, untested without customer research.
- **Recommended:** keep the safety pause; revisit the threshold; offer "resume" when the last outstanding order is acknowledged; alert when a pause lingers.
- **Resolution (2026-12-19):**
  - The owner retained the timings as provisional (C7).
  - Recovery is now one action, "Acknowledge and resume", on a functioning order screen (A4).
  - The reason for the pause is shown as a banner (A4).
  - Proposed and not yet approved: an owner reminder after 10 minutes, and "Resume ordering" on the banner (A4).
- **Residual risk:** the 2-minute threshold is unchanged, so the pause may still trigger often during a rush. It should be measured in the pilot.

### 2. Every path away from an accepted order ends in "transfer or callback", and neither is specified

- **Severity:** High
- **Type:** Defect
- **Finding:** ineligible orders, large orders, catering, allergy requests and paused ordering all ended in a transfer or a callback. The document did not say what either one is.
- **Evidence:**
  - C3 defined staff as available when "the order screen is connected". In most ineligible cases staff are not responding.
  - Nothing said where a callback request appears, who is alerted, what it contains or when it goes stale.
  - C3 sent every ineligible order to staff, including a sold-out item.
  - A2 gave staff no way to create an order, so a callback that became a sale left no record.
  - C5 gave the customer "the restaurant's contact number", which could be the number the AI answers.
  - B7 did not say whether "the affected order" was the whole order or one item.
- **Rationale:** the caller's experience in every failure case was undefined. Callbacks add outbound calls at the busiest time. Large and catering orders, which the owner singled out as measurable return, left no trace.
- **Recommended:** specify behaviour per reason; define the callback record and its life; decide whether staff record an outcome; decide which number customers are given.
- **Resolution (2026-12-19):**
  - Behaviour per cause is in C4. A sold-out item now leads to alternatives, not a transfer.
  - Transfers go to a verified staff destination that bypasses the AI, with no circular routing (C5).
  - A connected order screen no longer implies staff can take a call (C5).
  - The callback request, its fields, its place on the order screen, its outcomes and its handling at shift close are defined (C5, C9).
  - A converted callback is reported as a converted inquiry, never as an order (C5).
  - Proposed and not yet approved: any number given to a customer is the verified staff number; staff cannot create orders on the order screen; "the affected order" is the whole order (C5, B7).
- **Still open:** telephone routing, and whether the AI answers first or on overflow, are deferred to Group D.

### 3. An exact agreed total cannot be honoured reliably on an unintegrated POS

- **Severity:** High
- **Type:** Defect; a risk created by decided items B2 and B3
- **Finding:** LogicShades committed to a total that a separate system would actually charge. The customer also did not hear the total or the wait until after acceptance.
- **Evidence:**
  - B2, "The customer's agreed price is never silently increased".
  - The POS calculates its own prices and tax from a second, hand-maintained price list.
  - Dual pricing, where the total depends on the tender, was not addressed.
  - In C1 the customer confirmed at step 2 and heard the total and pickup time at step 4.
- **Rationale:** small differences from rounding, tax and price drift will be routine, each needing a manual adjustment at the counter. A customer who disliked the price or the wait could only back out through staff.
- **Recommended:** give the total and time before confirmation; decide between an exact total and an estimate; decide the treatment of dual pricing; state who signs off prices and tax.
- **Resolution (2026-12-19):**
  - The lifecycle is corrected: summary, total and estimated time come before confirmation, followed by revalidation (C1).
  - A change before acceptance is explained and confirmed again (C1, C4).
  - The owner kept the exact agreed total (B2).
  - Onboarding compares representative orders with POS receipts, and a restaurant must be able to honour quoted totals (B2, A1).
  - An order whose pricing cannot be represented, including dual pricing, goes to staff before acceptance (B2, ER2).
  - Tax verification stays a launch requirement; no tax engine is built (B3).
  - Proposed and not yet approved: the owner signs off the comparison before go-live (A1).
- **Residual risk:**
  - Small differences will still occur and are resolved by hand at the counter.
  - A restaurant that uses dual pricing would have every order routed to staff, so automatic acceptance would not work for it. How common that is among target restaurants is unknown.

### 4. Consent, disclosure and retention are assumed by the lifecycle but absent from it

- **Severity:** High
- **Type:** Defect
- **Finding:** the lifecycle sent text messages and stored conversations with no step that asked or told the customer.
- **Evidence:**
  - C1 sent SMS at steps 8, 10 and 11, and no step asked for agreement.
  - The dropped-call rule in C3 sent an SMS unconditionally, contradicting C6's "no SMS" for a customer who declined.
  - A5 let the administrator see "recent conversations", so they are stored. Nothing said whether calls are recorded, for how long, or who owns the data.
  - Whether a customer record and an opt-out belong to one restaurant or the platform was undecided.
- **Rationale:** California is understood to require all parties to consent to recording, and business texting may need carrier registration. Both are unverified. For a solo founder these are serious exposures.
- **Recommended:** add consent and disclosure to the lifecycle; extend the launch preconditions; decide the scope of the customer record.
- **Resolution (2026-12-19):**
  - The AI introduces itself at the start of the call, and asks separately for SMS permission and confirms the number (C8, C1).
  - A customer can decline SMS and still order; the choice applies to every order message (C8).
  - The dropped-call rule now follows the customer's choice (C8).
  - Order, missed-call and marketing consent are separate (C8).
  - The launch preconditions now cover AI disclosure, recording and transcription, consent, opt-outs, carrier registration, retention, ownership, and access and deletion.
  - Proposed and not yet approved: no retained recordings or full transcripts in the pilot, and restricted administrator access (X2).
- **Still open:** every launch precondition is unverified. The scope of the customer record is a Group I decision. Retention periods are unresolved (X2).

### 5. Automatic acceptance of unpaid orders has only one safeguard

- **Severity:** Medium
- **Type:** Defect (gap)
- **Finding:** the restaurant was committed to orders no person had seen, from an unverified number, with no payment.
- **Evidence:** the only limits in C3 were the size limit and a phone number. Nothing covered repeat no-shows, several open orders from one number, or an order split to get under the limit. "Duplicate" was not defined.
- **Rationale:** food cost and wasted rush capacity fall on the restaurant. One bad Friday could end a pilot.
- **Recommended:** accept the risk for the pilot, or add one simple rule.
- **Resolution (2026-12-19):**
  - A retried or repeated submission creates one order (C11).
  - When an unpaid order is already open from the same number, the AI asks whether the customer means that order (C11).
  - The owner ruled out automatic blacklists and a fraud system (C11).
  - Proposed and not yet approved: an additional unpaid order from the same number goes to staff (C11, ER2).
- **Residual risk:** a caller with a history of uncollected orders is not blocked. Accepted by the owner's decision.

### 6. The status taps after acknowledgement are fragile

- **Severity:** Medium
- **Type:** Defect
- **Finding:** each order needed three taps plus POS re-entry, and nothing handled missed or wrong taps.
- **Evidence:** if staff forgot "Collected", C6 sent a reminder to a customer who already had the food. C2 forbade timed closure, so stale orders accumulated. A mistaken "Ready" or "Cancel" sent an SMS at once.
- **Rationale:** wrong messages reach customers, and the collected and not-collected figures become unreliable.
- **Recommended:** define mis-tap correction and an end-of-day resolution; reconsider the reminder.
- **Resolution (2026-12-19):**
  - The owner retained the single 30-minute reminder, starting when the order is marked Ready, and ruled that an expired timer never classifies an order as uncollected (C9).
  - Proposed and not yet approved: one-step-back corrections, a 10-second undo before the ready message, a confirming action on cancellation, the reminder rule after a correction, and a shift-close list (C9).
- **Residual risk:** a forgotten "Collected" tap still produces a mistaken reminder.

### 7. Common ordering cases are unspecified

- **Severity:** Medium
- **Type:** Defect
- **Finding:** four everyday cases had no stated behaviour, and a customer name was never required.
- **Evidence:** a later pickup the same day; a substitution on an accepted order; a quoted time past closing; whether category hours are judged at order time or pickup time.
- **Rationale:** these are everyday calls, so the AI's behaviour would be improvised.
- **Recommended:** state each as supported, or as unsupported with what the caller is told.
- **Resolution (2026-12-19):**
  - A pickup name is required (C3, ER2).
  - Scheduled requests and changes to accepted orders go to staff (C3).
  - Category availability is judged at the expected pickup time (B4).
  - An order whose pickup time falls outside service hours is not accepted (B4, ER2).
  - What the customer is told in each unsupported case is tabulated (C3).
  - Proposed and not yet approved: ASAP pickup only (C3).
- **Gap noted:** when staff agree a change by phone, the accepted order's record no longer matches what is served, because an accepted order cannot be edited.

### 8. The controls that open and close ordering are inconsistent

- **Severity:** Medium
- **Type:** Defect
- **Finding:** the lists disagreed and several terms were undefined.
- **Evidence:** A3's list omitted ordering hours, dated exceptions and the connected screen, which C3 required. Channel hours, ordering hours and business hours were three schedules for one phone line. "Connected" was undefined. The rush level had no reset. The audible alert depended on a tablet that might be muted or asleep.
- **Rationale:** a restaurant could not tell why customers could not order.
- **Recommended:** one list; one set of ordering hours; a defined connection check; a reset for the rush level.
- **Resolution (2026-12-19):**
  - A single eligibility rule now exists, and Groups A and C refer to it (ER1, ER2).
  - Rush levels reset at the end of service (C6).
  - Proposed and not yet approved: two schedules only, with no channel hours (B4); order screen readiness with an opening alert test and provisional timings (ER3).
- **Still open:** whether a device can sound an alert when asleep or muted is to be verified in the hardware evaluation (ER3).

### 9. Named exceptions have no stated handling

- **Severity:** Medium
- **Type:** Defect
- **Finding:** most "Exceptions" lines named a case and stopped.
- **Evidence:** a channel closing mid-conversation; a lapsed subscription; a lost device; the only device revoked with orders open; the only owner losing access; a kitchen note the kitchen cannot honour; an unplanned closure; a platform-wide outage.
- **Rationale:** these would be decided silently during design or implementation.
- **Recommended:** a one-line rule for each, or mark it deliberately unresolved.
- **Resolution (2026-12-19):**
  - The owner decided that accepted orders are preserved and that responsibility for customer communication and recovery is defined (X1).
  - Proposed and not yet approved: the behaviour for each situation in X1, and the kitchen note rule in B7.
- **Still open:** falling back to ringing the restaurant when the AI provider or LogicShades is unavailable depends on Group D and the architecture phase.

### 10. Roles and the shared device are ambiguous

- **Severity:** Medium
- **Type:** Defect
- **Finding:** it was unclear whether Staff have accounts, how an owner's sign-in on the shared tablet ends, which device counts when there are several, and whether an administrator may edit a menu after go-live.
- **Evidence:** A2, staff "do not sign in individually". The role table granted the administrator only onboarding, entitlements, restrictions and support views.
- **Rationale:** anyone near the tablet can cancel an order or pause ordering. That may be acceptable, but it should be a stated choice.
- **Recommended:** decide each point explicitly.
- **Resolution (2026-12-19):**
  - Staff have no individual accounts; routine actions are attributed to the authorized device (A2).
  - Elevated access ends after an owner-only operation (A2).
  - An administrator may help maintain a menu when the owner authorizes it, fully audited, and never acknowledges an order or marks one ready (A2, A6).
  - Proposed and not yet approved: one primary alert device per pilot location (A2).

### 11. First-release scope risks

- **Severity:** Medium
- **Type:** Optional improvement; several items were decided
- **Finding:** five items looked larger than a first paying customer needs.
- **Evidence:** the owner-facing menu editor; refund rules with nothing to refund under pay at pickup; "one or more locations"; up to six SMS types per order; category schedules and item preparation times.
- **Rationale:** build time for one founder against a first paying restaurant in about four months.
- **Recommended:** treat these as scope questions before Phase 1F.
- **Resolution (2026-12-19):** decided by the owner (First-release scope).
  - Retained: a basic owner-facing menu editor, assisted onboarding, staff availability controls, single-location pilot restaurants.
  - Deferred: advanced menu tools, multi-location management, inventory management, automated billing, and online refund implementation until prepaid orders exist.
  - The refund business rules are preserved for future prepaid orders (C10).
- **Note:** final MVP scope remains a Phase 1F decision.

### 12. Requirements that cannot be verified as written

- **Severity:** Medium
- **Type:** Defect
- **Finding:** several phrases had no objective test.
- **Evidence:** "prominent", "simple", "quickly", "applies immediately", "connected and operational", "staff are available", "cannot be overlooked", "duplicate orders are prevented", and the absolute AI rules.
- **Rationale:** acceptance of the built product would become a matter of opinion.
- **Recommended:** give each a measurable condition.
- **Resolution (2026-12-19):**
  - Readiness, pauses, duplicates, notifications and the accepted total are restated as observable behaviour (ER3, A4, C11, C8, B2).
  - "No order changes status automatically" replaces the unverifiable promise that every order ends by a person's action (C2).
  - Seven acceptance examples are added (X3).
- **Still open:** "basic" in "basic owner-facing menu editor" is not yet bounded. A method for testing the AI's absolute rules belongs to Group D and the test design in Phase 2.

### 13. Proposed items outnumber the open-decision list

- **Severity:** Low
- **Type:** Defect
- **Finding:** the document held roughly 39 proposed bullets against eight listed open decisions, and some "(decided)" sections contained proposed sub-lists.
- **Evidence:** the "Open decisions for the owner" section; C5 and C7 as they stood.
- **Rationale:** proposals could become requirements without the owner's confirmation.
- **Recommended:** list them all, or confirm in bulk.
- **Resolution (2026-12-19):**
  - Five labels now distinguish decided, provisional, proposed, deferred and to-verify items (How to read this document).
  - Proposals are grouped in one table that marks which are material (Decision status).
  - The owner ruled out bulk approval, so every proposal stays proposed until confirmed.

### 14. No nonfunctional requirements yet

- **Severity:** Advisory
- **Type:** Defect (gap)
- **Finding:** nothing covered notification delay, availability during service, simultaneous calls, behaviour when LogicShades is down, backup, or support hours.
- **Evidence:** absence from the document.
- **Rationale:** these decide whether the C7 timetable is achievable.
- **Recommended:** say where these will be captured.
- **Resolution (2026-12-19):** each area is assigned to a later phase in X4. No targets are set; any stated before testing is provisional.

## First review round: check after the revisions

Carried out on 2026-12-19 against the revised document.

**Contradictions found and corrected during the revision**

- The eligibility conditions had been listed in three places with different contents. They are now in one rule.
- The reminder rule would have denied a reminder to any order corrected once. It now restarts when the order is marked Ready again, unless a reminder was already sent.
- Two eligibility conditions that are only proposed had been listed as decided. They are now marked.

**Duplication removed**

- The document's own "Review of Groups A, B and C" section is replaced by this file.
- Channel hours are merged into ordering hours.
- Large orders, catering inquiries and callbacks are one kind of record with different reasons.

**Complexity that remains**

- Seven conditions decide whether ordering is open. Each is justified; the order screen must list every failing condition by name, or the restaurant will not know why ordering is closed.
- The opening alert test adds a daily step for staff. If forgotten, ordering stays closed until the owner is alerted.
- Many time values are untested. Correction from the second round: the 30-minute reminder and the 10-minute delay threshold are owner decisions, not provisional values.

## Second review round

- Date: 2026-12-19
- Reviewers: Claude Code, with a fresh run of the `requirements-analyst` subagent
- Reviewed: the requirements as revised after the first round
- Result: of findings 1 to 14, three were fixed (10, 11, 14), one was fixed but introduced a new problem (5), and ten were partly fixed. Fourteen new findings: three High, nine Medium, one Low, one Advisory.

The owner then gave decisions on 2026-12-19, directed that the requirements be simplified, and directed that no further exhaustive review of Groups A, B and C be run at this point. Section numbers under "Resolution" are the current ones.

### Second-round status

| # | Finding | Severity | Status | Where now |
|---|---|---|---|---|
| R2-1 | Confirmation-to-acceptance boundary incomplete | High | Addressed | C1 |
| R2-2 | Privacy proposal removes evidence other requirements need | High | Addressed; limitation stated | X2, D9 |
| R2-3 | Callback request does not record what the customer wanted | High | Addressed | C5 |
| R2-4 | Tax has no owner; price check has no pass mark | Medium | Partly addressed; minimum tax capabilities are proposed in B3 (FR-07) | B2, B3 |
| R2-5 | Eligibility rule not quite the single rule | Medium | Addressed | ER1, ER2 |
| R2-6 | Order screen readiness contradicts itself | Medium | Addressed | ER3 |
| R2-7 | Pauses can be left on with no way out | Medium | Addressed | A4 |
| R2-8 | Three terms for two schedules; end-of-service side effects | Medium | Addressed | Terms, B4, B5, C6 |
| R2-9 | Callback requests can sit unnoticed | Medium | Addressed; transfer detection to verify | C5, D3 |
| R2-10 | Never-acknowledged order has no ending for the customer | Medium | Addressed | Terms, C7, C9 |
| R2-11 | Stale open orders have knock-on effects | Medium | Addressed | C12, ER2 |
| R2-12 | Labels and decision table do not match the body | Medium | Addressed | Throughout, Decision status |
| R2-13 | Message list incomplete | Low | Addressed | C9 |
| R2-14 | The revision added more than it removed | Advisory | Addressed; remainder deferred to Phase 1F | Scope review for Phase 1F |

### R2-1. The step between the customer saying yes and the system accepting is incomplete

- **Severity:** High. **Type:** Defect.
- **Finding:** three cases between customer confirmation and acceptance were unspecified or harmful.
- **Evidence:** revalidation required ordering to be open, so a caller mid-order when a safety pause fired was refused after confirming. The dropped-call rule covered only a drop "before acceptance". Reconfirmation was required "if the price or pickup time changes", and an ASAP clock time always moves.
- **Rationale:** refusals would land on callers in the rush. A customer who said yes and lost the call could believe they had ordered when nothing existed.
- **Resolution:** decided by the owner. Processing continues after a valid confirmation even if the call disconnects. A normal cutoff or routine manual pause does not void a confirmation. A safety pause, an unready screen, an emergency closure, an unavailable item or an invalid price is never bypassed. A failed acceptance is communicated through a permitted channel. Reconfirmation is needed only for a real change to price, contents or preparation commitment (C1, C9).

### R2-2. The pilot privacy proposal removes evidence other requirements rely on

- **Severity:** High. **Type:** Defect; a conflict created by a proposed item.
- **Finding:** with no recordings and no transcripts, several requirements had no supporting record, and "operational records" was undefined.
- **Evidence:** the proposal kept only orders, callback requests, preferences and "operational records". Price integrity, verbal consent and the allergy rule all depend on what was said.
- **Rationale:** a disputed order could not be settled, consent could not be evidenced, and a mis-heard order could not be diagnosed. It was unclear whether a basic record of each call existed at all.
- **Resolution:** decided by the owner. A structured call summary is kept, with a defined field list including the confirmation event and the SMS permission with its timestamp. No audio or full transcripts by default; temporary transcripts stay a future option (X2).
- **Limitation, stated in the requirements:** a structured record cannot prove everything said, and a mis-heard order can be detected but not diagnosed (X2, D9).

### R2-3. A callback request does not record what the customer wanted

- **Severity:** High. **Type:** Defect.
- **Finding:** the callback record held a name, number, reason and time, but no items.
- **Evidence:** the field list in C5 as it stood, with the privacy proposal removing the only other source.
- **Rationale:** staff would have to retake the whole order by phone during the rush, against the aim of reducing staff workload.
- **Resolution:** decided by the owner. A callback request carries the requested items, quantities, modifiers, notes and timing, marked as unconfirmed, with no order and no financial commitment (C5).

### R2-4. Tax has no owner, and the price check has no pass mark

- **Severity:** Medium (the subagent rated it High). **Type:** Defect.
- **Finding:** tax configuration was deferred to no named group, and the onboarding comparison had no pass criterion or check after go-live.
- **Evidence:** B3, "How tax is configured is deferred". B2 gave no criterion.
- **Rationale:** every quoted total includes tax, so the exact-total commitment could not be tested.
- **Resolution:** decided by the owner. Tax and payment-related pricing go to Group F, with material decisions before Phase 1F. The comparison must agree to the cent for supported pricing scenarios, discrepancies are resolved before automatic acceptance is enabled, and verification is repeated after a relevant change (B2, B3).
- **Proposed, not approved:** what counts as a supported pricing scenario, and the owner confirming the POS matches when saving a change (B2).

### R2-5. The eligibility rule is not quite the single rule

- **Severity:** Medium. **Type:** Defect.
- **Finding:** four things decided elsewhere contradicted the rule or were missing from it.
- **Evidence:** any failed condition gave Information only, while an expired subscription was said to give Disabled. Catering under the limit was eligible. The price condition had no trigger. Callbacks in Information only mode were unstated.
- **Rationale:** Group D could not say what the AI does in each state.
- **Resolution:** decided by the owner. One table gives the three channel states and their causes. Catering always follows the inquiry workflow. Callback capture is allowed in Information only when it can be recorded and delivered (ER1, ER2, C5).

### R2-6. Order screen readiness contradicts itself

- **Severity:** Medium. **Type:** Defect.
- **Finding:** two different thresholds, and several unstated behaviours.
- **Evidence:** "within the last 60 seconds" against "lost for more than 2 minutes".
- **Rationale:** a service period could pass with ordering silently closed.
- **Resolution:** decided by the owner. One provisional 60-second threshold. The opening check can be done before ordering hours begin. A simple visual indication. No other connectivity timers (ER3).

### R2-7. Pauses can be left on with no defined way out

- **Severity:** Medium. **Type:** Defect.
- **Finding:** several ways a pause could be left on.
- **Evidence:** the only decided way to clear a safety pause was at the moment of acknowledging the last order. Persistence across service periods and remote clearing were unstated.
- **Rationale:** ordering could stay closed unnoticed.
- **Resolution:** decided by the owner. One banner shows the reason. Resume ordering is available whenever a pause can be cleared, on acknowledgement or later. Indefinite and safety pauses remain until explicitly cleared. The owner can clear remotely only when the screen is ready. No additional reminder timers (A4).

### R2-8. Three terms for two schedules, and end-of-service side effects

- **Severity:** Medium. **Type:** Defect.
- **Finding:** "supported service hours" was undefined, and "end of service" fired after lunch on a split day.
- **Evidence:** B4 and ER2 as they stood; resets tied to the end of one continuous block.
- **Rationale:** an item sold out at lunch would be offered again at dinner.
- **Resolution:** decided by the owner. Four defined terms. Rush settings reset per service period; sold-out status lasts the business day. Closing a service period never cancels an order (Terms, B4, B5, C6).

### R2-9. Callback requests can sit unnoticed

- **Severity:** Medium. **Type:** Defect.
- **Finding:** no alert for a new request, no expectation given to the customer, missing outcomes, and no value on a converted request.
- **Evidence:** C5 and C7 as they stood.
- **Rationale:** a time-critical callback could sit unseen, and catering return could not be valued.
- **Resolution:** decided by the owner. A simple notification for a new request; five outcomes; an optional converted value; no callback time promised unless the restaurant commits to one (C5).
- **To verify:** whether an unanswered transfer can be detected (D3).

### R2-10. A never-acknowledged order has no ending for the customer

- **Severity:** Medium. **Type:** Defect.
- **Finding:** the customer was told an accepted order was "not confirmed", then nothing. "Confirmed" carried three meanings.
- **Evidence:** C7 and C1 as they stood.
- **Rationale:** the customer would not know whether to come.
- **Resolution:** decided by the owner. Three defined terms. The customer is told the order was received and to wait for an updated time before travelling. Escalation continues until staff or the owner resolve it, and the customer is told the outcome (Terms, C7, C9).

### R2-11. Stale open orders have knock-on effects

- **Severity:** Medium. **Type:** Defect; arose from a proposed rule.
- **Finding:** an order never marked Collected would block a regular customer indefinitely.
- **Evidence:** the proposed same-number rule acted on any open unpaid order.
- **Resolution:** decided by the owner. The check is limited to the same location and the current service period. An unresolved order from an earlier service period never prevents ordering (C12, ER2). The rule itself stays proposed.

### R2-12. The labels and the decision table do not match the body

- **Severity:** Medium. **Type:** Defect.
- **Finding:** the table omitted proposals, some blocks were unlabelled, and some decided text rested on proposed definitions.
- **Evidence:** missing rows for C4, C10, C5 and B6; the role table listed a proposed correction as decided.
- **Correction to the review itself:** the 30-minute reminder, the 10-minute delay threshold and category schedules were queried as unmarked. All three are owner decisions and were correctly labelled.
- **Resolution:** every block is labelled, and the Decision status table has one row per section that contains proposals. The "Material" column is marked as the author's judgment (Decision status).

### R2-13. The message list is incomplete

- **Severity:** Low. **Type:** Defect.
- **Finding:** the list omitted the unacknowledged warning, the dropped-call message and the cancellation message.
- **Resolution:** decided by the owner. One table lists every notification event (eight at the time; nine since a payment outcome row was added) with their conditions and what happens when SMS is not permitted (C9).

### R2-14. The revision added more than it removed

- **Severity:** Advisory. **Type:** Optional improvement.
- **Finding:** the order screen had grown to about eleven timers, two banners, a readiness test, a shift-close list and held messages.
- **Resolution:** decided by the owner. Removed: the held ready message, the separate shift-close workflow, the pause reminder, the forgotten-check alert, the backup contact, and the second connectivity threshold. Remaining optional items are listed for Phase 1F (Scope review for Phase 1F).

### Position after the second round

**No material blocker remains for Group D.**

Still open, and not blocking:

- **External verification before launch:** AI disclosure, recording and transcription, messaging consent and opt-outs, carrier registration, retention and ownership, access and deletion, and sales tax treatment.
- **Deferred to named groups:** tax and payment-related pricing (Group F); the scope of the customer record (Group I); report contents (Group J).
- **To verify with providers or hardware:** call forwarding and fallback, detection of an unanswered transfer, simultaneous calls, and whether the order screen device can sound an alert when asleep or muted.
- **Partly addressed:** finding 9 (exception behaviour is proposed) and finding 12 (some wording is still not objectively testable, including "basic" menu editor and a method for testing the AI's absolute rules).
- **Proposals awaiting the owner:** listed by section in the requirements under "Decision status".

## Group D review

- Date: 2026-12-19
- Reviewers: Claude Code, with the `requirements-analyst` subagent
- Scope: Group D (conversations) and its direct interactions with Groups A to C. Groups A to C were not re-reviewed, by the owner's instruction.
- Result: nine material findings and one advisory. Three High, five Medium, one Low, one Advisory. One blocked progression to Group E.
- Each finding was classified as a requirements defect, an implementation detail, a future enhancement or a provider verification item. Statements about provider behaviour are assumptions; nothing was checked against provider documentation.

The owner gave decisions on every finding on 2026-12-19. Section numbers under "Resolution" are the current ones.

### Group D status

| # | Finding | Severity | Kind | Blocked Group E | Status | Where now |
|---|---|---|---|---|---|---|
| GD-1 | The AI reveals that an order exists to an unverified caller | High | Requirements defect | Yes | Addressed | C12, D4 |
| GD-2 | Text did not reflect the owner's directions on the staff number; a one-line restaurant had undefined behaviour | High | Requirements defect | No | Addressed | D3, C5, A3, Terms |
| GD-3 | An allergy mentioned after acceptance never reaches the kitchen | High | Requirements defect; safety | No | Addressed | B7 |
| GD-4 | A transfer answered by voicemail counts as successful | Medium | Provider verification item | No | Addressed; detection to verify | D3, C5, D10 |
| GD-5 | A customer who opted out can say yes to texts and receive nothing | Medium | Requirements defect | No | Addressed | C8, D5 |
| GD-6 | Decided SMS and telephone behaviour rests on unlisted provider behaviour | Medium | Provider verification items | No | Addressed; items to verify | D10, D5 |
| GD-7 | Order accuracy has no measure and one unsupported claim | Medium | Requirements defect | No | Addressed | D9, D1 |
| GD-8 | "Material menu change" is a prompt, not a requirement | Medium | Requirements defect | No | Addressed | D9, B1 |
| GD-9 | The call summary cannot support the metrics as written | Low | Requirements defect | No | Addressed; the call summary was extended after FR-09 | X2, D9 |
| GD-10 | Simplification candidates | Advisory | Scope | No | Addressed | Scope review for Phase 1F, D2 |

### GD-1. The AI reveals that an order exists to an unverified caller

- **Reference:** C12, "the AI asks whether the customer means that order". D4, "discloses no order information" when verification fails.
- **Problem:** an earlier fix protected only the order's contents. C12 still confirmed that an open order existed, on caller ID alone or on a number the caller merely stated. "The same confirmed request" was undefined.
- **Scenario:** someone calls with a withheld number, gives another person's mobile as the contact number, and starts an order. The AI asks whether they mean the order already open. The caller now knows that person has an order waiting there.
- **Recommended:** remove the question; define the same request; send any other further order to staff without saying why.
- **Resolution:** decided by the owner. The existence, contents or reference of an existing order is never revealed to an unverified customer, and the question is removed. A duplicate is not defined by a matching number, restaurant and items, because customers may place identical orders deliberately. Three situations are kept apart: a technical retry, an intentional additional order, and a potentially suspicious repeated unpaid order. The rules apply to every ordering channel (C12, D4).
- **Proposed, not approved:** what counts as a technical retry, and the unpaid-order safeguard (C12).

### GD-2. The staff number and the one-line restaurant

- **Reference:** D3, "A restaurant with only one line has no human transfers". C5, "It gives the verified staff number". A3, "inquiry capture on or off".
- **Problem:** the document stated neither of the owner's rules: a staff number is required for AI-first and optional for Staff-first. With one line and the order screen not ready, a caller could have neither a transfer nor a callback, and the AI was told to give a number that did not exist.
- **Scenario:** Friday 7 pm, one phone line, the tablet's Wi-Fi drops. A caller with a nut-allergy question reaches the AI. Neither a transfer nor a callback is possible, and the document did not say what the AI tells her.
- **Recommended:** state both rules; say what happens when neither is possible; remove the inquiry capture switch.
- **Resolution:** decided by the owner. Staff-first: a transfer destination is recommended but optional when callback handling is available. AI-first: a verified destination is required before activation. It may be an existing mobile, an extension or another verified direct route, and no separate paid line is required unnecessarily. When neither a transfer nor a callback is available, the AI explains that staff cannot be reached, asks the caller to try again shortly, promises nothing, claims no order and leaves any accepted order as it is. The separate inquiry capture switch is removed (D3, C5, A3, Terms).

### GD-3. An allergy mentioned after acceptance never reaches the kitchen

- **Reference:** B7 covered an allergy raised before acceptance only. C3, "The AI does not change an accepted order."
- **Problem:** raised afterwards, the order stayed accepted and unchanged, and nothing linked the customer's statement to it.
- **Scenario:** the caller hears the order number and adds "and no nuts, my son is allergic." The kitchen cooks from a ticket that does not mention it.
- **Severity note:** the subagent rated this Medium. It was raised to High as a safety gap.
- **Resolution:** decided by the owner as a high-priority operational safety exception. The customer is told no accommodation has been confirmed; kitchen staff are notified immediately; the warning is attached to the order and shown prominently; staff must review it before the order is completed; a transfer or callback is offered. An accepted order is not silently changed or cancelled (B7).
- **Proposed, not approved:** an order counts as reliably identified in the conversation that placed it; the warning must be reviewed before the order can be marked Ready (B7).

### GD-4. A transfer answered by voicemail counts as successful

- **Reference:** D3, "whether an unanswered transfer can be detected".
- **Problem:** the staff number will often be a mobile. Its voicemail answers, which looks like a completed transfer, so no callback is recorded.
- **Scenario:** a catering caller asks for a person; the owner is cooking; voicemail picks up. Nothing appears on the order screen.
- **Resolution:** decided by the owner. Before a transfer the AI offers to take callback details, without forcing the customer. A voicemail is not treated as successful human contact (D3, C5).
- **To verify:** transfer success detection and voicemail detection (D10).

### GD-5. A customer who opted out can say yes to texts and receive nothing

- **Reference:** C8 asked permission on the call; D5 covered opt-outs; nothing said whether an opt-out was remembered.
- **Scenario:** a regular replied STOP last month. Tonight she agrees to updates, nothing arrives, and she waits at home.
- **Resolution:** decided by the owner. Permission is requested on each applicable order unless an earlier opt-out remains active. A verbal yes never overrides a recorded provider opt-out. Preferences are specific to each restaurant (C8, D5).

### GD-6. Provider behaviour not listed for verification

- **Reference:** D5 on CANCEL and per-restaurant opt-outs; the "SMS fails" column in C9; D2 on call forwarding.
- **Problem:** several decided behaviours depended on provider capabilities missing from the to-verify lists.
- **Scenario:** a customer replies CANCEL to an order text, receives only "you are unsubscribed", and does not come. The kitchen makes an unpaid order.
- **Resolution:** decided by the owner. One provider verification list now holds the telephone and messaging items, including the nine the owner named. If a CANCEL message cannot be clarified through the provider, the active order is flagged for staff where identifiable. A food order is never cancelled because of an unsubscribe (D10, D5).

### GD-7. Order accuracy has no measure and one unsupported claim

- **Reference:** D9, "a mis-heard order can be detected from its outcome". D6, dish names "are supported".
- **Problem:** nothing in the system records that an order was taken wrongly, so the claim was false. The onboarding tests had no pass condition. Nothing said the AI asks when a request matches more than one item.
- **Correction:** the false claim was the author's. It also appears in the R2-2 entry above as a stated limitation, and should be read in the light of this finding.
- **Scenario:** a caller asks for "chicken biryani"; the menu has two. The AI picks one, the mistake is settled at the counter, and nobody has a record of it.
- **Resolution:** decided by the owner. The claim is removed. Pilot accuracy is evaluated through onboarding test calls, errors reported by the restaurant and by customers, and manual feedback. The AI asks when more than one item matches. Onboarding tests have seven pass conditions, and critical ordering and safety scenarios must pass before automatic acceptance is enabled (D9, D1, A1).

### GD-8. "Material menu change" is a prompt, not a requirement

- **Reference:** D9, "several new items at once" and "the owner is prompted to make one test call".
- **Scenario:** at 4 pm on a Friday the owner adds twelve new items. The AI takes orders for them at 6 pm, untested.
- **Resolution:** decided by the owner. Recorded verification is required for a new item, category or modifier group, or a significant name or pronunciation change. It is a lightweight reminder with the owner's confirmation, and does not block publication (D9, B1).

### GD-9. The call summary cannot support the metrics as written

- **Reference:** X2, "the call outcome"; the metric list in D9.
- **Scenario:** after a month the owner asks what the product brought in. Orders from calls staff missed cannot be separated from calls the AI would have received anyway.
- **Resolution:** decided by the owner. The answering mode is recorded for each call, nine call outcomes are defined, and AI-first calls are distinguished from forwarded calls. Not every AI-taken order is claimed as incremental (X2, D9).

### GD-10. Simplification candidates

- **Resolution:** decided by the owner. Telephone order status stays a capability and is listed as a potential deferral candidate for Phase 1F. Answering-mode configuration is part of onboarding where the carrier requires it (Scope review for Phase 1F, D2).

### Position after the Group D review

No blocker remains for Group E. Still open, and not blocking: the provider verification list in D10, the launch preconditions, and the proposals listed under "Decision status" in the requirements.

Later on 2026-12-19 the owner approved the two proposals left open by GD-1 and GD-3: the definition of a technical retry (C12), and staff review of an allergy warning before an order can be marked Ready, or before collection if it is already Ready (B7).

## Groups E and F review

- Date: 2026-12-19
- Reviewers: Claude Code, with the `requirements-analyst` subagent
- Scope: Group E (direct web and QR ordering) and Group F (payments) together, with their direct interactions with earlier groups. Groups A to D were not re-reviewed.
- Result: 12 findings. Four High, seven Medium, one Low. None blocked Group G. Nine blocked implementation of payments or web checkout, and one blocked launch.
- Six Helcim documentation pages were re-read before the review. Two statements in the requirements about Helcim were found to be wrong and are corrected (EF-5).

The owner gave three directions with the review request (automatic corrective refunds, restaurant cancellations, and tax responsibility) and, after the review, decided that the MVP uses a single Helcim purchase in place of authorization followed by capture. Section numbers under "Resolution" are the current ones.

### Groups E and F status

| # | Finding | Severity | Kind | Status | Where now |
|---|---|---|---|---|---|
| EF-1 | Releasing an authorization is undocumented, and the fallback was not recorded | High | Provider verification | Resolved by the owner's decision | F5, F14, F15 |
| EF-2 | Restaurant cancellation of a prepaid order contradicted the owner's direction | High | Requirements defect | Addressed; details proposed | F9, C11 |
| EF-3 | A payment with an unknown outcome could become an order at any later time | High | Requirements defect | Addressed; provisional time values decided | F5 |
| EF-4 | "Payment verified" had no content; the onboarding test did not prove the right merchant account | High | Requirements defect | Addressed | F5, F12 |
| EF-5 | Provider facts in F2 were out of date | Medium | Requirements defect | Addressed | F2, F5 |
| EF-6 | Three abilities the recovery rules depend on are unverified | Medium | Provider verification | Addressed; items to verify | F15, F11 |
| EF-7 | Partial refunds may be unavailable on the day of the order | Medium | Requirements defect | Addressed; Helcim same-day behaviour to verify | F9, F15 |
| EF-8 | What a customer sees after an interrupted checkout was not stated | Medium | Requirements defect | Addressed as proposals | E3, E7 |
| EF-9 | Automatic corrections were still proposed, and the trigger was narrower than the cases listed | Medium | Business decision | Resolved by the owner's decision | F5 |
| EF-10 | Tax text was not aligned with the owner's direction | Medium | Legal and compliance verification | Addressed; verification outstanding | B3, Launch preconditions, E1 |
| EF-11 | The unpaid web order safeguard is undecided | Medium | Business decision | Addressed; decided for the pilot | E6, ER2, C12 |
| EF-12 | Small alignments | Low | Requirements defect | Addressed as proposals | F3, F5, F12, C9 |

### EF-1. Releasing an authorization is undocumented

- **Reference:** F5 as it stood, "The payment is not captured and the authorization is released".
- **Problem:** three failure cases relied on releasing an authorization. Helcim documents a reverse only for a purchase or a capture. The single-purchase fallback the owner had asked to be evaluated was not in the document.
- **Scenario:** a customer authorizes $64; an item sells out while they type the card number; no order exists; the $64 stays held for up to seven days.
- **Evaluation:** the single purchase is documented end to end, with a full reverse while the batch is open and a refund afterwards. Authorization followed by capture is documented only for its success path.
- **Resolution:** decided by the owner on 2026-12-19. The MVP uses a single Helcim purchase. Authorization followed by a later capture is no longer an MVP requirement and stays a future option. Releasing an authorization is no longer an MVP dependency (F5, F14, F15).

### EF-2. Restaurant cancellation of a prepaid order

- **Reference:** C11, "Cancelling never refunds automatically"; F9.
- **Problem:** the owner's direction makes a full refund the default when the restaurant cannot fulfil. The text said the opposite, and did not say whether a refund runs when staff cancel on the shared device.
- **Scenario:** Friday 8 pm, the owner is off site, the kitchen runs out of lamb, and staff cancel a $70 prepaid order. The customer got a cancellation message and no refund.
- **Resolution:** decided by the owner. A restaurant cancellation defaults to a full refund including taxes and tips; the consequence is shown during cancellation; a cancelled prepaid order never disappears without resolution; unresolved orders escalate to the owner and, at the end of the business day, to LogicShades (F9, C11).
- **Proposed, not approved:** which reasons count as restaurant cancellations; the refund running when staff confirm; the definition of an unresolved prepaid order (F9).

### EF-3. A payment with an unknown outcome could become an order at any time

- **Reference:** F5 as it stood, "The unknown outcome turns out to be a successful capture | The order is accepted".
- **Scenario:** Helcim times out at 7:10 pm; the customer pays again; at 7:35 the first payment is confirmed and a second order reaches the kitchen.
- **Resolution:** decided by the owner. A checkout expires, and an expired checkout never becomes an order. A payment later found successful is corrected. An unresolved payment never results in an unverified second charge (F5).
- **Proposed, not approved:** a five-minute expiry, as a provisional value (F5).

### EF-4. What "payment verified" means, and the wrong merchant account

- **Reference:** F5 step 8 as it stood; F12.
- **Scenario:** onboarding a third restaurant, restaurant A's Helcim credentials are entered for restaurant B. The test payment and refund succeed, and B's customers pay A.
- **Resolution:** decided by the owner. Verification means LogicShades obtains the result from Helcim and confirms the merchant identity, transaction type, amount, currency and outcome. A notification alone never establishes a payment (F5).
- **Proposed, not approved:** the owner confirms the test payment in their own Helcim account, under their own business name, before online payment is switched on (F12).

### EF-5. Provider facts in F2 were out of date

- **Problem:** F2 said notification documentation covered only payment hardware, and that two pages conflicted on idempotency keys. Both were the author's errors. A `cardTransaction` notification is sent for any card transaction on the merchant account and carries only an id and a type. The idempotency conflict came from pages for a different API.
- **Resolution:** F2 is rewritten from the re-read pages, with a note of the correction. The notification cases in F5 now say that a notification only prompts a check with Helcim (F2, F5).

### EF-6. Three unverified abilities

- **Problem:** not documented: whether LogicShades can set its own reference on a payment; how to establish the outcome of a refund or reversal after a lost response; and whether a batch's state can be read.
- **Scenario:** the owner refunds $20 and the response is lost. Ten minutes later nobody can tell whether it happened.
- **Resolution:** the items are on the payment verification list. Proposed: the daily reconciliation compares LogicShades' records with Helcim's transaction list for the day (F15, F11).

### EF-7. Partial refunds on the day of the order

- **Problem:** Helcim's reverse is full only and works while the batch is open; a partial refund works only after it closes.
- **Scenario:** a $62 prepaid order at 7 pm, one $14 dish unavailable. The owner can only reverse the whole payment.
- **Resolution:** proposed, not approved: a partial refund is one amount entered by the owner, with no automatic split; where the provider does not yet allow it, the order stays flagged with the amount recorded. The batch behaviour is to verify (F9, F15).

### EF-8. After an interrupted checkout

- **Scenario:** a customer switches to their bank app to approve a payment. The browser reloads to the menu with the cart still full, and they pay again.
- **Resolution:** proposed, not approved: a returning customer on the same device sees the state of the last checkout before paying again; the cart is kept on the device for a short time; order texts carry the private link (E3, E7).

### EF-9. The trigger for automatic corrections

- **Problem:** the owner's approval was limited to platform failures, while the cases listed included others.
- **Resolution:** decided by the owner. If payment succeeds and the order cannot be accepted, a full reversal or refund is initiated automatically, whatever the cause, subject to the conditions the owner set (F5).
- **Proposed, not approved:** who resolves a correction that fails or stays uncertain (F5).

### EF-10. Tax

- **Resolution:** decided by the owner. The restaurant declares and approves its tax configuration per location; LogicShades applies it, validates it against the POS at onboarding and gives no tax advice. California marketplace facilitator rules, the ordering-agency relationship and legal responsibility for sales tax are launch verification items. Each ordering page is the restaurant's own, with no directory (B3, Launch preconditions, E1).

### EF-11. The unpaid web order safeguard

- **Problem:** without number verification the same-number rule is defeated by typing any number; with the rule as written, a customer adding a forgotten item is refused with no explanation.
- **Status:** open. Mobile number verification stays a proposed safeguard, as the owner directed, with its cost and friction to be evaluated. A proposal is added for what happens when the code cannot be delivered (E6).

### EF-12. Small alignments

- **Resolution:** proposed, not approved: cards only in the MVP; behaviour when Helcim is unavailable; the restaurant supplies its no-show policy before online payment is enabled. The notification list now says that for a web order the private page always shows the same information (F3, F5, F12, C9).

### Position after the Groups E and F review

Nothing blocks Group G. Before technical design touches payments, the open items are: the questions for Helcim in F15, the launch verification items, and the proposals listed under "Decision status" in the requirements.

Later on 2026-12-19 the owner decided the six items left open by this review:

- **EF-3:** a provisional five-minute limit for resolving an unresolved payment after submission. Addressed.
- **EF-2:** the full financial correction runs automatically when staff explicitly confirm a restaurant-related cancellation, with the consequence shown first and the owner notified. Staff get no general refund permission. Addressed.
- **EF-7:** a partial refund is one owner-entered amount with no automatic allocation. Addressed as a requirement. Whether Helcim allows a partial refund on the day of the order remains to verify.
- **EF-12:** card payments only for the initial Helcim integration. Addressed.
- **EF-4:** the owner verifies the test transaction in their own Helcim merchant account before live payments. Addressed.
- **EF-11:** mobile number verification by one-time code for unpaid web and QR orders in the pilot, never for prepaid orders. Addressed; its friction, cost and effect are evaluated during the pilot.

Not resolved by these decisions, because they depend on Helcim: EF-6 and the provider questions in F15.

## Final consolidated review

- Date: 2026-12-19
- Reviewers: Claude Code, with the `requirements-analyst` subagent
- Scope: Groups A to J in full, the Phase 1C summary, the decision status table and the cross-references, checked against the vision, customer, handoff and instruction documents and this record.
- Verdict: ready to close Phase 1C after targeted corrections.
- Result: 14 findings. One Critical, two High, eight Medium, two Low, one Advisory. FR-03 was raised from High to Critical, because the owner's scale places customer safety there.

The owner approved the review on 2026-12-19 and gave a decision on every finding. Section numbers under "Resolution" are the current ones. Each finding carries the phase by which it must be resolved: A before Phase 1D; B before Phase 1F; C before technical design; D before a specific capability; E before pilot or launch; F business planning only.

### Final review status

| # | Finding | Severity | Phase | Status | Where now |
|---|---|---|---|---|---|
| FR-01 | A second successful payment on one checkout had no resolution | High | C | Addressed; Helcim behaviour to verify | F5, F15 |
| FR-02 | No limit before payment submission; inconsistent rechecks | High | C | Addressed; provisional values; submission detection to verify | F5 |
| FR-03 | An allergy in web special instructions had no working mechanism | Critical | A | Addressed | E4, B7, A2, D9 |
| FR-04 | Decided rules rested on proposals marked non-material | Medium | A | Addressed for the items the owner decided; others remain proposed | C3, C11, C12, ER2, Decision status |
| FR-05 | "Unresolved prepaid order" swept in forgotten taps and escalated nightly | Medium | A | Addressed | F9, C10 |
| FR-06 | Refund rules incomplete | Medium | D | Addressed; Helcim behaviour to verify | F9, F15 |
| FR-07 | What tax LogicShades can represent was never stated | Medium | B | Addressed as proposals for Phase 1F | B3 |
| FR-08 | Service period and business day not defined | Medium | C | Addressed | Terms |
| FR-09 | Report definitions could mislead; call summary lacked fields | Medium | D | Addressed | J3, J5, J6, X2 |
| FR-10 | No limits on public pages and messaging | Medium | C | Addressed as requirements; mechanisms left to design | X5, X4, E12 |
| FR-11 | Interviews before scope versus deferred research; MVP breadth versus the four-month target | Medium | B | Addressed by owner decision; reassessment due in Phase 1F | vision-and-objectives.md, MVP direction |
| FR-12 | An accidental Ready was never corrected for the customer | Low | A | Addressed | C10 |
| FR-13 | Stale labels and dangling references | Low | A | Addressed | Throughout |
| FR-14 | Simplification candidates missing from the Phase 1F table | Advisory | B | Addressed; evaluation due in Phase 1F | Scope review for Phase 1F |

### FR-01. A second successful payment on one checkout

- **Reference:** the corrective rule in F5; F6.
- **Problem:** the card is entered in Helcim's own form, so LogicShades may detect a second charge without being able to prevent it. The corrective rule covered only a payment with no valid order.
- **Example:** a customer leaves the payment form to approve the charge in a bank app; the page reloads and opens a new form; both complete. One $58 order, $116 charged.
- **Resolution:** decided by the owner. One accepted order has one successful payment. A verified additional payment on the same checkout is corrected automatically, whether or not a valid order exists. Multiple active payment forms are prevented where possible, and that prevention is never assumed sufficient. Ownership, restaurant, checkout, amount, currency and status are verified before a correction; no transaction is corrected twice; an unknown outcome stays under reconciliation; a second payment never creates a kitchen order (F5).
- **To verify:** early invalidation of a payment form, and whether a token can be used more than once (F15).

### FR-02. Checkout validity and rechecks

- **Reference:** F5; the never-bypassed list in C1.
- **Problem:** the only clock started at submission, so validation could be up to an hour old at acceptance. The proposed list of blockers after payment omitted an invalid price.
- **Example:** ordering hours end at 9:00 pm; a payment form opened at 8:55 is paid at 9:35, and a paid order is accepted for a closed kitchen.
- **Resolution:** decided by the owner. Two provisional rules: payment-entry validity of ten minutes from opening the payment checkout, and unknown payment resolution of five minutes from submission. Browsing and cart building are not limited. Eight things are revalidated before acceptance. An expired checkout never generates a kitchen order, and reconciliation continues independently. Helcim's token lifetime is separate (F5).
- **To verify:** how reliably payment submission can be detected (F15).

### FR-03. Allergy in web special instructions

- **Reference:** E4; B7; A2.
- **Problem:** an order was not to be accepted automatically when an allergy appeared in special instructions, but nothing could stop it. Staff had no action to raise a warning, the allergy question was not required, and an unreviewed warning had no escalation.
- **Example:** a web customer answers "no", then types "no peanuts, son is allergic". The prepaid order is accepted and the note sits among ordinary preferences.
- **Severity note:** the subagent rated this High. It was raised to Critical under the owner's scale.
- **Resolution:** decided by the owner as the highest-priority correction. The allergy question is mandatory with an explicit Yes or No and no pre-selected answer. On Yes, the order is not accepted, no payment is collected, and a callback request with the unconfirmed cart is offered. An unstructured special instruction that approved modifiers cannot represent needs human review before automatic acceptance. Staff have a "Flag allergy" action. An unresolved warning is prominent, alerts staff, alerts the owner if unresolved, and requires staff intervention before preparation proceeds or the order is handed over. Allergy scenarios are part of the mandatory onboarding and pilot safety checks. Food safety procedures and legal responsibilities are a launch verification item (E4, B7, A2, D9, Launch preconditions).
- **Left open at closure, decided since:** free text in the web special instructions field, the escalation of an unreviewed warning, and an allergy question on the telephone. See the note under "Closure".

### FR-04. Decided rules resting on proposals

- **Problem:** several proposals that move money or gate safety were marked non-material.
- **Resolution:** decided by the owner: a contact telephone number is required for accepted telephone, web and QR orders; MVP fulfilment is ASAP pickup only; the same-number unpaid-order safeguard applies to the current service period; a matching number never establishes identity; an order must be reliably associated with the customer interaction before anything order-specific is disclosed or changed. Four cancellation reasons are restaurant-related: item unavailable, restaurant unable to fulfil, unexpected restaurant closure, and restaurant operational failure (C3, C11, C12, ER2, B7). The Material column is re-marked. No approval was inferred for other proposals.

### FR-05. Unresolved prepaid orders

- **Resolution:** decided by the owner. The financial outcomes are a full refund or reversal, a partial refund, or no refund with the owner's decision and reason recorded. A failed or uncertain refund stays unresolved. A forgotten Collected action is an operational exception for staff, not escalated to LogicShades. Five genuine financial exceptions are escalated (F9, C10).

### FR-06. Refunds

- **Resolution:** decided by the owner. A partial refund is one owner-entered amount. The restaurant is responsible for allocation and accounting treatment. The original price, tax, tip and payment information are preserved. The remaining refundable balance is established with Helcim before any refund, including refunds made outside LogicShades. A refund that cannot yet be processed is pending, the owner completes it, overdue refunds are visible and escalated, and an uncertain refund is never retried blindly (F9).
- **To verify:** same-day partial refunds, and how the refundable balance is read (F15).

### FR-07. Tax representation

- **Resolution:** the owner asked for the minimum tax capabilities to be documented for Phase 1F. Nine are proposed, with unsupported items marked at onboarding as needing staff. Tax is never calculated silently for an unsupported scenario, and no generic tax engine is designed (B3).

### FR-08. Business day and service period

- **Resolution:** decided by the owner. A service period is one continuous operating interval. A business day may hold several and may run past midnight. An overnight service period belongs to the business day on which it began (Terms).

### FR-09. Reporting definitions

- **Resolution:** decided by the owner. Reporting is daily, Monday to Sunday, and by calendar month, on restaurant business dates. A financial event is counted when its outcome is verified; later refunds show the original order date; earlier periods are not restated. The telephone figures are the share of AI-answered calls resulting in an accepted order, counted by call, and a collected-order conversion on orders accepted in the period, shown to date. The call summary holds an order reference and one outcome by a consistent precedence. The standard CSV export holds no customer names or telephone numbers (J3, J5, J6, X2).

### FR-10. Public pages and messaging

- **Resolution:** decided by the owner. Proportionate abuse prevention covers ordering pages, verification codes, catering forms, callback requests and repeated checkout attempts, with the mechanisms left to design. The dependency of unpaid web checkout on verification is recorded (X5, X4, E12).

### FR-11. Research and delivery sequence

- **Resolution:** decided by the owner. The requirement that 8–10 interviews precede Phase 1F is removed; interviews remain a commercial validation activity alongside development. A delivery sequence is to be evaluated in Phase 1F: an initial pilot on pay at pickup, then Helcim payments. Helcim stays in the commercial MVP. The four-month target is a planning objective to be reassessed, not a delivery date (vision-and-objectives.md, MVP direction).

### FR-12. Accidental Ready

- **Resolution:** decided by the owner. When staff reverse an incorrect Ready after the customer was notified, the order screen prompts staff to contact the customer (C10).

### FR-13. Documentation corrections

- **Resolution:** the fourteen inconsistencies are corrected, and the stale statuses in this file are corrected: findings 5 and 11, R2-4, R2-13, GD-9, EF-3, EF-4, EF-7 and EF-11. The owner's seven personal and financial inputs are no longer listed as implementation blockers; they are business planning inputs.

### FR-14. Simplification candidates

- **Resolution:** cost and margin estimates, usage tracking, partial refund effort, AI-first answering, kitchen ticket printing and telephone order status are in the Phase 1F scope table. No confirmed capability was removed.

### Helcim documentation re-read for this review

Three pages were re-read. The card-only payment setting and the Google Pay switch are documented, and two Helcim pages disagree about the default for Google Pay. An integrator-supplied invoice number can be attached to a payment. The checkout token expires after 60 minutes or once the transaction is processed. No early invalidation and no payment-submission signal is documented. These are recorded in F2, and the open points stay on the verification list in F15.

### Closure

After the corrections, a targeted check confirmed: all ten groups are present; no confirmed MVP capability was removed; duplicate payments, checkout expiry, allergy warnings and cancellation outcomes are internally consistent; and the open items are recorded by the phase that needs them. No material requirement blocker remains for Phase 1D. Phase 1C was closed on 2026-12-19 under the owner's authorization.

When authorizing Phase 1D on 2026-12-19, the owner decided the three points left open under FR-03: free-text special instructions on the web require human review before automatic acceptance or payment; an unresolved allergy warning reuses the existing alert, repeat and owner escalation timings; and the AI asks an explicit allergy question before the final confirmation of every telephone food order (E4, B7).

## Phase 1D consolidated review

- Date: 2026-12-19
- Reviewers: Claude Code, with the `requirements-analyst` subagent
- Scope: all 23 journeys in `docs/product/user-journeys-and-workflows.md`, checked against the decided requirements, with fourteen restaurant scenarios walked through.
- Verdict: ready after targeted corrections. No Critical findings. One High, ten Medium and nine Low.
- The two reviewers agreed on the verdict. JR-10 was rated Low by the subagent and raised to Medium. JR-16 to JR-20 came from the author's own check.

The owner accepted the verdict on 2026-12-19 and decided every finding. Section numbers are those of the requirements document. "UJ" numbers are journeys.

### Phase 1D review status

| # | Finding | Severity | Resolution | Where now |
|---|---|---|---|---|
| JR-01 | A request about an existing order, including a late allergy report whose order cannot be verified, got only a quiet notification | High | Such requests get the existing order-style alert and escalation. A safety report stays actionable when ordering is paused, can be made without verification, and reaches staff even when the order cannot be identified. Nothing is changed or cancelled automatically. Opening a request never resolves an allergy warning | C5, B7, D4; UJ-15, UJ-16 |
| JR-02 | A pause did not stop a Helcim checkout already open | Medium | A payment form being opened is not an accepted order. A pause stops new checkouts and expires open ones; a payment verified afterwards is corrected. The telephone rule for a confirmation just before a routine pause is kept. Routine pause, safety pause and emergency closure are distinguished. The owner ends an emergency closure explicitly | C1, A4, F5; UJ-07, UJ-09, UJ-13 |
| JR-03 | No customer-visible state for an expired checkout whose payment is still unknown | Medium | An explicit state: no order placed, verification continuing, any confirmed charge corrected automatically, no further payment yet, a support reference. No retry for that checkout. Four states are distinguished | F5, E7; UJ-07 |
| JR-04 | "Payment exception" had no end state | Medium | The order is Collected with the external payment requiring investigation. It appears in the owner's daily summary and needs-attention list, and the owner resolves it as paid or confirmed unpaid. It is not escalated to LogicShades | F4, F9, J2, J4; UJ-08, UJ-11, UJ-12 |
| JR-05 | A no-show policy that owes a refund looked resolved once recorded | Medium | Recording the policy is not a payment resolution. A required refund stays visible until the owner completes it and the outcome is verified | F10, F9; UJ-13, UJ-14 |
| JR-06 | The web journey explained a refused second unpaid order, against C12 | Medium | C12 stands. Neutral wording, no disclosure, and the offer of online payment or a staff callback | C12, E6; UJ-06 |
| JR-07 | Dead ends at an online-payment-only restaurant | Medium | Two independent, explicit permissions at onboarding. When telephone ordering is unavailable the AI explains the methods and gives the web address. An order callback is offered only where staff can fulfil it. Owners are told the limits of disabling both | F3, C5; UJ-01, UJ-03 |
| JR-08 | The opted-out caller was asked for permission anyway | Medium | No request while a known opt-out is active. Neutral wording, with no history disclosed. The order continues without texts. Delivery is never promised when eligibility is unknown | C8; UJ-03, UJ-18 |
| JR-09 | Cancellation texts and staff calls for no-shows, duplicates and tests | Medium | Duplicate and test cancellations send nothing. An unpaid no-show needs no text or call. A prepaid no-show gets a policy outcome notification. A refund owed, initiated and confirmed are distinguished | C9; UJ-13 |
| JR-10 | The owner could acknowledge remotely while the kitchen was offline, stopping the customer warning | Medium | A prominent warning, and an explicit confirmation that the kitchen has received the order, before an acknowledgement stops escalation. Viewing is not acknowledging | A2, C7, A1; UJ-10 |
| JR-11 | Proposals the journeys could not work without | Medium | Decided individually: owner escalation by text (C7); carrier forwarding and the telephone behaviour table (D2, D3); the payment case table and failed corrections (F5); the private tracking link for every channel (E7); recovery of a checkout state (E3); identification on a later call (B7, D4); the allergy resolution action (B7); Helcim unavailability and go-live (F3, F12); unresolved items, the acceptance limit and oversized carts (C10, C3, E9); administration and exceptions (A6, J8, X1) | As listed |
| JR-12 | "Flagged for staff to call" had no stated place | Low | Shown on the relevant order. A safety or financial obligation is never cleared silently when an order closes | C9; UJ-08 |
| JR-13 | Takeover needed a second device that onboarding did not provide | Low | An optional authorized backup device at onboarding. The owner designates the primary device | A2; UJ-01, UJ-10 |
| JR-14 | Offboarding steps were incomplete | Low | A checklist covering orders, callbacks, refunds, financial exceptions, data export, forwarding, devices and payment-provider access | A5; UJ-23 |
| JR-15 | Two diagrams disagreed with the text | Low | Both corrected | UJ-07, UJ-08 |
| JR-16 | Part of a prepaid order cannot be fulfilled | Low | Two documented options, with the customer's agreement and no silent substitution or price change | B5; UJ-13 |
| JR-17 | A customer arrives after "Not collected" | Low | Mark Not collected at the close of service. A late arrival is served at the restaurant's discretion, without reopening the cancellation | C11; UJ-13 |
| JR-18 | Stale notification, callback and consent wording | Low | Corrected | UJ-04, UJ-16 |
| JR-19 | "Call the restaurant" could lead back to the AI | Low | No circular route, and no promise that staff can be reached at once | C5; UJ-05, UJ-16 |
| JR-20 | Staff can refund a prepaid order by cancelling it for a restaurant reason | Low | Retained, with the consequence warning, confirmation, recorded reason, audit history and owner notification. No second approval system | C11; UJ-13 |

Two simplifications were also approved: unresolved callback requests appear in the daily needs-attention list (J4), and staff are taught to raise the preparation estimate before using a routine pause, without ever being discouraged from pausing for a real problem (A1).

### Proposals left open

The owner asked that behaviour beyond the approvals in JR-11 be identified and not approved silently. These remain proposed, and each is assigned to a future phase in the requirements' decision table. None is on a money path. The B7 items are safety-related.

- D2: the answering mode and the channel state as two separate settings.
- D3: a test transfer at onboarding; Staff-first without a staff number meaning callbacks only.
- D4: order status given in the Information only state.
- B7, safety-related: the whole order being the affected order; attributes and notes not being guarantees. The owner has since decided that an ambiguous allergy-related request is routed to human review before acceptance.
- C5: which number a customer is given in each answering mode.
- C8: the contents of the consent record; the candidate conditions for reusing a consent.
- E7: the period after which the link stops showing details; the warning on the page; no change or cancellation on the page.
- E9: a separate web channel mode; the page shown when the channel is Disabled.
- The remaining items in the "Decision status" table of the requirements.

### Dependencies that remain open

Nothing below was verified by this review.

- **Provider, Phase 1E:** the messaging provider, including verbal consent, whether opt-out state can be read (JR-08 depends on it), a sender for each restaurant, registration and cost.
- **Provider, technical design:** the Helcim items in F15 and UJ-07, including the invoice-number matching workflow; carrier forwarding; transfer and voicemail detection.
- **Hardware:** whether the order screen device can alert when asleep, locked or muted.
- **Legal, before the pilot:** the consent wording; the FCC revocation rule and proposal; California requirements; no-show policies; allergy handling, including after collection; the items under Launch preconditions.
- **Scope, Phase 1F:** whether pilots offer online-payment-only before telephone payment links exist; telephone order status; the verification code on unpaid web orders; AI-first answering; the minimum tax capabilities; the delivery sequence.

### Closure

A final targeted check confirmed: all 23 journeys are present; all 20 findings have a disposition; order and payment lifecycles remain independent; no unresolved payment permits a retry; an existing-order safety report has an alert and an explicit resolution; a remote acknowledgement cannot conceal an unseen order; emergency closure and reopening are consistent; notifications and consent are consistent; no confirmed MVP capability was removed; and every requirement cited in the journeys exists. No material blocker to Phase 1E was found. Phase 1D was closed on 2026-12-19 under the owner's authorization.

## Phase 1F final review

- Date: 2026-12-20
- Reviewers: Claude Code, with the `requirements-analyst` subagent
- Scope: `docs/product/mvp-scope-and-delivery-plan.md`, checked against the requirements, the journeys and the commercial model. It covered release boundaries, dependencies, feasibility, estimates, exit criteria and readiness for technical architecture. It was not a review of the functional requirements.
- Verdict: ready after targeted corrections. No Critical findings. Three High, eight Medium and two Low.
- The two reviewers agreed on the verdict. PF-02 was rated Medium by the subagent and raised to High, because it concerns payment safety.

The owner decided every finding on 2026-12-20. "Plan" sections are in the scope and delivery plan. Other section numbers are requirements.

### Phase 1F review status

| # | Finding | Severity | Resolution | Where now |
|---|---|---|---|---|
| PF-01 | The legal gate before the first real order was narrower than the approved launch preconditions, and cash-discount review was assigned to online payment | High | One table assigns each launch precondition to the first real pilot order or to payment activation, with the responsible party and the evidence. The consent approach is reviewed before the production text registration is submitted. The legal cost stays provisional, with no clearance assumed and no expenditure authorized | Plan I7, I2, I4; Launch preconditions |
| PF-02 | A payment could count as accounted for through "an open exception with a named owner" | High | Broader payment rollout needs 14 consecutive clean reconciliation days, at least 30 real online payments, zero unresolved financial exceptions and the required scenarios tested. An assigned owner does not make an exception acceptable. An unresolved discrepancy restarts the clean period once resolved. Documented settlement timing differences are permitted and followed through. Rare failures are shown by controlled testing | Plan I5 |
| PF-03 | Inputs that shape the design were scheduled after the design | High | Provisional design is approved. For each material dependency the plan records the assumption, the verification, the fallback and the point by which it must be resolved. No provider abstraction framework or speculative infrastructure. Only public documentation research is authorized | Plan J2 |
| PF-04 | The remaining B7 safety proposals were due before technical design and still open | Medium | Approved: the whole affected order is held; attributes and notes are never guarantees; safety notes are prominent; ambiguous requests go to human review; no automatic acceptance or payment for an unresolved concern; explicit staff resolution before preparation or handover | B7 |
| PF-05 | M3 completion required a pilot restaurant to accept a standard price, which the founding offer rules out for a year | Medium | Removed from product completion. Willingness to pay the standard price is a separate commercial measure. The founding pricing is unchanged | Plan I6 |
| PF-06 | The expansion rules were incomplete, and four months to five restaurants was assumed | Medium | The 30-clean-day observation applies once, at the first restaurant. The volume minimums stay. Preparation for later restaurants may overlap when authorized. Each restaurant passes its own readiness checks. The period restarts only when a required safeguard fails to operate as intended. A low-volume exception needs the owner's approval with evidence, and none bypasses a safety, security, privacy or payment failure. Four months is a planning assumption | Plan I3, G4 |
| PF-07 | "Minutes match the provider's records within 2%" could not work, because one provider rounds each call up | Medium | Connected durations are compared in actual seconds, with documented exclusions. Provider-billed minutes and rounding are reconciled separately. Notices, monthly rounding, the limit and the fallback are tested with simulated usage and no customer charge | Plan I2 |
| PF-08 | The estimates omitted selling, administration, incidents and pilot corrections, and gave months to one decimal | Medium | Revised for all four availabilities, in whole months, with the deductions and formulas shown. Selling is a one-time cost for each restaurant. About one month is allowed for the payment observation | Plan G4, G5 |
| PF-09 | Texts could not be tested as scheduled, and step 0 disagreed with the lead times | Medium | No separate LogicShades registration is bought. Early development uses simulated messaging. Real end-to-end testing through an approved registered configuration is required before the first real order. Step 0, step 7 and the lead times are aligned, with the legal review ahead of registration. Eight weeks for choosing the restaurant stays as a cautious allowance, with its basis written down | Plan H2, J2 |
| PF-10 | The M1 acceptance set was too thin for the voice decision, and M1 carried items its criteria did not test | Medium | M1 is focused on a complete web order, a complete telephone order and their shared behaviour. Configuration screens, rush controls and correction screens move to M2. At least 10 web scenarios and at least 10 comparable telephone scenarios for each voice candidate, with the coverage the owner listed | Plan C2, E, I1 |
| PF-11 | Pilot selection ignored Helcim readiness | Medium | A first restaurant that needs no category schedules and is compatible with Helcim is preferred. The aim is one of the first five able to use Helcim. It does not block an otherwise eligible pay-at-pickup restaurant | Plan J3 |
| PF-12 | Smaller inconsistencies | Low | The matrix has 43 rows and cites C3, C4, E5, F7, F13, I8 and X1. Optional customer activity metrics are deferred beyond M3. Essential pilot reporting is defined. Cost and margin stay in a spreadsheet. Escalation is aligned with the build order. Outage detection is an alert being sent. Step 12 is developer testing only, and the payment sequence is: safeguards, full refunds and reconciliation before the first real prepaid order, then partial refunds, all within M3 | Plan D, E, H, I, J1; I8, J7 |
| PF-13 | The cash needed before the first revenue was not stated | Low | Estimated for each availability scenario, with unknown costs listed separately. It includes the first restaurant's registration and prepaid campaign costs, which are counted once with the pilot economics | Plan G6 |

### Documentation read for this review

- **Helcim developer testing:** a test account is requested by email with an existing merchant ID. Test cards are published, and a decline is simulated with a card security code of 200 or higher. Whether refunds, batch settlement and notifications work in a test account is not stated.
- **Telnyx test messaging:** mock brands and campaigns exist for testing the registration workflow. They carry no registration or monthly fees, and cannot send outbound messages or have numbers assigned. An earlier note here said none was found; the owner supplied the support article, and it was verified on 2026-12-20. A test-mode number also exists, which sends only to the account's own verified number with templated text, and cannot be attached to a registered campaign.

### Dependencies that remain open

Nothing below was verified by this review.

- **Designed provisionally in Phase 2:** the voice provider, carrier forwarding, the telephone fallback, messaging isolation, consent support and device alerting.
- **Before the first real order:** the launch preconditions assigned to it; an approved text registration and a real end-to-end text test; the carrier and fallback tests; the device test.
- **Before payment activation:** the Helcim questions; a developer test account; the restaurant's merchant approval; the launch preconditions assigned to it.
- **Customer validation:** deferred with Phase 1B, and gathered in the pilot.
- **The owner's inputs:** weekly availability, income target and runway.

### Closure

A final targeted check confirmed: all 13 findings have a recorded resolution; the three milestones are unchanged; every required payment safeguard precedes the first real prepaid order, with partial refunds inside M3; allergy safety is fully decided; the expansion rules are complete; each external dependency has an assumption, a verification, a fallback and a resolution point; the commercial assumptions agree with the commercial model; the calendar and cash figures recompute; every requirement cited exists; and no confirmed MVP capability was removed. No material product blocker remains.

Phase 1F was closed on 2026-12-20 under the owner's authorization. Phase 1 product planning is complete, with Phase 1B customer validation explicitly deferred.
