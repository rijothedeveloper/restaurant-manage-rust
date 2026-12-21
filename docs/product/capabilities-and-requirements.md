# Product capabilities and functional requirements

Status: Phase 1C closed on 2026-12-19. All ten capability groups, A to J, are written and decided by the owner, with some details still marked proposed. Three points left open at closure were decided by the owner on 2026-12-19, when Phase 1D was authorized: free-text special instructions (E4), allergy escalation timings (B7) and the telephone allergy question (B7). Further owner decisions made on 2026-12-19 during Phase 1D are recorded in A1, A2, A5, B7, C1, C2, C5, C7, C8, C9, C10, C11, D3, D5, D9, D10, E2, E3, E4, E6, E7, ER3, F2, F3, F4, F5, F9, F10, F11, F15, H4, I5, J3, J8, X2 and X4.

Phase 1D, user journeys and business workflows, was closed on 2026-12-19 after its consolidated review. The corrections from that review, JR-01 to JR-20, are applied here and recorded in the review file.

Phase 1F was closed on 2026-12-20. Its scope decisions are applied here: B1, B3, B7, D2, D4, H3, I8, J4, J5 and J7. The release in which each capability is delivered, and the launch preconditions by milestone, are set out in [mvp-scope-and-delivery-plan.md](mvp-scope-and-delivery-plan.md). Phase 1 product planning is complete, with Phase 1B customer validation deferred.

- Five review rounds were carried out on 2026-12-19, ending with a final consolidated review. The record is in [reviews/2026-12-19-requirements-groups-a-b-c.md](../../reviews/2026-12-19-requirements-groups-a-b-c.md).
- The "Phase 1C summary" lists the MVP, later capabilities, remaining proposals, provisional thresholds and open items by phase.
- The Phase 1D journeys are in [user-journeys-and-workflows.md](user-journeys-and-workflows.md). Phase 1E has not started.

## How to read this document

| Label | Meaning |
|---|---|
| **Decided** | Confirmed by the owner |
| **Provisional** | The behaviour is confirmed by the owner; the number in it is untested and may change |
| **Proposed** | A recommendation awaiting the owner's confirmation. Not approved |
| **Deferred** | Outside the first release by the owner's decision |
| **To verify** | Depends on a law, a provider or hardware, and is unverified |

- Customer research is deferred. These requirements rest on unvalidated assumptions (see [customer-problems-and-value.md](customer-problems-and-value.md)).
- "MVP" and "first release" mean the same thing in this document. The owner has confirmed the core MVP capabilities (see "MVP direction"). Phase 1F evaluates effort, viability and simplification, and preserves the confirmed core unless the owner approves a change.
- Confirmed strategy, positioning and payment policy are in [vision-and-objectives.md](vision-and-objectives.md).
- This document states what the product must do. It makes no technical design decisions.
- The aim is a reliable, commercially useful product that one founder can build and support. An edge case does not justify a new feature, workflow, timer or setting unless safety or reliability requires it.

## Terms

**Decided.** These words are used with one meaning throughout.

| Term | Meaning |
|---|---|
| Customer confirmation | The customer agrees to the proposed order |
| Accepted | LogicShades has successfully accepted the order on the restaurant's behalf |
| Acknowledged | Restaurant staff have seen the order |
| Business hours | When the restaurant is open to customers |
| Ordering hours | When new orders may be accepted |
| Service period | One continuous restaurant operating interval, such as lunch or dinner |
| Business day | The restaurant's complete operating day, in its local time. It may consist of several service periods and may extend beyond midnight |
| Callback request | A record that a customer wants the restaurant to call them. Never an order |
| Verified staff number | A telephone destination that reaches restaurant staff and bypasses the AI. It may be an existing mobile number, an extension or another verified direct route |

Rules for the business day, all decided:

- An overnight service period belongs to the business day on which it began. For example, with lunch from 11 am to 2:30 pm and dinner from 5 pm to 1 am, an order placed at 12:30 am during that dinner service belongs to the previous business day.
- Temporary rush settings reset after the relevant service period.
- An item sold out for the day stays unavailable through all service periods of that business day.
- Existing orders stay operational across service-period and business-day boundaries.
- The same definitions apply to reporting, availability, escalation and reconciliation.
- Time zone and daylight-saving detail is left to technical design.

## Capability groups

**Decided.** Numbers refer to the owner's list of 25 candidates.

| Group | Covers | Working priority |
|---|---|---|
| A. Platform foundation | Restaurant onboarding and management (1), users and roles (2), subscription and billing (22), platform administration (23), channel controls (24) | First release, kept minimal |
| B. Menu, hours, availability and restaurant knowledge | Menu and availability (3) | First release |
| C. Orders and the order screen | Order management (12), standalone order acceptance screen (13), order status messages from (20) | First release |
| D. Conversations | AI phone (4), missed-call SMS (5), SMS ordering (6), WhatsApp (7), website chat (9), Facebook and Instagram (10) | Phone: first release. Missed-call SMS recovery and SMS ordering: first expansion. WhatsApp, website chat, social: future |
| E. Web ordering | Direct online ordering (8), QR code ordering (11) | First release: basic web and QR ordering are owner-confirmed MVP capabilities |
| F. Payments | Payment processing and refunds (15), sales tax and payment-related pricing | First release: pay at pickup and Helcim online payment, both owner-confirmed. Payment links, Square payments, Stripe and in-person terminals: later |
| G. Catering | Catering inquiries and ordering (16) | Inquiry capture: first release. Catering ordering: future |
| H. POS integration and native POS | Existing POS integrations (14), native POS, kitchen display and hardware (25) | First release: standalone ordering and manual POS entry. Square integration: first expansion. Toast, Clover, native POS and hardware: deferred or future |
| I. Customers and growth | Customer management (17), loyalty and promotions (18), reviews and reputation (19), marketing messages from (20) | First release: minimum order-level customer information and consent. Feedback and review requests: first expansion. Loyalty, promotions and marketing: future |
| J. Reporting | Reporting and analytics (21) | First release: four owner reports, a CSV export and two administrator views. Analytics: future |

## MVP direction

**Decided** by the owner on 2026-12-19. This supersedes the earlier working assumption, including the earlier classification of web ordering as a first expansion.

Core product capabilities:

- **A.** AI telephone answering and ordering.
- **B.** Basic direct web and QR ordering.
- **C.** A shared standalone restaurant order screen.

Supporting capabilities: restaurant onboarding; menu and availability management; order management; transactional SMS notifications; catering inquiry capture; basic reporting; restaurant administration.

Payments in the MVP: pay at pickup, and online payment through Helcim. Each restaurant chooses pay at pickup only, online payment only, or both. Helcim is optional for each restaurant; the integration is a confirmed MVP capability.

Shape of the MVP:

- Pickup only.
- Assisted onboarding, a basic owner-facing menu editor, staff availability controls, and single-location pilot restaurants.
- For a restaurant with an existing POS and no integration, a manual single-line POS payment workflow (H4).
- One restaurant order screen; one ordering status indicator; one callback list inside the order screen; one eligibility rule; one order lifecycle; sensible defaults; minimal staff interaction.

Phase 1F set the delivery sequence in [mvp-scope-and-delivery-plan.md](mvp-scope-and-delivery-plan.md): an internal demonstration, an operational pilot on pay at pickup, and the complete commercial MVP with Helcim. It preserves every confirmed capability.

**First expansion:** missed-call SMS recovery, alongside conversational SMS ordering; Square API integration, starting with one-way menu and availability synchronization from Square; secure payment links for telephone orders; automated feedback and review requests.

**Delivery sequence to evaluate in Phase 1F.** Decided as something to evaluate, not as the plan:

- **Initial pilot:** AI telephone ordering; web and QR ordering; the shared order screen; pay at pickup; transactional notifications; basic operational reporting; catering inquiry capture; and the manual existing-POS payment workflow.
- **Subsequent pilot stage:** Helcim online payments; refunds; payment reconciliation; and the remaining commercial MVP capabilities.
- **Commercial MVP:** every confirmed capability. The sequence does not remove Helcim from it.

The four-month target in [vision-and-objectives.md](vision-and-objectives.md) is a planning objective to be reassessed in Phase 1F. It is not a delivery date.

**Deferred:** delivery; advanced menu management tools; multi-location management; inventory management; automated subscription billing; scheduled ordering; AI-assisted and Manual channel modes; Manager and Support roles; automatic POS price synchronization; a comprehensive tax engine; retained audio recordings and transcripts; Stripe; in-person Helcim terminals; table-specific QR codes and dine-in features; and the future capabilities listed in E11.

## Launch preconditions

**Decided.** Each must be verified before launch. All are **to verify**: nothing here has been checked against the law or a provider's current terms. Section I7 of [mvp-scope-and-delivery-plan.md](mvp-scope-and-delivery-plan.md) assigns each to the first real pilot order or to online payment activation, with the responsible party and the evidence required.

- AI disclosure to callers.
- Recording and transcription, including what the AI and telephony providers do with call audio.
- Messaging consent, opt-outs and communication preferences, including ongoing consent, its wording and its evidence (C8).
- Carrier registration for business text messages.
- Data retention periods, data ownership, and access and deletion requests.
- Sales tax treatment, including combination meals and the relevant food categories. A single location tax rate and a taxable-item setting must not be assumed to cover every California restaurant.
- Accessibility requirements that apply to a public ordering page.
- For online payment: the card data security self-assessment that applies, and the restaurant's merchant account terms.
- California marketplace facilitator rules, and the ordering-agency relationship between LogicShades and each restaurant.
- Legal responsibility for collecting, reporting and remitting sales tax, verified by a professional.
- Restaurant food safety procedures for allergies, and the associated legal responsibilities.
- No-show and refund policies applied to prepaid orders (F10).

## Group A. Platform foundation

### A1. Restaurants and locations

- **Decided:**
  - Onboarding is assisted and done manually by LogicShades.
  - Pilot restaurants have one location.
  - No user or device of one restaurant can see or change another restaurant's data.
  - Onboarding includes price and tax verification against the restaurant's existing POS (B2).
  - Onboarding includes conversation tests. Critical ordering and safety scenarios must pass before automatic order acceptance is enabled (D9).
  - The telephone answering mode is set during onboarding where it depends on the restaurant's carrier (D2).
  - Onboarding includes a short practical staff walkthrough covering: receiving and acknowledging orders; marking orders Ready and Collected; payment at pickup; prepaid orders; pausing and resuming ordering; allergy warnings; callback requests; connectivity failures; and device takeover. It is given to staff and to the owner. It also covers the owner's acknowledgement when the kitchen device is unavailable (A2), and raising the preparation estimate during a rush before using a routine pause, where appropriate. An immediate pause for a genuine safety or operational problem is never discouraged.
  - Onboarding follows a simple documented checklist. It includes the staff walkthrough and the owner's confirmation of the price and tax comparison.
  - The prerequisites that apply to a channel are verified before that channel goes live.
  - A failed optional capability does not unnecessarily block an otherwise valid deployment.
  - No separate onboarding management system is built.
- **Proposed:**
  - A location has a name, address, time zone, contact phone, business hours and ordering hours, and a verified staff number where one is used (D3).
  - The checklist covers: profile, hours, menu, price and tax verification, restaurant knowledge, phone setup, conversation tests, owner account, order screen device, the POS payment workflow the restaurant will use, with its verification (H4), and a test order.

### A2. Roles and the shared order screen

- **Decided:**
  - Three roles: Restaurant Owner, Restaurant Staff and LogicShades Administrator.
  - The Owner can do everything for their own restaurant, including account settings, menu, hours, channels, restaurant knowledge, devices and refunds.
  - Staff have no individual accounts. They work on an authorized shared device, and routine actions are attributed to that device.
  - Routine staff actions are: acknowledge, set the pickup time, mark ready and collected, cancel with a reason, flag an allergy on an order, mark items sold out and restore them, set the rush level, pause and resume new orders, record callback outcomes, and record that a payment was collected externally (F4).
  - The owner authorizes a device and can revoke it. A device works only for its own restaurant and location.
  - **Working through an internet outage.** Decided by the owner on 2026-12-19.
    - The restaurant owner can sign in through a mobile browser and manage live orders.
    - An authorized second device using mobile data can be made the primary alert device by hand.
    - A location has only one primary alert device at a time, and the order screen shows clearly which device receives alerts.
    - All existing permissions and safety checks are preserved.
    - The same order action is never applied twice across devices.
    - A device takeover never silently resumes paused ordering.
    - An optional authorized backup device can be set up at onboarding. The owner designates the primary alert device.
  - **The owner's acknowledgement when the primary alert device is unavailable.**
    - The owner is shown a prominent warning.
    - An acknowledgement stops escalation only after the owner explicitly confirms that the kitchen has actually received the order.
    - Viewing an order remotely does not count as kitchen acknowledgement.
    - If the kitchen cannot be reached, the existing escalation, customer warning and resolution workflow continue (C7).
    - An owner who is physically operating the restaurant can use the device takeover above.
    - Not introduced: automatic device switching, offline synchronization, native mobile applications and store hubs.
  - Sensitive actions, including refunds and account settings, require the owner to authenticate individually. Elevated access ends when the owner-only operation is finished.
  - Every action is authorized on the server for the restaurant, location and role or device.
  - Changes to users, devices, channel settings, menus and anything financial are recorded with who or which device, when, and what changed. LogicShades access to a restaurant's data is recorded.
  - Order screen readiness is judged on the location's primary alert device. A newly designated primary alert device completes the audible readiness check before it counts as ready (ER3).
  - Staff can correct an accidental status change (C10).

### A3. Channel modes and switches

- **Decided:**
  - Channels and business capabilities are each controllable independently, by LogicShades and by the restaurant owner. The most restrictive applicable setting wins.
  - The owner sets a channel to one of three modes: Disabled, Information only, or Automated. AI-assisted and Manual modes are deferred.
  - What a channel actually does at any moment is decided only by the channel state rule (ER1).
- **Proposed:**
  - LogicShades sets which capabilities a location has subscribed to, and can restrict a channel or capability for one location or the whole platform.
  - The only first-release setting the owner changes for the phone channel is the channel mode above. The answering mode is set at onboarding (D2), and there is no separate switch for callback capture (C5).

### A4. Pauses and the ordering status banner

- **Decided:**
  - **One banner.** The order screen shows a single ordering status banner. When ordering is unavailable it shows the reason.
  - **Manual pause.** Staff or the owner pause new orders for 15, 30 or 60 minutes, or until manually resumed. A timed pause expires at the selected time. An indefinite pause remains until explicitly cleared.
  - **Safety pause.** Set automatically at the 2-minute escalation step (C7). It remains until explicitly cleared by authorized restaurant personnel.
  - **Resume ordering.** The action is available whenever a pause can be cleared. Staff can resume when acknowledging the final outstanding order, or later through the banner.
  - The owner can clear a pause remotely only when the order screen is ready (ER3).
  - Clearing one pause never clears another pause or any unrelated restriction.
  - While a pause applies, existing orders stay visible and operational, and questions are still answered where the channel allows.
  - No additional reminder timers are attached to pauses.
  - Three things are kept distinct:

    | | Set by | Effect on orders not yet accepted | Cleared by |
    |---|---|---|---|
    | Routine pause | Staff or the owner | New checkouts stop. Open web checkouts expire (F5). A telephone order the customer had just validly confirmed is honoured where operationally possible (C1) | The timer, or staff or the owner |
    | Safety pause | The system, at the 2-minute step (C7) | Nothing further is accepted | Authorized restaurant personnel, explicitly |
    | Emergency closure | The owner | Overrides acceptance of anything not already validly accepted (C1) | The owner, explicitly |
- **Decided:** each pause is recorded when set and when cleared, with who or what did it.

### A5. Subscription, billing and usage

- **Decided:**
  - Billing is manual in the first release, outside the product.
  - Usage is tracked from the first day.
  - Capabilities are sold individually, per location.
  - Pricing is not final; $149 per location per month is a discovery placeholder. No unlimited-usage promise.
  - Restaurant suspension and offboarding follow a documented checklist. It covers: outstanding orders; callback requests; refunds; financial exceptions; data export; the safe removal of telephone forwarding; device revocation; and payment-provider access. An authorized way to resolve outstanding financial obligations is preserved during offboarding. No additional system is introduced for it.
- **Proposed:** a subscription record lists a location's capabilities, the agreed price and the start date.

### A6. LogicShades platform administration

- **Decided:**
  - Restaurant owners and staff remain responsible for normal order operations.
  - An administrator never acknowledges an order or marks one ready on a restaurant's behalf.
  - An administrator may cancel an order only in exceptional cases, with the restaurant's authorization, a recorded reason and an audit trail.
  - An administrator may help maintain a menu when the owner explicitly authorizes it, fully audited.
  - Administrator access is restricted to the information needed to support a restaurant, and every use of a support view is recorded (X2).
  - The administrator can create a restaurant, set entitlements, apply or lift platform restrictions, see usage per location, and see any location where an order is unacknowledged or ordering is not open. Approved by the owner on 2026-12-19, within these limits:
    - access is limited to the information necessary for support;
    - restaurant data isolation is preserved;
    - authorized administrative actions are recorded;
    - the administrator has no unrestricted authority over a restaurant's orders, payments or refunds.

## Group B. Menu, hours, availability and restaurant knowledge

### B1. Menu

- **Decided:**
  - LogicShades assists with initial menu entry during onboarding.
  - After onboarding the owner maintains the menu and restaurant knowledge through a basic owner-facing menu editor.
  - The menu supports: categories and items; alternative item names; size and portion variants; required and optional modifier groups with selection limits; paid add-ons; spice levels; dietary attributes provided by the restaurant; descriptions approved by the restaurant; optional item photographs; preparation times where relevant; temporary sold-out status; and category-level availability schedules.
  - Prices, tax and totals come from the system. The AI never calculates or alters them.
  - The AI offers only items that are on the menu and available.
  - A material menu change needs recorded verification by the owner (D9).
- **Deferred:** advanced menu management tools; inventory management, ingredient stock tracking, recipe costing and purchasing.
  - One menu and one set of prices for each location, across every supported ordering channel. The existing availability, approved discount and tax rules are preserved. There is no channel-specific pricing in the MVP. Decided by the owner on 2026-12-20.
- **Deferred:** an item's own preparation time. The location's preparation estimate and the rush controls are used (C6).
- **Proposed:** a price change is recorded with who made it and when.

### B2. Price integrity

