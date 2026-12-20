# Handoff

Last updated: 2026-12-19

## Current phase

Phase 1 — Product Discovery and Business Requirements, authorized by the owner on 2026-12-19. Phase 0 is complete and was accepted by the owner on 2026-12-18.

On 2026-12-19 the owner changed direction: application design, functional requirements and technical documentation come first, and customer research runs later alongside product development.

- 1A (vision and objectives): closed by the owner on 2026-12-19.
- 1B (customers and problems): paused by the owner on 2026-12-19. Customer interviews, market validation and willingness-to-pay research are deferred. They do not block requirements, architecture or technical design. Nothing in 1B is validated.
- 1C (product capabilities and functional requirements): closed on 2026-12-19 under the owner's authorization, after a final consolidated requirements review and its targeted corrections. All ten capability groups, A to J, are written.
- 1D (user journeys and business workflows): authorized by the owner on 2026-12-19. No journey document exists yet.
- 1E and 1F have not been authorized.

## Completed work

- Phase 0: `AGENTS.md`, `CLAUDE.md`, `README.md`, two read-only subagents and five skills, validated.
- Phase 1A: confirmed objectives, market entry, positioning, POS strategy, payment policy and the MVP direction, in `docs/product/vision-and-objectives.md`.
- Phase 1C: functional requirements for Groups A to J, the channel state and eligibility rule, cross-cutting requirements and a Phase 1C summary, in `docs/product/capabilities-and-requirements.md`.
- Five requirements review rounds, 64 findings in all, with their resolutions, in `reviews/2026-12-19-requirements-groups-a-b-c.md`.

## Incomplete work

- Phase 1 work through Phase 1C is committed locally, as authorized by the owner on 2026-12-19. Phase 1D work is not to be committed without a new authorization. Nothing is pushed, and there is no remote.
- `docs/product/target-restaurants.md` is deliberately not committed. It holds addresses and telephone numbers of restaurants that have not been contacted, and the owner has not yet said whether a lead list belongs in the repository.
- Target restaurant research stopped part-way; what was found is in `docs/product/target-restaurants.md`. No research agents are to be started until the owner resumes research.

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
- Allergy safety: a mandatory allergy question at web and QR checkout; an explicit allergy question before the final confirmation of every telephone food order; free-text special instructions on the web require human review before acceptance or payment; an unresolved allergy warning reuses the existing escalation timings.

## Proposed decisions (not yet approved)

- The rest of the technology direction in `AGENTS.md`, including Serde, is a baseline for architecture evaluation, not a set of accepted decisions.
- Native AI provider SDKs are a preference where appropriate, not a requirement.
- Product proposals: listed by section under "Decision status" in `docs/product/capabilities-and-requirements.md`, with the main ones under "Remaining product decisions" in its Phase 1C summary. They are to be confirmed individually, as each Phase 1D journey reaches them.

## Outstanding questions

The Phase 1C summary in `docs/product/capabilities-and-requirements.md` lists open items by the phase that needs them. In outline:

- Before Phase 1F: the minimum tax capabilities, the delivery sequence, and the effort evaluations including AI-first answering and kitchen ticket printing.
- Before technical design: the Helcim, telephone, messaging and order screen hardware questions; abuse prevention; nonfunctional targets.
- Before a specific capability: tips, same-day partial refunds, verification code cost, the CANCEL keyword, and Square custom payment methods.
- Before a pilot or launch: every legal and compliance verification item, carrier registration, each restaurant's Helcim approval and POS contract, onboarding verification, retention periods and support hours.
- Business planning inputs, which are not technical blockers: the owner's weekly hours, runway, income target, owners known, their POS systems, languages and design partners. See "Open inputs" in `docs/product/vision-and-objectives.md`.
- Whether and when a remote will be used.

## Blockers

None.

## Next authorized activity

Phase 1D, user journeys and business workflows, as authorized by the owner on 2026-12-19: a lean journeys document under `docs/product/`, starting with a workflow inventory and three core journeys, then stopping for the owner's decisions. Do not begin Phase 1E. Do not start technical architecture or Phase 2. Do not commit Phase 1D work. Do not contact external parties, including providers. Do not resume restaurant research or start research agents. Do not stage, commit or push without owner authorization.

## References

- `AGENTS.md` — shared engineering rules and workflow.
- `CLAUDE.md` — Claude-specific instructions.
- `README.md` — navigation, skills and subagents.
- `docs/product/vision-and-objectives.md` — confirmed objectives, strategy and MVP direction, competitor and payment facts, open inputs.
- `docs/product/customer-problems-and-value.md` — segments, problem hypotheses, interview strategy and questionnaires (research deferred).
- `docs/product/target-restaurants.md` — unverified restaurant leads by city (research paused).
- `docs/product/capabilities-and-requirements.md` — the MVP direction, functional requirements for Groups A to J, and the Phase 1C summary.
- `reviews/2026-12-19-requirements-groups-a-b-c.md` — all five requirements review rounds and their resolution status.
