# Handoff

Last updated: 2026-12-21

## Current phase

**M1 implementation has started, under the Phase 2E plan.** The first task, **M1-01, backend foundation and local development, is Completed.** The owner did checkpoint A and accepted it on 2026-12-21. The next task, M1-02 (restaurant isolation), is Draft and awaits the owner's review and approval. No other task is authorized.

- **What exists.** One Rust package in `backend/`, with a thin binary and the modules `config`, `db` and `http`. It starts only in the `local` environment, listens on the loopback address, and answers `GET /health`: 200 with `{"status":"ok"}`, or 503 when the database cannot be reached or a migration the build knows is missing. Every other path or method is a 404 in the one error shape, and every response carries a request identifier. There is no business route, no migration, no product table and no frontend.
- **Local development works.** `make db-up` starts PostgreSQL 18 in Docker and creates the three roles and the working database, with generated passwords in an untracked `.env`. `make migrate`, `make check`, `make run` and `make db-down` do the rest. `dev/` holds the container, the roles and the script behind those commands. The commands are in `README.md`.
- **Verified on 2026-12-21.** `make check` passed in the working tree and in a clean clone of the commit: formatting, Clippy with warnings as errors, the query check, 3 unit tests and 11 integration tests, none failed or ignored. With PostgreSQL stopped, `make check` fails with its message. The application's role cannot create a database, role, schema, table or temporary table, each refused with PostgreSQL's code `42501`.
- **Checkpoint A, done by the owner on 2026-12-21.** The application starts; `/health` answers 200, then 503 with PostgreSQL stopped, then 200 again once it is restarted, without restarting the application.
- **Reviewed.** Claude Code's static review and a focused recheck, made before the commit, found no required finding. The report is not kept in the repository.
- **Commit and publication.** The implementation is commit `4f115c3daf3e0cb1ab88b00d83c7aa136b1c1769` on the branch `task/M1-01-backend-foundation`, pushed to `origin` on 2026-12-21 with the Phase 2A to 2E commits beneath it. The owner also authorized, on 2026-12-21, merging that branch into `main` and pushing `main`. This file was written before that step: `git log origin/main` shows whether it has been done.
- **The record** of the acceptance, the verification and the observations carried forward is under "Completion" in `tasks/M1-01-backend-foundation.md`.

Phase 2 — Technical Architecture, authorized by the owner on 2026-12-20, beginning with Phase 2A only. **Phase 2A is closed**, on 2026-12-20, under the owner's authorization. The owner approved its architecture decisions, except sign-in for owners and administrators (A-9), which Phase 2D then decided provisionally. **Phase 2B, domain and data design, is closed**, on 2026-12-20, under the owner's authorization. All 28 of its decisions are approved, some conditionally or provisionally. **Phase 2C, interfaces and API design, is closed**, on 2026-12-20, under the owner's authorization. **Phase 2D, security and operations, is closed**, on 2026-12-21, under the owner's authorization. All 23 of its decisions are decided, several provisionally or with conditions. **Phase 2E, the M1 implementation plan, is final.** The owner approved the plan on 2026-12-21 and approved the first task, M1-01, which is now Completed. M1-02 to M1-17 are Draft.

Phase 1 — Product Discovery and Business Requirements, authorized by the owner on 2026-12-19, is complete. Phase 0 is complete and was accepted by the owner on 2026-12-18.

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
- 1F (MVP scope, delivery sequence and development readiness): closed on 2026-12-20 under the owner's authorization, after a final focused review and its targeted corrections, PF-01 to PF-13.
  - `docs/product/mvp-scope-and-delivery-plan.md` holds the release boundaries, the scope decisions S-1 to S-23, the release matrix, estimates, the order of development, the exit criteria, the launch preconditions by milestone, and the external dependencies.

**Phase 1 product planning is complete.** Phase 1B customer validation is explicitly deferred, and runs alongside development.

