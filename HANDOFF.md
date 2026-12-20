# Handoff

Last updated: 2026-12-19

## Current phase

Phase 1 — Product Discovery and Business Requirements, authorized by the owner on 2026-12-19. Phase 0 is complete and was accepted by the owner on 2026-12-18.

On 2026-12-19 the owner changed direction: application design, functional requirements and technical documentation come first, and customer research runs later alongside product development.

- 1A (vision and objectives): closed by the owner on 2026-12-19.
- 1B (customers and problems): paused by the owner on 2026-12-19. Customer interviews, market validation and willingness-to-pay research are deferred. They do not block requirements, architecture or technical design. Nothing in 1B is validated.
- 1C (product capabilities and functional requirements): closed on 2026-12-19 under the owner's authorization, after a final consolidated requirements review and its targeted corrections. All ten capability groups, A to J, are written.
- 1D (user journeys and business workflows): closed on 2026-12-19 under the owner's authorization, after a consolidated review and its targeted corrections.
  - `docs/product/user-journeys-and-workflows.md` holds all 23 journeys, UJ-01 to UJ-23.
  - The owner decided OD-1 to OD-16, proposals P-1 to P-10, and the 20 review findings JR-01 to JR-20. All are recorded in the requirements.
- 1E (commercial model, pricing and unit economics): closed on 2026-12-19 under the owner's authorization, after a focused final review.
  - `docs/product/commercial-model-and-unit-economics.md` holds Sections A to K, the owner's decisions E-1 to E-13, the pilot economics, the provider questions and the implications for Phase 1F.
  - Every price and the pilot offer are provisional commercial hypotheses for validation. No provider is selected, no price is published and no offer is binding.
- 1F (MVP scope, delivery sequence and development readiness): authorized by the owner on 2026-12-20. Not yet started at the time of the Phase 1E commit.

## Completed work

- Phase 0: `AGENTS.md`, `CLAUDE.md`, `README.md`, two read-only subagents and five skills, validated.
- Phase 1A: confirmed objectives, market entry, positioning, POS strategy, payment policy and the MVP direction, in `docs/product/vision-and-objectives.md`.
- Phase 1C: functional requirements for Groups A to J, the channel state and eligibility rule, cross-cutting requirements and a Phase 1C summary, in `docs/product/capabilities-and-requirements.md`.
- Phase 1D: 23 user journeys in `docs/product/user-journeys-and-workflows.md`, with the decisions and corrections they led to applied to the requirements.
- Phase 1E: the commercial model and unit economics in `docs/product/commercial-model-and-unit-economics.md`.
- Six review rounds, 84 findings in all, with their resolutions, in `reviews/2026-12-19-requirements-groups-a-b-c.md`. The last is the Phase 1D consolidated review, JR-01 to JR-20.

## Incomplete work

- Phase 1 work through Phase 1E is committed locally. The Phase 1E commit is "docs: complete Phase 1E commercial model and unit economics".
- A remote named `origin` exists, pointing at a GitHub repository, and `main` tracks `origin/main`. The owner set it up and pushed the Phase 1C commit; Claude Code did not. The owner has said to keep later commits local for now. Do not push, modify the remote, create another repository or change branch tracking.
- Phase 1F work is not to be committed without a new authorization.
- `docs/product/target-restaurants.md` is kept outside Git by the owner's decision. Its path is in the local `.git/info/exclude`. It is not to be committed, deleted or uploaded. Research stopped part-way, and no research agents are to be started until the owner resumes research.

## Confirmed decisions

Working rules:

- Roles: Claude Code owns architecture, technical design and reviews. Codex owns implementation and testing. The founder approves significant decisions. See `AGENTS.md`.
- Development workflow and task states as written in `AGENTS.md`.
- Git: one branch per implementation task, related minor documentation changes may be grouped, and no commit or push without owner authorization.
- Keep the two subagents and five skills. No additional agents, skills, hooks, configuration or governance documents.
- Phase 1 produces product documents under `docs/product/`, and review records under `reviews/` when the owner authorizes one. No application code, schemas, API specifications, technical architecture, infrastructure, implementation tasks or backlog.
- Customer research does not block design. Unvalidated assumptions are never recorded as confirmed facts.
- Proposals are never approved in bulk. A proposed requirement stays proposed until the owner confirms it, and untested thresholds stay provisional.
- Simplicity: the aim is a reliable, commercially useful product one founder can build and support. An edge case does not justify a new feature, workflow, timer or setting unless safety or reliability requires it. Reviews are not to become an expanding cycle.

Technology decisions:

- Dbmate is the database migration tool.
- Helcim is the initial payment processor. Stripe and in-person Helcim terminals are deferred.
- Orders and payments have independent lifecycles.

Product decisions. The authoritative text is in `docs/product/vision-and-objectives.md` and `docs/product/capabilities-and-requirements.md`, where every item is labelled Decided, Provisional, Proposed, Deferred or To verify. In outline:

- MVP direction: AI telephone answering and ordering; basic direct web and QR ordering; a shared standalone restaurant order screen; pay at pickup; and online card payment through Helcim as a single purchase, optional for each restaurant. Basic web ordering is not removed from the MVP without the owner's explicit approval, and Phase 1F preserves the confirmed core unless the owner approves a change.
- Supporting MVP capabilities: assisted onboarding, a basic owner menu editor, order management with automatic acceptance, transactional SMS, callbacks, catering inquiry capture, the manual single-line POS payment workflow, four owner reports with a CSV export, and two administrator views.
- First expansion: missed-call SMS recovery with conversational SMS ordering; Square API integration, menu first; payment links for telephone orders; feedback and review requests.
- A delivery sequence is to be evaluated in Phase 1F: an initial pilot on pay at pickup, then Helcim payments. It removes nothing from the commercial MVP. The four-month target is a planning objective to be reassessed in Phase 1F, not a delivery date.
- Customer interviews are a commercial validation activity alongside development, not a precondition for Phase 1F.
- Phase 1D decisions, 2026-12-19: order-style alerts for callback requests carrying a potential food order, with no safety pause; one free-text field at web checkout; immediate return of a verified payment whose order cannot be accepted; payment status on the private page with the customer's text preference respected; direct collection from Acknowledged; the 2-minute safety pause kept and measured in the pilot; the payment form removed at ten minutes; Helcim batch state verified and never assumed.
- Further Phase 1D decisions, 2026-12-19: the owner can manage live orders from a mobile browser, and a second device can be made the primary alert device by hand; opening a callback request marks it seen; the disclosed no-show policy applies when staff confirm a prepaid order was not collected; the owner completes pending partial refunds; working assumptions for pilot support (Staff-first, next-business-day financial support, no continuous founder availability); a staff walkthrough at onboarding; single-line POS entry as the pilot default; callbacks preferred where no reliable transfer destination exists; cancellations irreversible with their financial consequences shown; suspension and offboarding documented.
- Text consent, decided 2026-12-19 (C8): ongoing consent for order texts, held separately for each restaurant, is the preferred direction, subject to provider and legal verification. Per-order consent is the pilot fallback. One mechanism, not two. Verification is never consent, caller ID is never proof, consent history is never disclosed to an unverified caller, opt-outs take effect immediately, and a twelve-month inactivity expiry is a provisional policy only. No customer wording is legally approved.
- Notifications, decided 2026-12-19 (C9): an acceptance text goes to consenting customers on every channel, with the order reference, total and pickup estimate. It replaces the dropped-call follow-up.
- Order screen, decided 2026-12-19: one audible readiness check in each service period; one primary alert device, which must pass the check when newly designated; the owner alerted once for each outage; corrections of accidental status changes; one final action for each order (Collected, Paid & Collected, Payment exception, Not collected); an emergency closure by the owner.
- Callbacks, decided 2026-12-19: the owner is alerted at two minutes only if nobody has opened the request; staff do not create orders in LogicShades; an online-payment-only policy is never bypassed silently.
- Decided 2026-12-19 (OD-14 to OD-16): no text merely because staff acknowledge, so a normal order sends an acceptance text and a Ready text, with cumulative delays of 10 minutes or more announced; caller ID never authorizes reuse of a text consent, the conditions for reuse come from provider and legal verification, per-order consent is the fallback, and ordering without optional texts is the last resort; an online-payment-only restaurant may give a standing authorization, off by default, for staff to take confirmed callback orders for payment at pickup.
- Decided 2026-12-19 after the Phase 1D review (JR-01 to JR-20): a request about an existing order, including an unverified safety report, gets the order-style alert, and an allergy warning needs one explicit staff resolution; a pause expires open web checkouts, and the owner ends an emergency closure explicitly; an expired checkout with an unknown payment has its own customer state and no retry; Payment exception leaves the order Collected for the owner to resolve; a no-show policy that owes a refund stays open until the refund is verified; a second unpaid web order gets neutral wording; an online-payment-only restaurant records two separate permissions; an opted-out caller is not asked and hears neutral wording; the owner must confirm the kitchen has an order before acknowledging it remotely; the private tracking link applies to every channel; and owner escalation is by text.
- Phase 1E, decided 2026-12-19, all provisional (E-1 to E-13):
  - Working assumptions: Telnyx for telephony and messaging; a managed voice approach, with Telnyx Voice AI Agents and OpenAI GPT-Live-1.1 over SIP as the two candidates to test; one dedicated LogicShades number for each pilot restaurant; planning rates of $0.08 an actual AI call minute, $0.01 a text segment, about $11 a month and $20 once for each restaurant.
  - Standard pricing hypotheses, for each location: web and QR $79 a month; AI telephone $199; combined $249; 500 AI minutes included in the telephone and combined plans; $0.20 for each additional minute; $249 setup.
  - Founding pilot: 90 days, combined, Staff-first, $149 a month with 250 AI minutes; $99 for the first three restaurants in exchange for feedback every two weeks; setup waived; no early termination fee; no permanent discounts.
  - Safeguards: owner alerts at 80% and 100% of included minutes; a default $50 additional spending limit that stops AI answering, raised only on the owner's explicit authorization; a tested fallback to restaurant-managed answering.
  - LogicShades reimburses actual unrecovered processing fees after a verified platform failure, by manual invoice credit.
  - AI-first is not offered at the Staff-first prices. It is a Phase 1F candidate.
  - The owner's income target, weekly availability and runway stay unconfirmed. The model uses labelled illustrations.