- **Decided:**
  - The customer hears the total before confirming (C1).
  - After acceptance the agreed total is preserved: item prices, modifiers, taxes, fees and total stay as accepted even when the menu changes.
  - The customer pays the accepted total. It is never silently increased.
  - The accepted total is displayed prominently on the order screen.
  - During onboarding, representative orders are compared with the restaurant's existing POS, covering item prices, modifiers, add-ons, combination meals, taxes, fees and rounding.
  - The comparison must agree exactly, to the cent, for every supported pricing scenario.
  - A discrepancy is investigated and resolved before automatic acceptance is enabled for the affected scenario.
  - Price verification is required again after a relevant menu, price or tax change.
  - The price displayed is the restaurant's verified regular card price. A genuine cash discount is disclosed before the customer confirms, and is applied by the restaurant at pickup (F7).
  - Where a pricing arrangement cannot be represented reliably, the affected order goes to restaurant staff before acceptance.
- **Deferred:** automatic POS price synchronization; a comprehensive tax engine.
- **Proposed:**
  - A "supported pricing scenario" is a kind of order that passed the onboarding comparison for that restaurant. Anything else is unsupported until verified.
  - When the owner saves a price or tax change, the editor asks the owner to confirm that the POS charges the same.

### B3. Taxes and fees

- **Decided:**
  - The restaurant declares and approves its tax configuration for each location.
  - LogicShades applies the configured treatment, and validates representative transactions against the restaurant's POS during onboarding.
  - LogicShades does not provide tax advice.
  - Applicable tax treatment and legal responsibility for collection, reporting and remittance are subject to professional verification (see Launch preconditions).
  - Tax and fees are calculated by the system before the customer confirms, and preserved with the accepted order. The AI never calculates them.
  - Tax is never calculated silently for an unsupported scenario.
  - No service fees, packaging fees, convenience fees or card surcharges in the MVP (F1).
  - No generic tax engine is designed.
- **Minimum tax capabilities.** Approved by the owner on 2026-12-20 for the operational pilot, subject to the verification requirements above:
  1. a tax rate for each restaurant location;
  2. taxable and non-taxable items;
  3. modifiers taxed as their item is;
  4. additive tax, added to the price;
  5. orders that mix taxable and non-taxable items;
  6. rounding that reconciles with the restaurant's POS to the cent.
- An unsupported tax situation never results in an automatically accepted order with an incorrect total.
- With online payment: optional tips, which are never taxed by LogicShades. Tax adjustments on refunds stay the restaurant's responsibility (F9).
- **Proposed**, only where a restaurant needs it: tax-inclusive pricing. A combination meal is taxed as the restaurant declares for that item.
- **Proposed** treatment of unsupported scenarios: where an item or category cannot be represented within these capabilities, it is marked during onboarding as needing staff. An order containing it is not accepted automatically and goes to staff (C4). This is the "supported pricing scenario" test in ER2.

### B4. Hours

- **Decided:**
  - Business hours, ordering hours, service period and business day have the meanings in Terms.
  - Category-level availability schedules, for lunch specials, breakfast menus, dinner menus and similar offerings. Schedules for individual items are deferred.
  - A category's availability is evaluated at the expected pickup time.
  - An order is not accepted automatically when its expected pickup time falls outside business hours.
  - Closing a service period never cancels an order. Accepted orders stay active until resolved.
- **Proposed:**
  - Business hours and ordering hours are weekly, per location, in the location's time zone. Ordering hours can end before business hours do.
  - A dated exception for a named date, either closed or special hours, takes precedence over the weekly schedule.

### B5. Item availability

- **Decided:**
  - Staff can mark an item sold out for the day and restore it.
  - An item sold out for the day stays unavailable across lunch and dinner, and resets for the next business day unless otherwise specified.
  - When a caller asks for an unavailable item, the AI offers available alternatives. It substitutes only after the customer agrees, and never silently. An unavailable item does not close the channel.
  - An accepted order is not changed when an item sells out afterwards.
  - **When part of a prepaid order cannot be fulfilled.** Items are never substituted silently, and an agreed price is never changed. Staff contact the customer, and one of two things follows:
    - with the customer's agreement, the rest of the order is fulfilled, and the refund owed is completed by the owner through the existing refund workflow (F9);
    - or the order is cancelled for a restaurant-related reason, which refunds it in full (C11).
- **Proposed:** when an accepted order can no longer be fulfilled, staff contact the customer and cancel it with the reason "item unavailable" (C11).

### B6. Restaurant knowledge

- **Decided:**
  - The AI answers from structured restaurant information and questions and answers approved by the owner.
  - The AI never invents menu items, prices, ingredients, opening hours, promotions or restaurant policies.
  - When information is unavailable, the AI says so and offers a handoff to a person (C5).
  - A vector database or advanced retrieval architecture is not assumed to be necessary.
- **Proposed:**
  - Structured information covers address, directions, parking, business hours, payment methods accepted, pickup instructions, whether catering is offered, and that delivery is not offered.
  - Prices, hours and availability are always taken from the system, never from the question-and-answer list.

### B7. Allergies and special requests

- **Decided:**
  - The AI never guarantees that a dish is safe for someone with an allergy, never guarantees an allergy accommodation, and never assumes the kitchen has made one.
  - When a customer identifies an allergy or asks for an allergy-related accommodation, the AI explains that restaurant staff must confirm suitability, offers a transfer, captures a callback request if staff are unavailable, and does not automatically accept the affected order.
  - Dietary preferences are distinguished from allergy-related safety questions.
  - Restaurant-approved structured modifiers and preparation preferences are preferred to free text.
  - Ordinary preparation preferences can be recorded as kitchen notes.
    - **Confirmed** by the owner on 2026-12-20 for telephone orders, with limits (interface design, section 5): one short, customer-confirmed note for the order, of preparation or packaging preferences, such as "no onions" or "sauce on the side". Where a preference applies to one dish, the note names the dish and the quantity. The complete note is read back before confirmation, and the AI asks when the dish meant is unclear. No note is stored for each item in M1 to M3. A configured modifier is used wherever one applies. A note never introduces a chargeable extra, overrides availability or a restriction, bypasses a required choice or allergy handling, authorizes a substitution, or alters system behaviour. Anything needing staff judgement, a price change or allergy handling follows the existing workflow. The web restrictions in E4 are unchanged.
  - Allergy safety never relies exclusively on the AI, on keyword detection, on a disclaimer, or on staff noticing an ordinary note.
  - **Flag allergy.** Authorized restaurant staff have a "Flag allergy" action on an order. It raises the same allergy warning as every other route.
  - **An unresolved allergy warning:**
    - is prominently visible with the order;
    - alerts restaurant staff;
    - alerts the restaurant owner if it stays unresolved;
    - requires staff intervention before preparation proceeds or the affected order is handed over;
    - reuses the existing alert, repeat and owner escalation timings (C7). No additional timer is introduced unless demonstrably necessary.
  - **The telephone allergy question.** Before the final confirmation of every telephone food order, the AI explicitly asks whether anyone has a food allergy.
    - It does not ask twice when the customer has already answered explicitly during the conversation.
    - An affirmative or uncertain answer follows the allergy handoff or callback workflow above.
    - Silence is never taken to mean no.
    - The question applies to food ordering. It is not asked on an ordinary information call or an order-status inquiry.
  - **An allergy disclosed after the order was accepted** is a high-priority operational safety exception:
    - the AI clearly tells the customer that the restaurant has not confirmed an allergy accommodation;
    - kitchen staff are notified immediately;
    - the warning is attached to the order when the order is reliably identified;
    - staff must review the warning before the order can be marked Ready;
    - if the order is already Ready when the allergy is reported, staff are alerted immediately and must review the warning before the order is collected;
    - the AI offers a transfer or a callback.
  - An order must be reliably associated with the customer interaction before any order-specific information is disclosed or any change is applied. If the order cannot be reliably identified, the matter is escalated to staff without exposing another customer's information.
  - An accepted order is not silently modified or cancelled because of an allergy disclosure.
  - The handling of an allergy reported after the order was collected is documented, subject to appropriate professional safety review before launch.
  - Allergy scenarios are part of the mandatory onboarding and pilot safety checks (D9).
  - Restaurant food safety procedures and the associated legal responsibilities are subject to professional verification before launch.
  - **Reporting a safety concern.** An unverified caller can report a safety concern without being given any information about an order. Staff receive the concern even when the order cannot immediately be identified. An order is never changed or cancelled automatically because of an unverified request.
  - **Resolving an allergy warning.** A warning is resolved only by one explicit staff action, in which staff confirm that the concern has been reviewed and appropriately resolved. The responsible device or user, the time and the outcome are recorded. A routine acknowledgement does not clear a warning, and neither does opening a callback request. No additional approval system is introduced.
  - An order counts as reliably identified in the conversation or checkout that placed it. In a later conversation, the verification in D4 applies.
  - An ambiguous allergy-related request, one that could be either a preference or a safety matter, is routed to human review before acceptance. Decided by the owner on 2026-12-19 for the working requirements.
  - Approved by the owner on 2026-12-20:
    - The entire affected order is subject to the safety hold.
    - Menu attributes and kitchen notes are never safety guarantees. A dietary attribute is relayed as the restaurant's own statement.
    - Allergy and safety notes are displayed prominently with the order.
    - There is no automatic acceptance and no payment for an unresolved allergy concern raised before acceptance.
    - An identified safety warning requires explicit staff resolution before the affected preparation or handover can proceed.
    - The urgent reporting procedure for a concern raised after collection is preserved.
- **Decided** by the owner on 2026-12-20: a kitchen note cannot add anything that has a price.

## Channel state and eligibility

**Decided:** this section is the single authority for what a channel does and whether an order can be taken. Other sections refer to it and do not restate it.

### ER1. Channel state

**Decided.** A channel is in exactly one of three states. The first matching row applies.

| State | When | What the AI does |
|---|---|---|
| **Disabled** | A platform restriction applies; or the subscription is inactive; or the restaurant has disabled the channel; or the location has disabled the channel | Nothing. The restaurant handles calls itself. For calls still being forwarded, see D3 |
| **Information only** | Answering is enabled, and any of: the owner set Information only; outside ordering hours; a manual pause; a safety pause; the order screen is not ready; the restaurant is temporarily unable to accept orders; or, for the telephone channel, the restaurant takes online payment only and has not permitted pay-at-pickup telephone orders (F3) | Answers questions. Takes no orders. Offers a transfer or a callback request where C5 allows |
| **Automatic ordering** | The owner set Automated and none of the above applies | Takes orders under ER2 |

The ordering status banner (A4) shows the current state and, when ordering is unavailable, the reason.

### ER2. Order eligibility

**Decided.** In the Automatic ordering state, an order is accepted automatically when all of these hold:

1. Every item and modifier choice is on the menu and available, and its category is available at the expected pickup time.
2. The expected pickup time falls within business hours.
3. The order is within the restaurant's automatic acceptance limit.
4. It is not a catering request. Catering always follows the inquiry workflow, whatever its value.
5. It involves no allergy-related request, and no special instruction that needs human review (B7, E4).
6. It uses only supported pricing and tax scenarios (B2, B3).
7. A pickup name and a contact telephone number have been collected (C3).
8. No other unpaid order from the same contact number is open at the same location in the current service period (C12).
9. For an unpaid web or QR order, the mobile number has been verified (E6).

An unavailable item leads to an offer of alternatives (B5), not to a refusal of the order.

### ER3. Order screen readiness

- **Decided:**
  - The order screen is ready when the opening readiness check has been done and the device has been in contact with the system within the last 60 seconds. (**Provisional** value; this is the only connectivity threshold.)
  - **The opening readiness check.** One audible readiness check is required in each service period before automatic ordering becomes available: the primary alert device plays its order alert, and staff confirm they heard it. Staff can do it before ordering hours begin.
  - Restaurant information and access to existing orders stay available, where appropriate, before the check is done.
  - A previously checked device that reconnects during the same service period does not need another check.
  - A newly designated primary alert device must complete the audible check (A2).
  - A device takeover or a reconnection never silently removes an existing manual pause or safety pause.
  - There is one primary alert device for each location.
  - The owner is alerted once for each outage occurrence, when the screen is not ready during ordering hours. Repeated alerts are avoided while connectivity is unstable.
  - Readiness is shown by a simple visual indication on the order screen.
  - There are no other connectivity timers and no device-monitoring features. No additional timers are introduced.
  - Technical reliability is validated in the architecture and testing phases.
- **To verify in the architecture or hardware evaluation:** whether the chosen device can sound an alert when asleep, locked or muted, and whether orders already shown stay visible when the connection drops.

## Group C. Orders and the order screen

The lifecycle applies to every ordering channel, present and future, wherever it fits. It is written for pickup.

### C1. Order lifecycle

**Decided.** Automatic acceptance is the preferred workflow. The customer never waits on the phone for staff approval.

Taking the order:

1. Collect the customer's order.
2. Validate items, modifiers and availability.
3. Collect the pickup name and relevant contact details.
4. Calculate prices, taxes and applicable fees.
5. Communicate the complete order summary.
6. Communicate the total and the estimated pickup time.
7. Obtain explicit customer confirmation.
8. Revalidate pricing, availability, timing and eligibility.
9. Automatically accept an eligible order.
10. Communicate the accepted order number.

Fulfilling the order:

11. The restaurant receives the order with an audible and visual notification.
12. Staff acknowledge the order and confirm or update the pickup time.
13. Staff mark the order as ready.
14. Staff mark the order as collected, which completes it.

Customer notifications during fulfilment are listed once, in C9.

On a telephone food order, the AI asks the allergy question before step 7 (B7). On web and QR, the allergy question is part of checkout (E4).

Between customer confirmation and acceptance:

- An order exists only after step 9 succeeds. The customer is never told an order is placed before then.
- For an order paid online, payment is taken and verified before acceptance is finalized, and the kitchen receives the order only when payment and acceptance are both established (F5).
- Once the customer has explicitly confirmed a valid order, processing continues even if the call disconnects.
  - **Clarified** by the owner on 2026-12-20, provisionally (decision D-28 in [the data design](../database/domain-and-data-design.md)): for an order that needs no online payment first, including pay at pickup, processing continues for at most 120 seconds from the first valid confirmation the backend received. A retry does not restart that time. At or beyond it, a confirmation that has not produced an order expires, the expiry is recorded, and telling the customer is attempted through a permitted channel. An order already accepted stays accepted. The customer may review and confirm again. This never extends the telephone grace period and never overrides a safety, eligibility or emergency closure rule. Online payment checkouts keep their own validity rules (F5).
- A normal ordering cutoff or a routine manual pause that takes effect immediately after a valid telephone confirmation does not void it. The confirmation is honoured where operationally possible. A web payment form that has been opened is not an accepted order, and a pause expires it (F5).
- These are never bypassed: a safety pause; an order screen that is not ready; an emergency restaurant closure; an unavailable item; an invalid price; any other critical eligibility restriction.
- If acceptance fails, the customer is told the outcome through an available permitted channel, with a fallback (C9).
- Reconfirmation is needed only when the quoted price, the order contents or the preparation commitment actually changes. The clock advancing during the conversation is not a change.
- The quoted pickup estimate is preserved where feasible.

**Emergency closure.** Decided by the owner on 2026-12-19.

- The owner can declare an emergency closure, which takes effect immediately.
- Staff can immediately pause new orders. A pause set from the order screen is treated as routine.
- Existing accepted orders remain visible and require explicit resolution.
- Affected customers are contacted through the approved channels.
- The financial correction and refund requirements are preserved (F9).
- An emergency closure overrides acceptance of any order that has not already been validly accepted.
- The owner explicitly ends an emergency closure, once the restaurant is operationally ready.
- Reopening does not automatically clear any other active pause or safety restriction. The existing readiness checks still apply (ER3, A4).

### C2. Order statuses

**Decided.**

| Status | Set by | Meaning |
|---|---|---|
| Accepted | System | LogicShades has accepted the order on the restaurant's behalf |
| Acknowledged | Restaurant staff | Staff have seen the order. It does not prove cooking has started |
| Ready | Restaurant staff | The food is ready for pickup |
| Collected | Restaurant staff | The customer has it; the order is complete |
| Cancelled | Restaurant staff or owner, with a reason. Exceptionally a LogicShades administrator (A6) | The order will not be fulfilled |

- An order can be cancelled from any status before Collected.
- No order changes status automatically after acceptance. No accepted order is silently cancelled, expired or classified as uncollected.
- **Direct collection.** Staff can mark an Acknowledged order Collected without first marking it Ready, when the customer is already present.
  - The applicable payment checks are preserved, and so are unresolved allergy warnings and safety restrictions (B7).
  - The actual collection time is recorded. No Ready time is created.
  - No Ready message is sent, and no pickup reminder follows.
  - Reports handle the missing Ready event correctly (J3).

### C3. What an order needs

- **Decided:**
  - A pickup name is required.
  - A contact telephone number is required for every accepted telephone, web and QR order. If a caller's number is withheld, the AI asks for one.
  - MVP fulfilment is ASAP pickup only: the pickup time is the current estimate. Scheduled pickup is deferred, and a request for a later pickup time is routed to restaurant staff.
  - Changes to an accepted order are routed to restaurant staff. The AI does not change an accepted order.
  - Each restaurant sets its automatic acceptance limit, based on order value. The same definition of order value applies to telephone, web and QR orders: the food subtotal, as in J1.
- **Proposed:**
  - When a request is not supported, the AI says so plainly and offers a transfer or a callback request. This covers a chosen pickup time, an order for another day, delivery, and a change to an accepted order.
- **Known limitation:** an accepted order cannot be edited in the MVP. If staff agree a change with the customer by phone, the order screen still shows the original items and total.

### C4. When an order cannot be accepted

**Decided.** The AI always states plainly whether an order has been placed.

| Cause | What happens |
|---|---|
| An item is unavailable | The AI offers alternatives and continues the order |
| The price, contents or preparation commitment changed before acceptance | The AI explains the change and asks for confirmation again |
| An allergy-related request, a large order, a catering request, or an unsupported pricing scenario | The AI explains the limitation and offers a transfer or a callback request (C5) |
| Acceptance fails after the customer confirmed | The customer is told no order was placed, by the permitted channel, with a fallback (C9) |

**Proposed:**

| Cause | What happens |
|---|---|
| A category is not available at the expected pickup time | The AI says when it is available and continues with the rest of the order |
| The channel is in the Information only state | The AI says it cannot take orders right now, answers questions, and offers a transfer or a callback request where C5 allows |
| The expected pickup time falls outside business hours | The AI says the order cannot be ready before closing, and offers a transfer or a callback request |

### C5. Transfers and callback requests

