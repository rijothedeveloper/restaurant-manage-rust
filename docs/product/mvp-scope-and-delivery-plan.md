# MVP scope and delivery plan

Status: Phase 1F closed on 2026-12-20, under the owner's authorization. The owner decided S-1 to S-23, and the corrections from the final review, PF-01 to PF-13, are applied. Phase 1 product planning is complete, with Phase 1B customer validation deferred. Phase 2 has not started.

## How to read this document

- This document says **what** is built, **when**, and **why** it belongs in that release. It contains no architecture, no design and no implementation tasks.
- [capabilities-and-requirements.md](capabilities-and-requirements.md) remains the source of truth for what each capability does. Requirements are cited by identifier, for example C7, and are not restated.
- Journeys are cited as UJ-01 to UJ-23, from [user-journeys-and-workflows.md](user-journeys-and-workflows.md). Commercial sections are cited as, for example, "commercial H9", from [commercial-model-and-unit-economics.md](commercial-model-and-unit-economics.md).
- **Sequencing is not removal.** A capability placed in a later milestone is still part of the commercial MVP.
- Hours and durations in Section G are preliminary ranges, made before any architecture exists. They are not commitments.

| Label | Meaning |
|---|---|
| **Confirmed** | An owner decision |
| **Proposed** | The author's proposal. Not approved |
| **Assumption** | A planning input, not validated |

## A. Release boundaries

**Confirmed** (S-1). Three milestones of one product, in one codebase, followed by the first expansion and the future.

| Milestone | Purpose | Who uses it | Money |
|---|---|---|---|
| **M1. Internal demonstration** | Prove that one complete order works end to end, and that the AI telephone call is workable | The founder only | None. No real customers and no real payments |
| **M2. Operational pilot** | Real restaurants take real orders reliably, with payment at pickup | One restaurant first, expanding gradually toward five | The founding offer (commercial K1). Customers pay the restaurant at pickup |
| **M3. Commercial MVP** | Every confirmed MVP capability, including online card payment | Paying restaurants | Online payment through each restaurant's own Helcim account, at one restaurant first |
| **First expansion** | The capabilities assigned to it | Existing customers | |
| **Future** | Preserved, and not designed now | | |

- **M1 to M2** is the step from simulated to real: real forwarding, real texts, real restaurants, production reliability and recovery.
- **M2 to M3** is the step from money handled by the restaurant to money handled through LogicShades' checkout.

## B. Confirmed MVP scope

**Confirmed.** The commercial MVP, reached at M3, includes all of the following. Nothing in this document removes any of them.

| Capability | Requirements |
|---|---|
| AI telephone answering and ordering, Staff-first | D1 to D6, D9 |
| Basic direct web ordering, and QR ordering | E1 to E9 |
| Shared standalone order screen | A2, C1 to C7, C10 |
| Restaurant onboarding, assisted | A1 |
| Owner and staff access, device authorization and takeover | A2 |
| Restaurant menu management | B1, B2 |
| Hours, availability and rush controls | B4, B5, C6, A4 |
| Automatic order acceptance, and staff acknowledgement with escalation | ER1 to ER3, C1, C7 |
| Order preparation, readiness and collection | C2, C10, F4 |
| Transactional notifications | C9 |
| Customer consent and privacy controls | C8, D5, I1 to I7, X2 |
| Callback requests | C5 |
| Catering inquiries, by telephone and web | G1 to G6 |
| Pay at pickup | F3, F4 |
| Existing POS manual payment workflows | H4 |
| Helcim online card payments, in all three payment configurations | F1 to F6, F12 |
| Refunds, full and partial, and reconciliation | F9 to F11 |
| Approved reporting and the CSV export | J1 to J8 |
| Usage tracking and spending controls | A5, commercial H8 and H9 |
| Essential platform administration | A6, J7, J8 |
| Allergy handling, on every channel | B7, E4 |
| Abuse prevention and the nonfunctional requirements | X4, X5 |

## C. Delivery sequence

### C1. The approved adjustments

**Confirmed** (S-1).

1. The two slowest outside items are prepared early: practical testing of the two voice candidates, and messaging registration. Preparation is planned here. Paid testing, registration, purchases and provider contact each need separate authorization.
2. In M1, the telephone demonstration uses a real voice candidate, when testing is separately authorized. It evaluates latency, interruptions, dish recognition, modifier handling and tool execution.
3. M1 establishes one complete web ordering workflow first, then telephone ordering on the same underlying ordering behaviour.
4. M2 runs on pay at pickup only.
5. M2 starts with one restaurant, and expands gradually toward five after that restaurant has demonstrated reliable operation.
6. In M3, online payment is enabled at one restaurant first, and expanded after payment, reconciliation and recovery procedures have been verified.

### C2. What each milestone contains

**M1. Internal demonstration.** Focused on a complete web order, a complete telephone order, and the ordering behaviour they share.

- One restaurant, set up by hand, with a real menu and modifiers.
- Web ordering: menu, cart, sold-out items, checkout with the allergy question, and a confirmation page.
- The order screen: alert, acknowledge, ready and collected.
- The ordering behaviour: eligibility, price and tax at a single rate, and acceptance.
- A telephone order placed through the same ordering behaviour.
- Simulated: texts, which are shown and not sent; carrier forwarding; verification codes.
- No real customer payments.
- Restaurant data isolation from the first piece of work.
- Not in M1: restaurant management and configuration screens, channel modes, pauses, rush controls and correction screens. They arrive in M2.

**M2. Operational pilot.** Everything in M1, made real and reliable, plus:

- Staff-first telephone ordering through real carrier forwarding, with a tested fallback (commercial H9).
- Web and QR ordering with payment at pickup, including verification codes and the unpaid-order safeguard (E6, C12).
- Texts: acceptance, Ready, delay, reminder, warning and resolution, cancellation, and owner alerts (C9, C7).
- Consent, opt-out handling and the private tracking page (C8, D5, E7).
- Allergy handling in full, on both channels (B7, E4).
- Callback requests with their alerts, and catering inquiries (C5, G1 to G6).
- The opening readiness check, escalation, the safety pause, manual pause and emergency closure (ER3, C7, A4, C1).
- Rush controls and sold-out items (C6, B5).
- Device authorization, the owner's access from a mobile browser, and manual device takeover (A2).
- The existing-POS payment workflow, with single-line entry as the default (H4).
- Restaurant and location management, channel modes, corrections and the final actions for each order (A1, A3, C10, F4).
- The owner's common menu edits (S-11), and essential reporting (S-8).
- Usage measurement, the alerts and the spending limit (A5, commercial H8 and H9).
- The administrator's exceptions and usage views (J7, J8).
- Production reliability and recovery, abuse prevention, and the onboarding tests (X4, X5, D9).
- The launch preconditions for the first real order (I7).
- Manual onboarding from the checklist, and manual invoicing (A1, A5).

**M3. Commercial MVP.** Everything in M2, plus:

