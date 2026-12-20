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
- 1E (commercial model and provider evaluation): not started. It needs the owner's authorization.
- 1F has not been authorized.

## Completed work

- Phase 0: `AGENTS.md`, `CLAUDE.md`, `README.md`, two read-only subagents and five skills, validated.
- Phase 1A: confirmed objectives, market entry, positioning, POS strategy, payment policy and the MVP direction, in `docs/product/vision-and-objectives.md`.
- Phase 1C: functional requirements for Groups A to J, the channel state and eligibility rule, cross-cutting requirements and a Phase 1C summary, in `docs/product/capabilities-and-requirements.md`.
- Phase 1D: 23 user journeys in `docs/product/user-journeys-and-workflows.md`, with the decisions and corrections they led to applied to the requirements.
- Six review rounds, 84 findings in all, with their resolutions, in `reviews/2026-12-19-requirements-groups-a-b-c.md`. The last is the Phase 1D consolidated review, JR-01 to JR-20.

## Incomplete work

- Phase 1 work through Phase 1C is committed locally (fourth commit, `a857d41`). Nothing is pushed, and there is no remote.
- All Phase 1D work is uncommitted: `docs/product/user-journeys-and-workflows.md` (new), and changes to `docs/product/capabilities-and-requirements.md`, `reviews/2026-12-19-requirements-groups-a-b-c.md`, `README.md` and this file. The owner has said not to stage, commit or push.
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
- Allergy safety: a mandatory allergy question at web and QR checkout; an explicit allergy question before the final confirmation of every telephone food order; free-text special instructions on the web require human review before acceptance or payment; an unresolved allergy warning reuses the existing escalation timings.

## Proposed decisions (not yet approved)

- The rest of the technology direction in `AGENTS.md`, including Serde, is a baseline for architecture evaluation, not a set of accepted decisions.
- Native AI provider SDKs are a preference where appropriate, not a requirement.
- Product proposals: listed by section under "Decision status" in `docs/product/capabilities-and-requirements.md`, with the main ones under "Remaining product decisions" in its Phase 1C summary. They are to be confirmed individually, as each Phase 1D journey reaches them.

## Outstanding questions

No owner decision is open. What remains is verification and later-phase work. It is listed in full in the Phase 1D section of the review file, in the journey document's "Remaining dependencies", and in C8, D10 and F15 of the requirements. In outline:

- Phase 1E: the messaging provider, including whether verbal consent is accepted, whether opt-out state can be read, a sender for each restaurant, registration lead time and cost; the support commitment; pricing; Helcim partner terms. No provider is selected.
- Phase 1F: the minimum tax capabilities; the delivery sequence; AI-first answering; kitchen ticket printing; telephone order status; whether pilots offer online-payment-only; the verification code on unpaid web orders.
- Technical design: the Helcim items, including the invoice-number matching workflow and the 24 or 48 hour batch closure; carrier forwarding; transfer and voicemail detection; whether the order screen device can alert when asleep or muted; abuse prevention; nonfunctional targets.
- Legal, before the pilot: the text consent wording and evidence; the FCC revocation rule in force since 2026-11-25 and the open proposal, read only in summary; California requirements, not read; no-show policies; allergy and food safety responsibilities, including reports after collection; every item under Launch preconditions.
- Proposals still open: listed in the "Decision status" table of the requirements, each with the phase by which it should be decided. The B7 and E4 items are safety-related. An ambiguous allergy-related request is already decided: it goes to human review before acceptance.
- Business planning inputs, which are not technical blockers: the owner's weekly hours, runway, income target, owners known, their POS systems, languages and design partners.
- Whether and when a remote will be used.

## Blockers

None.

## Next authorized activity

None. Phase 1D is closed. Do not begin Phase 1E until the owner authorizes it. Do not start technical architecture or Phase 2. Do not contact external parties, including providers. Do not resume restaurant research. Do not stage, commit or push without owner authorization.

## References

- `AGENTS.md` — shared engineering rules and workflow.
- `CLAUDE.md` — Claude-specific instructions.
- `README.md` — navigation, skills and subagents.
- `docs/product/vision-and-objectives.md` — confirmed objectives, strategy and MVP direction, competitor and payment facts, open inputs.
- `docs/product/customer-problems-and-value.md` — segments, problem hypotheses, interview strategy and questionnaires (research deferred).
- `docs/product/target-restaurants.md` — unverified restaurant leads by city (research paused).
- `docs/product/capabilities-and-requirements.md` — the MVP direction, functional requirements for Groups A to J, and the Phase 1C summary.
- `docs/product/user-journeys-and-workflows.md` — the 23 Phase 1D journeys, the decisions made, the gaps found, and the remaining dependencies and risks.
- `reviews/2026-12-19-requirements-groups-a-b-c.md` — all six review rounds, including the Phase 1D journey review, and their resolution status.