- **Decided:**
  - A transfer goes to the verified staff number. Call routing never loops back to the AI.
  - A customer is never directed along a telephone route that returns to the AI, and is never told that staff can be reached immediately when they cannot.
  - A connected order screen does not establish that staff can answer a telephone call.
  - Before attempting a transfer, the AI offers to take callback details in case the transfer fails. The customer is not forced to give them. A voicemail answering a transfer is not treated as successful human contact (D3).
  - If a transfer fails or is unavailable, the AI offers a callback and obtains the customer's agreement.
  - Callback capture is available whenever the system is operational and the customer agrees. There is no separate switch for it in the first release.
  - A callback is never promised unless the request can be recorded and delivered to restaurant staff. When neither a transfer nor a callback is available, D3 applies.
  - No specific callback time is promised unless the restaurant has committed to one.
  - A callback request holds: customer name, callback number, reason, requested items, quantities, modifiers, relevant customer notes, requested timing, and the time of the request.
  - The order details in a callback request are unconfirmed. They are clearly distinguished from an accepted order, and create no order and no financial commitment.
  - Callback requests appear in one list on the existing order screen.
  - A callback request carrying a potential food order alerts staff immediately, repeats after one minute, and alerts the owner at two minutes only if nobody has opened the request. It reuses the timings in C7.
    - It never sets a safety pause.
    - It stays visible until it is resolved.
    - The order screen makes it unmistakable that it is an inquiry and that no order has been accepted.
  - Any other callback request gives a simple notification when it arrives. An ordinary information request raises no alert.
  - **A request about an existing order** — an allergy or other safety report, a change request or a cancellation request — gets immediate staff attention through the same alert and escalation.
    - A safety report about an existing order stays actionable when new ordering is paused or unavailable.
    - Staff receive it even when the order cannot immediately be identified (B7).
    - An order is never changed or cancelled automatically on an unverified request.
    - Opening the request never resolves an allergy warning (B7).
  - Opening a callback request marks it as seen and stops the repeated alerts. Seen and resolved are separate conditions.
  - An unresolved request stays visible until staff record an outcome.
  - A request received outside ordering hours becomes actionable at the next opening.
  - A catering inquiry keeps its existing simple notification (G5).
  - A callback request never triggers an ordering safety pause.
  - An order-related callback is not promised during an operational outage unless there is a reliable path for the restaurant to receive it.
  - A callback can be taken outside ordering hours, for the next opening. Existing callback requests are preserved. Catering inquiries stay separate (G5).
  - Manual order creation by staff is not built in the MVP. A converted callback follows the restaurant's existing sales process, including at a restaurant without a POS.
  - A converted callback never silently bypasses an online-payment-only policy. An exception requires the restaurant's explicit authorization, or the customer is directed to an eligible prepaid checkout.
  - **Standing authorization.** For an online-payment-only restaurant, the owner may choose whether staff can accept manually confirmed callback orders for payment at pickup. The choice is recorded during onboarding and is disabled by default.
    - It applies only to explicitly confirmed callback conversions. It does not change the ordinary telephone or web payment policies (F3).
    - An inquiry is never converted into an order automatically.
    - Staff resolve an allergy or other special requirement before agreeing to fulfil the order.
    - A customer is not sent back through a checkout that would reject the same unresolved condition.
    - Where the exception is not available, staff explain the available alternatives or decline the request.
  - A callback conversion is recorded separately from orders processed by LogicShades.
  - Staff record an outcome: Contacted, Converted, Unreachable, Duplicate or No longer required. Staff may optionally record the value of a converted order, for reporting.
  - A converted callback is reported as a converted inquiry, never as an accepted order.
  - Large orders and catering requests are callback requests with that reason. Catering requests stay visible until they have an outcome.
  - Callback and inquiry capture is allowed in the Information only state when operationally available.
  - This stays lightweight. It is not a CRM and not a staff messaging system.
- **Proposed:**
  - The number given to a customer for reaching the restaurant is the restaurant's public number in Staff-first, and the verified staff number in AI-first.

### C6. Preparation time and rush control

**Decided.**

- The order screen has a control with these options: Normal, Busy, Very busy, Custom preparation time, and Pause new orders.
- The restaurant defines the preparation time for each level.
- A change applies to orders accepted after it is made, on every enabled channel.
- Pickup times already given to customers stay as they are unless staff adjust them explicitly.
- Temporary rush settings reset after each service period.
- No predictive or AI-calculated preparation times.
- "Pause new orders" is the manual pause in A4.

### C7. Acknowledgement and escalation

**Decided**, with **provisional** timings counted from acceptance:

| When | What happens |
|---|---|
| Immediately | Audible and visual notification on the order screen |
| After 1 minute | The notification repeats |
| After 2 minutes | The restaurant owner is alerted, and the safety pause is set (A4) |
| After 5 minutes, or half the originally quoted preparation time, whichever is earlier | The customer receives the unacknowledged-order warning (C9) |

- The 2-minute escalation is a business rule about unacknowledged orders. It is separate from order screen readiness (ER3).
- The provisional 2-minute automatic safety pause is retained for the pilot. The pilot measures the number of automatic pauses, their duration, the number of affected locations, and the time until ordering resumes. Existing operational records and reporting are used, and no other dashboard is introduced (J8). The threshold is reassessed using pilot evidence.
- The customer is never told that an accepted order is unconfirmed. The warning uses wording such as: "Your order has been received, but the kitchen has not yet acknowledged it. Please wait for an updated pickup time before travelling to the restaurant."
- Internal escalation continues until restaurant staff or the owner resolve the order, by acknowledging or cancelling it.
- The customer is told the eventual outcome through an available permitted channel.
- A customer who received the warning is told when staff acknowledge the order (C9). No other text is sent on acknowledgement.
- When staff acknowledge, they can set or adjust the preparation time in the same action.
- No automated outbound voice calls in the first release.

**Owner escalation.** Approved by the owner on 2026-12-19.

- A text message is the primary way the owner is alerted.
- Unresolved alerts stay visible on the order screen.
- A failed text never counts as acknowledgement or resolution.
- No other notification platform is introduced in the MVP.
- When the primary alert device is unavailable, the owner's acknowledgement follows A2.

### C8. Consent and communication preferences

**Decided.** Revised by the owner on 2026-12-19. The wording a customer hears or reads is not legally approved, and is verified before the pilot.

- The AI introduces itself as an AI assistant at the beginning of the call.
- **Direction.** Ongoing consent for order texts, held separately for each restaurant, is the preferred product direction. It is subject to provider and legal verification. Per-order consent is retained as the pilot fallback, where its own consent process has been verified. There is one consent mechanism, and the two differ only in the scope the customer is asked to agree to. Two independent consent systems are not built.
- **Giving consent.** The customer gives explicit consent covering the current order and future orders from the named restaurant. Silence or an unclear answer is never consent. A customer can decline and still order.
- Consent is held independently for each restaurant, and communication preferences are specific to each restaurant.
- These purposes are kept separate, and one never implies another: transactional order notifications; verification codes; missed-call recovery; and marketing. Marketing is outside the MVP. Consent for order texts is never used for marketing, loyalty, promotions or review requests.
- Verifying a telephone number does not itself establish consent to receive texts.
- Caller ID alone never establishes a customer's identity, ownership of a telephone number, or authorization to reuse a consent.
- A message is never sent automatically simply because an incoming number matches a stored record.
- **Reusing a consent.** The conditions under which a stored consent may be reused without asking again are established during provider and legal verification. Where ongoing consent cannot be reliably established, the approved per-order consent process is used. Where neither method is approved, ordering continues through a workflow without optional text notifications.
- Mandatory customer accounts and additional telephone verification steps are not introduced solely to support persistent consent, without further approval.
- Previous consent history, previous orders and customer details are never disclosed to an unverified caller.
- **Confirmation.** An appropriate consent confirmation is sent where one is required. It is not sent twice where the provider already sends one. It is separate from order acceptance, and never implies that an order was accepted.
- **Opt-out.** An opt-out is respected immediately. Declining texts for the current order is distinguished from withdrawing ongoing consent. An unqualified request to stop texts is treated as an opt-out. A food order is never cancelled because of one (D5).
- **Re-subscription.** Only a valid re-subscription initiated by the customer restores an opted-out number. Permission is not requested while an opt-out for that number at that restaurant remains active, and a verbal yes never overrides a recorded provider opt-out (D5).
- **Expiry.** Ongoing consent lapses after twelve months without an order from that number at that restaurant. This is a **provisional** product policy only. It is not assumed to solve reassigned or deactivated numbers, which are investigated together with the safeguards a provider supports.
- **Evidence.** Sufficient evidence of consent is kept, without audio recording, permanent transcripts, customer accounts or a CRM.
- **When texts are unavailable.** The private order page and the other approved alternatives are preserved. The AI uses neutral wording: it says that text updates are unavailable for that number and how the customer can restore them, without disclosing any consent or opt-out history. It gives the information verbally, and an eligible order is still completed without optional texts. Text delivery is never promised when eligibility is unknown. A reply the provider already sends to an opt-out is not duplicated. Anything urgent is flagged on the order screen for staff to call the customer, provided a usable callback number exists.
- A verification code never silently bypasses a provider's or a customer's opt-out (E6).
- The customer's choice applies to every notification in C9.

**Proposed** detail. Not approved.

- Candidate conditions for reusing a consent, to be put to provider and legal verification: the number was verified by a one-time code in that web checkout; or the call arrives from the contact number the customer confirms, with a spoken notice of where updates will go and how to decline. Neither is approved. Until one is, the customer is asked on each order.
- The consent record holds: the restaurant; the telephone number; the status and scope; when it was given; the channel; the wording version; and the opt-out and re-subscription history.

**To verify, in Phase 1E and before the pilot.** What the sources say is summarized in D10.

Legal:

- The spoken and written consent wording.
- Whether a structured record of verbal consent, without audio, is sufficient evidence.
- California requirements, which have not been read.
- The FCC's consent revocation rules. A final rule took effect on 2026-11-25, and a further proposal on a shorter deadline and a "revoke all" method is open. Neither has been read in full.
- Reassigned and deactivated numbers.
- The conditions under which a stored consent may be reused without asking again, and whether not repeating the question discloses anything about a number.
- Whether a verification code may be sent after an opt-out, and whether any order message may be sent without this consent. Neither is assumed.

Provider:

- Whether verbal consent is acceptable for a platform's users. Twilio's policy requires a platform to make its customers obtain "prior express written consent"; Telnyx's guide accepts verbal consent with a spoken disclosure.
- The disclosures that must be spoken when consent is asked, and how long they make the call.
- Whether the provider sends the consent confirmation and the opt-out replies itself, and whether they can be changed.
- The scope of an opt-out; whether opt-out state can be read; whether an opt-out given verbally can be added to the provider's block.
- Whether the provider supplies deactivated numbers.
- Registration for each restaurant, its lead time and its cost.

### C9. Customer notifications

**Decided.** This is the only list of customer notification events. Each is sent at most once per order, except a pickup delay, which can recur. A failed SMS never blocks or cancels an order.

| Notification | Sent when | If SMS is not permitted or fails |
|---|---|---|
| Order acceptance | The order is accepted. Carries the order reference, the total and the estimated pickup time. For telephone, web and QR orders | Nothing further. If the call ended before the order number was given, the order is flagged for staff: the customer may not know it was placed |
| Pickup delay | The revised estimate is at least 10 minutes later than the last estimate communicated to the customer. Delays are measured cumulatively against that estimate, so several smaller delays cannot build up unannounced | Flagged for staff to call |
| Ready for pickup | Staff mark the order Ready | Nothing further |
| Pickup reminder | 30 minutes after the order was marked Ready, if it is still Ready. One only | Nothing further |
| Failed order acceptance | The customer confirmed, acceptance failed, and the customer is no longer on the call | Flagged for staff to call |
| Unacknowledged-order warning | The time in C7 passes with the order still unacknowledged | Flagged for staff and the owner to call |
| Acknowledgement after a warning | Staff acknowledge an order whose customer had received the unacknowledged-order warning. Says the kitchen has the order, with the pickup time | Nothing further. Staff and the owner were already flagged to call |
| Cancellation | An accepted order is cancelled, other than as a duplicate, a test or a no-show | Flagged for staff to call, unless staff cancelled while speaking to the customer |
| No-show policy outcome | A prepaid order is closed as Not collected. States the outcome under the restaurant's policy | The status is on the customer's private page (E7) |
| Payment outcome | A payment could not be completed, or a payment was reversed or refunded (F5, F9) | The status is on the customer's private page (E7). A financial exception is visible to the restaurant owner when follow-up is necessary (F5) |

- Several messages with essentially the same information are not sent. The acceptance text replaces the earlier dropped-call follow-up.
- Automatic acceptance and staff acknowledgement stay distinct. The acceptance text never says that staff have seen the order.
- A consent confirmation is a separate message from the acceptance text (C8).
- A duplicate or test cancellation sends no routine cancellation notification. An unpaid no-show needs no cancellation text and no staff call by default.
- Where money is concerned, a refund that is owed, one that has been initiated and one that has been confirmed are clearly distinguished. Genuine financial and payment notifications are preserved, and so are the consent and opt-out requirements (C8).
- A call that staff are required to make is shown on the relevant order. An outstanding safety or financial obligation is never cleared silently when an order closes.
- No text is sent merely because staff acknowledge an order. Acknowledgement stays visible on the private order page (E7).
- A normal successful order needs only two texts: the acceptance text and the Ready text. A separately required consent confirmation is not counted.
- Two notifications describing the same event are never sent.
- The Ready, cancellation, reminder and applicable financial notifications are preserved, and so are the escalation and safety rules in C7.

For a web order, the private page (E7) always shows the same information, whether or not SMS is permitted. That includes a checkout that produced no accepted order.

The reminder is not sent after collection, cancellation or a status correction, and never causes an order to be classified as uncollected.

### C10. Corrections and unresolved items

- **Decided:**
  - Simple behaviour is defined for accidental status changes, an accidental Ready, cancellation confirmation, an incorrectly recorded collection, and unresolved orders at the end of a service period.
  - When staff reverse an incorrect Ready status after the customer has been notified, the order screen visibly prompts staff to contact the customer.
  - A forgotten Collected action is an operational exception for restaurant staff. It is not a financial exception (F9).
  - Unresolved callback requests are flagged at the end of a service period.
  - **Accidental status changes.** Ready may return to Acknowledged. Collected may return to its actual preceding status.
    - Each correction is recorded, with the responsible user or device.
    - A correction never automatically reverses or repeats a payment, and never automatically repeats a customer notification.
    - The actual payment history is preserved.
    - Cancellation remains final (C11).
  - Unresolved orders, callback requests and operational exceptions stay visible until they are resolved. At the end of a service period they are marked as unresolved. There is no separate shift-close workflow.

### C11. Cancellations

**Decided.**

- Cancellation carries a recorded reason: item unavailable; restaurant unable to fulfil; unexpected restaurant closure; restaurant operational failure; customer asked; not collected; duplicate; or test.
- The first four are restaurant-related reasons. For a prepaid order they trigger the full financial correction in F9.
- A customer-requested cancellation and a genuine no-show are subject to the restaurant's policy (F9, F10).
- An uncollected order is closed by staff with the reason "Not collected", and is separately identifiable in reporting.
- A cancellation and a refund are separate records, and refunding never changes the order's status.
- A cancelled prepaid order stays flagged until its financial outcome is resolved. It never disappears without one.
- A cancellation is irreversible. It requires an explicit confirmation that shows its financial consequences.
- Staff can cancel for the approved restaurant-related reasons. The safeguards are the financial consequence warning, the confirmation, the recorded reason, the audit history and the notification to the owner. No second approval system is introduced.
- An order should be marked Not collected only after the appropriate pickup opportunity has passed, normally at the close of service.
- A customer who arrives after an order was closed as Not collected is served at the restaurant's discretion, through its own sales process. The finalized cancellation is not reopened. For a prepaid order, the owner decides whether a refund is due (F10).
- Refunds and reversals are specified in F9.

### C12. Existing orders, duplicates and unpaid orders

**Decided.** These rules apply to telephone, web and every future ordering channel. How they are implemented is left to architecture.

- **Privacy.** The existence, contents or reference of an existing order is never revealed to an unverified customer. The AI does not ask a caller whether they mean an order that is already open.
- **Identity.** A matching telephone number never establishes who a customer is.
- Three situations are kept apart:
  - **A technical retry** is a repeated submission of the same customer confirmation, including a retry caused by a network interruption, a browser refresh, a timeout or a repeated request. It produces the same accepted order and never creates another.
  - **An intentional additional order** is a separate customer confirmation, even when its contents are identical. Matching telephone numbers and order contents alone never determine a duplicate.
  - **A potentially suspicious repeated unpaid order** is directed to staff, without telling the customer why.
- **The unpaid-order safeguard.** A further unpaid order from the same contact number, at the same location and in the current service period, while an earlier one is still open, is not accepted automatically. It goes to staff through a transfer or a callback request.
- On the web, the customer is given neutral wording that discloses neither the existence of another order nor why the safeguard applied. They are offered eligible online payment or a staff callback, which follows the existing callback workflow (C5). Another accepted order is never created automatically.
- An unresolved order from an earlier service period never prevents a customer from ordering again.
- No automated customer blacklists and no complex fraud prevention.

## Group D. Conversations

Covers AI conversations, telephone ordering, human handoff, replies to order texts, language, and the planned messaging channels. Reviewed on 2026-12-19 and revised with the owner's decisions.

### D1. What the AI does in a conversation

- **Decided:**
  - The AI supports: restaurant information and FAQs; menu inquiries; pickup ordering; required modifier selection; item availability; order status inquiries; the current estimated preparation time; catering inquiry capture; callback requests; and requests for human assistance.
  - A caller can: interrupt the AI; correct a misunderstood item; change quantities before confirmation; remove items before confirmation; ask for the current order summary; ask for the running total; and request a human at any time.
  - When more than one menu item matches a request, the AI asks which one. It never guesses. For example, a customer asks for chicken biryani where the menu has both Hyderabadi chicken biryani and boneless chicken biryani.
  - After three consecutive unsuccessful attempts to understand the same request, the AI offers human assistance or a callback.
  - A caller who explicitly asks for a human is not made to go through failed attempts first.
  - The AI uses authoritative restaurant information only (B6).
  - Prices, taxes, totals, availability and order acceptance are controlled by the business system (B1, ER2).
  - The allergy handling in B7 and the automatic acceptance rules in ER2 and C1 apply unchanged. That includes the allergy question asked before the final confirmation of every telephone food order.
  - Not in the first release: AI upselling, personalized recommendations, repeat-order suggestions and telephone payment collection.
- **Proposed:**
  - The AI declines anything outside the list above politely.
  - It asks for a required choice the customer has not given, and never assumes a default.
  - It ends a call politely when the caller is abusive or the call is plainly not about the restaurant.

### D2. Telephone answering modes