- Helcim single-purchase online payment, with verification, expiry, duplicate handling and corrective returns (F5, F6). It is built and tested in developer testing first. Every required payment safeguard is in place before the first real prepaid order (I4).
- Payment configuration B, then configuration C once A and B are stable (F3, S-6).
- Full refunds and reversals first, then partial refunds, with no-show policies and financial exceptions (F9, F10, S-10).
- Payment reconciliation and the complete daily summary (F11, J4).
- The prepaid-order side of the POS workflow (H4).
- Telephone order status (D4, S-4).
- The complete owner reports and the CSV export (J4 to J6).
- The owner's independent menu maintenance, category schedules and dated hour exceptions (B1, B4).
- Online tipping, subject to verified Helcim support (F8, S-14).
- The launch preconditions for payment activation (I7).

## D. Scope decisions

**Confirmed** by the owner on 2026-12-20.

| # | Item | Decision | Release |
|---|---|---|---|
| S-1 | Milestones | M1, M2 and M3, with the six adjustments in C1 | |
| S-2 | AI-first answering (D2) | Deferred. Staff-first is the only active commercial answering mode in the initial pilot. AI-first can be evaluated later, and is not designed now | First expansion |
| S-3 | Kitchen ticket printing (H3) | Excluded from the initial MVP. A candidate, subject to pilot demand. No printer integration or hardware management is designed in Phase 1F | First-expansion candidate |
| S-4 | Telephone order status (D4) | Not in the pilot. A confirmed commercial MVP capability: read-only status and pickup estimates, with the existing verification and privacy rules, no changes or cancellation, and the separate safety-reporting workflow preserved. The private tracking page is available in the pilot | M3 |
| S-5 | Verification codes for unpaid web and QR orders (E6) | Retained. The pilot measures the completion rate, failed deliveries, checkout abandonment, verification cost, suspicious unpaid orders and customer support requests. Simplification is evaluated afterwards | M2 |
| S-6 | Online-payment-only restaurants (F3) | Implemented after the pay-at-pickup and optional online-payment configurations are stable. Not offered during the pilot. The separate telephone ordering and callback conversion permissions are preserved | M3 |
| S-7 | Minimum tax capabilities (B3) | The six capabilities below, subject to the existing verification requirements | M2 |
| S-8 | Reporting (J4 to J8) | Essential reporting in the pilot is: the daily summary; actionable exceptions, for the owner and the administrator; telephone performance; and usage figures. All approved owner reports and the CSV export are in the commercial MVP | M2, then M3 |
| S-9 | Cost and margin (J7) | Kept in a spreadsheet at first. The application still measures and retains the usage data needed for accurate analysis and billing. No in-product cost and margin analysis in M3, and no advanced financial analytics | Usage in M2 |
| S-10 | Partial refunds (F9) | After full refunds, reversals and corrective handling are stable. All approved refund safeguards are preserved. Available before M3 is complete | M3 |
| S-11 | Owner menu management (B1) | Pilot: the owner manages prices, descriptions, availability and other approved basic edits, and LogicShades helps with structural changes. Commercial MVP: the owner independently handles routine additions, removal from sale, categories, modifier groups and common structural changes. No sophisticated menu design system | M2, then M3 |
| S-12 | Category schedules (B4) | Scheduled for the commercial MVP. The minimum necessary moves into the pilot if the selected pilot restaurant needs it. An order is never accepted for an unavailable category | M3 |
| S-13 | Item-level preparation times (B1) | Deferred. The location's preparation estimate and the rush controls are used | Future |
| S-14 | Online tipping (F8) | Targeted, subject to verified Helcim support and correct financial reporting. Optional, with no default tip. A provider limitation is reported before any change to approved scope | M3 |
| S-15 | Telephone transfers (D3) | Only to a verified destination that can reasonably be expected to answer. Callbacks by default where appropriate. No forwarding loops, and the telephone fallback requirements are preserved | M2 |
| S-16 | Shared menu (B1) | One menu and price set for each location across every supported channel. Existing availability, approved discount and tax rules preserved. No channel-specific pricing | M2 |
| S-17 | Telephone order status while ordering is paused or outside ordering hours (D4) | Allowed for verified customers, read-only, where the telephone information service remains available. All verification, privacy and non-disclosure requirements are preserved. A fully disabled telephone channel stays disabled | M3 |
| S-18 | Reporting definitions (J4, J5) | Applied, as below | M3 |
| S-19 | Onboarding (A1) | A documented checklist, manual assistance, practical staff walkthroughs and minimal configuration. All essential readiness and verification checks preserved. No separate onboarding management system | M2 |
| S-20 | Milestone exit criteria | Approved provisionally, as refined in Section I | |
| S-21 | Founder availability | Unconfirmed. All four planning scenarios are kept, and no delivery date is committed (Section G) | |
| S-22 | Early external verification | Public documentation research is authorized. Every other activity needs separate authorization (J2) | |
| S-23 | The first pilot restaurant | The selection criteria are approved. The restaurant is unselected (J3) | |

**About S-17.** It was not an omitted recommendation. In the first draft it was a one-line row that followed S-4, and the summary said it was decided with S-4. The owner has since decided it separately, as above.

**The six minimum tax capabilities (S-7).**

1. A tax rate for each restaurant location.
2. Taxable and non-taxable items.
3. Modifiers taxed as their item is.
4. Additive tax, added to the price.
5. Orders that mix taxable and non-taxable items.
6. Rounding that reconciles with the restaurant's POS to the cent.

- An unsupported tax situation never results in an automatically accepted order with an incorrect total. Such an item is marked as needing staff (B3).
- The restaurant approves its tax configuration, and it is compared with actual POS receipts (B2, B3).
- No general-purpose tax engine is introduced without a demonstrated requirement.

**The reporting definitions (S-18).** Both are consistent with the approved financial and reporting rules, and neither changes the meaning of an approved metric.

- **Average order value** is the collected food order value divided by the number of collected orders. The food subtotal excludes tax and tips (J2).
- **"Share of answered calls"** is the label for the approved figure: the number of AI-answered calls in the period that resulted in an accepted order, divided by the number of AI-answered calls in the period (J5). Only the label is new.

**Onboarding practices under S-19.** None adds a capability.

- The checklist is a document, not a feature.
- Registration for texts starts on the first day, because it takes the longest.
- The founder enters the menu from the restaurant's existing menu, and the owner reviews it.
- Single-line POS entry is the default (H4).
- One telephone number and one registration for each restaurant.
- Standard scripts for the conversation tests and the allergy scenarios (D9), and a standard walkthrough (A1).

## E. Release matrix

Forty-three rows, one for each group of requirements. "Full" means as specified. "Basic" means a reduced form, described in the cell. "Simulated" means shown and not sent or charged. "—" means not present.