- 2A (system architecture): closed on 2026-12-20.
  - `docs/architecture/system-architecture.md` holds the architecture: one Rust backend, one PostgreSQL database and one frontend codebase; ordering correctness; the order screen; background work; restaurant isolation; voice AI and privacy; payments in M3; failure and recovery; logs and sensitive data; the sign-in comparison; deployment and cost; and the open verification items, each assigned to a phase.
  - `docs/adr/` holds five accepted ADRs, 0001 to 0005.
  - The owner approved the five-part structure of Phase 2: 2A system architecture, 2B domain and data design, 2C interfaces, 2D security and operations, 2E the M1 implementation plan.
  - Reviews before closure: the `architecture-reviewer` on the first proposal, ten findings, all corrected; the owner's ten corrections, all applied; a focused consistency review by the `architecture-reviewer`, no material blocker and nine smaller findings, all corrected; and an independent review by Codex, supplied by the owner, whose seven findings were each compared with the documents and whose remaining corrections were applied. That review is not stored in the repository, by the owner's instruction.
  - Of this architecture, only the M1-01 foundation has been built. Nothing is provisioned. Every provider and device check is pending.
- 2B (domain and data design): closed on 2026-12-20.
  - `docs/database/domain-and-data-design.md` holds all thirteen sections: the domain model and ownership; conventions; multi-tenant isolation; menu, pricing and availability; quotes, checkout and acceptance; background jobs and reliability; consent and messaging; callbacks and catering; calls; payments and returns; usage; reporting; and administration and audit. It lists 40 tables, approved by the owner with their milestones: 23 first needed in M1, 12 in M2 and 5 in M3. The fortieth, `console_session`, was added in Phase 2D (decision S-22).
  - **All 28 decisions are approved.** The register under "Decisions" in the document is the authority.
    - As proposed: D-1 to D-6, D-9, D-10, D-13, D-15 to D-19, D-21, D-22, D-24, D-26 and D-27.
    - With conditions or clarifications: D-7 (subject to the runtime tests and permission checks, all pending implementation); D-8 (a second location cannot be activated until database-level location isolation and its tests exist); D-11 (photographs and the cover image stay in the commercial MVP, deferred to M3, with no object storage in M1 or M2); D-12 (no generic cart expiry, subject to the quote-validity rules); D-20 (message bodies not stored; immutable template versions, scoped consent evidence, provider identifiers and delivery outcomes preserved); D-23 (payments and returns, subject to the final consistency checks, which are applied); D-25 (calendar-month billing in the location's time zone, subject to the billing rules).
    - Provisionally: D-14 (a two-minute maximum telephone grace period); D-18 (device contact written at most every ten seconds); D-28 (a confirmation of an order that needs no online payment first lasts at most 120 seconds, recorded as a clarification of the dropped-call rule in C1).
  - The `architecture-reviewer` reviewed the design four times on 2026-12-20. Every verdict: not overengineered. The last, a focused consistency check, found no Critical or High finding and no unresolved material blocker. Every finding of all four reviews is applied.
  - **None of the tables or isolation rules has been built or run.** M1-01 created the three database roles and tested that the application's role cannot create objects. "Outstanding verification" in the document lists every proposed test and open provider question with the milestone that settles it. The isolation design rests on PostgreSQL behaviour that its maintainers do not document, so its tests run on every change and every PostgreSQL upgrade.
  - It contains no SQL, migrations or code.
- 2C (interfaces and API design): closed on 2026-12-20.
  - `docs/api/interface-design.md` holds the design: the conventions and trust boundaries; the customer ordering, order screen, owner and administrator interfaces; seven voice AI operations; provider notifications; the Helcim payment association, recovery and capacity; cross-channel consistency; failure and recovery scenarios; the endpoint inventory by milestone; and the outstanding assumptions.
  - **Decided by the owner on 2026-12-20.** The register under "Decisions" in the document is the authority.
    - Approved as proposed: I-1, I-2, I-6, I-9, I-11, and I-12 (subject to separate authorization on the server and auditing).
    - Approved with clarifications: I-3; I-4 (a stale request changes nothing, and an identical repeat issues no new revision while the current one is usable); I-5 (ordered poll answers and a version on every order); I-8 (on the dedicated terminal every transaction that cannot be attached by reference is surfaced for review, as is one with our reference on an unexpected terminal or with a terminal that cannot be established, amending requirement F5 and data design D-23); I-10.
    - Approved provisionally: I-7 (our payment reference as Helcim's invoice number, until `invoiceRequest` is verified in M3); I-14 (a Helcim processing account dedicated to LogicShades online orders, for online payment only).
    - Approved as modified: I-15 (a stable callback submission identifier tied to the session or call; a content fingerprint only compares and flags).
    - Rejected and replaced: I-13. Requirement B7 is kept. A telephone order may carry one short, customer-confirmed kitchen note for the order, naming the dish where a preference applies to one. No note is stored for each item in M1 to M3.
  - Changes made to approved documents, as the decisions require: requirement F5, B7 and F12; and field-level additions to the data design (a kitchen note and the confirmed details version on the quote, a details version on the session, a version on the order, the action and resulting version on the order event, a submission identifier and fingerprint on the callback request, and the Helcim terminal identifier). **No table was added. The count stays at 39.**
  - Also approved by the owner on 2026-12-20: a provisional service-level maximum of two Cloud Run instances for the first M3 online payment rollout, as an operational setting to be revisited, with the application required to handle provider throttling safely even when Cloud Run briefly exceeds it; and temporary suppression of texts to a number across its orders at a restaurant after an ambiguous Telnyx error, kept distinct from a confirmed opt-out, with a visible exception, a recorded reason and release only by the administrator.
  - The `architecture-reviewer` reviewed it three times on 2026-12-20. Every verdict: not overengineered. The last found one High defect, a sentence that would have let a timed-out refund be retried, and smaller ones. All findings of all three reviews are applied. The corrections made after the last review have not themselves been reviewed.
  - It contains no code. **Of its interfaces, only the health path and the error shape have been built,** in M1-01. Every provider, device and runtime check is listed under "Outstanding assumptions" in the document, with its milestone.
- 2D (security and operations): **closed** on 2026-12-21.
  - `docs/security/security-and-operations.md` holds the design: the sign-in comparison and decision; sessions, credentials and how a session is ended; the permission matrix; recovery through the administrator and the 24-hour restriction; the founder's own access; device security; abuse limits; secrets, logs and retention; backups, the recovery hold and the restore runbook; monitoring; hosting, the release process and infrastructure state; cost; the decision register; and outstanding verification.
  - All 23 decisions are decided. Approved: S-2, S-4, S-6, S-7, S-8, S-11, S-12, S-13, S-15, S-17, S-19, S-21, S-22 and S-23. Approved provisionally, each subject to a named check: S-1, S-3, S-9, S-10, S-14, S-16, S-18 and S-20. Approved with conditions: S-5.
  - Sign-in (A-9, S-1): Google Identity Platform, sessions issued and ended by LogicShades, an authenticator app as the only second factor. Provisional until the sign-in checks have been run in M2, including an independent test that the token shows a second factor was used.
  - Changes made to approved documents, as the decisions require: the table `console_session` and the sign-in fields in the data design, which now lists 40 tables; the sign-in and account-security requests in the interface design; the sign-in status and four dated notes in the architecture; a dated note in ADR-0004; and two sentences in `AGENTS.md`, each explicitly authorized by the owner (Terraform state, S-11, and sign-in, S-23).
  - Deployment (S-12, approved 2026-12-21): an isolated, founder-controlled release. GitHub Actions checks and builds with no production credential. The founder selects the reviewed main-branch commit and its image digest, and runs migrations and deployment in Google Cloud under the founder's own identity. GitHub and coding agents have no route to production. The setup tests are still owed. A job runner works only while it holds a recent call from the scheduler, so a version deployed without traffic runs no jobs.
  - The `architecture-reviewer` reviewed the design three times. The third review, on 2026-12-21, found no Critical or High defect, no material blocker and nothing overengineered, and eight Medium defects in wording and runbook steps. All are applied. The corrections after the third review have not themselves been reviewed.
  - The approved budget stays at about $196 a month. The revised operating estimate is about $197, the difference being an unverified estimate for quarterly restore drills. With a private repository, workflow usage beyond the included $12 a month is charged by the minute, with no fixed ceiling.
  - It contains no code and no infrastructure configuration. Nothing in it has been provisioned or run in a cloud environment. Every provider, legal and runtime check is carried forward under "Outstanding verification" in that document.
- 2E (M1 implementation plan): approved by the owner and final, on 2026-12-21. Phase 2D was committed locally on 2026-12-21 as `caebcbd`.
  - `docs/planning/m1-implementation-plan.md` holds the plan: what M1 is in this plan; rulings, interface details, default values and provisional wording for M1; the repository layout; one Cargo package with a library and a thin binary; tools and commands; proposed dependencies; the build sequence and checkpoints A to F; coverage of the 23 tables, the 21 requests, the security controls, the requirements and the deferred checks; the testing strategy; estimates; how a task moves; and the decisions awaiting the owner.
  - `tasks/` holds seventeen task specifications, M1-01 to M1-17, one file each. **M1-01 is Completed,** accepted by the owner on 2026-12-21. M1-02 to M1-17 are Draft, and none of them may be implemented until the owner approves it.
  - Fourteen decisions, P-1 to P-14. The plan's section 12 is the authority. Decided by the owner on 2026-12-21:
    - Approved: P-1, P-3, P-6, P-10 and P-13.
    - Approved for the isolated, simulated M1 demonstration only, with the production requirement unchanged and built in M2: P-2 (screen readiness is shown and not enforced) and P-11 (no verification step).
    - Approved as modified: P-4. An allergy answer of yes or uncertain after acceptance keeps the order locked and raises a visible warning for staff, recorded as an `order_event`. `order_flag` stays in M2. Real callbacks stay deferred.
    - Approved provisionally: P-5 (kitchen-note word stems, as an added escalation only, never a substitute for the allergy question and never a sign that food is safe) and P-12.
    - P-7: approved. The dependency list in the plan's section 6 is the allowlist. Each dependency is introduced only when its assigned task needs it, exact versions and compatibility are verified during implementation, `Cargo.lock` is preserved, and nothing further is added without approval.
    - P-8: approved for M1-01, with `APP_ENV` accepting explicitly supported values only (`local` alone in M1), a loopback-only listener and no deployment configuration. The rest of P-8 is pending, and is needed before M1-03.
    - The health path is `GET /health` in every environment, with no `/healthz` alias. The owner chose it on 2026-12-21 because Google's documentation reserves some paths ending in z on Cloud Run. The interface design and the security design name it.
    - P-9: deferred until before M1-15. No paid provider testing is authorized.
    - P-14, as revised by the owner on 2026-12-21 when M1-01 was closed: the GitHub repository may remain public; approved documentation and application code may be published; a task branch is pushed, and a completed and accepted task is merged into `main`, each with the owner's authorization; `make check` on the founder's computer remains the mandatory acceptance gate; GitHub Actions is not run until the owner separately authorizes it, and the workflow file stays uncommitted; no automatic deployment; secrets, credentials, private prospect information and sensitive personal data are never published. The first decision, no pushes, held while M1-01 was implemented.
  - M1 in this plan is built and demonstrated locally. The delivery plan's M1 exit criteria that need a real voice candidate or a real tablet stay open.
  - Estimate: 207 founder hours realistic (147 optimistic, 304 conservative), with a web order accepted at about 105 hours and an order on the order screen through to collection at about 140. Task approvals had been counted twice, and that is corrected.
  - Reviewed three times: the plan by the `architecture-reviewer` before the tasks were written, and the plan with all tasks by the `requirements-analyst`. The second review found nine High defects, each a place where a task left a rule for Codex to invent. All are corrected. A third review, by the `architecture-reviewer` on 2026-12-21, read M1-01, the owner's eight required corrections and those nine findings. It found no Critical or High defect and four Medium ones, in M1-13, M1-15 and M1-16, and judged three of the nine only partly fixed. All are corrected. The corrections after the third review have not themselves been reviewed, and each task from M1-06 onwards should be read once more against the interface design when it comes up for approval.
  - One sentence in `docs/security/security-and-operations.md` was corrected: it said no job creates an order, and the completion job does.
  - Field-level additions to approved documents, as the decisions require. Data design: the pending status and pairing-code fields on `device` (P-3); the customer's session as an actor on `order_event`, with the M1 form of the late allergy warning (P-4); and that the application's role cannot create a table, including a temporary one. Interface design: the 500 status, and what is fixed for M1-01. Security design: the health path's name in two places. No table was added.
  - The owner's final clarifications of 2026-12-21 are applied to M1-01 and the plan. They were checked by Claude Code and not independently reviewed.
  - M1-01 is the only task built. No migration, business route, product table or frontend exists yet.

## Completed work

- Phase 0: `AGENTS.md`, `CLAUDE.md`, `README.md`, two read-only subagents and five skills, validated.
- Phase 1A: confirmed objectives, market entry, positioning, POS strategy, payment policy and the MVP direction, in `docs/product/vision-and-objectives.md`.
- Phase 1C: functional requirements for Groups A to J, the channel state and eligibility rule, cross-cutting requirements and a Phase 1C summary, in `docs/product/capabilities-and-requirements.md`.
- Phase 1D: 23 user journeys in `docs/product/user-journeys-and-workflows.md`, with the decisions and corrections they led to applied to the requirements.
- Phase 1E: the commercial model and unit economics in `docs/product/commercial-model-and-unit-economics.md`.
- Phase 1F: the MVP scope and delivery plan in `docs/product/mvp-scope-and-delivery-plan.md`.
- Phase 2A to 2E: the architecture and five ADRs, the data design, the interface design, the security and operations design, and the M1 implementation plan with seventeen task specifications.
- M1-01: the backend foundation and local development, commit `4f115c3`, accepted by the owner on 2026-12-21.
- Seven review rounds, 97 findings in all, with their resolutions, in `reviews/2026-12-19-requirements-groups-a-b-c.md`. The last two are the Phase 1D consolidated review, JR-01 to JR-20, and the Phase 1F final review, PF-01 to PF-13.

## Incomplete work

- Phase 1 is committed and pushed. On 2026-12-20 the owner approved keeping the GitHub repository public, with the product requirements, commercial model, pricing assumptions and delivery roadmap publicly accessible, and authorized the push. `main` and the annotated tag `v0.1.0-planning`, on the Phase 1F commit `d82939f`, are on `origin`. The owner set up the remote.
- Do not modify the tag or Git history. Do not force-push, change the repository's visibility or change branch tracking.
- Phase 2A to 2E are committed: 2A `f66044d`, 2B `0505707`, 2C `d4efb33`, 2D `caebcbd`, and 2E `12c24ac`. They were published on 2026-12-21 as the history beneath the M1-01 task branch. No new tag exists. Every push, merge and tag needs the owner's authorization.
- The checks workflow file, `.github/workflows/checks.yml`, is in the working folder and uncommitted, by decision P-14. It has never been run. Committing it would make it run on the next push, because it starts on a push and on a pull request.
- Four skills for the implement, review and correct cycle are in the working folder and uncommitted: Claude Code's `/implementation-review`, and Codex's `implement-task`, `self-review` and `fix-review-findings`. The owner keeps them separate from task commits.
- `.idea/` is untracked and not ignored.
- `docs/product/target-restaurants.md` is kept outside Git by the owner's decision. Its path is in the local `.git/info/exclude`. It is not to be committed, deleted or uploaded. Research stopped part-way, and no research agents are to be started until the owner resumes research.

## Confirmed decisions

Working rules:

- Roles: Claude Code owns architecture, technical design and reviews. Codex owns implementation and testing. The founder approves significant decisions. See `AGENTS.md`.
- Development workflow and task states as written in `AGENTS.md`.
- Git: one branch per implementation task, related minor documentation changes may be grouped, and no commit or push without owner authorization.
- Keep the two subagents and five skills. Codex has the same five skills and two reviewer agents, under `.agents/` and `.codex/`, committed on 2026-12-21 as `412386e`. No additional agents, skills, hooks, configuration or governance documents without the owner's decision.
- Phase 1 produces product documents under `docs/product/`, and review records under `reviews/` when the owner authorizes one. No application code, schemas, API specifications, technical architecture, infrastructure, implementation tasks or backlog.
- Customer research does not block design. Unvalidated assumptions are never recorded as confirmed facts.
- Proposals are never approved in bulk. A proposed requirement stays proposed until the owner confirms it, and untested thresholds stay provisional.
- Simplicity: the aim is a reliable, commercially useful product one founder can build and support. An edge case does not justify a new feature, workflow, timer or setting unless safety or reliability requires it. Reviews are not to become an expanding cycle.

Technology decisions:

- Dbmate is the database migration tool.
- Phase 2A, approved 2026-12-20. The authoritative text is in `docs/adr/` and `docs/architecture/system-architecture.md`:
  - Rust, PostgreSQL 18, React, TypeScript, Google Cloud and Terraform are confirmed (A-13).
  - A modular monolith: one backend and one database, with Axum, Tokio, SQLx and Serde, and one React and TypeScript codebase served by the backend (A-2, A-3, A-8; ADR-0001).
  - Rust owns all authoritative business logic and transactional operations. No separately deployed Python service is planned for M1 to M3. Python may be introduced for specialized AI work or offline evaluation when a demonstrated need justifies it and the owner approves (A-4; ADR-0001).
  - Restaurant isolation in the application and in PostgreSQL row-level security, from M1, with isolation tests on populated data for two restaurants (A-5; ADR-0002).
  - Background jobs in a PostgreSQL table, run in-process, with Cloud Scheduler as a recovery mechanism. Short polling for the order screen. Safety rules are worked out from the data and never depend on a job. An outside effect is never blindly retried (A-6, A-7; ADR-0003).
  - Hosting: us-west1; separate development and production projects; one Cloud Run service; Cloud SQL Enterprise edition with high availability; one load balancer; GitHub Actions; structured logs and built-in monitoring. The planning baseline stays at about $196 a month (A-10, A-12; ADR-0004).
  - The voice integration boundary: a fixed set of ordering operations, the restaurant taken from the call and never from the AI, and recording and conversation retention turned off and proved with synthetic test calls before any real customer call. No provider is selected (A-11; ADR-0005).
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
- Phase 1F, decided 2026-12-20 (S-1 to S-19):
  - Three milestones of one product: M1 internal demonstration; M2 operational pilot, Staff-first and pay at pickup only, starting with one restaurant and expanding gradually toward five; M3 complete commercial MVP with Helcim, enabled at one restaurant first.
  - M1 establishes a complete web order first, then telephone ordering on the same ordering behaviour, with a real voice candidate when testing is separately authorized.
  - Deferred to the first expansion: AI-first answering. Kitchen ticket printing is a first-expansion candidate. Item-level preparation times are deferred.
  - In M3, and not in the pilot: telephone order status; online-payment-only restaurants, after the other two configurations are stable; partial refunds, after full refunds; category schedules, unless the pilot restaurant needs them; tipping, subject to verified Helcim support; the complete reports and CSV export; the owner's independent menu maintenance.
  - In the pilot: verification codes for unpaid web orders; six minimum tax capabilities; essential reporting; usage measurement, with cost and margin in a spreadsheet; the owner's common menu edits; transfers only to a verified destination; one menu and price set for each location; onboarding from a documented checklist.
  - Commercial clarifications: 5 seconds is the provisional threshold for an unbilled, immediately disconnected call; about $196 a month is the provisional pilot infrastructure baseline; the pilot deliberately assumes three support hours a month for each restaurant; the staggered rollout is modelled separately from the five-at-once comparison.
  - Decided later on 2026-12-20 (S-17, S-20 to S-23): telephone order status in M3 is available to verified customers while ordering is paused or outside ordering hours, and a fully disabled channel stays disabled; the milestone exit criteria are approved provisionally, with first-order readiness separated from expansion readiness, and initial payment activation separated from broader rollout; the owner's weekly availability is unconfirmed, all four scenarios are kept and no delivery date is committed; public documentation research is authorized, and every other external activity needs separate authorization; the pilot restaurant selection criteria are approved, and the restaurant is unselected.
  - Native POS is a strategic future product direction, with no committed date or milestone. After the commercial MVP it is evaluated against further POS integrations. Phase 2 is to keep business logic reusable where naturally appropriate, without speculative abstractions.
  - Decided after the final Phase 1F review (PF-01 to PF-13): the launch preconditions are assigned to the first real pilot order or to payment activation; broader payment rollout needs 14 clean reconciliation days, at least 30 real online payments and zero unresolved financial exceptions; Phase 2 design is provisional wherever external evidence is missing; the remaining B7 allergy safety proposals are approved; acceptance of the standard price is not a condition of M3; the 30-clean-day observation applies once, at the first restaurant, and restarts only when a required safeguard fails; usage is compared in actual seconds; M1 is focused on a complete web order, a complete telephone order and their shared behaviour, with at least 10 scenarios on the web and for each voice candidate; a first restaurant that needs no category schedules and can use Helcim is preferred; step 12 is developer testing only, and every payment safeguard precedes the first real prepaid order.
- Allergy safety: a mandatory allergy question at web and QR checkout; an explicit allergy question before the final confirmation of every telephone food order; free-text special instructions on the web require human review before acceptance or payment; an unresolved allergy warning reuses the existing escalation timings.

## Proposed decisions (not yet approved)

- Sign-in for owners and administrators (A-9): Google Identity Platform is approved provisionally (S-1). It is settled only when the sign-in checks have been run in M2.
- Phase 2E: P-8 is pending for every task after M1-01, and is needed before M1-03. P-9 is deferred until before M1-15. The rest of P-1 to P-14 are decided, in `docs/planning/m1-implementation-plan.md`, section 12.
- The repository stays public for now: the owner decided on 2026-12-21 that it may remain public (P-14). Changing visibility or any GitHub setting needs separate authorization.
- From M1-01, to be decided or done before M1-03: whether a panic gets a fixed-field log event, which is the owner's decision (O6); and the incorrect `Allow` header on a 404 for a wrong method. They are listed with the other observations under "Completion" in `tasks/M1-01-backend-foundation.md`.
- Native AI provider SDKs are a preference where appropriate, not a requirement.
- Product proposals: listed by section under "Decision status" in `docs/product/capabilities-and-requirements.md`, with the main ones under "Remaining product decisions" in its Phase 1C summary. They are to be confirmed individually, as each Phase 1D journey reaches them.

## Outstanding questions

No product scope question is open. What remains is authorization, verification and evidence. The technical items are listed, each with the phase that settles it, under "Open verification items" in `docs/architecture/system-architecture.md`. It is set out in Sections I7, J2 and J6 of `docs/product/mvp-scope-and-delivery-plan.md`, and in the earlier documents. In outline:

- Authorizations, each separate and none given: Phase 2B and later parts; cloud provisioning; testing of the voice candidates; a device purchase; a legal engagement; outreach to choose the first pilot restaurant; a provider account, registration and provider questions; a Helcim account and its test account. Only public documentation research is authorized.
- Designed provisionally in Phase 2, on recorded assumptions: the voice provider, carrier forwarding, the telephone fallback, messaging isolation, consent support and device alerting.
- Before the first real order: the launch preconditions assigned to it, an approved text registration with a real end-to-end test, the carrier and fallback tests, and the device test.
- Before payment activation: the Helcim questions, a developer test account, the restaurant's merchant approval, and the launch preconditions assigned to it.
- Preliminary estimates, realistic case, in whole months from the start of development: a first paying restaurant at 15, 9, 6 or 5 months, at 15, 25, 40 or 50 founder hours a week; the commercial MVP at 31, 17, 11 or 9. No date is committed. Cash before the first revenue is estimated at $7,600, $5,300, $4,100 or $3,800.
- The owner's personal inputs, unconfirmed: weekly availability, income target and runway.
- The first pilot restaurant is unselected. Customer research is deferred.
- Requirement proposals still open: the "Decision status" table of the requirements, each with its phase. Most are due in technical design.
- A proposal kept for the first expansion: an AI-first price hypothesis of $399 with 1,250 minutes.

## Blockers

None.

## Next authorized activity

**The owner's review and approval of M1-02, restaurant isolation.** It is Draft. Nothing in it may be implemented until the owner approves it, and this handoff does not approve it.

How a task then moves, as the plan's section 11 sets out: Codex checks feasibility, implements on one local branch for the task, and runs `make check`. Claude Code reviews the actual changes and test evidence. Codex corrects confirmed findings and Claude Code verifies each one. The owner does the manual check where there is one and accepts the task. A commit, a push of the task branch and a merge into `main` each need the owner's authorization (P-14). `make check` on the founder's computer is the acceptance gate.

Before M1-03: the owner decides the rest of P-8 and the panic log event (O6), and the `Allow` header is corrected. Before M1-15: the owner decides P-9.

GitHub Actions is not run, and the checks workflow file stays uncommitted, until the owner authorizes it. No deployment and no tag. Do not change the repository's visibility or any GitHub setting. No Terraform, deployment workflow run, infrastructure provisioning, provider account or paid test. Public documentation research is authorized where needed. Do not contact providers or restaurants, make paid API calls or live telephone tests, create accounts, register for messaging, buy hardware, provision cloud resources or engage a lawyer: each needs separate authorization. Do not change the prospect list.

## References

- `AGENTS.md` — shared engineering rules and workflow.
- `CLAUDE.md` — Claude-specific instructions.
- `README.md` — status, how to run the backend locally, navigation, skills and subagents.
- `docs/product/vision-and-objectives.md` — confirmed objectives, strategy and MVP direction, competitor and payment facts, open inputs.
- `docs/product/customer-problems-and-value.md` — segments, problem hypotheses, interview strategy and questionnaires (research deferred).
- `docs/product/target-restaurants.md` — unverified restaurant leads by city (research paused).
- `docs/product/capabilities-and-requirements.md` — the MVP direction, functional requirements for Groups A to J, and the Phase 1C summary.
- `docs/product/user-journeys-and-workflows.md` — the 23 Phase 1D journeys, the decisions made, the gaps found, and the remaining dependencies and risks.
- `docs/product/commercial-model-and-unit-economics.md` — the Phase 1E commercial model: verified provider prices, assumptions, formulas, calculated costs, the provisional prices and pilot offer, provider questions and implications for Phase 1F.
- `docs/product/mvp-scope-and-delivery-plan.md` — the Phase 1F release boundaries, scope decisions, release matrix, preliminary estimates, development order, exit criteria, launch preconditions, external dependencies and exclusions.
- `docs/architecture/system-architecture.md` — the system architecture: decisions and their status, components, ordering correctness, background work, isolation, voice and privacy, recovery, cost, and the open verification items.
- `docs/database/domain-and-data-design.md` — the Phase 2B domain and logical data design: thirteen sections, 40 approved tables, the decision register D-1 to D-28, all approved, and the outstanding verification list by milestone.
- `docs/api/interface-design.md` — the Phase 2C interface design: conventions, endpoint inventory by milestone, voice operations, provider notifications and the Helcim payment association, with the decision register I-1 to I-15, all decided by the owner.
- `docs/security/security-and-operations.md` — the Phase 2D security and operations design, closed, with the decision register S-1 to S-23 and the outstanding verification.
- `docs/planning/m1-implementation-plan.md` — the Phase 2E plan for M1, with the owner's decisions on P-1 to P-14 in its section 12, including P-14 as revised on 2026-12-21.
- `tasks/` — seventeen M1 task specifications. M1-01 is Completed, with its outcome and carried-forward observations under "Completion". The rest are Draft.
- `backend/`, `dev/`, `Makefile` — the Rust backend, the local database setup and the local commands, from M1-01.
- `docs/adr/` — ADR-0001 one application and one database; ADR-0002 restaurant isolation; ADR-0003 background jobs and polling; ADR-0004 hosting; ADR-0005 the voice boundary.
- `reviews/2026-12-19-requirements-groups-a-b-c.md` — all seven review rounds, including the Phase 1D journey review and the Phase 1F final review, and their resolution status.