- **Decided:**
  - A restaurant uses one of three answering modes:
    - **Staff-first.** The restaurant's existing telephone rings first. Busy or unanswered calls are forwarded to the LogicShades AI. This is the recommended default for the initial pilots.
    - **AI-first.** The LogicShades AI answers incoming calls immediately. Customers can ask for human assistance.
    - **Disabled.** The restaurant handles calls normally.
  - AI-first is deferred to the first expansion. Decided by the owner on 2026-12-20. Staff-first is the only active commercial answering mode during the initial pilot.
  - The restaurant's existing public telephone number is preserved wherever technically feasible.
  - No complex telephone routing system.
  - Where the mode depends on configuration at the restaurant's telephone carrier, setting it is part of onboarding. An immediate in-application mode change is not assumed to be possible with every provider.
  - The restaurant's own line uses its carrier's call forwarding, and the number stays with the restaurant. The owner can then turn forwarding off at the carrier without LogicShades. Approved by the owner on 2026-12-19, subject to carrier verification (D10).
- **Proposed:** the answering mode decides who answers first. What the AI does once it answers is decided separately by the channel state (ER1).

### D3. Human transfers, reliability and fallback

- **Decided:**
  - **Staff-first:** a separate human transfer destination is recommended but optional, provided callback handling is available.
  - **AI-first:** a verified human transfer destination is required before activation.
  - The destination is the verified staff number (see Terms). It may be an existing mobile number, an extension or another verified direct route. A separate paid telephone line is not required unnecessarily.
  - Circular telephone forwarding is prevented.
  - Before attempting a transfer, the AI offers to take callback details in case the transfer fails. The customer is not forced to give them.
  - A voicemail answering a transfer is not automatically treated as successful human contact.
  - If a transfer is unavailable or fails, a callback is offered when the system can reliably capture it (C5).
  - When neither a transfer nor a callback is available, the AI:
    - clearly explains that staff cannot currently be reached;
    - asks the caller to try again shortly;
    - does not promise a callback;
    - does not claim an order has been placed when none was accepted;
    - leaves any existing accepted order as it is.
  - Restaurant telephone providers are not assumed to support identical functionality. Provider-specific behaviour is verified during technical design and at onboarding (D10).
  - No voicemail functionality is built in the first release.
  - Where a restaurant has no reliable transfer destination, callback requests are preferred to transfers.
- **Decided** behaviour for each situation. Approved by the owner on 2026-12-19, where consistent with earlier decisions. Items marked "to verify" stay open:

| Situation | Expected behaviour |
|---|---|
| The restaurant's line is busy | Staff-first: the call is forwarded to the AI. AI-first: not applicable, the AI answers |
| The restaurant does not answer | Staff-first: the call is forwarded to the AI after the carrier's no-answer interval |
| Several callers at once | Each caller is answered separately by the AI. What a caller hears if the AI cannot take another call is to verify |
| The line already has voicemail | In Staff-first, voicemail that picks up before forwarding must be turned off or re-ordered at the carrier. This is checked at onboarding. If it cannot be done, Staff-first is not offered to that restaurant |
| Call forwarding is unsupported or unavailable | Checked at onboarding, before go-live. The restaurant is offered a mode its carrier supports, or the phone channel is not enabled |
| The AI fails before answering | The call goes to the verified staff number where one exists. Otherwise what the caller hears is to verify |
| The AI fails after answering | The call is passed to the verified staff number where possible. No order exists unless it was already accepted. C1 and C9 apply to an order the customer had already confirmed |
| A human transfer fails, or is answered by voicemail | The callback details taken before the transfer stand as a callback request. If none were taken and the caller is still on the line, the AI offers a callback |
| The caller disconnects | Before customer confirmation: nothing is created, and the call is recorded as abandoned. After customer confirmation: processing continues (C1). After acceptance: the acceptance text applies, or the order is flagged for staff (C9) |
| The telephony provider has an outage | Staff-first: the restaurant's phone still rings; unanswered calls are not picked up by the AI. AI-first: the owner turns forwarding off at the carrier. LogicShades notifies affected owners |
| Caller ID is missing or unreliable | The AI asks for a contact number and confirms it. Caller ID alone is never treated as proof of who is calling (D4) |
| The channel is Disabled while forwarding is still in place | A forwarded call goes to the verified staff number where one exists. Otherwise the call is declined, and what the caller hears is to verify. A lasting Disabled setting means removing forwarding at the carrier |

- **Proposed** rules:
  - The verified staff number must be a route that does not forward to the AI. This is confirmed at onboarding with a test transfer.
  - A restaurant in Staff-first with no verified staff number has no transfers. A request for a person becomes a callback request.

### D4. Order status inquiries

- **Decided:**
  - A customer can ask by telephone, read-only: whether the order has been accepted; whether the kitchen has acknowledged it; whether it is ready; and the expected pickup time.
  - The AI never reveals the existence, contents or reference of an existing order to an unverified caller (C12).
  - Basic verification uses the order reference and matching customer telephone information. Displayed caller ID is not relied on by itself.
  - A customer without an order reference is transferred to staff or offered a callback.
  - If verification fails, the AI offers human assistance and discloses no order information.
  - The capability is limited to active orders and the status information needed.
  - The AI does not modify, cancel or refund an accepted order.
  - The order number must match the contact number on the order, either the number the customer is calling from or one they state.
  - A safety concern can be reported without verifying or disclosing an existing order (B7).
  - Telephone order status is delivered in the commercial MVP, not in the operational pilot. Decided by the owner on 2026-12-20. The private tracking page is available in the pilot (E7).
  - A verified customer can obtain read-only order status and pickup information while new ordering is paused or outside ordering hours, where the telephone information service remains available. All verification, privacy and non-disclosure requirements apply. A fully disabled telephone channel stays disabled. Decided by the owner on 2026-12-20.

### D5. Replies to order notifications

- **Decided:**
  - SMS interaction is limited to four cases: opt-out requests; supported re-subscription requests; HELP requests; and unsupported replies.
  - Provider-managed messaging behaviour is respected, and duplicate automatic responses are avoided.
  - A clear request to stop messages is recognized, including one written in ordinary language.
  - A food order is never cancelled automatically because of an SMS unsubscribe.
  - An opt-out takes effect immediately in the product, whatever period the law allows (C8).
  - Particular care is taken with the word CANCEL, which messaging providers may treat as an opt-out. If a CANCEL message cannot receive an appropriate clarification through the provider, the associated active order is flagged for staff attention where it can be identified.
  - An unsupported reply gets a single response explaining how to contact the restaurant, where messaging permission allows.
  - Customers are never told that staff will read a reply. There is no staff messaging inbox.
  - Communication preferences are specific to each restaurant. One restaurant's opt-out must not unnecessarily affect unrelated restaurants.
  - Phase 1E evaluates a separate messaging profile for each restaurant as well as a sending number for each restaurant. It investigates opt-out isolation, verification codes, registration requirements, recurring costs, and the fallback when a verification message cannot be delivered. No provider is selected yet. Documentation read as an input is summarized in D10.
- **Proposed:**
  - The response to a stop request that may have been meant as an order cancellation says that messages have stopped, that the order is not cancelled, and how to reach the restaurant.
  - After an opt-out, the remaining notifications for an active order follow the "SMS not permitted" column in C9.

### D6. Language

- **Decided:**
  - English is the initial supported language.
  - Common restaurant dish names, alternative names and pronunciation variations are supported, for example Murgh Makhani and Butter Chicken, Chicken Dum Biryani, Paneer Tikka Masala, Chicken 65 and Masala Dosa.
  - Pronunciation support is not multilingual conversation support.
  - Spanish, Hindi and other languages are future candidates, based on customer demand.
  - No multilingual management system is built now.
- **Proposed:** alternative names and pronunciations are entered with the menu item (B1) and checked in the onboarding tests (D9).
- **To verify:** how reliably the chosen speech provider recognizes the pilot menus' dish names (D10).

### D7. Missed-call SMS recovery

- **Decided:**
  - Missed-call SMS recovery moves to the first expansion, alongside conversational SMS ordering. It remains an important planned capability.
  - Transactional order notifications (C9) stay in the first release.
  - Five situations are distinguished:

| Situation | In the first release |
|---|---|
| A call missed by restaurant staff but answered by the AI | Not a missed call. Handled as a normal conversation |
| A call abandoned before reaching LogicShades | Not visible to LogicShades. Nothing happens |
| A call disconnected during the AI conversation, before customer confirmation | Recorded as abandoned. No follow-up |
| A call disconnected after customer confirmation | Processing continues, and C9 applies |
| A call missed because of a technical failure | Recorded in the metrics (D9). No follow-up |

  - SMS recovery is initiated only when the call event, the customer's contact information and messaging permission are all available.
  - SMS recovery never creates a duplicate order.

### D8. Future communication channels

- **Decided:**
  - The long-term capability map keeps conversational SMS, missed-call SMS recovery, WhatsApp ordering, website chat, Facebook Messenger and Instagram messaging.
  - Shared conversation behaviour stays consistent across channels wherever appropriate, with channel-specific differences recognized.
  - These are documented at a high level only. No generalized communication framework and no provider abstractions are designed in Phase 1C.
- **Proposed:** each channel uses the conversation behaviour in D1, the lifecycle in C1 and the eligibility rule, and is specified when it is scheduled.

### D9. Accuracy, verification and operating metrics

- **Decided, accuracy:**
  - Pilot accuracy is evaluated through controlled onboarding test calls, ordering errors reported by the restaurant, ordering errors reported by customers, and manual feedback during the pilot.
  - Incorrect orders cannot always be identified from call outcomes, and the product does not claim to.
  - No AI quality-management platform is built.
  - A simple manual process is used for reporting AI errors. No system is built for it.
- **Decided, onboarding tests:**
  - The tests pass when they show: correct item identification; correct quantities; required modifiers asked for and recorded; correct pricing; an accurate order read-back; successful order submission; and appropriate handling of unsupported requests.
  - Critical ordering and safety scenarios must pass before automatic order acceptance is enabled. Allergy scenarios are part of the mandatory onboarding and pilot safety checks.
- **Decided, menu changes:**
  - Recorded verification is required for a material menu change: a new item, a new category, a new modifier group, or a significant change to an item's name or pronunciation.
  - Verification is a lightweight reminder and the owner's confirmation. It does not automatically block a menu from being published.
  - An ordinary description edit needs no telephone test.
  - A price change is covered by price verification (B2).
- **Decided, metrics:**
  - Basic operational metrics are captured per restaurant: calls reaching LogicShades; calls answered by the AI; calls resulting in accepted orders; information-only calls; catering inquiries; human transfer attempts and outcomes; callback requests; abandoned conversations; failed conversations; AI conversation duration; estimated operating cost; and order value captured through the AI.
  - Calls answered in AI-first are distinguished from calls forwarded after staff did not answer.
  - Not every AI-taken order is claimed as incremental or recovered revenue.
  - Metrics come from structured call summaries (X2). Detailed reporting design belongs to Group J.
- **Proposed:**
  - The critical scenarios are: a standard order with required modifiers; an order with a sold-out item; the allergy question answered no, answered yes, and left unanswered; an allergy mention after acceptance; a request the AI cannot handle; and a request for a person.
  - LogicShades runs the onboarding tests. After a material menu change the owner makes one test call and confirms it.

### D10. Provider verification list

**Decided:** these are verified during technical design, in Phase 1E where they affect cost, and at each onboarding where they depend on the restaurant's own carrier. Provider-specific technical decisions are deferred. Nothing here has been checked.

Telephone:

- Forwarding on busy and on no answer from the restaurant's existing line, and how it interacts with voicemail.
- Conditional call forwarding charges on the restaurant's own telephone bill.
- Whether the caller's number is passed through a forwarded call.
- Human transfer success detection, and voicemail detection during transfers.
- What a caller hears when the AI or the telephony provider is unavailable, or when a forwarded call is declined.
- How many simultaneous calls can be handled, and at what cost.
- Recognition of the pilot menus' dish names by the speech provider.

Messaging:

- STOP, CANCEL, HELP and re-subscription behaviour, and which of these the provider handles itself.
- Customization of automatic unsubscribe responses.
- Messaging profile isolation between restaurants.
- Attribution of incoming replies to the right restaurant.
- SMS delivery failure reporting.
- Behaviour when a text is sent to a landline.

**Provider documentation read as an evaluation input** on 2026-12-19. No provider is selected. Each point is rechecked in Phase 1E.

| Source | What it says |
|---|---|
| Telnyx, opt-out keywords | Stop words are stop, stopall, stop all, unsubscribe, cancel, end and quit, and count only when they are the whole message. Start and unstop opt back in, and must be sent "to the exact same number they opted out from" |
| Telnyx, scope of an opt-out | Per messaging profile: further messages "from numbers on the same messaging profile" to that recipient are not processed. A blocked send returns an error |
| Telnyx, replies and lists | Telnyx sends the automatic replies. Keywords and replies can be customized. Retrieving the opt-out list is described as "coming soon" |
| Telnyx, default replies | To an opt-out: "You have successfully been unsubscribed, you will not receive any more messages from this number. Reply START to re-subscribe." A similar reply confirms a re-subscription |
| Telnyx, verbal consent | Its registration guide gives a verbal script: by providing the number the customer agrees to receive the named kind of texts from the named brand, with message frequency, message and data rates, STOP and HELP, and a statement that the number is not shared. The number is then recorded and a confirmation text is sent. Whether Telnyx or the sender sends that text is not stated |
| Telnyx, registration | For a platform sending for other businesses, "each of your customers needs their own brand". Brand vetting is stated as 1 to 7 business days, and campaign review as 5 to 10. The registration must describe how end users consent. Verbal opt-in is accepted. Opt-in records are kept for at least four years |
| Telnyx, confirmation messages | A campaign supplies opt-in, opt-out and help confirmation messages. The opt-in message names the brand and includes frequency, message and data rates, STOP and HELP |
| Twilio, for comparison | Consent is given "by each recipient to each sender for each message subject", cannot be transferred, and must be provable. Reconfirming is recommended "if a significant amount of time has passed". A one-time verification code is listed as needing prior express consent. Opt-out handling is configured per messaging service. Each customer of a platform has its own brand |
| Twilio, platforms | "You must require those End Users and customers to obtain prior express written consent from any downstream users of your software application or service." Verbal consent is not mentioned. The first message must include "Reply STOP to unsubscribe" or the equivalent |
| FCC, consent revocation | The current rule names the words stop, quit, end, revoke, opt out, cancel and unsubscribe, and allows up to ten business days. A final rule, "Enhancing the Ability of Consumers To Control the Robocalls", took effect on 2026-11-25; its summary says a caller may treat a revocation as applying only to that category of informational messages, and may designate an exclusive way to revoke. A proposed rule published the same day would shorten the time allowed and require a "revoke all" method. Only the summaries were read |
| CTIA Messaging Principles, May 2023 | An informational message needs express consent, which may be given verbally. A recurring programme sends an opt-in confirmation. An opt-in applies only to the sender and campaign it was given for. Consent records are kept, and deactivated numbers are removed from opt-in lists |

Not found in the pages read: whether a platform can remove an opt-out itself; whether an automatic reply can be switched off; how a verification code is treated after an opt-out on Telnyx; and any fees.

## Group E. Direct web and QR ordering

**Decided:** basic direct web ordering and basic QR ordering are owner-confirmed MVP capabilities (2026-12-19). This supersedes their earlier classification as a first expansion. Phase 1F evaluates effort and simplification, and does not remove them without the owner's explicit approval.

Web and QR orders reuse the requirements already recorded: the menu and price integrity (B1, B2); hours and item availability (B4, B5); allergies (B7); the channel state and eligibility rule (ER1 to ER3); the order lifecycle and statuses (C1, C2); callback requests (C5); consent and notifications (C8, C9); cancellations (C11); and existing-order, duplicate and unpaid-order rules (C12).

### E1. The ordering page

- **Decided:**
  - Each restaurant location has a unique ordering address hosted by LogicShades, for example `order.logicshades.us/spice-garden`.
  - The page shows the restaurant's name, logo, an optional cover image, address, contact information, business hours, current ordering availability and the estimated preparation time.
  - A restaurant can add an "Order Online" button to its existing website that links to this page.
  - The ordering experience is mobile-first and responsive.
  - Each ordering page is the restaurant's own. There is no LogicShades directory of restaurants and no search across restaurants.
  - Not in the MVP: a website builder, an advanced theme editor, a custom-domain system, and an embedded ordering widget.
- **Proposed:** the address does not change once issued.

### E2. Menu browsing

- **Decided:**
  - The page provides: category navigation; basic text search; item names and descriptions; optional item photographs; prices; variants; required and optional modifiers; paid add-ons; dietary attributes where provided; quantity selection; special preparation instructions, given once at checkout and not for each item (E4); sold-out indicators; and category availability.
  - Photographs are optional. An item can be published and sold without one.
  - Image management is kept simple.
  - Not built: advanced search, AI recommendations, image generation and image editing.
- **Proposed:**
  - Search matches item names, alternative names and descriptions.
  - An item has at most one photograph, uploaded by the owner in the menu editor.

### E3. Cart and checkout

- **Decided:**
  - The customer can add, edit and remove items, change quantities and change modifiers, and review the complete cart.
  - The cart shows the subtotal, applicable taxes, applicable fees, the final total and the estimated pickup time.
  - Checkout is as a guest. No account, password, application download or registration is required.
  - Permission for order texts is an optional choice that is not pre-selected. It is separate from acceptance of any general terms, and covers the current order and future orders from the named restaurant (C8).
  - Only the information necessary to fulfil the order is collected.
  - Prices, availability, business hours, preparation time and ordering eligibility are revalidated before an order is accepted.
  - If material information changes, the change is explained and the customer confirms again.
  - An interrupted checkout, a browser refresh or a repeated submission never creates a duplicate order (C12).
  - The state of a previous checkout is recovered through the same authorized checkout session or a valid private link. Previous orders and payments are never exposed on the strength of a matching telephone number alone. Another payment attempt is prevented while a checkout is unresolved (F5).
- **Proposed:**
  - The information collected is: a pickup name, a mobile number, the customer's choice about order texts, which is not pre-selected, and the answer to the allergy question.
  - Pickup is as soon as the order is ready (C3).
  - The cart is kept on the customer's device for a short time, so a refresh does not empty it. There is no recovery across devices.

### E4. Allergy question and special instructions