| Capability | Requirements | M1 demonstration | M2 pilot | M3 commercial MVP | First expansion | Future |
|---|---|---|---|---|---|---|
| Restaurant, location and onboarding | A1 | Set up by hand | Full, from the checklist | Full | | Self-service onboarding |
| Roles, the shared device and device authorization | A2 | One device, basic sign-in | Full, with the owner's mobile access and manual takeover | Full | | More roles |
| Channel modes | A3, ER1 | — | Full | Full | | |
| Pauses and the status banner | A4 | — | Full, with the safety pause | Full | | |
| Usage tracking, alerts and the spending limit | A5 | — | Full | Full | | Automated billing |
| Platform administration | A6, J7, J8 | — | Exceptions and usage views | Full, with cost and margin kept in a spreadsheet | | In-product cost and margin |
| Menu and modifiers | B1 | Entered by hand | The owner's common edits | The owner's independent maintenance | Menu import from Square | Advanced menu tools |
| Price integrity | B2 | Accepted totals preserved | Full | Full | | Automatic POS price sync |
| Tax | B3 | One rate | The six capabilities | With tips | | A tax engine |
| Hours | B4 | Weekly hours | Weekly hours and emergency closure. Category schedules only if the pilot restaurant needs them | Category schedules and dated exceptions | | |
| Sold-out items and rush controls | B5, C6 | Sold-out items only | Full | Full | | Item-level preparation times |
| Restaurant knowledge | B6 | — | Full | Full | | |
| Allergy handling | B7, E4 | The allergy question | Full | Full | | |
| Order eligibility and readiness | ER2, ER3 | Eligibility only | Full | Full | | |
| Order lifecycle, what an order needs, and when it cannot be accepted | C1 to C4 | Full, for pay at pickup | Full | Full, with prepaid orders | | Scheduled and delivery orders |
| Callback requests | C5 | — | Full | Full | | |
| Acknowledgement and escalation | C7 | The alert only | Full | Full | | |
| Consent and communication preferences | C8, D5 | Simulated | Full. Asked on each order until reuse is verified | Full | | Marketing consent |
| Customer notifications | C9 | Simulated | All except payment outcomes | Full | Missed-call recovery | |
| Corrections and cancellations | C10, C11 | — | Full, for unpaid orders | Full, with prepaid orders | | |
| Duplicates and the unpaid-order safeguard | C12 | Technical retries | Full | Full | | |
| AI telephone conversation | D1, D6 | A real voice candidate, one restaurant | Full, Staff-first | Full | AI-first | Other languages |
| Forwarding, transfers and fallback | D2, D3 | Simulated | Full, with a tested fallback. Transfers only to a verified destination | Full | | |
| Telephone order status | D4 | — | — | Full | | |
| Conversation tests and metrics | D9 | — | Full | Full | | |
| Web ordering page, menu, cart and checkout | E1 to E4, E9 | Basic | Full, pay at pickup | Full, with online payment | | Customer accounts, reordering |
| Verification codes | E6 | Simulated | Full | Full | | |
| Confirmation and private tracking page | E7 | The confirmation page | Full, for web and telephone orders | Full, with payment states | | |
| QR ordering | E8 | — | Full | Full | | Table ordering |
| Payment configurations, and payment choice at checkout | F3, E5 | Pay at pickup | A | A and B, then C | Payment links for telephone orders | Stripe |
| Pay at pickup, cash and card prices, and the final actions | F4, F7 | Collection only | Full | Full | | |
| Helcim online payment | F1, F5, F6, F12, F13 | — | — | Full. Developer testing first, then one restaurant | | Delayed capture |
| Tips | F8 | — | — | Subject to verified Helcim support | | |
| Refunds and financial exceptions | F9, F10 | — | — | Full refunds and corrections first, then partial refunds | | Automatic submission of pending refunds |
| Reconciliation | F11 | — | Pay at pickup only | Full | | Accounting integration |
| Catering inquiries | G1 to G6 | — | Full | Full | | Catering ordering |
| Existing POS manual workflow | H4 | — | Pay at pickup, single-line by default | Full, with prepaid orders | Square integration | Toast, Clover, native POS |
| Kitchen ticket printing | H3 | — | — | — | Candidate, subject to pilot demand | Kitchen display |
| Customer data, privacy and isolation | I1 to I7 | Isolation from the start | Full. Requests handled by hand | Full | Feedback and review requests | Loyalty, marketing |
| Owner reports | J1 to J6 | — | Essential reporting (S-8) | Full, with the CSV export | | Analytics |
| Optional customer activity metrics | I8 | — | — | — | | Deferred beyond M3 |
| Call summaries | X2 | Basic | Full | Full | | |
| Exceptions, reliability, recovery and abuse prevention | X1, X4, X5 | — | Required | Required | | Offline store hub |

**Shared parts, built once.**

| Shared part | Used by |
|---|---|
| Restaurant, location and data isolation | Everything |
| Menu, price and tax calculation | Web ordering, telephone ordering, the order screen, reports |
| The ordering behaviour: eligibility, acceptance and lifecycle | Web, QR and telephone ordering. One for every channel (E10) |
| The order screen | Every accepted order, callback requests, allergy warnings |
| Notifications and consent | Order texts, owner alerts, verification codes |
| Usage records | Invoicing, alerts, the spending limit, the administrator's views |
| The private page | Web confirmation, tracking, and later the payment states |

## F. Commercial and operational objectives

| Objective | Does the scope support it? | Depends mainly on |
|---|---|---|
| First working demonstration | Yes. M1 is one restaurant, one order path and one voice candidate | Product work, and authorization to test a voice candidate |
| First paying pilot restaurant | Yes. M2 needs no online payment. It needs everything that makes a real order safe | Product work; messaging registration; legal review; one restaurant whose carrier can forward |
| First five restaurants | Yes, by gradual expansion after the first restaurant is reliable | Customer evidence: whether the first restaurant sees a benefit, and how much support it takes |
| The four-month planning objective | Not in the realistic case at any of the four availabilities: 15, 9, 6 and 5 months. Only in the optimistic case, at 40 or 50 founder hours a week (G5) | The founder's available hours, which are unconfirmed |
| Onboarding toward two to four hours | Partly. The checklist, single-line POS entry and one number for each restaurant reduce it. Menu entry, price verification and the carrier check remain manual | Product design, and how standard the pilot restaurants are |
| Support toward 30 minutes a month | Partly. The owner's menu edits, rush controls, the needs-attention list and documented fallbacks remove the common reasons to call | Product design first. The real figure is customer evidence |
| Founder capacity | The pilot is within reach at any availability. Growth beyond roughly 25 to 60 restaurants is not, at 25 hours a week (commercial I9) | The founder's hours, and support time |
| Reliable operation in a rush | Yes in M2: the readiness check, escalation, safety pause, tested fallback and device takeover are all in the pilot | Product design, and the hardware check of the order screen device |
| Sustainable commercial margins | Yes at the standard price hypotheses: about 79% gross margin (commercial I2). Usage tracking and the spending limit protect it | Customer evidence: whether restaurants pay $199 to $249 |

**Capabilities essential to reducing founder workload**, all in M2:

- The owner's common menu edits (S-11).
- Rush controls, sold-out items and pause on the order screen (C6, B5, A4).
- The needs-attention list in the daily summary (J4).
- Escalation to the owner, not to LogicShades (C7).
- The tested telephone fallback and manual device takeover (commercial H9, A2).
- Usage alerts and the spending limit (commercial H9).

## G. Preliminary estimates

### G1. What these numbers are

- They are **assumptions**, made before any architecture exists. Phase 2 will change them.
- They count **founder hours**: the hours the founder spends deciding, reviewing designs, directing implementation, testing, debugging, deploying and dealing with providers.
- AI-assisted coding shortens the writing of code. It does not remove specification, review, testing, debugging, deployment or the founder's decisions. Most founder hours below are those things.
- The hours in G2 are for building. Selling, onboarding, support, administration and corrections are separate, and are brought into the calendar in G4.