- Phase 1E housekeeping, decided 2026-12-20: the $149 founding rate continues for twelve months after the pilot for the first five restaurants only, subject to pilot validation before any contractual commitment; a customer-billable AI minute is actual AI-connected seconds, aggregated monthly and rounded up once; notifications at 80% and 100% of included minutes and of the spending limit; a verified telephone fallback is a pilot readiness requirement, and a spending limit interrupts AI answering only where one exists; ordinary transactional texts are included during the pilot, with no overage billing.
- Allergy safety: a mandatory allergy question at web and QR checkout; an explicit allergy question before the final confirmation of every telephone food order; free-text special instructions on the web require human review before acceptance or payment; an unresolved allergy warning reuses the existing escalation timings.

## Proposed decisions (not yet approved)

- The rest of the technology direction in `AGENTS.md`, including Serde, is a baseline for architecture evaluation, not a set of accepted decisions.
- Native AI provider SDKs are a preference where appropriate, not a requirement.
- Product proposals: listed by section under "Decision status" in `docs/product/capabilities-and-requirements.md`, with the main ones under "Remaining product decisions" in its Phase 1C summary. They are to be confirmed individually, as each Phase 1D journey reaches them.

## Outstanding questions

No owner decision blocks Phase 1F. What remains is listed in full in `docs/product/commercial-model-and-unit-economics.md` and in the earlier documents. In outline:

- Proposals still open: the 5-second threshold for an unbilled, immediately disconnected call, before the first pilot agreement; and, for Phase 1F, an AI-first price hypothesis of $399 with 1,250 minutes.
- Provider questions for Telnyx, Twilio, Helcim and OpenAI are written and not asked. Contacting a provider needs the owner's separate approval.
- Phase 1F: the three questions the commercial model raises (the delivery sequence, usage tracking with a spending limit in the first release, and which support-reducing capabilities are needed); the minimum tax capabilities; AI-first answering; kitchen ticket printing; telephone order status; whether pilots offer online-payment-only; the verification code on unpaid web orders.
- Provisional product objectives for Phase 1F: onboarding toward 2 to 4 hours; support toward 30 minutes for each restaurant a month; owners doing routine tasks independently; no dependence on the founder during service hours.
- Technical evaluation: practical testing of the two voice candidates for latency, accuracy, interruptions, tool execution and dish-name recognition; the Helcim items; carrier forwarding and what a declined caller hears; the order screen device.
- Legal, before the pilot: the text consent wording and evidence; the FCC revocation rule and open proposal, read only in summary; California requirements, not read; no-show policies; allergy and food safety responsibilities; every item under Launch preconditions.
- Customer validation, in the pilot: support and onboarding hours; willingness to pay; missed-call volume; conversion; the real cost of an AI minute.
- The owner's personal inputs: income target, weekly availability and runway.
- Requirement proposals still open: the "Decision status" table of the requirements, each with its phase.
- When the local commits are pushed to the owner's remote. The owner has said to keep them local for now.

## Blockers

None.

## Next authorized activity

Phase 1F, MVP scope, delivery sequence and development readiness, as authorized by the owner on 2026-12-20: one concise scope and delivery planning document under `docs/product/`, starting with Sections A to E, then stopping for the owner's decisions. Do not begin Phase 2 or technical architecture. Do not create implementation tasks. Do not contact external parties. Do not commit Phase 1F work or push anything.

## References

- `AGENTS.md` — shared engineering rules and workflow.
- `CLAUDE.md` — Claude-specific instructions.
- `README.md` — navigation, skills and subagents.
- `docs/product/vision-and-objectives.md` — confirmed objectives, strategy and MVP direction, competitor and payment facts, open inputs.
- `docs/product/customer-problems-and-value.md` — segments, problem hypotheses, interview strategy and questionnaires (research deferred).
- `docs/product/target-restaurants.md` — unverified restaurant leads by city (research paused).
- `docs/product/capabilities-and-requirements.md` — the MVP direction, functional requirements for Groups A to J, and the Phase 1C summary.
- `docs/product/user-journeys-and-workflows.md` — the 23 Phase 1D journeys, the decisions made, the gaps found, and the remaining dependencies and risks.
- `docs/product/commercial-model-and-unit-economics.md` — the Phase 1E commercial model: verified provider prices, assumptions, formulas, calculated costs, the provisional prices and pilot offer, provider questions and implications for Phase 1F.
- `reviews/2026-12-19-requirements-groups-a-b-c.md` — all six review rounds, including the Phase 1D journey review, and their resolution status.