- **Decided:**
  - The allergy question is mandatory for web and QR checkout, with an explicit Yes or No answer. No is never pre-selected.
  - When the answer is Yes: the order is not accepted automatically; no payment is collected; the page explains that the restaurant must confirm; and the customer is offered a human-assisted callback request containing the unconfirmed cart. The page states clearly that no order has been placed.
  - Restaurant-approved structured modifiers and preparation preferences are preferred.
  - There is one optional free-text field for special instructions, at checkout. There are no free-text fields for individual items.
  - Before the customer submits, the page explains that entering special instructions requires the restaurant's confirmation.
  - Free-text special instructions require human review before automatic acceptance or payment. Decided by the owner on 2026-12-19, replacing a narrower rule.
  - Common preferences are represented through structured menu modifiers wherever practical.
  - The customer is told clearly when a request needs the restaurant's confirmation, and that no order has been placed and nothing has been charged.
  - No separate approval system is introduced. The existing callback workflow is reused (C5).
  - The same safety requirements apply when an allergy is disclosed through special instructions.
  - Safety never relies exclusively on automated detection of allergy-related text, on a disclaimer, or on staff noticing an ordinary note (B7).
- **Proposed:** the special instructions field says that it must not be used for allergies and points to the allergy question.

### E5. Payment

- **Decided:**
  - Pay at pickup and online payment through Helcim are both in the MVP. The Helcim integration is a confirmed MVP capability, and using it is optional for each restaurant.
  - A restaurant chooses one of three configurations: pay at pickup only; pay at pickup and online payment; or online payment only (F3).
  - A restaurant can use web ordering without replacing its existing POS or payment processor.
  - Prepayment is not assumed to remove every no-show or operational risk.
  - The checkout shows the restaurant's no-show and refund policy before an online payment (F10), and any tip separately (F8).

### E6. Mobile number verification

**Decided** for the initial pilot.

- An unpaid web or QR order requires the mobile number to be verified with a one-time code before the order is accepted automatically.
- No additional one-time code is required at checkout for an order that is successfully paid online.
- Verification is independent of marketing consent and of transactional notification preferences. Completing it never enrols a customer in marketing.
- Verification is kept simple, and needs no customer account system.
- An appropriate alternative is provided when verification cannot be completed.
- Customer friction, messaging costs and the reduction in fraudulent orders are evaluated during the pilot.

- When verification cannot be completed, the customer is offered online payment where it is enabled, or a reachable restaurant contact. The contact offered must not lead the customer into a forwarding loop.
- Telephone verification may support the unpaid-order safeguard in C12. It never establishes a customer's identity, and never establishes ongoing permission to send texts, by itself (C8).
- A verification code never silently bypasses a provider's or a customer's opt-out. Where one cannot be sent, the alternative above applies.

A second unpaid order follows C12.

### E7. Order confirmation and tracking

- **Decided:**
  - After acceptance, a confirmation page shows: the order number; the restaurant's name and address; the ordered items; the total; the payment status; the estimated pickup time; the current order status; and the restaurant's contact information.
  - Order tracking is private and needs no customer account. The customer can follow the order through Accepted, Acknowledged, Ready, Collected and Cancelled.
  - Order details are protected from unauthorized access. Customer information is never exposed through predictable order numbers or public addresses.
  - The same private page shows the payment status of a checkout, including where no accepted order exists. It distinguishes a correction that has been initiated from one that has been confirmed, and gives a support reference and contact instructions (F5).
  - Tracking works when the customer declined SMS notifications.
  - The SMS notification lifecycle in C9 is reused.
  - **The private tracking link.** Approved by the owner on 2026-12-19, for web, QR and telephone orders.
    - The confirmation page is also the tracking page, reached through a private link that cannot be guessed. The order number alone gives access to nothing.
    - Eligible acceptance texts carry the link (C9).
    - Access is restricted to the individual checkout or order. Other orders and customer history are never revealed, and unnecessary personal information is avoided.
    - An order whose confirmation was not seen to be viewed is described as "confirmation view unconfirmed". It is never assumed that the customer did not receive the information merely because a viewing was not recorded.
  - **An expired checkout whose payment outcome is unknown** has its own state on the page (F5).
- **Proposed:**
  - The page shows the unacknowledged-order warning when C7 applies.
  - The customer cannot change or cancel an order on the page. It gives the restaurant's contact number.
  - The link stops showing order details after a stated period.

### E8. QR ordering

- **Decided:**
  - QR ordering is in the MVP.
  - Each restaurant has a QR code that links directly to its web ordering page. There is no separate QR ordering system.
  - The owner can download and print the QR code.
  - The QR destination stays the same when menu items, prices or restaurant settings change.
- **Deferred:** table-specific QR codes, dine-in table management, waiter assistance, split billing and pay-at-table.

### E9. Independence and channel controls

- **Decided:**
  - Web ordering is independently usable and independently controllable.
  - A restaurant should eventually be able to buy web ordering only, AI telephone ordering only, or both.
  - LogicShades and the restaurant owner can each disable a supported channel, under the existing rules (A3, ER1).
  - Disabling AI telephone ordering does not disable web ordering.
  - An AI voice service outage does not prevent web ordering when the shared ordering system is healthy.
  - When ordering is temporarily paused, the menu can still be browsed where the restaurant permits it, and the page states clearly whether orders can be placed.
  - An eligible cart above the automatic acceptance limit uses the existing callback workflow, carrying the cart (C5, C3). A catering request uses the inquiry form (G4).
- **Proposed:**
  - The web channel has its own channel mode. Pauses, ordering hours and order screen readiness apply to every channel at the location.
  - When the web channel is Disabled, the page says online ordering is unavailable and gives the restaurant's contact number.

### E10. Shared business functionality

- **Decided:**
  - Every ordering channel uses the same business capabilities: restaurant and location configuration; menu; pricing; taxes; modifiers; item availability; ordering hours; preparation times; eligibility rules; the order lifecycle; payment functionality; customer communication preferences; notifications; the restaurant order screen; and reporting.
  - There is no separate order management for web, QR, telephone or future messaging channels.
  - The originating channel of an order is identified for operational reporting.

### E11. Future capabilities

**Decided:** these are preserved as future expansion candidates and are not automatically in the MVP: missed-call SMS recovery with ordering links; conversational SMS ordering; WhatsApp ordering; social media ordering; customer accounts; saved orders; reordering; loyalty programs; promotions; scheduled pickup; delivery; custom restaurant domains; and advanced restaurant website customization.

### E12. To verify before launch

- Accessibility requirements that apply to a public ordering page.
- The wording and placement of the text-message permission and the privacy notice.
- For mobile number verification, which is decided for the pilot (E6): cost per code, delivery failures, and how a verification text interacts with an opt-out.
- That an unpaid web or QR order depends on text delivery. If verification texts cannot be sent, such an order cannot be accepted, and the alternative in E6 applies.

## Group F. Payments

Decided by the owner on 2026-12-19, except where an item is marked proposed. This group concerns payments by restaurant customers. LogicShades' own subscription billing is separate and is covered by A5.

### F1. Principles

**Decided.**

- Each restaurant that uses Helcim online payments has its own Helcim merchant account.
- Payments flow directly from the customer to the restaurant through the payment processor. LogicShades does not collect, hold or distribute restaurant customer funds.
- LogicShades adds no transaction mark-up in the MVP.
- The opportunity to join Helcim's integration partner revenue-sharing program is preserved. No partnership revenue is assumed until commercial terms are confirmed.
- Payment and order lifecycles are independent.
- Helcim's hosted payment interface is used wherever supported. LogicShades application servers never receive or store raw card numbers or card security codes.
- The AI never collects card numbers or sensitive payment details verbally.
- Not in the MVP: Stripe, in-person payment hardware, a generic payment-provider framework, telephone payment links, and a payment-waiting telephone order workflow.
- No service fees, packaging fees, convenience fees or card surcharges in the MVP.

### F2. What Helcim's documentation says

Read from Helcim's own developer documentation on 2026-12-19. Each item is rechecked during technical design, and unverified hosted checkout behaviour is an integration test requirement.

| Topic | What the documentation says |
|---|---|
| Hosted checkout | HelcimPay.js shows Helcim's payment form inside a frame on the merchant's page. A server call starts each payment with an amount. It supports purchase, pre-authorization and verify, and cannot refund or reverse. Helcim states that card details never touch the merchant's site or server |
| Checkout token | Each server call returns a token that is "a unique value for each payment instance". It "expires after 60 minutes, or once the transaction is processed" |
| Restricting payment methods | A `paymentMethod` setting takes card, bank, or both. The card setting shows card fields. A `digitalWallet` setting turns Google Pay on or off. Two Helcim pages disagree about the default for Google Pay, so it is set explicitly |
| A reference on the payment | The starting call can create an invoice with the payment, and that invoice can carry an invoice number supplied by the integrator. Card transactions can later be listed by invoice number |
| Tips | The invoice created with a payment has a tip amount field. The hosted checkout has no tip field of its own |
| Refund and reverse | A reverse is a full reverse of a purchase or capture that is in an open card batch. A refund applies to a payment in a closed batch and can be full or partial. Batch closing is described in the next row |
| Card batches and settlement | Two official Helcim sources were read on 2026-12-19. The merchant guide says the default for card batches is "5:00 PM in [your account timezone]", that the merchant selects another auto-settlement time from a drop-down for each processing account, and that a batch can be settled by hand at any time except the first. The developer page says a batch closes "at 5PM in your local time, unless auto-settlement has been disabled". **The two disagree** on what happens when auto-settlement is off: the merchant guide says open batches close after 48 hours, and the developer page says after 24 hours. A batch record shows whether it is open or closed, and when it closed. Exact behaviour is subject to provider verification (F15). An earlier version of this row said a configurable time was not documented; that was wrong, because only the developer page had been read |
| Idempotency keys | They apply to the Payment API and are cleared after 5 minutes. The same key with the same content returns the first response; with different content it returns an error |
| Notifications | A `cardTransaction` notification is sent when a card transaction occurs on the merchant account through any Helcim payment tool, for approved and declined payments. It contains only an id and a type. It is signed, and delivery is retried for up to about 10 hours. A separate `terminalCancel` notification concerns payment hardware only |
| Looking up transactions | Card transactions can be listed by invoice number, date, customer code, card token and batch. A transaction shows its status, type, amount, currency, batch and invoice number |
| Chargebacks | $15 per chargeback, debited when the dispute starts and credited back if the merchant wins |
| Partner program | An Integration Partner Program pays a share of Helcim's net revenue on volume processed through the integration, on terms set in a separate addendum |

Corrections to earlier versions of this table: one said notification documentation was found only for payment hardware, and that two pages conflicted on idempotency keys. Both were wrong; the apparent conflict came from pages for a different Helcim API.

Not stated in the documentation read: whether a checkout token can be invalidated early; whether a token can ever be used for more than one payment; any signal that the customer has submitted a payment, as distinct from a result being returned; whether notifications are sent for refunds and reverses, in what order they arrive and whether they repeat; whether a batch's open or closed state can be read; how to establish the outcome of a refund or reverse after a lost response; whether Helcim keeps its fee on a reversed or refunded payment; how a tip is reported; and how long merchant approval takes.

Helcim's token lifetime is a provider limit. It is separate from LogicShades' own checkout validity in F5.

### F3. Payment configurations

**Decided.**

| Configuration | Web and QR orders | Telephone orders |
|---|---|---|
| A. Pay at pickup only | Pay at pickup | Pay at pickup |
| B. Pay at pickup and online payment | The customer chooses | Pay at pickup |
| C. Online payment only | Online payment | Information only, until telephone payment links are available |

- An online-payment-only restriction is never bypassed silently.
- For configuration C, two independent permissions are recorded at onboarding. Each must be explicit:
  1. whether telephone pay-at-pickup orders are permitted;
  2. whether staff may convert eligible callback requests into pay-at-pickup orders (C5). This is disabled by default.
- When direct telephone ordering is unavailable, the AI explains the available ordering methods and gives the restaurant's web ordering address. It offers an order-conversion callback only where staff have an authorized way to fulfil the request. Information, safety reports and support for existing orders are preserved.
- The limitations of disabling both permissions are explained to the restaurant owner.
- The allergy workflow is never bypassed, and a customer is never sent into a repeating checkout failure.
- Telephone payment links are not added to the MVP (F14).
- Web and telephone channel controls stay independent.

**When Helcim is unavailable.** Approved by the owner on 2026-12-19.

- Unavailable online payment paths are disabled.
- Pay at pickup is offered only where it is authorized. Configuration B offers pay at pickup only.
- An online-payment-only restaurant is never silently downgraded. Configuration C shows that online ordering is unavailable and gives the restaurant's contact number.
- Access to existing orders and unresolved financial records is preserved.

### F4. Pay at pickup

- **Decided:**
  - The restaurant collects payment through its existing POS, cash register or payment terminal.
  - These orders are clearly identified as "Pay at pickup". The order screen shows the order reference, the food subtotal, the applicable taxes, the total amount due and the payment status (H4).
  - Staff can record that payment was collected externally, without LogicShades processing a transaction.
  - Four payment situations are distinguished on every order: payment due at pickup; payment collected externally; payment collected online through LogicShades; and a payment outcome requiring investigation.
  - A prepaid order is clearly identified on the order screen, so staff do not charge the customer twice.
  - No cash register or cash drawer management is built.
  - The normal workflow ends with one final action:

    | Situation | Final action |
    |---|---|
    | A prepaid order is handed over | Collected |
    | A pay-at-pickup order is paid and handed over | Paid & Collected |
    | An order is handed over without payment | Payment exception |
    | The customer did not come | Not collected |

  - If a collection was recorded incorrectly, the external payment record can be corrected explicitly. Doing so never affects a real payment.
  - A successful Helcim payment is never inferred from staff marking an order collected.
  - **Payment exception.** When staff select it:
    - the order is Collected, and the external payment requires investigation;
    - the outstanding amount appears in the owner's daily summary and needs-attention list (J4);
    - the owner resolves it as externally paid or as confirmed unpaid, with a reason;
    - it stays separate from payments processed through LogicShades;
    - an ordinary external payment exception is the restaurant's responsibility, and is not escalated to LogicShades.

### F5. Online payment and order acceptance

**Decided.** The MVP uses a single Helcim purchase. Authorization followed by a later capture is not an MVP requirement; it stays a future option for workflows that genuinely need delayed capture.

1. The complete order is validated before payment.
2. A persistent pending order and payment reference are established before payment is initiated.
3. A single purchase is processed through Helcim.
4. The payment outcome is verified independently.
5. Order acceptance is finalized after successful payment and eligibility checks.
6. The accepted order is released to the kitchen.

**Rules.**

- A pending order is not an accepted order. It is never shown to the kitchen and never counted as an order.
- A prepaid order reaches the kitchen only when successful payment and order acceptance are both established.
- **Verification** means LogicShades itself obtains the result from Helcim, and confirms the merchant identity, the transaction type, the amount, the currency and the payment outcome. A result reported by the customer's browser is not relied on. Receipt of a notification alone never establishes a successful payment.
- An unknown payment outcome is never treated automatically as a failed payment.
- An unresolved payment never results in an unverified second charge.
- The MVP's Helcim integration accepts card payments only. Pay-at-pickup options are unchanged.
- A customer is never promised that a charge will disappear immediately.

**Checkout validity.** Two distinct timing rules, both with **provisional** values:

- **Payment-entry validity:** ten minutes from opening the payment checkout. If it expires before the payment is submitted, the checkout must be validated again before payment can proceed.
- **Unknown payment resolution:** five minutes from payment submission. If the outcome is not established in that time, the checkout expires.
- Ordinary menu browsing and cart building are not time-limited.
- An expired checkout never generates a kitchen order, even if its payment succeeds later.
- Payment reconciliation and corrective processing continue independently of checkout expiry, until the payment is resolved.
- When payment-entry validity expires, the visible payment form is removed from the page. Removing it is not assumed to invalidate Helcim's checkout token, so late payments, duplicate payments and unknown outcomes are still handled as set out below.
- Helcim's checkout token lifetime is separate from this business checkout validity.
- No payment submission event is assumed to exist. How reliably payment submission can be detected through Helcim's hosted checkout is **to verify**, and a conservative fallback is defined during technical design.

**Revalidation before acceptance.** Before an order is accepted, these are revalidated: prices and the customer-approved total; item availability; required modifiers; ordering eligibility; the restaurant's operational readiness; the expected pickup time; applicable service hours; and safety restrictions.

- A customer-approved price is never changed silently.
- The distinction in C1 is preserved for telephone orders. A critical restriction is never bypassed.

**When ordering is paused.** Decided by the owner on 2026-12-19. A payment form being opened is not an accepted order.

- New checkouts stop.
- Outstanding web checkouts that have not reached verified payment and valid order acceptance are expired. The visible payment form is removed where possible.
- Unresolved payment attempts continue to be monitored. A payment verified afterwards that cannot result in a valid accepted order is corrected automatically.
- An expired checkout is never reactivated automatically.
- Orders already accepted are preserved.
- An emergency closure overrides acceptance of any order not already validly accepted (C1).

**One payment per order.**

- One accepted order has only one successful payment applied to it.
- Several active payment forms for the same pending checkout are prevented wherever possible. That prevention is never assumed to be sufficient by itself.
- A second successful payment never creates an additional kitchen order.

**Corrective reversals and refunds.** The system makes one automatically in two cases:

- a payment was verified as successful, and it is conclusively established that no valid order exists or can be accepted from that checkout, whatever the cause;
- a verified additional payment is associated with the same checkout, whether or not a valid order already exists.

Before a correction, the system verifies payment ownership, the restaurant, the checkout, the amount, the currency and the transaction status. A transaction is never corrected twice. An unknown outcome stays under reconciliation and is not corrected until it is established. Whether a reversal or a refund is used depends on the transaction's batch status. Every corrective action is recorded and visible to the restaurant owner and the LogicShades administrator, and the customer is notified. Discretionary refunds stay with the restaurant owner (F9).

**Decided** behaviour in each case. Approved by the owner on 2026-12-19, subject to the rules on pauses above and on expired checkouts below:

| Case | What happens |
|---|---|
| The payment is declined | The customer is told, and can try again or, in configuration B, choose pay at pickup. No order exists |
| The payment succeeds and the order is accepted | The customer sees the confirmation, and the kitchen receives the order |
| The payment succeeds, but the order cannot be accepted | A corrective reversal or refund is made. The customer is told that no order was placed and that the charge is being returned |
| A second payment succeeds on the same checkout | It is corrected automatically. The order and its first payment are unaffected |
| Payment-entry validity expires before submission | The customer is asked to review the order again. Nothing has been charged |
| The payment times out, or its outcome is unknown | The checkout shows that the payment is being confirmed. The outcome is checked with Helcim. No other payment can be started from that checkout |
| The outcome is still unknown when the checkout expires | No order is created from that checkout, then or later. If the payment is later found to have succeeded, it is corrected and the customer is told |
| The customer closes the browser during payment | Before the payment is submitted, nothing happens and the pending order lapses. After it is submitted, processing continues without the browser, and the customer is told the outcome through the permitted channel |
| The checkout is submitted more than once | It is a technical retry (C12): one payment and one order |
| A notification arrives, late or on time | It only prompts a check with Helcim. A record changes only from the transaction LogicShades fetches |
| A notification arrives twice, or out of order | It has no further effect |
| A notification concerns a transaction not associated with any LogicShades checkout | It is ignored, unless it was made on the Helcim processing account dedicated to LogicShades online orders. **Amended** by the owner on 2026-12-20 (interface decision I-8): on that account every transaction that cannot be attached to a checkout by its reference is surfaced for review and reconciliation. So is a transaction that carries a LogicShades reference on an unexpected terminal, and any transaction whose terminal cannot be established. It is never attached, settled or returned on amount, currency and timing alone |
| A payment is confirmed after its order was cancelled or its checkout expired | It is corrected by a reversal or refund |
| The restaurant becomes unavailable during checkout | Before payment, the checkout stops and no payment is taken. After payment, the order is not accepted and the payment is corrected |
| Ordering is paused while a checkout is open | The checkout expires and the payment form is removed. A payment verified afterwards is corrected |
| The platform recovers from an outage | Every pending payment is checked with Helcim before any new payment is allowed on that checkout |

**Three situations are kept apart.** Decided by the owner on 2026-12-19.

| Situation | What happens |
|---|---|
| An unknown payment outcome | It stays under reconciliation. It is never treated as failed, and nothing is corrected until the outcome is established |
| A verified successful payment whose order cannot be accepted | The corrective reversal or refund is made immediately. No additional waiting period is introduced |
| An accepted order whose restaurant then loses connectivity | The order stays accepted. An accepted order is never cancelled automatically merely because the order screen disconnects. The escalation in C7 applies |

**Deferred:** a short recovery window before the correction, for a restaurant that is briefly unavailable, is kept as a future evaluation candidate if pilot evidence supports it.

**Telling the customer about a payment.** Decided by the owner on 2026-12-19.

- The customer's SMS preference is respected. A payment-related message is not assumed to override an opt-out or a lack of consent.
- The payment status is available on the existing private checkout or tracking page, including where no accepted order exists (E7).
- Four states are distinguished: payment verification in progress; correction pending; correction confirmed; and failed correction.
- **An expired checkout whose payment outcome is still unknown** has an explicit state for the customer. It says that: no order was placed; payment verification remains in progress; any confirmed charge without a valid accepted order will be corrected automatically; the customer should not attempt another payment until the outcome is established; and a support reference and the private status page are available.
  - No payment retry is offered for the unresolved checkout.
  - Reconciliation continues after the checkout expires.
  - The provisional five-minute resolution limit is never treated as proof that a payment failed.
  - The rule against an unverified repeat charge is preserved.
- The page gives a support reference and contact instructions.
- The restaurant owner sees a visible financial exception when follow-up is necessary.
- No mandatory email collection, no customer accounts and no other messaging system are introduced.
- The messaging and legal position stays open until verified (Launch preconditions).

**Failed corrections.** Approved by the owner on 2026-12-19. LogicShades owns the investigation of a failed automatic financial correction caused by a platform failure. The restaurant owner performs any necessary action in the merchant account. An unresolved case stays visible until its resolution is verified.

### F6. Duplicate payment prevention

**Decided.**

- LogicShades keeps its own independent, persistent record of every payment transaction.
- Provider duplicate protection is not relied on alone. Helcim's idempotency keys are cleared after five minutes.
- A payment retry, a browser refresh or a repeated provider notification never creates an unintended duplicate charge, refund or restaurant order.
- How this is implemented is left to the architecture phase.

### F7. Cash and card prices

**Decided.**

- The price displayed is the restaurant's verified regular card price.
- Where a genuine cash discount is available, it is disclosed appropriately before the customer confirms.
- The restaurant applies the cash discount through its existing POS at pickup.
- An accepted order's agreed total is never increased unexpectedly.
- Pricing and tax are verified during onboarding (B2).
- Legal, card-network and merchant-contract verification of this arrangement is a launch requirement.

### F8. Tips

- **Decided:**
  - Optional tipping is included for online payments. The options are No tip, 10%, 15%, 20% and a custom amount. The default is no tip.
  - The tip is displayed separately before the final payment confirmation.
  - A restaurant can disable online tipping.
  - A percentage tip is calculated on the food subtotal before tax.
  - Tips stay separately identifiable for reporting, accounting and refund handling.
  - No employee tip distribution, payroll or tip pooling functionality.
  - Pay-at-pickup tips stay with the restaurant's POS.
  - Tipping is enabled only after provider compatibility, transaction reporting, refund handling and applicable tax treatment have been verified.
- **To evaluate:** collecting the chosen tip in the LogicShades checkout, so that the amount sent to Helcim already includes it. Helcim's hosted checkout has no documented tip field of its own.

### F9. Refunds, reversals and cancellations

**Decided.**

- Full and partial refunds are supported.
- Only the restaurant owner authorizes a discretionary refund. Staff receive no general discretionary refund permission.
- Funds return to the original payment method.
- Each refund records: the original transaction reference; the refunded amount; the reason; the person who authorized it; the date and time; and the outcome.
- A reversal and a refund are distinguished. The actual transaction and batch state is verified with Helcim before deciding whether a reversal or a refund is possible. No batch closing time is hardcoded, and a same-day payment is not assumed to be reversible.
- A discretionary refund is distinguished from a corrective action (F5).

**Restaurant cancellations:**

- When a restaurant cancels a prepaid order for a restaurant-related reason (C11), the default is a full refund of the remaining refundable amount, including applicable taxes and tips.
- When authorized restaurant staff explicitly confirm such a cancellation, the full financial correction runs automatically. The financial consequence is shown before they confirm, the owner is notified, and the audit record is kept.
- Restaurant cancellations, customer cancellations and customer no-shows are distinguished.

**Partial refunds:**

- The owner enters one amount. There is no automatic item-by-item allocation.
- The restaurant is responsible for deciding how a refund is allocated and for its accounting treatment.
- The order's original price, tax, tip and payment information are preserved for reconciliation.
- Before any refund is processed, the remaining refundable balance is established with Helcim, including refunds made outside LogicShades. A refund never exceeds it.
- If a partial refund cannot currently be processed, it is kept as pending. The restaurant owner is responsible for completing it when it becomes available.
- A customer is never reversed and charged again to simulate a partial refund.
- A pending refund is shown prominently to the owner, with an indication of when it becomes eligible. The remaining refundable amount is checked again before it is submitted.
- A pending partial refund becomes overdue at the end of the next restaurant business day after it becomes eligible. A refund whose eligibility is unknown stays visible and is escalated through the existing financial exception workflow. A refund is never retried blindly.
- **Deferred:** automatic submission of a previously authorized partial refund is kept as a future simplification candidate. Completion by the owner is retained for the MVP.
- Overdue pending refunds are visible and escalated, without a workflow engine.
- An uncertain refund is never retried blindly.

**Financial resolution of a prepaid order.** The outcomes are: a full refund or reversal; a partial refund; or no refund, with the owner's decision and reason recorded. For an uncollected order, the no-show policy applied under F10 is that record. A failed or uncertain refund leaves the order unresolved.

**Escalation:**

- A cancelled prepaid order never disappears without a financial resolution. It stays visible until resolved, and is escalated promptly to the restaurant owner.
- These genuine financial exceptions are escalated to LogicShades at the end of the business day: a cancelled prepaid order without a financial outcome; a failed corrective transaction; an unknown payment or refund outcome; a confirmed payment without a valid order; and a duplicate successful payment.
- A prepaid order that is merely not marked Collected is not a financial exception, and is not escalated to LogicShades (C10).
- An ordinary external payment exception on a pay-at-pickup order is the restaurant's responsibility, and is not escalated to LogicShades (F4).
- An unresolved financial exception never disappears silently.

**Proposed:**

- Owners are asked to make refunds through LogicShades, so that its records stay complete. A refund found only on Helcim's side is recorded against the order when it is discovered.
- A refund of a Helcim payment is made through Helcim. Any corresponding manual record in the restaurant's POS is adjusted by the restaurant (H4).
- The customer is told of a refund through the permitted channel (C9).

### F10. Uncollected prepaid orders

**Decided.**

- An order is not refunded automatically because the customer failed to collect it.
- The restaurant determines its no-show and refund policy, subject to applicable requirements.
- The policy is displayed before checkout.
- The restaurant must resolve the order explicitly.
- The 30-minute pickup reminder applies as in C9.
- When staff confirm that a prepaid order was not collected, the restaurant's disclosed and approved no-show policy is applied. Decided by the owner on 2026-12-19.
  - Staff confirmation is required before the order is closed.
  - The policy applied to that order is recorded.
  - An order is never classified as a no-show merely because a reminder was sent.
  - The owner may subsequently authorize a refund.
  - Where the policy is missing, unclear or disputed, the order is escalated to the owner.
  - The policy and its application are subject to legal verification before launch.
  - Recording the policy is not a payment resolution. Where the policy requires a refund, the financial obligation stays visible, the owner completes it through the existing refund workflow (F9), and the financial exception closes only when the required refund outcome is verified.
  - Discretionary refunds are unaffected.

### F11. Reconciliation, reporting and disputes

- **Decided:**
  - Basic reconciliation covers: successful online payments; external payments recorded by staff; failed payments; pending or uncertain payments; reversals; full and partial refunds; tips; paid orders that were cancelled; and discrepancies between a payment and its order.
  - A daily summary suitable for a restaurant owner is provided.
  - A payment collected externally is never counted as payment volume processed by LogicShades, and the same sale is never counted twice across LogicShades and the restaurant's POS (H4).
  - No complete accounting system is built.
  - Chargeback management stays with Helcim and the restaurant.
  - Restaurant business-day reporting is kept separate from the processor's settlement and deposit reporting. Financial decisions are always based on verified transaction and batch state.
  - The relevant order and payment records are made available for a legitimate dispute investigation.
- **Proposed:**
  - The daily reconciliation compares LogicShades' payment records with Helcim's list of transactions for the day, and shows anything present on one side only.
  - Each payment carries a LogicShades reference that Helcim also holds, so a transaction can be matched to its checkout. Retrieval by invoice number is the candidate mechanism and is to verify.
  - The private order page is the customer's receipt. No email address is collected for one.

### F12. Restaurant merchant onboarding

- **Decided:** before live online payments are enabled, the restaurant owner verifies the test transaction in their own Helcim merchant account.
  - Approved by the owner on 2026-12-19: the applicable merchant approval, payment testing and reconciliation prerequisites are maintained before online payment goes live.
  - A restaurant that wants online payment applies for its own Helcim merchant account. Helcim does the identity and risk checks.
  - Online payment is also switched on only after: the account is approved; a live test payment and its reversal or refund have succeeded; the owner has confirmed that the business name shown to the customer is theirs; and the restaurant has supplied its no-show and refund policy.
  - A restaurant without an approved account uses configuration A.
  - **Decided provisionally** by the owner on 2026-12-20 (interface decision I-14): the first online-payment activation uses a Helcim processing account dedicated to LogicShades online orders. This applies to online payment only. A new legal business, a card reader or a separate bank account is not assumed to be needed. The requirement, and any commercial condition, stay subject to provider verification in M3.

### F13. Processing cost reduction

- **Already decided:** it is a core business objective, evaluated from actual restaurant statements, and never guaranteed.
- **Proposed:** LogicShades states the saving honestly. In the MVP it can arise only on orders paid online through LogicShades, which is a small share of a restaurant's card volume.

### F14. Later payment capabilities

**Decided.**

- Secure payment links for telephone orders are deferred to the first expansion, and the future workflow stays in the capability map.
- Authorization followed by a later capture is a future option for workflows that genuinely need delayed capture.
- Stripe and in-person Helcim terminals are deferred.
- Online payment through Square for Square-integrated orders remains the default for that integration, when it is built (Group H).

### F15. Payment verification list

**Decided:** these stay open until verified from official provider documentation, the provider itself, or an integration test. Verified facts are kept separate from assumptions.

- Merchant onboarding and approval time.
- Early invalidation of a payment form, and whether a checkout token can ever be used for more than one payment.
- Reliable detection of payment submission through the hosted checkout.
- That the card-only setting hides bank payment, and that Google Pay stays off when set off.
- The complete invoice-number matching workflow: that a number supplied by LogicShades is kept on the transaction, including a declined one, and can be used to retrieve it reliably. It is not treated as a confirmed integration capability until verified.
- Tip handling and how a tip is reported.
- Refund and reversal behaviour: that a batch's open or closed state can be read as documented, the batch closing options, including whether a batch with auto-settlement off closes after 24 or 48 hours, whether a partial refund is possible while the batch is open, and how the remaining refundable balance is read.
- How the outcome of a refund or reversal is established after a lost response.
- Payment notification delivery: which transactions trigger one, ordering and repeats.
- Whether Helcim keeps its processing fee on a reversed or refunded payment.
- The scope of LogicShades' access to a restaurant's merchant account, and how it is withdrawn.
- Merchant agreement restrictions, including whether a restaurant's POS contract allows another processor.
- Integration partner commercial terms.
- Applicable taxes and pricing disclosures.
- The PCI responsibilities that apply to LogicShades and to each restaurant.

Releasing an uncaptured authorization is not an MVP dependency. It matters only if delayed capture is introduced later.

## Group G. Catering

**Decided** by the owner on 2026-12-19. Catering inquiry capture is an MVP capability. It is kept lightweight and reuses the callback functionality in C5.

### G1. What counts as a catering inquiry

- Explicit catering, party, event and group-order inquiries are recognized as catering.
- When an ordinary large order could be mistaken for catering, the customer's intention is clarified.
- An ordinary large order stays a separate callback reason.
- A catering request always follows the inquiry workflow and is never accepted automatically (ER2).

### G2. What an inquiry captures

- The inquiry captures: customer name; telephone number; event date; event time; estimated number of guests; requested dishes or menu preferences; pickup or delivery preference; estimated budget, if provided; special requirements; preferred callback time; and additional notes.
- Event details are optional when the customer does not know them. The customer is not put through a lengthy questionnaire.
- Allergy-related information is handled under the existing safety and privacy requirements (B7).
- A delivery preference is recorded as a preference. Delivery availability is never confirmed merely because the customer asked for it.

### G3. AI telephone catering inquiries

- The AI may: answer restaurant-approved catering questions; explain minimum notice requirements; explain restaurant-provided catering policies; direct customers to an existing catering menu; collect inquiry details; and arrange a callback request.
- The AI never independently: generates a catering quotation; guarantees pricing; confirms event availability; guarantees delivery; confirms an allergy accommodation; accepts a catering order; or collects a catering deposit.
- The AI clearly communicates that an inquiry has been submitted and that the restaurant must confirm the arrangements.

### G4. Website catering inquiry form

- The restaurant's ordering page includes a short catering inquiry form, reached from a visible "Catering Enquiry" or "Request Catering" option.
- The form uses the same inquiry workflow as a telephone catering request.
- It works on mobile devices and requires no customer account.
- There is no separate catering application.
- The restaurant owner can enable or disable the catering capability. When it is disabled, the AI and the ordering page say the restaurant does not take catering inquiries here.

### G5. Restaurant and owner notifications

- Catering inquiries appear in the existing callback list, clearly distinguished from ordinary callbacks, with the event date and estimated guest count when available.
- An optional SMS notification can be sent to the restaurant owner for each new catering inquiry.
- Duplicate notifications are prevented.
- Sensitive customer details are kept out of the SMS where practical.
- An SMS delivery failure never causes an inquiry to disappear.
- The existing callback outcome tracking is used (C5).
- An unresolved catering inquiry stays visible across business days until it is explicitly resolved.

### G6. Catering reporting

- Existing reporting is reused to track: total catering inquiries; telephone versus website inquiries; pending inquiries; converted inquiries; unsuccessful inquiries; and owner-reported converted revenue.
- An inquiry is never automatically classified as revenue.
- No separate CRM is built.

### G7. Future catering capabilities

Retained for future evaluation and excluded from the MVP: dedicated catering menus; automated quotations; customer quotation approval; deposits and advance payments; scheduled catering orders; catering invoices; event management; and delivery coordination.

## Group H. POS integrations and the future native POS

**Decided** by the owner on 2026-12-19, except where an item is marked proposed. The native POS and other future capabilities are not expanded into detailed requirements.

### H1. Direction

- The standalone order screen is an MVP capability. A restaurant is not required to replace its existing POS.
- A manual single-line POS payment workflow is an MVP capability (H4).
- Square is the first integration candidate. Square API integration is in the first expansion (H6).
- Toast and Clover integrations are deferred.
- A native POS, dedicated kitchen display systems, in-person Helcim payment terminals, offline hubs and advanced hardware support are future capabilities.
- Helcim remains the preferred processor for eligible direct orders. Square payments remain the default for Square-integrated orders.
- No POS integration is built for a requirement that existing restaurant configuration can meet.

### H2. What the providers' documentation says

Read from the providers' own documentation on 2026-12-19. Forum answers are marked as such and are not official.

| Topic | What it says |
|---|---|
| Orders appearing in Square POS | Square's developer documentation: for an order to appear in the Square Point of Sale application it "must include fulfillment details and must be paid for" |
| Unpaid orders in Square POS | Square staff on the developer forum say unpaid orders created through the API are not supported on the POS |
| Payments taken outside Square, through the API | An outside payment can be recorded against a Square order as an external payment, which completes the order. Using the Orders API with a non-Square payments provider carries a 1% fee per transaction. Who is billed is stated only on the forum |
| Square custom payment methods | Square's help article describes "a custom named payment method you can use to track orders received from outside payment sources". It is set up in the Square Dashboard with a name of the seller's choosing and appears on the seller's devices. Totals show under "Other" in Square's reports, with a breakout for each custom method. An optional setting records a tip with the payment |
| Square's menu data | Items, variations, modifier lists and taxes are available through Square's Catalog API. An item's sold-out state is held per location, and Square sends a notification when the catalog changes. Square warns these notifications can be noisy |
| Toast | API access for an ordering integration is through Toast's partner program, with vetting and a signed agreement. Toast's terms require Toast as the exclusive payment processor |
| Clover | Not checked |

Not stated in the custom payment methods article: which Square plans, apps and versions support it; whether any fee applies; how tax on such a sale is reported; and how such a sale is refunded or voided.

### H3. Configurations

| Configuration | Position |
|---|---|
| 1. Standalone order screen, no POS integration | MVP |
| 2. LogicShades alongside an existing POS, with manual entry | MVP (H4) |
| 3. Direct Square integration | First expansion, in two independent steps (H6) |
| 4. Toast and Clover integrations | Deferred |
| 5. Native LogicShades POS | Future |
| 6. Dedicated kitchen display and printing | Future. Basic kitchen ticket printing is excluded from the initial MVP, and is a first-expansion candidate subject to pilot demand |
| 7. In-person Helcim payment processing | Future |