### G2. Founder hours for each milestone

**Assumption.**

| | Optimistic | Realistic | Conservative |
|---|---|---|---|
| M1, internal demonstration | 180 | 280 | 420 |
| M2, operational pilot, incremental | 350 | 520 | 800 |
| M3, commercial MVP, incremental | 280 | 420 | 650 |
| First expansion, incremental | 300 | 450 | 700 |
| **Cumulative to M1** | **180** | **280** | **420** |
| **Cumulative to M2** | **530** | **800** | **1,220** |
| **Cumulative to M3** | **810** | **1,220** | **1,870** |
| Cumulative through the first expansion | 1,110 | 1,670 | 2,570 |

The realistic case, by kind of work. **Assumption:** the same proportions in each milestone.

| Kind of work | Share | M1 | M2 | M3 | First expansion |
|---|---|---|---|---|---|
| Founder specification, decisions and planning | 10% | 28 | 52 | 42 | 45 |
| Technical design and review. Claude Code designs, the founder reviews and decides | 12% | 34 | 62 | 50 | 54 |
| AI-assisted implementation, directed and reviewed by the founder | 30% | 84 | 156 | 126 | 135 |
| Integration, testing and debugging, including providers | 25% | 70 | 130 | 105 | 112 |
| Deployment and operational preparation | 8% | 22 | 42 | 34 | 36 |
| Rework and contingency | 15% | 42 | 78 | 63 | 68 |
| **Total** | | **280** | **520** | **420** | **450** |

### G3. Waiting on others

These run in parallel with the work, and can still hold a milestone. None is authorized by this document (J2).

| Item | Lead time | Holds |
|---|---|---|
| Practical testing of the two voice candidates | Not started | The telephone half of M1 |
| Legal review of the launch preconditions for the first real order (I7) | **Assumption:** two to four weeks. The consent approach is reviewed before the production text registration is submitted | The first real order |
| Text registration for each restaurant | **Verified** as published: 1 to 7 business days for the brand and 5 to 10 for the campaign | The first real order at that restaurant |
| The restaurant's carrier: forwarding and the fallback test | Checked at onboarding | Each pilot restaurant |
| The order screen device: alerting when idle | A hardware test | The first real order |
| A Helcim developer test account, Helcim's answers, and a restaurant's merchant approval | **Unverified** | Online payment |

### G4. Calendar time

No delivery date is committed. The owner's weekly availability is unconfirmed (S-21), so all four scenarios are kept. Everything here is reassessed after the technical architecture.

**What is counted.** Three kinds of time are kept apart.

| Kind | What it is | Where it enters |
|---|---|---|
| Founder effort to build | The hours in G2 | Divided by the hours left each month after the deductions below |
| Other founder effort | Administration, incidents, selling, onboarding, support, feedback sessions, and correcting what the pilot reveals | Deducted from the hours available each month |
| External waiting | G3 | Half a month before the first real order, and half a month before online payment is switched on |
| Operational observation | The 30 clean days at the first restaurant, and the payment observation (Section I) | Four months from the first restaurant to the fifth, as a planning assumption. About one month for the payment observation at typical volume |

**Assumptions** for the other founder effort. None is counted twice with the rework already inside G2.

| Item | Value |
|---|---|
| A month | 4.33 weeks |
| Administration before the pilot | 5 hours a month |
| Administration and incidents during the pilot | 15 hours a month (commercial I9) |
| Selling | 6 hours, once, for each new restaurant |
| Onboarding | 10 hours, once, for each new restaurant |
| Support during the pilot | 3 hours a month for each live restaurant (commercial K2a) |
| Feedback sessions | 2 hours a month for each of the first three restaurants, for three months |
| Corrections the pilot reveals | 52 hours in the realistic case, over the first three months of the pilot. 35 optimistic, 80 conservative |
| Rollout | The first restaurant in month 1 of the pilot, two more in month 3, one in month 4, one in month 5 (commercial K2b) |

**Formulas.**

- Before the pilot: months = hours ÷ (weekly hours × 4.33 − 5).
- First paying restaurant: (cumulative M2 hours + 16 hours to sell to and onboard the first restaurant) ÷ the same, plus half a month of waiting.
- M3 is built month by month during the pilot, from whatever is left after the deductions above. The commercial MVP is complete half a month of waiting and one month of observation after that.

**Calculated**, in whole months from the start of development, rounded up. Realistic case:

| Founder hours a week | First working web order | First working AI telephone order | Demonstration complete | First paying restaurant | Five restaurants | Commercial MVP complete |
|---|---|---|---|---|---|---|
| 15 | 2 | 4 | 5 | 15 | 19 | 31 |
| 25 | 1 | 3 | 3 | 9 | 13 | 17 |
| 40 | 1 | 2 | 2 | 6 | 10 | 11 |
| 50 | 1 | 2 | 2 | 5 | 9 | 9 |

The range, optimistic to conservative:

| Founder hours a week | First paying restaurant | Commercial MVP complete |
|---|---|---|
| 15 | 10 to 22 | 23 to 45 |
| 25 | 6 to 13 | 13 to 24 |
| 40 | 4 to 8 | 9 to 16 |
| 50 | 4 to 7 | 7 to 13 |

**What the pilot takes from building.** In the realistic case, the first seven months of the pilot need about 311 founder hours that are not building: 105 of administration and incidents, 72 of support, 18 of feedback, 64 to sell to and onboard four more restaurants, and 52 of corrections. That is about 44 hours a month.

- At 15 hours a week, which is 65 hours a month, months 2 and 3 of the rollout leave almost nothing for building. The rollout pace and M3 cannot both be kept at that availability.
- At 40 or 50 hours a week, M3 can be built in three to four months of the pilot, about when the fifth restaurant starts.

**Four months from the first restaurant to the fifth is a planning assumption**, not a derived figure. The observation in I3 applies once, and preparation for later restaurants may overlap it when authorized. A typical first restaurant could pass in about a month and a half. A low-volume one, or a restart, takes longer.

### G5. The four-month objective

The planning objective is a first paying restaurant about four months after development starts.

- **The realistic case does not meet it at any of the four availabilities:** 15, 9, 6 and 5 months.
- **It is met only in the optimistic case, at 40 or 50 hours a week,** at about four months.
- A first paying restaurant in four months needs roughly 35 to 40 founder hours a week if everything goes well, and more than 50 in the realistic case.

**Reading.** Four months is possible only for a founder working on this full time, and only if little goes wrong. It is not a commitment, and no date is set here. The objective is restated once the owner's weekly availability is known, and again after Phase 2. Scope is not cut to chase it: the pilot is already the smallest set of capabilities that makes a real order safe.

### G6. Cash needed before the first revenue

**Calculated**, for the realistic case. This is cash, not founder time. Every amount is an **assumption** from the commercial model, and none is a quote. No expenditure is authorized by this estimate.

| | 15 hours a week | 25 | 40 | 50 |
|---|---|---|---|---|
| Months to the first paying restaurant | 15 | 9 | 6 | 5 |
| Mandatory overhead, $340 a month: AI coding tools, email and hosting, state fees (commercial I1) | $5,100 | $3,060 | $2,040 | $1,700 |
| Development infrastructure, about $25 a month until production exists (commercial F4) | $325 | $175 | $100 | $75 |
| Production infrastructure, $196 a month for the last two months (commercial F4) | $392 | $392 | $392 | $392 |
| Test device and mobile data, $28 a month from the start of M2 work (commercial I1) | $280 | $168 | $112 | $84 |
| Legal review, once. Provisional (commercial I1) | $1,300 | $1,300 | $1,300 | $1,300 |
| Provider testing: voice candidate test calls and a test number | $150 | $150 | $150 | $150 |
| The first restaurant's registration, three prepaid campaign months and number, paid about five weeks before its first order (commercial B4) | $51 | $51 | $51 | $51 |
| **Total, to the nearest $100** | **$7,600** | **$5,300** | **$4,100** | **$3,800** |

- **The first restaurant's registration costs are included,** because they are payable before the first revenue. They are the same $51 that appears in month 1 of the pilot economics (commercial K2b). When the two estimates are added together, that $51 is counted once.
- **Not included:** the pilot's running costs from its first month, which are in the pilot economics.
- **Unknown, and not estimated:** the actual legal fee, which could be several times the provisional figure given the full list in I7; business insurance, if it is taken before the first order, at about $150 a month; a separate test text registration, if one is ever approved; the real cost of voice testing; and taxes.
- The largest part is time: every extra month before the first restaurant costs about $365.

## H. Development order

### H1. The candidate sequence, challenged

The fifteen-step candidate is sound in its dependencies. Four changes were recommended, and the owner has accepted the ordering.

| Change | Why |
|---|---|
| **A first order before restaurant management.** The demonstration restaurant and its menu are entered by hand | Management screens are not needed to prove an order. They come before the pilot |
| **Data isolation and sign-in from the first step, in their smallest form.** Not a separate later step, and not a general platform first | Isolation cannot be added afterwards (AGENTS.md). It also does not need to be elaborate to protect the first order |
| **Deploy from the start.** A deployed development environment exists before the first order works | Deployment problems found in week two are cheap. Found before the pilot, they are not |
| **Each safeguard arrives with the capability that needs it.** The order alert with the order screen; usage records with telephony; consent with texts; escalation once owner texts exist; the spending limit once the fallback exists | A safeguard added at the end is the one that gets cut |

### H2. The order of development

Each step ends in something that can be shown working.

| Step | What is built | What can be shown | Milestone |
|---|---|---|---|
| 0 | Not software. Public documentation research, which is authorized. Then, each only when separately authorized and at the dates in J2: voice candidate testing; the device test; the legal review; choosing the first restaurant and checking its carrier; registration | Answers and evidence | Alongside the steps they inform |
| 1 | The project foundation, a deployed development environment, and minimal sign-in and data isolation | A deployed, empty application that keeps two restaurants apart | M1 |
| 2 | **The first order:** one hand-entered restaurant and menu, price and tax at one rate, order acceptance, and an order screen that shows it | **A web order appears on the order screen with the right total.** This is the earliest working restaurant order | M1 |
| 3 | The order screen's basic lifecycle: alert, acknowledge, ready and collected | An order taken through to collection | M1 |
| 4 | Web ordering made complete enough: modifiers, cart, sold-out items, the allergy question, and the confirmation page | A realistic web order, with modifiers | M1 |
| 5 | Telephone ordering with a real voice candidate, on the same ordering behaviour | A spoken order arrives on the same order screen. **M1 is complete** when I1 passes | M1 |
| 6 | Restaurant and location management, owner sign-in, device authorization, channel modes, and the owner's common menu edits | A second restaurant set up without hand-entered data | M2 |
| 7 | Texts: consent, the notifications, verification codes and opt-outs, built against simulated delivery | The right text is produced for each event, and a simulated STOP stops them. Real delivery is proved later, through an approved registration (J2) | M2 |
| 8 | Real telephony: forwarding, the fallback, callbacks, call summaries and usage records | A forwarded call from a real line, and its seconds counted | M2 |
| 9 | Operational safeguards: the readiness check, escalation and the safety pause, pauses and emergency closure, rush controls, corrections, allergy warnings, the unpaid-order safeguard, device takeover, abuse limits | Each failure path in UJ-08 to UJ-10 demonstrated | M2 |
| 10 | Essential reporting, the usage alerts and spending limit, the administrator's views, and catering inquiries | The daily summary, and a simulated limit that stops AI answering safely | M2 |
| 11 | Production readiness: database availability, backups and a tested restore, monitoring, the onboarding checklist and procedures | A restored backup. **M2 is ready, and the first restaurant is onboarded** when I2 passes | M2 |
| 12 | Helcim, **in developer testing only:** checkout, verification, expiry, duplicates, unknown outcomes and corrective returns | Every payment path in UJ-07, in a test account. No real customer payment | M3 |
| 13 | Full refunds and reversals, financial exceptions, no-show policies, reconciliation, the payment states on the private page, and the second payment configuration | A full refund that matches Helcim's record. **Online payment can be switched on at one restaurant** when I4 passes | M3 |
| 14 | Partial refunds | A partial refund that matches Helcim's record | M3 |
| 15 | The rest of the commercial MVP: the online-payment-only configuration, telephone order status, the owner's independent menu maintenance, category schedules, the complete reports and CSV export, tipping | **M3 is complete** when I5 and I6 pass | M3 |

- **Earliest working order:** the end of step 2.
- **Shortest credible route to the demonstration:** steps 1 to 5.
- **Can be developed independently once step 2 exists:** the web ordering page, the order screen, reports, and the catering form.
- **Can be deferred within a milestone:** catering inquiries in M2; the online-payment-only configuration, tipping and the CSV export in M3.
- **Payment sequence:** every required payment safeguard is built and tested, in steps 12 and 13, before the first real prepaid order. Partial refunds follow in step 14, and are in place before M3 is complete. The single-purchase decision is unchanged (F5).

**What Helcim's documentation says about developer testing. Verified** on 2026-12-20 from Helcim's developer documentation.

- A test account is requested by email, with "confirmation of your existing Helcim merchant ID number". So a Helcim merchant account must exist first. Neither is authorized here.
- Test accounts give access to "the full range of products and services", including hosted payment pages. Test payments appear in a separate list.
- Test card numbers are published. A decline is simulated on the Payment API by "sending a CVV2 value of 200 or higher".
- Not stated: whether refunds and reversals work in a test account; whether test batches settle or can be closed; whether notifications are sent for test transactions; and any way to simulate a timeout or an unknown outcome.
- Testing "should be done without submitting real authorizations to the card networks". Test cards used on a production account are declined, "and charges may apply".

So declines and ordinary checkouts can be tested as documented. Refunds, batch state, notifications and unknown outcomes in a test account are **unverified**, and are added to the Helcim questions.

## I. Exit criteria

**Confirmed** as a provisional direction (S-20), with the corrections from the final review. Every number is provisional, and each criterion is something that can be observed and counted. Nothing from a later milestone is required to pass an earlier one. No criterion requires a real customer to experience a failure.

### I1. M1, internal demonstration

**A checkpoint, not the milestone: the first working web order.** One web order, for a hand-entered restaurant, appears on the order screen with the correct items and total (step 2). M1 is not complete until everything below holds.