### H4. Working without a POS integration

Three operational approaches are supported in the MVP. None needs integration infrastructure, and none depends on Square's Orders API.

Verified single-line entry is the pilot default where the restaurant's POS supports it. Itemized entry is preserved where it is required. Taxes and customer-agreed totals are verified in either case.

| Approach | What staff do in their own POS |
|---|---|
| Standalone ordering | Nothing. The restaurant runs on the LogicShades order screen and its own register |
| Existing POS with manual single-line entry | Enter one variable-priced line for the order |
| Existing POS with manual itemized entry | Enter each item of the order, or an appropriate grouped entry |

**Paying at pickup:**

1. The customer places an order through LogicShades and selects pay at pickup.
2. The complete itemized order appears on the LogicShades order screen.
3. Staff prepare the order.
4. When the customer arrives, staff enter one variable-priced item into their existing POS. A reusable item is used where the POS supports one, for example "LogicShades Order".
5. Staff collect payment using the existing POS.
6. Staff mark the payment as collected externally, and the order as collected, in LogicShades.

**An order already paid online through Helcim:**

- The order screen shows the order clearly as paid online, with the amount already paid and any tip shown separately.
- Staff can record the sale in the existing POS through a custom payment method, where the POS supports one. For a compatible Square restaurant this is the item "LogicShades Order" with a custom payment method such as "LogicShades Prepaid".
- Payment is not collected again.
- LogicShades keeps the original Helcim transaction reference.
- A refund of a Helcim payment is made through Helcim (F9). Any corresponding manual POS record is adjusted by the restaurant.

**The amount staff enter.** During onboarding the restaurant selects its verified entry method:

- the food subtotal, with the POS adding tax; or
- the tax-inclusive total, with the POS treating the line as tax-inclusive.

Rules:

- A taxable transaction is never classified as tax-exempt merely to prevent additional tax.
- The restaurant's tax reporting must be accurate, and the customer's total must match.
- Where one line cannot accurately represent the applicable tax treatment, staff use grouped or itemized entry.
- The order screen prominently indicates the correct amount to enter into the POS.
- The order screen clearly displays the order reference, the food subtotal, the applicable taxes, the total amount due and the payment status.
- An optional order reference is provided for reconciliation, and can be added as a note on the POS transaction where supported.

**Kitchen tickets:**

- The manual POS payment item is kept off kitchen printers and external kitchen displays wherever the POS supports it.
- Entering a payment after the food is prepared must never cause a second kitchen preparation request.
- If the routing cannot be disabled, a verified operational procedure is documented to prevent duplicate preparation.

**Records and reporting:**

- The complete itemized order is kept in LogicShades, and detailed sales reporting is preserved there.
- The daily reconciliation avoids counting the same sale twice across LogicShades and the existing POS (F11).
- A payment collected externally is never counted as payment volume processed by LogicShades.
- Payment is never collected twice. A prepaid order is clearly distinguished from an order awaiting payment.

**Onboarding verification.** Kept practical and lightweight. For each restaurant using an existing POS it checks: variable-priced POS items; additive and inclusive tax settings; transaction totals matching to the cent; accurate tax reporting; custom external payment methods; prepaid order recording; optional tip recording; kitchen printer and display routing; order references; and refund and reconciliation procedures. Compatibility is verified against the restaurant's actual POS version, configuration and subscription. The workflow is part of the operational documentation given to the restaurant.

**Known limitations:**

- With single-line entry, the restaurant's POS holds no item-level detail for LogicShades orders.
- The menu, prices and sold-out items are kept in step by hand between LogicShades and the POS until the Square integration exists.
- How heavy this is for staff has not been tested with restaurants.

### H5. Rules for any POS integration

**Proposed.**

- An integration is available per restaurant, and only where the provider and the restaurant's contract allow it.
- The restaurant owner authorizes the connection and can withdraw it. Both are recorded.
- LogicShades remains the record of the order and its lifecycle. The POS receives a copy.
- An integration never decides whether an order is accepted. If the POS is unavailable or a transfer fails, the order is still accepted, stays on the order screen, and is marked as not sent to the POS.
- Sending an order again never creates a second order in the POS.
- Any provider fee an integration causes is disclosed to the restaurant before it is switched on.
- A restaurant can always fall back to the manual approaches in H4.

### H6. Square integration

- **Decided:**
  - Square API integration is in the first expansion.
  - The first step is one-way menu and availability synchronization from Square into LogicShades.
  - Submission of eligible prepaid orders to Square follows as a separate step.
  - The two steps are independently usable.
  - Helcim-paid orders are not submitted through Square's Orders API by default. That remains a future optional capability, subject to commercial and provider verification.
- **Proposed:**
  - The owner reviews an imported menu before it goes live, and Square stays the place where the restaurant changes its menu. Nothing is written back to Square.
  - An item marked sold out in Square becomes unavailable in LogicShades.
  - Only an order paid online is eligible for submission, because Square shows an order in its POS only once it is paid. A pay-at-pickup order stays on the LogicShades order screen and uses the manual workflow in H4.
- **To verify before either step is built:** who is billed Square's 1% fee; whether Square's treatment of unpaid orders changes; how reliably catalog change notifications arrive; and how Square's taxes and modifiers map to LogicShades without loss.

### H7. Future capabilities

Deferred, with no technical requirements written: Toast and Clover integrations; a native LogicShades POS; dedicated kitchen display systems; in-person Helcim payment terminals; offline hubs; and advanced hardware support.

## Group I. Customers and growth

**Decided** by the owner on 2026-12-19.

### I1. Ownership and isolation

- Each restaurant controls its own customer relationships.
- Customer information is isolated between restaurants.
- There is no global LogicShades customer profile across unrelated restaurants.
- LogicShades does not independently market to restaurant customers, and never uses one restaurant's customer information to benefit another restaurant.
- Tenant isolation and the authorized support access requirements apply (A1, A2, A6).

### I2. Customer information in the MVP

- Only the minimum customer data is collected. It is retained for: order processing; customer communication; pickup identification; payment reconciliation; customer support; catering inquiries; dispute resolution; and applicable privacy and regulatory requirements.
- For an ordinary pickup order, the information retained is: the pickup name; the customer's telephone number; the order reference; the order contents; order-specific preparation instructions; order-specific allergy warnings where applicable; the order and payment status; and communication preferences with the relevant consent events.
- There is no separate comprehensive customer profile in the MVP.
- Email addresses, delivery addresses, birthdays and demographic information are not collected unless an approved workflow requires them.
- No permanent customer allergy profile and no unrelated personal notes are kept.

### I3. Order lookup

- An authorized restaurant owner can search the restaurant's own order history by order reference, telephone number, customer name and order date.
- Staff access is restricted to the information their operational responsibilities need.
- A matching telephone number or customer name is never treated as proof of identity.
- The existing verification requirements apply before any customer order information is disclosed (C12, D4).
- No customer account or authentication is introduced for ordinary guest checkout.

### I4. Returning customers

- A returning customer is not recognized automatically in the MVP. A caller is not greeted by name, and previous orders are not disclosed.
- Preserved as future capabilities, outside the MVP: verified returning customer recognition; repeat ordering; favourite items; saved preferences; customer loyalty; and personalized recommendations.

### I5. Communication and marketing consent

- No marketing consent is collected in the MVP, and no promotional or marketing messages are sent.
- Telephone number verification, transactional order notifications and marketing communications are kept separate, as is missed-call recovery (C8).
- Communication preferences and consent records are specific to each restaurant.
- An existing opt-out stays effective until a valid re-subscription occurs.
- Transactional permission is never converted automatically into marketing permission.
- Consent for order texts may be ongoing for one restaurant (C8). It is never used for marketing, loyalty, promotions or review requests, including the review requests planned for the first expansion (I6).
- Future restaurant-specific marketing capabilities are preserved. No marketing infrastructure is built in the MVP.

### I6. Feedback and reputation

- Automated feedback requests and public review requests are deferred to the first expansion.
- Preserved for consideration: customer feedback after collection; Google review requests; restaurant reputation management; customer satisfaction reporting; and private complaint resolution.
- A future review request must follow the applicable communication requirements and the review platform's requirements.
- Public reviews are never requested selectively from satisfied customers only.
- No incentive is offered in exchange for a public review.
- No review management platform is built in the MVP.

### I7. Privacy, export and retention

- A practical process exists for: customer information access requests; correction requests; deletion requests; restaurant data export; restaurant account closure; and data retention and deletion.
- The restaurant is the primary contact for a customer's privacy request, with LogicShades giving appropriate assistance.
- The actual legal roles and responsibilities are verified before launch.
- Records that must be kept for legitimate financial, dispute or legal obligations are preserved.
- A restaurant owner can obtain an export of the restaurant's own authorized business records. A manual, support-assisted export is acceptable in the initial release.
- No complex self-service privacy portal is built.
- Exported transactional customer data is never treated automatically as a marketing list.

### I8. Basic customer metrics

- Basic aggregate reporting from existing order records is allowed: distinct ordering telephone numbers; telephone numbers associated with more than one order; average order frequency; average order value; and repeat-order value.
- These metrics are allowed, and are not part of the four MVP reports in J4. Repeat-customer analytics is deferred (J9). These optional customer activity metrics are deferred beyond the commercial MVP. Decided by the owner on 2026-12-20.
- Any metric based on telephone numbers is clearly identified as an approximation.
- These metrics need no dedicated customer profile system.
- Reports do not expose unnecessary customer information.

### I9. Future commercial capabilities

Preserved as future capabilities that a restaurant could subscribe to independently: SMS marketing; email marketing; WhatsApp marketing; customer re-engagement; loyalty and rewards; promotional offers; review management; customer retention reporting; and digital marketing services. No generic CRM or marketing automation framework is designed.

## Group J. Reporting and analytics

**Decided** by the owner on 2026-12-19, except where an item is marked proposed. Reporting serves two audiences: the restaurant owner, and LogicShades as the platform owner.

### J1. Rules

- Reports are simple and actionable. They use plain figures and tables initially.
- Reporting periods are daily, weekly and monthly.
- Existing operational records are used wherever possible.
- Figures use the restaurant's local time zone and its defined business-day boundaries.
- Four things are kept distinct and never presented as one another:
  - **Order value:** what customers ordered through LogicShades, measured on the food subtotal.
  - **Payment volume:** money that passed through Helcim on LogicShades orders.
  - **Restaurant sales:** the restaurant's own total sales, held in its POS and books. LogicShades does not report this.
  - **LogicShades subscription revenue:** what restaurants pay LogicShades.
- The same sale is never counted twice when it appears in LogicShades and in an existing POS.
- A reversed or refunded payment is never counted twice.
- Gross order value is never described as incremental revenue or as a guaranteed saving.
- Not every AI-taken order is classified as recovered or incremental revenue.
- No estimated customer savings or business benefits are presented in the MVP. They can be evaluated by hand with restaurant owners.
- An exact net food sales figure is not presented where the available refund information cannot support it. No refund allocation is introduced solely for reporting.
- A converted inquiry is never counted as an accepted order, and an inquiry is never automatically classified as revenue (C5, G6).
- A metric based on telephone numbers is identified as an approximation (I8).
- Not built: an accounting integration; business intelligence infrastructure; data warehouses; complex dashboards; custom report builders; predictive analytics; AI-generated business recommendations; and unnecessary real-time charts.

### J2. Financial figures

The food subtotal, before taxes and tips, is the basis for food order value. These figures are kept separate:

| Figure | Meaning |
|---|---|
| Accepted food order value | The food subtotal of orders accepted in the period |
| Collected food order value before refunds | The food subtotal of orders marked Collected in the period |
| Cancelled order value | The food subtotal of orders cancelled in the period, other than uncollected orders |
| Uncollected order value | The food subtotal of orders closed as "Not collected" in the period |
| Gross online payments | The full amount of payments verified as successful in the period, including tax and tips |
| Successful refunds | Refund amounts confirmed by Helcim in the period |
| Successful reversals | Reversal amounts confirmed by Helcim in the period |
| Net online payments before processing fees | Gross online payments, less successful refunds and successful reversals |
| Payments collected externally | The amount due on pay-at-pickup orders that staff marked as paid outside LogicShades |
| Taxes calculated | Tax LogicShades calculated on collected orders. It is not a tax return |
| Online tips | Tips taken with online payments |
| Outstanding payment amounts | The amount due on pay-at-pickup orders still open at the end of the period |
| Unresolved financial exceptions | Payments or refunds whose outcome is not yet resolved, by number and amount |
| External payment exceptions | The amount due on orders handed over with a payment exception that the owner has not yet resolved (F4). Kept separate from payments processed through LogicShades |

- A full refund of a payment includes tax and tip, so refunds are never subtracted from a food-only figure.
- A payment appears once in gross online payments. If it is later refunded or reversed, that appears once, as a refund or a reversal. It is never removed from the gross figure as well.

### J3. Timing of each figure

**Decided.**

- Reporting is daily, weekly from Monday to Sunday, and by calendar month, using the restaurant's business dates (see Terms).
- A financial event is counted in the period in which its outcome is verified.
- A refund or reversal made in a later period than the original payment is reported in the period it was verified, and shown with the original order's date.
- Earlier financial periods are never silently restated.
- An order marked Collected directly from Acknowledged has no Ready event. Every report counts it as a collected order, and no figure depends on a Ready time (C2).

**Proposed** detail:

| Figure | Counted in the period of |
|---|---|
| Accepted orders and accepted food order value | The moment of acceptance |
| Collected orders, collected food order value and taxes calculated | The moment the order was marked Collected |
| Cancelled and uncollected orders and their values | The moment of cancellation |
| Gross online payments and online tips | The moment the payment was verified as successful |
| Refunds and reversals | The moment Helcim confirmed them |
| Payments collected externally | The moment staff marked the payment |
| Outstanding payment amounts and unresolved financial exceptions | The end of the period |
| Calls | The moment the call began |
| Callback requests and catering inquiries | The moment the request was created; an outcome, the moment it was recorded |

Taxes calculated are on collected orders, while gross online payments include the tax on every paid order. The two are different figures and are not expected to agree.

### J4. Restaurant owner reports

Four reports are in the MVP.

| Report | What it shows |
|---|---|
| Daily summary | The day's accepted, collected, cancelled, uncollected and open orders, and every figure in J2, with Helcim references for online payments, refunds and reversals. This is the reconciliation in F11. It opens with a needs-attention list, which includes external payment exceptions and unresolved callback requests |
| Orders and sales | Accepted, collected, cancelled by reason and uncollected orders; accepted and collected food order value; average order value; and orders by channel |
| Telephone performance | The figures in J5 |
| Callbacks and catering | Callback requests by reason and outcome; catering inquiries by source, with pending, converted and unsuccessful counts; and owner-reported catering revenue |

Average order value is the collected food order value divided by the number of collected orders. Applied by the owner's decision of 2026-12-20, consistent with J1 and J2.

### J5. Telephone performance

**Decided.**

- These are distinguished: all calls reaching LogicShades; calls handled through Staff-first; calls handled through AI-first; calls resulting in accepted orders; calls resulting in collected orders; information-only calls; and failed and abandoned conversations. Transfers and callback requests are also shown (D9).
- **Share of AI-answered calls resulting in an accepted order:** the number of AI-answered calls in the period that resulted in an accepted order, divided by the number of AI-answered calls in the period. It counts qualifying calls, not orders.
- **Collected-order conversion:** of the telephone orders accepted in the period, the share that have been collected. It is shown as an outcome to date, so a later collection updates it and it can never exceed 100%.
- Each figure is shown separately for Staff-first and AI-first.
- The order value from AI-assisted calls is the accepted food order value of telephone orders. It is a measured total, never described as recovered or incremental revenue.

The first figure is labelled "share of answered calls", because it includes calls that were never orders, such as questions and calls outside ordering hours. Its definition above is unchanged. Applied by the owner's decision of 2026-12-20.

### J6. CSV export

**Decided.**

- A basic CSV export of the restaurant's orders is in the MVP, with one row per order.
- It is restricted to authorized users and to their own restaurant.
- It holds operational and financial fields: order reference; the times of acceptance, collection and cancellation; channel; status; cancellation reason; number of items; food subtotal; tax; tip; total; how the order was paid; payment status; refund or reversal amount; and the Helcim reference.
- The standard order export holds no customer names or telephone numbers, no sensitive allergy details, no payment credentials and no private order-tracking links.
- A customer data export, where applicable, goes through the separate authorized process in I7.
- No accounting integration and no custom reporting platform is built.

### J7. LogicShades administrator views

Two views are in the MVP.

| View | What it shows |
|---|---|
| A. Monthly usage, revenue and estimated cost, by restaurant location | Subscription revenue; active capabilities; order counts; AI call minutes; telephony usage; AI processing usage; SMS volume; estimated provider costs; estimated infrastructure costs; estimated gross profit; and estimated gross margin |
| B. Operational and financial exceptions | The exceptions in J8 |

- Provider rates are maintained by hand initially.
- When a provider rate changes, earlier months keep the rates that applied to them.
- Estimated costs are clearly distinguished from actual provider invoices.
- Restaurant customer payment volume is never treated as LogicShades revenue.
- Unconfirmed payment partnership revenue is not included in any profitability figure.
- Subscription invoicing stays manual in the MVP. View A is what LogicShades uses to prepare each invoice.
- Decided by the owner on 2026-12-20: cost and margin are calculated in a spreadsheet at first. View A measures and retains the usage figures. Its estimated cost, gross profit and margin columns are not built in the commercial MVP.
- **Proposed:** estimated infrastructure cost is one monthly amount, entered by hand and shared equally across active locations.

### J8. Exceptions

- The exceptions view includes the material exceptions that need attention: unresolved payment outcomes; failed corrective payment actions; unresolved refunds; unacknowledged orders; unexpectedly unavailable restaurant locations; and material notification failures.
- A normal business closure is distinguished from an unexpected operational problem.
- This is not a monitoring or incident management product.
- The pilot's safety pause measures (C7) are taken from the existing pause records (A4) and shown here. No other dashboard is introduced.
- Administrators are not shown unnecessary customer information. Reaching an individual order goes through the recorded support view (A6).
- A location is unexpectedly unavailable when ordering is not open during its ordering hours because the order screen is not ready or a safety pause is active. A location that is closed, outside its hours or paused by its own staff is not an exception. Approved by the owner on 2026-12-19.

### J9. Deferred reporting

Outside the MVP and preserved as future capabilities: popular menu item analysis; peak ordering periods; customer segmentation; repeat-customer analytics; advanced profitability analysis; scheduled reports; custom dashboards; advanced visualizations; AI-generated business insights; and predictive forecasting.