| Area | Criterion |
|---|---|
| Web scenarios | At least 10 scripted web scenarios |
| Telephone scenarios | At least 10 comparable scripted telephone scenarios for each voice candidate. Real voice testing needs separate authorization |
| What the scenarios cover | Difficult Indian dish names; modifiers; interruptions; an ambiguous request; an unavailable item; allergy handling; unsuccessful orders; correct totals; and, by telephone, a dropped call |
| Order correctness | Every accepted order holds exactly the items and modifiers the customer confirmed |
| Pricing and tax | Every total matches its expected value to the cent |
| Shared ordering behaviour | The same order placed by web and by telephone gives the same items and total |
| Unsuccessful interactions | None produces an accepted order |
| Voice evaluation | Accuracy, latency and the successful execution of ordering operations are measured and recorded for each candidate, for the owner's decision |
| Allergy handling | The allergy question is asked on every order on both channels. A "yes" never produces an accepted order |
| Alert | An accepted order appears on the order screen, with its alert, within 5 seconds |
| Data isolation | A second restaurant cannot see the first one's menu or orders |
| Limits respected | No real customer, no real text and no real payment |

### I2. M2, readiness to accept the first real order

Every check applies before the first restaurant goes live. Each later restaurant passes the same onboarding and operational checks before it is activated.

| Area | Criterion |
|---|---|
| Pricing and tax | The comparison with the restaurant's POS receipts matches to the cent for every supported scenario, and the owner has confirmed it (B2). Unsupported items are marked as needing staff |
| Menu accuracy | The owner has reviewed the entered menu, and the six tax capabilities are configured |
| AI accuracy and fallback | The conversation tests pass, including every allergy scenario (D9) |
| Telephone reliability | Forwarding works on busy and on no answer on the restaurant's own carrier. The fallback has been tested. No forwarding loop exists |
| Alert reliability | The order alert is heard on the actual device in its actual place, including after the device has been idle. Escalation reaches the owner by text at two minutes, in a test |
| Texts, end to end | Real texts are delivered through the restaurant's approved registered configuration, on the three large carriers. STOP stops them. A code never reaches an opted-out number |
| Allergy handling | A warning blocks preparation and handover until staff resolve it explicitly, in a test |
| Security and data isolation | Cross-restaurant access tests pass for owners, devices and the administrator. Abuse limits are in force on the public page and on code requests (X5) |
| Usage measurement | For each test call, the connected duration LogicShades records, in seconds, agrees with the provider's recorded duration to within 2 seconds, with the billing exclusions documented (commercial H8). Provider-billed minutes and provider rounding are reconciled separately |
| Spending controls | The notices at 80% and 100% of included minutes and of the spending limit, the monthly rounding, the limit and the telephone fallback are tested with simulated usage. The test creates no customer charge |
| Backups and recovery | A backup has been restored successfully once, and the time it took is known |
| Outage detection | An alert is sent within 5 minutes of an outage. Continuous founder availability is not promised (X4) |
| Operational readiness | The onboarding checklist, the staff and owner walkthrough, the outage procedure and the offboarding procedure exist and have been used once |
| Launch preconditions | Every item assigned to the first real order in I7 has its evidence |

### I3. M2, readiness to expand beyond the first restaurant

**The observation period applies once, at the first restaurant.** It does not repeat before each later restaurant.

| Condition | Provisional value |
|---|---|
| Clean operating days | 30, not necessarily consecutive calendar days, with no restart between them |
| Real orders in that period | At least 100 accepted orders, including at least 40 by telephone and at least 20 by web or QR |
| Real calls in that period | At least 100 calls answered by the AI |

**A clean operating day** is a day on which the restaurant was open for ordering, had meaningful activity, and saw no restart. Meaningful activity is at least 3 real orders or AI-answered calls. A quiet day is not counted, and it does not restart the period.

**The period restarts when a required safeguard fails to operate as intended.** For example:

- An accepted order was not shown or alerted on a screen that was ready, or escalation did not run.
- A total was calculated incorrectly, or an accepted order differed from what the customer confirmed.
- An order was accepted automatically after an allergy was declared, or a warning did not block handover.
- One restaurant's data was shown to another, or a customer's details to the wrong person.
- The fallback did not operate, and a caller was left without a destination.
- A text was sent to a number that had opted out.
- Order data was lost, or a recovery did not work.

**The period does not automatically restart** when the intended safeguards handled the event:

- A provider or carrier incident during which the fallback or escalation worked as designed.
- A mistake by staff or by a customer that the read-back, the alert, the escalation or a correction caught.
- Staff not returning a callback, or keying the wrong amount into the POS.
- Cosmetic and wording defects, a late text, and planned downtime outside ordering hours.

These are logged. A pattern of the same incident is reviewed, and may be a reason to reconsider the restaurant or the safeguard.

**Rules for expansion.**

- Preparation for restaurants two to five, such as registration and menu entry, may overlap the observation period, when separately authorized.
- Each restaurant independently passes its own onboarding and readiness checks in I2 before it is activated.
- A low-volume exception to the order and call minimums needs the owner's explicit approval, with documented supporting evidence.
- No exception bypasses an unresolved safety, security, privacy or payment failure.
- Four months to reach five restaurants remains a planning assumption (G4).

Support hours are recorded throughout. They are evidence for the commercial model, not a pass or fail.

### I4. M3, before the first real prepaid order

Every required payment safeguard is built and tested first. Everything in I2 still holds for the restaurant.

| Area | Criterion |
|---|---|
| Merchant readiness | The restaurant's own Helcim account is approved. Its test payment and reversal are verified in that account (F12) |
| Payment safeguards, in developer testing | A scripted set of at least 30 checkouts covers a successful payment, a decline, an abandoned form, expiry, a late payment, a duplicate attempt, an unknown outcome and a pause. Each ends as an accepted paid order or a returned payment |
| No order without payment | No prepaid order reaches the kitchen without a verified payment, in any scripted case |
| Duplicate prevention | A repeated submission produces one order and one payment. A second successful payment is returned automatically |
| Corrective returns and full refunds | A corrective return, a full refund and a reversal each match Helcim's record. An unknown outcome is never retried |
| Reconciliation and exceptions | The daily summary agrees with Helcim's transactions in testing. A financial exception stays visible until it is resolved |
| Customer support | A customer with a payment problem can find its status and a support reference on the private page |
| Provider | The Helcim items in F15 are closed, or their limits are documented |
| Launch preconditions | Every item assigned to payment activation in I7 has its evidence |

Partial refunds are not required for this first activation. Until they are built, the owner makes a partial refund in Helcim, and it is recorded when found (F9).

### I5. M3, readiness for broader payment rollout

All four are required.

| Condition | Value |
|---|---|
| Reconciliation | 14 consecutive clean reconciliation days at the first restaurant |
| Volume | At least 30 real online payments |
| Exceptions | Zero unresolved financial exceptions |
| Scenarios | The required payment and refund scenarios tested successfully |

- **An assigned owner does not make an unresolved exception acceptable.** Naming who is responsible is required while an exception is open. It never counts as passing.
- **A clean reconciliation day** is one on which every verified payment maps to an accepted order or to a return confirmed by Helcim, and the amounts agree.
- **An unresolved financial discrepancy at the daily reconciliation restarts the clean period, once it is resolved.** This covers a payment or refund with no established outcome, a corrective return that failed, a verified payment with no order and no return, and an amount that differs between LogicShades and Helcim.
- **A documented settlement timing difference is permitted,** and is followed through until it settles. A payment taken in the evening can appear in the next day's Helcim batch and deposit (commercial G1).
- **Required scenarios:** a declined payment; an expired or abandoned checkout; a late payment; a duplicate attempt; an unknown outcome; a full refund; a reversal; a partial refund; a restaurant cancellation of a prepaid order; and a no-show policy outcome.
- **Rare failures are shown by controlled testing.** No real customer is made to experience one.
- At typical volume, 30 real online payments take about a month. The two observations run together where possible, and continue until both are met.

### I6. M3, complete commercial MVP

| Area | Criterion |
|---|---|
| Completeness | The three payment configurations; partial refunds; telephone order status; the owner's independent menu maintenance; category schedules; the complete reports and the CSV export all work |
| Tipping | Working, or a provider limitation has been reported to the owner (S-14) |

Acceptance of the standard price is not a condition of product completion. Willingness to pay the standard price is a separate commercial validation measure (commercial model). The founding-customer pricing commitments are unchanged.

### I7. Launch preconditions, by milestone

The existing launch preconditions from the requirements, in one table. Nothing here has been verified. The legal cost in the commercial model stays provisional, no legal clearance is assumed, and no expenditure is authorized.

**Before the first real M2 order:**

| Precondition | Responsible | Evidence required |
|---|---|---|
| AI disclosure to callers (C8) | LogicShades, with legal review | The reviewed wording, heard on a test call |
| Recording and transcription, including what the voice and telephone providers do with call audio (X2) | LogicShades | The providers' settings and terms, checked and recorded. No audio kept by default |
| Messaging consent, opt-outs and evidence of consent (C8) | LogicShades, with legal review | The reviewed consent approach and wording. **Reviewed before the production text registration is submitted** |
| Carrier registration for business texts | LogicShades, with the restaurant's details | The approved registration |
| Privacy notice, data retention, data ownership, and access and deletion requests (I7 of the requirements) | LogicShades, with legal review | The reviewed notice and the written retention periods |
| Terms and the pilot agreement | LogicShades, with legal review | The agreement signed by the restaurant |
| Sales tax treatment, and who collects, reports and remits it (B3) | The restaurant owner, with professional advice | The owner's approved tax configuration and the POS comparison |
| Marketplace facilitator rules and the ordering-agency relationship | LogicShades, with professional advice | A written conclusion |
| Accessibility of the public ordering page | LogicShades | A recorded review against the applicable requirements |
| Allergy and food safety responsibilities, including a report after collection (B7) | The restaurant owner, with professional safety review | The documented procedure, covered in the walkthrough |
| Cash discount disclosure (F7) | The restaurant owner, with legal review | The reviewed wording and the owner's confirmation of the restaurant's practice |
| Restrictions in the restaurant's POS contract | The restaurant owner | The owner's confirmation |

**Before M3 payment activation:**

| Precondition | Responsible | Evidence required |
|---|---|---|
| Merchant approval, and merchant account terms (F12) | The restaurant owner | The approved Helcim account |
| Whether the POS contract allows another processor (F15) | The restaurant owner | The owner's confirmation |
| Card data security responsibilities, for LogicShades and for the restaurant | LogicShades and the restaurant owner | The applicable self-assessment, identified and completed |
| Refund rules (F9) | The restaurant owner, with legal review | The reviewed refund terms shown at checkout |
| No-show policy for prepaid orders (F10) | The restaurant owner, with legal review | The policy text shown before payment |
| Tipping: reporting and tax treatment (F8) | The restaurant owner, with professional advice | Verified Helcim tip reporting, and the treatment recorded |

## J. Scope control

### J1. What is not built initially

| Not built | Position |
|---|---|
| AI-first answering | First expansion |
| Missed-call SMS recovery and conversational SMS ordering | First expansion |
| Square API integration | First expansion |
| Payment links for telephone orders | First expansion |
| Feedback and review requests | First expansion |
| Kitchen ticket printing | First-expansion candidate, subject to pilot demand |
| Native POS, a full kitchen display system, advanced hardware | Future |
| Offline store hub | Future. Nothing is chosen that would block it (AGENTS.md) |
| Toast and Clover integrations | Future |
| Delivery management and scheduled ordering | Future |
| Loyalty, promotions and marketing automation | Future |
| WhatsApp ordering and social messaging | Future |
| Additional languages | Future |
| Customer accounts and reordering | Future |
| Stripe | Future |
| Advanced analytics | Future |
| Optional customer activity metrics (I8) | Deferred beyond M3 |
| In-product cost and margin analysis | Kept in a spreadsheet at first (S-9). Not in M3 |
| Item-level preparation times, automated subscription billing, self-service onboarding | Future |

Future expansion stays possible. None of these is designed now.

### J2. External dependencies and provisional design

**Confirmed** (S-22, and the final review). Phase 2 may proceed, once separately authorized, without waiting for every external verification. Where evidence is missing, the design is provisional.

- Public documentation research is authorized.
- Not authorized: provider contact, account creation, paid testing, live telephone tests, hardware purchase, cloud provisioning, external registration, customer outreach and legal engagements. Each needs the owner's separate authorization.
- No provider abstraction framework or speculative infrastructure is built to cover these uncertainties.

| Dependency | Working assumption | Verification required | Fallback | Resolve before |
|---|---|---|---|---|
| Voice provider | One of the two managed candidates can take an order through tool calls, with acceptable latency, interruptions and dish-name recognition | Practical tests of both, to I1 | The other candidate. Then a custom pipeline (commercial E-2) | Telephone ordering in step 5 is committed to one candidate |
| Carrier forwarding | The restaurant's carrier forwards on busy and no answer, ahead of voicemail, and passes the caller's number | A check on the chosen restaurant's carrier | Another restaurant. Or web ordering only at that one | That restaurant's onboarding |
| Telephone fallback | A verified staff number that does not forward back. Declining a forwarded call is not assumed to return it to staff | A test at onboarding | The owner removes forwarding by hand. No telephone go-live without a verified fallback | The first real order (I2) |
| Messaging isolation | One number, one messaging profile and one registration for each restaurant keep opt-outs separate | Provider confirmation, and a test | A second number for each restaurant | Texts in step 7 are committed to a provider's opt-out model |
| Consent support | The provider accepts verbal consent with spoken disclosures. Permission is asked on each order until reuse is verified (C8) | Provider confirmation and the legal review | Consent on the web only. Telephone customers hear the information and get no texts | The production text registration is submitted |
| Real text delivery | Texts are simulated in early development | A real end-to-end test through an approved registered configuration | Go-live waits. A separate test registration only with the owner's approval | The first real order (I2) |
| Device alerting | The chosen device can sound an alert while idle | A hardware test | Device settings, a different device, and escalation as the backstop | The safeguards in step 9 are committed, and the first real order |
| Helcim | The items in F15 behave as the conservative design in F5 assumes | Helcim's answers, and a developer test account | The conservative design, which already assumes no early invalidation and no submission signal | Payment work in step 12 is committed |
| Merchant approval | A pilot restaurant can and will open a Helcim account | The restaurant's own application | Another of the five restaurants | Payment activation (I4) |