## Cross-cutting requirements

### X1. Exceptions

**Decided:** existing accepted orders are preserved wherever possible, and responsibility for customer communication and recovery is defined. The behaviour in the table was approved by the owner on 2026-12-19, where consistent with the earlier authorization, privacy and access restrictions (A6).

| Situation | What happens | Who tells the customer | Who recovers |
|---|---|---|---|
| The channel leaves Automatic ordering during a conversation | C1 applies: a confirmed order is honoured through a routine pause or cutoff, and not through a safety pause, an unready screen or an emergency closure | The AI, during the call | Nobody, if no order exists |
| The restaurant closes unexpectedly | The owner marks the location closed. Accepted orders stay open | The restaurant contacts customers whose orders it cannot fulfil, then cancels them | Restaurant owner |
| The subscription becomes inactive | The channel becomes Disabled (ER1), outside business hours and after the owner is notified | Not needed | LogicShades administrator |
| The only owner loses access | An administrator restores access after verifying identity; audited | Not needed | LogicShades administrator |
| A device is lost or revoked | It loses access at once. If it was the primary alert device, the screen is not ready | The AI, to new callers | Owner authorizes another device |
| The order screen or the restaurant's internet fails | The screen is not ready, so the channel is Information only. Orders awaiting acknowledgement escalate as in C7 | The system, at the C7 step; then the restaurant | Restaurant owner |
| The AI or the telephony provider fails, or LogicShades itself is unavailable | See D3 for calls. Accepted orders are preserved; the order screen keeps what it already shows where the device allows | The restaurant, for orders it already knows about | LogicShades administrator notifies affected owners |

### X2. Call records and privacy

- **Decided:**
  - The first release keeps a structured call summary. It keeps no audio recordings and no full conversation transcripts by default.
  - The summary holds only what is necessary: call reference; restaurant and location; date and time; call duration; necessary customer contact details; requested items and modifiers where relevant; quoted prices and pickup time; the customer confirmation event; SMS permission, with its scope, wording version and timestamp; the telephone answering mode that applied to the call; the call outcome; the transfer or callback outcome; and usage information.
  - The call outcome is one of: information provided; order accepted; order status provided; catering inquiry captured; callback requested; human transfer; customer abandoned; technical failure; unsupported request.
  - A structured record cannot independently prove everything said in a conversation.
  - Temporary transcript retention stays a future option, subject to business justification, privacy considerations, provider capabilities and legal verification.
  - Retention periods and the applicable legal requirements stay open until verified before launch.
  - No complex conversation storage system is designed.
  - Where a call produced an order or a callback request, the summary holds its reference.
  - A call has one outcome, chosen by a consistent precedence.
  - Administrator access to call summaries is restricted to what support needs, and is recorded (A6).
- **Proposed** precedence, highest first: order accepted; catering inquiry captured; callback requested; human transfer; order status provided; information provided; unsupported request; customer abandoned; technical failure.
- **To verify:** the legal roles of the restaurant and LogicShades, and who owns customer data when a restaurant leaves (I7).

### X3. Acceptance examples

A small set of observable examples. They illustrate the requirements and are not a test plan. Examples 3, 5, 6 and 7 include behaviour that is still proposed.

1. **Price change before acceptance.** The customer hears a total of $42.10 and confirms. Revalidation finds the total is now $43.19 because the owner changed a price. The AI states the new total and asks again. No order exists until the customer confirms the new total.
2. **Technical retry and a new request.** A confirmed order is submitted twice because the first attempt was slow. One order exists, with one order number. Later the same customer calls again and orders the same items. That is a new request: the AI does not mention the earlier order, and the unpaid-order safeguard applies.
3. **Failed transfer.** A caller mentions a nut allergy after asking for two items, before any order is accepted. The AI explains that staff must confirm, and offers to take callback details in case nobody answers. The caller agrees. The transfer reaches the owner's voicemail. A callback request is on the order screen with the name, number, reason and the two items, marked as unconfirmed. No order exists, and the caller was told so.
4. **Declined SMS.** A caller declines text updates and places an order. The AI gives the order number, total and estimate aloud. No text is sent for that order at any point. When staff later move the pickup time 15 minutes later, the order screen flags that the customer must be called.
5. **Safety pause and recovery.** An order is accepted and nobody acknowledges it. At 1 minute the alert repeats. At 2 minutes the owner is alerted and the banner shows that ordering is paused because an order is unacknowledged. A new caller is told orders cannot be taken right now. Staff acknowledge the order without resuming, then press Resume ordering on the banner. Ordering reopens, unless a manual pause is also active.
6. **Unsupported answer.** A caller asks whether the restaurant has a private dining room. The restaurant's information does not say. The AI says it does not know and offers a transfer or a callback. It does not guess.
7. **No duplicate notifications.** Staff move a pickup time 5 minutes later, then another 5. The first change sends nothing. The second puts it 10 minutes later than the last time the customer was given, so one message is sent. Staff mark the order Ready, move it back, and mark it Ready again. The customer receives one ready message.

### X4. Nonfunctional requirements

Not specified here. Any target stated before testing is provisional.

| Area | Where it will be addressed |
|---|---|
| Availability during business hours; order reliability; data recovery | Phase 2, architecture |
| Order notification latency, which the C7 timetable depends on | Phase 2, architecture; hardware evaluation |
| Simultaneous calls; AI response latency on a call | Phase 2, with the telephony and AI provider evaluation |
| Operational continuity during outages | X1 for business behaviour; Phase 2 for the means |
| Security and restaurant data isolation | Phase 2, architecture and security design; rules in `AGENTS.md` |
| Support hours and response to incidents | Phase 1E, with the commercial model |
| Limits on public pages and messaging (X5) | Phase 2, security design |

**Working assumptions for Phase 1E**, set by the owner on 2026-12-19. The commercial support commitment is finalized in Phase 1E.

- Pilots are deployed in Staff-first.
- Continuous founder availability is not promised.
- Routine financial support is given by the next business day.
- Critical operational and payment failures have automatic safeguards.
- Critical exceptions are visible immediately.
- Restaurants have clear fallback procedures that they control themselves.

### X5. Abuse prevention

**Decided.**

- Proportionate abuse prevention covers: public ordering pages; verification-code requests; catering inquiry forms; callback requests; and repeated checkout attempts.
- It includes reasonable usage limits and protection against excessive messaging costs.
- An unpaid web or QR checkout depends on successful telephone verification. An appropriate alternative is provided when verification is unavailable, and the verification requirement is never bypassed silently (E6).
- The specific security mechanisms and limits are left to the design phase.
- No advanced fraud detection system is built.

## Phase 1C summary

Phase 1C was closed on 2026-12-19, after the final consolidated requirements review (FR-01 to FR-14 in the review record). All ten capability groups, A to J, are present.

### Owner-confirmed MVP capabilities

- **Core:** AI telephone answering and ordering; basic direct web and QR ordering; a shared standalone restaurant order screen.
- **Payments:** pay at pickup; online card payment through Helcim, as a single purchase, optional for each restaurant; three payment configurations (F3).
- **Supporting:** assisted restaurant onboarding; a basic owner-facing menu editor; hours, category schedules and sold-out controls; order management with automatic acceptance, escalation and pauses; transactional SMS notifications; callback requests; catering inquiry capture by telephone and web; the manual single-line POS payment workflow; four owner reports with a CSV export; two administrator views; restaurant administration with three roles and a device-authenticated order screen.
- **Shape:** ASAP pickup only; single-location pilot restaurants; English; Staff-first as the pilot default; manual onboarding and manual subscription billing.

A delivery sequence is to be evaluated in Phase 1F (see MVP direction). It removes nothing from the commercial MVP.

### First-expansion capabilities

- Missed-call SMS recovery with conversational SMS ordering.
- Square API integration: one-way menu and availability synchronization first, eligible prepaid order submission second.
- Secure payment links for telephone orders.
- Automated feedback and review requests.

AI-first answering is deferred to the first expansion. Basic kitchen ticket printing is a first-expansion candidate, subject to pilot demand.

### Future capabilities

Delivery; scheduled pickup; customer accounts, reordering and recognition of returning customers; loyalty, promotions and marketing by SMS, email or WhatsApp; WhatsApp, website chat and social ordering; other languages; catering menus, quotations and deposits; Toast and Clover integrations; a native POS, kitchen displays, in-person Helcim terminals and offline hubs; Stripe; authorization with delayed capture; multi-location management; advanced menu tools and inventory; automated subscription billing; and the reporting listed in J9.

### Remaining product decisions

Proposals not yet approved. They are confirmed individually, as each Phase 1D journey reaches them. The full list is under "Decision status".

| Where | Proposal awaiting the owner |
|---|---|
| B2, B3 | Unsupported items marked as needing staff; tax-inclusive pricing where a restaurant needs it; the owner confirming the POS matches when saving a price or tax change |
| C8 | The consent record. The conditions for reusing a stored consent are set during provider and legal verification |
| C5 | Which number is given to customers in each answering mode, without creating a route back to the AI |
| D2, D3 | The answering mode and the channel state as two separate settings; a test transfer at onboarding |
| F9 | Refunds found only on Helcim's side; how a customer is told of a refund |

### Provisional operating thresholds

| Threshold | Value | Status |
|---|---|---|
| Order alert repeats | 1 minute after acceptance | Provisional |
| Owner alerted and safety pause set | 2 minutes after acceptance | Provisional |
| Customer warned of an unacknowledged order | 5 minutes, or half the quoted preparation time if earlier | Provisional |
| Order screen contact for readiness | 60 seconds | Provisional |
| Payment-entry validity | 10 minutes from opening the payment checkout | Provisional |
| Unknown payment resolution | 5 minutes from payment submission | Provisional |
| Pickup reminder | 30 minutes after Ready | Decided |
| Ongoing consent for order texts lapses | 12 months without an order from that number at that restaurant | Provisional product policy |
| Significant pickup delay | 10 minutes or more | Decided |
| Failed attempts before the AI offers a person | 3 | Decided |
| Manual pause durations | 15, 30 and 60 minutes, or until resumed | Decided |
| Online tip options | None, 10%, 15%, 20% or custom | Decided |
| Subscription price | $149 per location per month | Discovery placeholder only |
| First paying restaurant | About four months after development starts | Planning objective, reassessed in Phase 1F. Not a delivery date |

### Open items by the phase that needs them

**Before Phase 1F (MVP scope definition):**

- The minimum tax capabilities in B3, and which scenarios are unsupported.
- The delivery sequence in MVP direction.
- The effort evaluations in "Scope review for Phase 1F", including AI-first answering and kitchen ticket printing.

**Before technical design:**

- Helcim: early invalidation of a payment form; detection of payment submission; a LogicShades reference on each payment; the outcome of a refund after a lost response; batch state; notification coverage; the scope of API access (F15).
- Telephone: forwarding on busy and no answer; transfer and voicemail detection; what callers hear in an outage; simultaneous calls (D10).
- Messaging: keyword handling, and isolation between restaurants (D10).
- Hardware: whether the order screen device can alert when asleep, locked or muted (ER3).
- The abuse-prevention requirements in X5, and the nonfunctional targets in X4.

**Before a specific capability is built:**

- Tips: how a tip is passed and reported (F8).
- Refunds: same-day partial refunds, the refundable balance, and fees on reversed payments (F9, F15).
- Mobile number verification: cost and delivery (E6).
- The CANCEL keyword (D5).
- Square custom payment method details, for the manual POS workflow (H4).

**Before a pilot or commercial launch:**

- Every item under Launch preconditions, by professional verification.
- Carrier registration for business text messages.
- Each restaurant's Helcim merchant account, and whether its POS contract allows another processor.
- The per-restaurant onboarding verification in A1, D9, F12 and H4, including the allergy and safety scenarios.
- Retention periods, and support hours.

**Business planning inputs.** These inform timelines and the commercial model. They are not technical blockers.

- The owner's weekly hours and runway, which Phase 1F needs to reassess the four-month planning objective.
- The POS systems used by the restaurants the owner knows, which decides whether the first pilot restaurants can use online payment.
- The owner's income target, the number of owners known, languages spoken and potential design partners.
- Pricing, Helcim partner terms, unit economics and customer research.

## Scope review for Phase 1F

Phase 1F has since decided these items. The outcome for each is in [mvp-scope-and-delivery-plan.md](mvp-scope-and-delivery-plan.md), which takes precedence over the views in this table.

**Decided:** optional operational sophistication is deferred to Phase 1F for scope evaluation, and essential safety and reliability controls are not removed to simplify. The views in the table are the author's, and the removals have already been made in the text above.

| Item | View |
|---|---|
| Escalation at 1, 2 and 5 minutes | Essential. It is what makes automatic acceptance safe |
| One ordering status banner with Resume | Essential |
| One 60-second readiness threshold and an opening check | Essential, in its simplest form |
| 30-minute pickup reminder | Decided. Low cost |
| Callback list with outcomes | Essential. It is where every non-order ends up |
| One-step-back status correction | Small. Keep |
| A held "ready" message with an undo window | Removed. A ready message is sent once per order instead |
| A separate shift-close workflow | Removed. Unresolved items simply stay on the screen |
| A reminder when a safety pause lingers; a forgotten-check alert | Removed. One owner alert when the screen is not ready remains proposed |
| A backup contact for owner alerts | Removed |
| Item-level preparation times | Optional. Evaluate in 1F |
| Category availability schedules | Decided. Evaluate build cost in 1F |
| Basic web and QR ordering; Helcim online payment | Owner-confirmed MVP capabilities. Preserved unless the owner approves a change |
| Mobile number verification for unpaid web orders | Decided for the pilot. Friction, cost and fraud reduction evaluated during it (E6) |
| Square integration | First expansion, decided: menu and availability first, prepaid order submission second (H6) |
| Basic kitchen ticket printing from LogicShades | Phase 1F evaluation candidate (H3) |
| Payment links for telephone orders | Deferred to the first expansion by the owner (F14) |
| Online tipping | Decided. Enabled only after provider verification (F8) |
| Single purchase as the payment workflow | Decided. Authorization with later capture is a future option (F5, F14) |
| Missed-call SMS recovery | Moved to the first expansion by the owner (D7) |
| Telephone order status (D4) | Decided as a capability. A potential deferral candidate. A late safety report no longer depends on it, because a concern can be reported without verification (B7). If deferred, a late report can no longer be attached to its order by the AI |
| Online-payment-only restaurants in the pilots | Evaluate whether to offer configuration C before telephone payment links exist, given the limits in F3 |
| The verification code on unpaid web orders | Decided for the pilot (E6). Evaluate with pilot evidence, since the telephone channel accepts the same order without one |
| Cost and margin estimates | Evaluate working these out in a spreadsheet at first, with only usage tracked in the product (J7) |
| In-product usage tracking | Decided: usage is tracked from the first day (A5). Evaluate its minimum form |
| Partial refunds | Decided as a capability. Evaluate the implementation effort, given Helcim's same-day limits (F9) |
| AI-first answering | MVP candidate. Effort evaluated before 1F (D2) |
| A short recovery window before a paid checkout is corrected | Future evaluation candidate, if pilot evidence supports it (F5) |
| The 2-minute safety pause | Retained for the pilot. Reassessed with the measures in C7 |
| Automatic submission of a previously authorized partial refund | Future simplification candidate (F9) |

## Decision status

Everything marked **Decided** is owner-confirmed. Everything marked **Proposed** is not approved and stays proposed until the owner confirms it. Each remaining proposal is assigned to the phase by which it should be decided. The "Material" column is the author's judgment. A proposal is marked material when it affects money, safety, a customer's experience, cost or scope.

| Section | Proposals | Material | Decide by |
|---|---|---|---|
| A1 | Location fields; the contents of the checklist | No | Before the pilot, with the onboarding checklist |
| A3 | LogicShades sets subscribed capabilities; the channel mode as the only owner setting | No | Technical design |
| A4 | "Resume ordering" on the banner when no order awaits acknowledgement | No | Technical design |
| A5 | Subscription record | No | Phase 1E |
| B1 | Price changes recorded | No | Technical design |
| B2 | Meaning of "supported pricing scenario"; owner confirms the POS matches when saving a price or tax change | Yes | Before the pilot, with onboarding |
| B3 | Unsupported items marked as needing staff; tax-inclusive pricing where a restaurant needs it | Yes | Before the pilot, with onboarding |
| B4 | Weekly hours; dated exceptions | No | Technical design |
| B5 | Staff cancel an order that can no longer be fulfilled | No | Technical design |
| B6 | What structured information covers; prices and hours never from the Q&A list | No | Technical design |
| B7 | A kitchen note cannot add anything that has a price | No | Technical design |
| C3 | Wording for unsupported requests | No | Technical design |
| C4 | Three proposed causes | No | Technical design |
| C5 | Which number is given out in each answering mode | No | Technical design, with carrier verification |
| C8 | The consent record; the candidate conditions for reusing a consent, which go to provider and legal verification | Yes | Phase 1E, and legal review before the pilot |
| D1 | Declining out-of-scope requests; no assumed defaults; ending abusive calls | No | Technical design |
| D2 | The answering mode and the channel state as two separate settings | No | Technical design |
| D3 | Test transfer at onboarding; Staff-first without a staff number means callbacks only | No | Before the pilot, with onboarding |
| D5 | Wording after a stop request; notifications after an opt-out | No | Phase 1E, with the messaging provider |
| D6 | Alternative names entered with the menu item | No | Technical design |
| D8 | Each future channel reuses D1, C1 and the eligibility rule | No | When each channel is scheduled |
| D9 | The list of critical scenarios; who runs the tests | Yes | Before the pilot. Safety-related |
| E1 to E3 | A stable address; what search matches; one photograph per item; what checkout collects; the cart kept on the device | No | Technical design |
| E4 | The notice on the special instructions field | No | Before the pilot. Safety-related wording |
| E7 | The period after which the link stops showing details; the warning on the page; no change or cancellation on the page | No | Technical design |
| E9 | A separate web channel mode; the Disabled page | No | Technical design |
| F9 | Refunds found only on Helcim's side; telling the customer of a refund | Yes | Technical design, with Helcim verification |
| F11 | Comparison with Helcim's daily transaction list; a shared reference on each payment; the order page as the receipt | Yes | Technical design, with Helcim verification |
| F13 | How the saving is described | No | Phase 1E |
| H5 | Rules for any POS integration | No | First expansion |
| H6 | The owner reviews an imported menu; nothing is written back to Square; which orders are eligible for submission | No | First expansion |
| J3 | The table of moments at which each figure is counted | No | Technical design |
| J7 | Infrastructure cost shared equally | No | Phase 1E |
| X2 | Call outcome precedence | No | Technical design |