**Testing texts.**

- No separate LogicShades text registration is bought at this stage.
- Early development uses simulated messaging.
- **Verified** on 2026-12-20, from Telnyx's support article on mock brands and campaigns: they exist for testing "API behavior, webhook events, or general 10DLC provisioning pipelines". "No registration or monthly recurring fees are incurred". They "cannot be used for sending any outbound traffic or assigning numbers", and their information is not vetted. So they can exercise the registration workflow, and cannot show a text being delivered.
- **Verified** on 2026-12-20: Telnyx also documents a test-mode number, which sends only "to the verified phone number from your Telnyx account", replaces the text with a template, is limited to one for each account, and cannot be attached to a registered campaign. It cannot show real delivery of our texts to customers either.
- Both need a provider account, which is not authorized.
- Real end-to-end text testing through an approved registered configuration is required before the first real customer order (I2).
- If a separate test registration becomes necessary, its cost, lead time and justification are put to the owner. **Calculated** from commercial B4: about $25 to $51 at the start and $2.60 to $11.10 a month, with one to three weeks of lead time.

**Latest practical start dates.** Planning allowances, counted back from the intended first real order.

| Activity | Needs | Latest practical start |
|---|---|---|
| A development environment in the cloud | Cloud provisioning | The start of step 1 |
| Practical testing of the two voice candidates | Accounts, paid API calls and live test calls | The start of step 3, so that results exist before step 5 |
| The order screen device test | A hardware purchase | The start of step 3, and no later than step 9 |
| The legal review | A legal engagement | About nine weeks before the first real order, so that the consent approach is reviewed before registration |
| Choosing the first pilot restaurant, and checking its carrier | Customer outreach | About eight weeks before |
| The provider account, the number, and the restaurant's text registration | Account creation and a messaging registration | About five weeks before |
| The Telnyx questions | Provider communication | Before step 7 is committed |
| A Helcim merchant and developer test account, and the Helcim questions | Account creation and provider communication | Before step 12 is committed |
| A pilot restaurant's own Helcim application | The restaurant | About four weeks before payment activation |

**Why eight weeks for the restaurant.** It is a cautious planning allowance. The published registration time is up to about three and a half weeks, and registration needs that restaurant's own business details. Onboarding, the carrier check and the fallback test come before it. That gives five to six weeks as the derived minimum, and eight with a margin for an owner's availability and a resubmitted registration.

### J3. The first pilot restaurant

**Confirmed** selection criteria (S-23, and the final review). The restaurant itself is unselected, and customer research stays deferred.

Priority goes to a restaurant with:

- a demonstrated missed-call problem;
- meaningful telephone takeout volume;
- an owner willing to give structured feedback;
- carrier forwarding that is compatible;
- a verified telephone fallback;
- a manageable menu that needs no category schedules;
- a supported tax treatment;
- a workable existing payment process;
- staff willing to use the standalone order screen;
- convenient local access for onboarding and support.

Helcim:

- A first restaurant that is compatible with Helcim is preferred.
- The aim is for at least one of the first five restaurants to be willing and contractually able to use Helcim.
- Helcim readiness does not block an otherwise eligible pay-at-pickup pilot restaurant.

### J4. Native POS as a strategic direction

**Confirmed** by the owner on 2026-12-20.

- A native POS is a strategic future product direction for LogicShades.
- The initial commercial strategy is unchanged: LogicShades operates alongside a restaurant's existing POS.
- After the commercial MVP, native POS development is evaluated against additional third-party POS integrations, using customer demand, operating costs, processing economics and founder capacity.
- It has no committed release date and no development milestone.

**A consideration for Phase 2.** Where it is naturally appropriate, the current product has reusable business logic for: restaurant and location management; menu and modifier management; pricing and taxation; order management; payment processing; refunds; permissions; audit history; and reporting. These rules are not coupled exclusively to telephone or web ordering.

This is a consideration, not a design. Not built during the current MVP: speculative abstractions, native POS functions, hardware integrations, offline synchronization, offline hubs and cash management.

### J5. The largest delivery risks

| # | Risk | Mitigation |
|---|---|---|
| 1 | The founder's available hours are lower than the plan needs | Keep all four scenarios. Restate the target after Phase 2 and once availability is known |
| 2 | Neither voice candidate is good enough on dish names or interruptions | Test both early. Keep the custom pipeline as the fallback (commercial E-2) |
| 3 | The pilot waits on a restaurant, registration, the legal review or a carrier | Use the latest practical start dates in J2 |
| 4 | The pilot grows before the first restaurant is stable | The expansion rules in I3 |
| 5 | M3's payment failure handling takes longer than estimated | It is the least certain estimate. Developer testing first, then one restaurant, with full refunds before partial |
| 6 | The pilot's own workload leaves no time to build M3 | At 15 hours a week it does (G4). Slow the rollout, or delay M3, deliberately |
| 7 | Scope grows during the build | This document is the boundary. A new capability is a proposal to the owner, not a change made on the way (AGENTS.md) |

### J6. Founder actions with a date attached

None is authorized by this document.

| Action | By when |
|---|---|
| Authorize Phase 2 | Before any architecture work |
| State the weekly availability | Before a target date is set |
| Authorize cloud provisioning for development | The start of implementation |
| Authorize testing of the voice candidates, and the device purchase | Early in M1 |
| Engage a lawyer | About nine weeks before the intended first real order |
| Authorize outreach to choose the first pilot restaurant | About eight weeks before |
| Authorize the provider account, registration and the Telnyx questions | About five weeks before |
| Authorize a Helcim account, its test account and the Helcim questions | Before the design of M3 is committed |

## Remaining decisions

No product scope question is open.

| Item | Status |
|---|---|
| The owner's weekly availability (S-21) | Unconfirmed, by the owner's decision. All four scenarios are kept, and no date is committed |
| The authorizations in J2 and J6, including Phase 2 itself | Each is separate, and none is given here |
| The first pilot restaurant (S-23) | Unselected. The criteria are approved |
| The provisional numbers in Section I | Approved as a direction. Phase 2 and the pilot may adjust them |
| Phase 1B customer validation | Deferred. It runs alongside development, and does not block Phase 2 |

## Readiness for Phase 2

- The scope of each milestone is decided, with the requirement for every capability cited.
- The order of development is set out, with the earliest working order at step 2.
- Phase 2 can design M1 and M2. Telephone behaviour, the voice provider, messaging isolation, consent support, forwarding, fallback and device alerting are designed provisionally, on the assumptions in J2.
- Phase 2 keeps M3's payment handling in view without designing it fully.
- Phase 2 takes account of the consideration in J4.
- Phase 2 will replace the estimates in Section G with estimates based on a design.

## Closure

Phase 1F was closed on 2026-12-20 under the owner's authorization, after the final focused review and its targeted corrections, PF-01 to PF-13, which are recorded in [the review file](../../reviews/2026-12-19-requirements-groups-a-b-c.md). A final targeted consistency check found no material product blocker.

**Phase 1 product planning is complete**, with Phase 1B customer validation explicitly deferred. Phase 2 has not started and needs the owner's authorization.
