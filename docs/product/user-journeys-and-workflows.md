# User journeys and business workflows

Status: Phase 1D closed on 2026-12-19, under the owner's authorization. All 23 journeys are written. The owner's decisions OD-1 to OD-16 and P-1 to P-10 are applied, and so are the corrections from the consolidated review, JR-01 to JR-20, which are recorded in [the review file](../../reviews/2026-12-19-requirements-groups-a-b-c.md). Phase 1E has not started.

## How to read this document

- [capabilities-and-requirements.md](capabilities-and-requirements.md) is the source of truth. A journey shows how requirements work together in sequence, and cites them by identifier (for example C7 or F5). It does not restate them.
- Where a journey and a requirement disagree, the requirement stands and the journey is wrong.
- Journeys are numbered UJ-01 onward, so that they are not confused with requirement groups A to J.
- Each statement that is not simply a cited requirement carries one of these labels:

| Label | Meaning |
|---|---|
| **Confirmed** | An owner decision recorded in the requirements |
| **Proposed** | Not approved. Either a requirement still marked proposed, or a practical suggestion made here where a decision was missing |
| **Recommendation** | The author's advice on how to operate or sequence something. Not approved |
| **Assumption** | Believed but not verified |
| **Provider dependency** | The workflow relies on behaviour of an outside provider that is not verified |
| **Owner decision** | A business decision the owner needs to make. Listed at the end, with the decisions already made |

## Workflow inventory

| # | Journey | Main actor | Area |
|---|---|---|---|
| UJ-01 | Restaurant onboarding, configuration and go-live | LogicShades administrator, owner | A. Onboarding |
| UJ-02 | Opening readiness at the start of a service period | Staff | A. Onboarding |
| UJ-03 | Telephone order, pay at pickup | Customer, AI | B. Telephone |
| UJ-04 | Information call and order status inquiry | Customer, AI | B. Telephone |
| UJ-05 | Transfers, dropped calls and telephone failures | Customer, AI, staff | B. Telephone |
| UJ-06 | Web or QR order, pay at pickup | Customer | C. Web and QR |
| UJ-07 | Web or QR order, paid online through Helcim | Customer | D. Helcim |
| UJ-08 | Restaurant handling of an accepted order | Staff | E. Order screen |
| UJ-09 | Rush controls: preparation time, sold-out items, pause and resume | Staff | E. Order screen |
| UJ-10 | Order screen connectivity loss and recovery | Staff, owner | E. Order screen |
| UJ-11 | Taking payment at pickup through the existing POS | Staff | F. Existing POS |
| UJ-12 | End-of-day reconciliation | Owner | F. Existing POS |
| UJ-13 | Cancellation: by the customer, by the restaurant, and a no-show | Staff, owner | G. Exceptions |
| UJ-14 | Refunds: full, partial, pending and unknown outcomes | Owner | G. Exceptions |
| UJ-15 | Allergy reported after acceptance, and incorrect orders | Customer, staff | G. Exceptions |
| UJ-16 | Callback request, from creation to outcome | Customer, staff | H. Callbacks and catering |
| UJ-17 | Catering inquiry, by telephone and by web form | Customer, owner | H. Callbacks and catering |
| UJ-18 | Message consent, opt-out, re-subscription and failed delivery | Customer | I. Communication |
| UJ-19 | Customer information request, and data isolation between restaurants | Customer, owner, administrator | I. Communication |
| UJ-20 | Menu maintenance and channel controls | Owner | J. Operations |
| UJ-21 | Daily review, reports and CSV export | Owner | J. Operations |
| UJ-22 | Platform exceptions and financial escalation | LogicShades administrator | J. Operations |
| UJ-23 | Usage and cost monitoring, and manual subscription administration | LogicShades administrator | J. Operations |

## UJ-01. Restaurant onboarding, configuration and go-live

- **Actor:** the LogicShades administrator, working with the restaurant owner.
- **Trigger:** an owner agrees to start.
- **Outcome wanted:** a location that takes real orders safely, on the channels it has subscribed to.

Onboarding is assisted and done by hand, from a simple documented checklist (A1). The stages below are that checklist's proposed contents. Prerequisites are checked for each channel before it goes live, and a failed optional capability does not block an otherwise valid deployment.

| # | Stage | Who | Done when | Reference |
|---|---|---|---|---|
| 1 | Restaurant, location and owner account | Administrator | The location has its name, address, time zone and contact phone, its subscribed capabilities, and an owner who can sign in | A1, A3, A5 |
| 2 | Menu | Administrator enters, owner reviews | Items, variants, modifiers, alternative names and dietary attributes are entered. Spice level and common preferences are modifiers, so customers do not need free text (E4). Items that cannot be taxed correctly are marked as needing staff | B1, B3, D6 |
| 3 | Price and tax verification | Administrator and owner, at the POS | Representative orders match the POS to the cent, and the owner has confirmed the comparison | B2, B3 |
| 4 | Hours and timings | Owner decides, administrator enters | Business hours, ordering hours, category schedules, the preparation time for each rush level and the automatic acceptance limit are set | B4, C6, C3 |
| 5 | Restaurant knowledge and policies | Owner supplies | Approved answers, catering on or off, and the no-show and refund policy are recorded | B6, G4, F10 |
| 6 | Telephone | Administrator, with the owner at the carrier | Forwarding on busy and no answer works and comes before any voicemail. The caller's number arrives. A verified staff number, if used, passes a test transfer | D2, D3, D10 |
| 7 | Payment configuration | Owner chooses | Configuration A, B or C is set. For online payment only, two separate permissions are recorded: whether telephone pay-at-pickup orders are allowed, and whether staff may take confirmed callback orders for payment at pickup. The second is off by default, and the owner is told what switching both off means. For Helcim: the merchant account is approved, a live test payment and its reversal succeed, and the owner has seen the test in their own Helcim account | F3, F12 |
| 8 | Existing POS workflow | Administrator and owner, at the POS | The restaurant's approach and entry method are chosen and tested to the cent. Single-line entry is the default where the POS supports it. The "LogicShades Order" item prints no kitchen ticket | H4 |
| 9 | Order screen device | Owner authorizes | The tablet is authorized, placed where it is heard, on power, and its alert is tested. The owner designates it as the primary alert device. A backup device on mobile data can also be authorized | A2, ER3 |
| 10 | Conversation tests | Administrator | The critical ordering and allergy scenarios pass | D9 |
| 11 | Test orders and staff walkthrough | Administrator, with staff | One real order on each enabled channel goes from acceptance to Collected, including payment in the POS. Staff have had the walkthrough below | A1 |
| 12 | Go-live | Owner signs off | The checklist is complete and the channel modes are set to Automated | A1, A3 |

### Alternative and failure paths

| Situation | What happens | Reference |
|---|---|---|
| The carrier cannot forward on busy and no answer, or voicemail cannot be moved | The telephone channel is not enabled in Staff-first. Web ordering can still go live | D3, E9 |
| POS totals do not match for a kind of order | That scenario stays unsupported and goes to staff until it is resolved | B2 |
| The POS has no variable-priced item | The restaurant uses itemized entry, or runs standalone | H4 |
| Helcim does not approve the account, or the restaurant's POS contract forbids another processor | Configuration A | F12, F15 |
| A critical or allergy test fails | Automatic acceptance is not enabled | D9 |

### Dependencies

- **Provider dependency:** carrier forwarding behaviour, per restaurant (D10). Carrier registration for business texts, which can take time and must be finished before go-live (Launch preconditions). Helcim's approval time (F15).
- **Proposed** requirements used: the contents of the checklist (A1); the remaining merchant onboarding steps (F12).

### Observations

- **Go live in two steps.** **Recommendation:** telephone and web ordering with pay at pickup first, and Helcim only when that is stable. Stage 7 is the slowest and depends most on outside parties. This matches the delivery sequence already set for evaluation in Phase 1F.
- **The staff walkthrough (Confirmed, A1)** is short and practical. It covers: receiving and acknowledging orders; marking orders Ready and Collected; payment at pickup; prepaid orders; pausing and resuming; allergy warnings; callback requests; connectivity failures; and device takeover. It is given to staff and to the owner. It also covers what the owner must confirm before acknowledging an order while the kitchen device is offline, and raising the preparation estimate before pausing in a rush. Pausing at once for a real safety or operational problem is never discouraged.
- **Each restaurant is registered as its own text sender.** The provider documentation read gives 1 to 7 business days for the brand and 5 to 10 for the campaign (D10). **Recommendation:** start the registration at stage 1, because it can outlast everything else.
- **Every stage needs the founder.** Twelve stages for each restaurant is the largest single demand on the founder's time before a restaurant pays. The time per restaurant is unknown until the first pilot.

## UJ-02. Opening readiness at the start of a service period

- **Actor:** restaurant staff.
- **Trigger:** staff arrive before a service period.
- **Preconditions:** the device is authorized (UJ-01).

### Normal sequence

1. Staff wake the tablet. The banner shows that ordering is not open because the opening check has not been done (A4).
2. Staff start the check. The primary alert device plays its order alert, and staff confirm they heard it (ER3).
3. The banner shows the screen is ready. Ordering opens when ordering hours begin.
4. Staff look at anything left unresolved from the previous period, and set the rush level if the day needs it (C10, C6).

### Alternative and failure paths

| Situation | What happens | Reference |
|---|---|---|
| Staff forget the check | When ordering hours begin, every channel is Information only. The owner is alerted once. Callers and web customers cannot order until the check is done. Restaurant information and existing orders stay available | ER1, ER3 |
| The tablet is muted | Staff cannot confirm they heard the alert, so the check does not pass. This is the purpose of the check | ER3 |
| The tablet restarts or loses contact during service | The same device is ready again when it regains contact in the same service period, without repeating the check. A pause that was in force stays in force | ER3 |
| Another device takes over | It completes its own audible check first (UJ-10) | ER3, A2 |

### Observations

- One action per service period. A restaurant with separate lunch and dinner service does it twice a day.
- **The check proves the alert was audible once.** It cannot prove the tablet stays awake and audible all evening. That depends on the device (see UJ-10).

## UJ-03. Telephone order, pay at pickup

- **Actor:** a customer calling the restaurant; the AI; staff, afterward.
- **Trigger:** the customer calls the restaurant's existing public number.
- **Preconditions:**
  - Staff-first answering, with the carrier forwarding busy and unanswered calls (D2).
  - The telephone channel is in the Automatic ordering state: within ordering hours, no pause, and the order screen ready (ER1, ER3).
  - Payment configuration A or B, or C with the owner's pay-at-pickup exception (F3).

```mermaid
flowchart TD
    A["Customer calls the restaurant"] --> B{"Do staff answer?"}
    B -- "Yes" --> B1["Staff handle the call themselves"]
    B -- "Busy or no answer" --> C["Carrier forwards the call. The AI answers and says it is an AI assistant"]
    C --> D{"Channel state"}
    D -- "Information only" --> D1["AI answers questions. No order is taken"]
    D -- "Automatic ordering" --> E["AI takes items and required modifiers"]
    E --> F["Pickup name, contact number, permission for order texts"]
    F --> G{"Allergy question"}
    G -- "Yes, unsure, or no answer" --> G1["No order. Transfer or callback request"]
    G -- "No" --> H["Read-back, total and pickup estimate"]
    H --> I{"Customer confirms?"}
    I -- "Wants a change" --> E
    I -- "Yes" --> J{"Revalidation passes?"}
    J -- "No" --> J1["Customer is told what changed, or that no order was placed"]
    J -- "Yes" --> K["Order accepted. AI gives the order number"]
    K --> L["Order screen alerts staff, UJ-08"]
```

### Normal sequence

1. The restaurant's phone rings. Staff are busy, and the carrier forwards the call (D2, D3).
2. The AI answers and introduces itself as an AI assistant for the restaurant (C8).
3. The customer says what they want. The AI matches each item, asks for required choices, and asks which item is meant when more than one matches (D1). A sold-out item leads to an offer of alternatives (B5).
4. The AI takes a pickup name and confirms the contact number. It asks whether the customer would like text updates about this and future orders from the restaurant. Whether a returning customer can skip this question depends on provider and legal verification. Until then it is asked on each order (C3, C8).
5. The AI asks whether anyone has a food allergy, unless the customer has already said (B7).
6. The AI reads back the order, the total, and the estimated pickup time. It says that payment is at pickup, and mentions a cash discount where the restaurant has one (C1, F7).
7. The customer confirms.
8. The system revalidates and accepts the order. The AI gives the order number (C1).
9. A customer who agreed to texts receives the acceptance text, with the order reference, total, pickup estimate and private tracking link (C9, E7).
10. Staff handle the order as in UJ-08.

Beyond the food, a first-time customer is asked for three things: a name, a number with permission to text, and the allergy answer. If reuse of a consent is verified, a returning customer is asked for two.

### Alternative and failure paths

| Situation | What the customer experiences | What the restaurant sees | Reference |
|---|---|---|---|
| Ordering is paused, the screen is not ready, or it is outside ordering hours | The AI says it cannot take orders now and answers questions. A callback is offered only when staff would see it | Nothing, or a callback request | ER1, C4, C5 |
| The answer to the allergy question is yes, unsure, or silence | The AI explains that staff must confirm, and that no order has been placed. It offers a transfer where there is a verified staff number, taking callback details first. Otherwise it takes a callback request | A callback request carrying the unconfirmed order, with the alert in UJ-16 | B7, C5 |
| The order is over the automatic limit | The same: transfer or callback request | A callback request, with the alert in UJ-16 | ER2, C5 |
| The request is catering | The inquiry in UJ-17 | A catering inquiry | G1 |
| The customer asks for a person, or the AI cannot understand after three attempts | UJ-05 | A call, or a callback request | D1, D3 |
| The price, contents or preparation time changed before acceptance | The AI explains the change and asks again | Nothing | C4 |
| The call drops | UJ-05 | Depends on when it dropped | C1, C9 |
| Acceptance fails after confirmation | The AI says plainly that no order was placed. If the call has ended, a text says so | A flag to call the customer, if no text could be sent | C4, C9 |
| A second unpaid order from the same number while the first is still open | The AI does not accept it, does not say why, and offers a transfer or callback | A callback request | C12 |
| The number has a known opt-out from texts | The AI does not ask about texts. It says only that text updates are unavailable for that number and how to restore them. The order goes ahead | The order | C8 |
| The restaurant takes online payment only, and has not allowed telephone pay at pickup | The AI explains how to order and gives the web ordering address. It answers questions, takes safety reports and helps with existing orders. It offers an order callback only if staff are authorized to fulfil one | Nothing, or a callback request | F3 |

### Outcomes

- **Customer:** an order number, a total and a pickup estimate, without waiting for staff. Or a plain statement that no order was placed, and what happens next.
- **Restaurant:** an accepted order on the screen with the amount due. No call was answered by staff.

### Dependencies

- **Provider dependency:** the restaurant's carrier must forward on both busy and no answer, ahead of any voicemail (D10). The carrier's no-answer interval is the time a customer waits before the AI answers.
- **Provider dependency:** several callers at once, and what a caller hears when LogicShades cannot answer (D10).
- **Proposed** requirements used: carrier call forwarding with the number staying with the restaurant (D2); the telephone behaviour table (D3).

### Observations

- **The wait before the AI answers is set by the carrier.** **Recommendation:** at onboarding, set no-answer forwarding to the shortest interval the carrier allows. **Assumption:** this is usually 15 to 30 seconds.
- **The quoted pickup time is only as good as the rush setting.** If staff forget to set "Busy", the AI quotes the normal time. The correction is the acknowledge action, which lets staff change the time and tells the customer (C6, C9). No further mechanism is recommended.
- **Asking for texts may take longer than one sentence.** A provider's registration can require disclosures to be spoken with the question (D10). That is a reason to ask once, not on every call, and it is unverified.
- **A customer whose call dropped may call back and order again.** The unpaid-order safeguard catches this and sends it to staff, who can see both the first order and the callback (C12).

## UJ-04. Information call and order status inquiry

- **Actor:** a caller; the AI.
- **Trigger:** a forwarded call that is not an order.
- **Preconditions:** the telephone channel is in Automatic ordering or Information only (ER1).

### Information

1. The caller asks about hours, the address, parking, the menu or a policy.
2. The AI answers from the restaurant's approved information. Prices, hours and availability come from the system (B6).
3. If the answer is not known, the AI says so and offers a person or a callback (B6, C5).

No alert is raised at the restaurant for an information call (C5). The call is counted in the telephone report (J5).

### Order status

1. The caller asks about an existing order.
2. The AI asks for the order number, and checks it against the contact number on the order (D4).
3. If they match, the AI says whether the order is accepted, acknowledged or ready, and gives the expected pickup time. It changes nothing.

| Situation | What happens | Reference |
|---|---|---|
| The caller has no order number, or the details do not match | No order information is given. The AI offers a person or a callback | D4, C12 |
| The caller wants to change or cancel the order | The AI does not do it. The request reaches staff with the order-style alert (UJ-16). Nothing is changed or cancelled automatically | C3, C5 |
| The caller reports an allergy | UJ-15 | B7 |

### Observations

- **Many telephone customers will not have their order number.** They heard it once. Those who accepted texts have it in writing, with a private tracking link, so they rarely need to call. The customers most likely to ask are the ones least able to pass the check.
- Telephone order status is already a deferral candidate for Phase 1F. This journey supports deferring it. A late allergy report does not depend on it: the concern reaches staff even when the order cannot be identified (UJ-15).

## UJ-05. Transfers, dropped calls and telephone failures

- **Actor:** a caller; the AI; staff.
- **Trigger:** the caller wants a person, the AI cannot help, or the call or the service fails.

### Asking for a person

| Restaurant setup | What happens | Reference |
|---|---|---|
| A verified staff number exists | The AI offers to take callback details first, then transfers. If staff answer, the AI leaves the call. If the transfer fails or reaches voicemail, the details already taken stand as a callback request | C5, D3 |
| No verified staff number, which is allowed in Staff-first | The AI takes a callback request | D3 |
| No transfer and no callback is possible, for example because the order screen is not ready | The AI says staff cannot be reached now, asks the caller to try again shortly, and promises nothing | D3 |

### Dropped calls

| When the call drops | What happens | Reference |
|---|---|---|
| Before the customer confirmed | Nothing is created. The call is recorded as abandoned | D3, D7 |
| After the customer confirmed, before acceptance | Processing continues. The customer is told the outcome by text if permitted. Otherwise the order is flagged for staff | C1, C9 |
| After acceptance, before the order number was given | The acceptance text carries the order number, total and estimate, if permitted. Otherwise the order is flagged: the customer may not know it was placed | C9 |

### Service failures

| Failure | Staff-first | Reference |
|---|---|---|
| The AI fails before answering | The call goes to the verified staff number where there is one. Otherwise what the caller hears is unverified | D3 |
| The AI fails during a call | The call passes to the verified staff number where possible. No order exists unless it was already accepted | D3 |
| LogicShades or its telephone provider is down | The restaurant's phone rings as it always did. Unanswered calls are not picked up. LogicShades notifies affected owners | D3, X1 |
| The channel is Disabled while forwarding is still set at the carrier | A forwarded call goes to the verified staff number, or is declined | D3 |

### Dependencies

- **Provider dependency:** detecting that a transfer was answered by a person and not by voicemail; what a caller hears when a forwarded call cannot be answered or is declined (D10).

### Observations

- **In Staff-first, a transfer will usually fail on a busy night.** The AI has the call because staff did not answer. Transferring to a cook's mobile means the caller waits through a second ring-out before the callback is taken. **Confirmed** (D3): where a restaurant has no reliable transfer destination, callback requests are preferred to transfers. This also removes the pilots' reliance on voicemail detection.
- **No circular routes** (**Confirmed**, C5). A customer is never sent along a telephone route that returns to the AI, and is never told staff can be reached at once when they cannot.
- **An outage does not need the founder in real time in Staff-first.** The restaurant's phone keeps ringing. In AI-first the owner would have to turn forwarding off at the carrier before any call got through. This is a practical reason to keep the pilots on Staff-first.

## UJ-06. Web or QR order, pay at pickup

- **Actor:** a customer on their own phone or computer.
- **Trigger:** the customer opens the restaurant's ordering page from a link, an "Order Online" button or the QR code (E1, E8).
- **Preconditions:** the web channel is in the Automatic ordering state, and the restaurant uses payment configuration A or B (ER1, F3).

### Normal sequence

1. The page shows the restaurant, its hours, whether orders can be placed now, and the current preparation time (E1).
2. The customer browses or searches the menu, chooses items and modifiers, and builds a cart. Sold-out items are marked. Items have no free-text box (E2, E4).
3. The customer reviews the cart: subtotal, tax, total and estimated pickup time (E3).
4. At checkout the customer gives a pickup name and mobile number, chooses whether to receive text updates about this and future orders from the restaurant, and answers the allergy question Yes or No. Neither choice is pre-selected, and the text permission is separate from any terms (E3, E4, C8).
5. One optional field takes special instructions. Beside it, the page says that anything entered there needs the restaurant's confirmation before an order is placed (E4).
6. The customer chooses "Pay at pickup", where the restaurant also offers online payment. A cash discount is disclosed where there is one (F3, F7).
7. The customer receives a one-time code by text and enters it (E6).
8. The customer places the order. The system revalidates and accepts it (E3, C1).
9. The confirmation page shows the order number, items, total, "Pay at pickup", the pickup estimate and the restaurant's contact details. The same private page then tracks the order. A customer who chose texts also receives the acceptance text (E7, C9).
10. Staff handle the order as in UJ-08. The customer pays at the counter (UJ-11).

### Alternative and failure paths

| Situation | What the customer experiences | What the restaurant sees | Reference |
|---|---|---|---|
| Ordering is paused, or outside ordering hours | The menu can be browsed. The page says clearly that orders cannot be placed | Nothing | E9 |
| The allergy answer is Yes | No order is placed. The page explains that the restaurant must confirm, and offers a callback request carrying the cart | A callback request carrying the cart, with the alert in UJ-16 | E4, B7 |
| The customer entered special instructions | The same. The customer was told before submitting | A callback request carrying the cart, with the alert in UJ-16 | E4 |
| The cart is over the automatic limit | A callback request carrying the cart | A callback request, with the alert in UJ-16 | E9, C3 |
| A price or availability changed since the cart was built | The change is explained, and the customer confirms again | Nothing | E3 |
| The code does not arrive, or the number cannot receive texts or has opted out | The customer is offered online payment where the restaurant has it, or a reachable restaurant contact. A code is never sent around an opt-out | Nothing | E6, C8 |
| A second unpaid order from the same number while the first is still open | Neutral wording that mentions no other order and gives no reason. The customer can pay online where that is offered, or ask for a callback. No order is created automatically | A callback request, if the customer asks for one | C12 |
| The customer refreshes, or taps "Place order" twice | One order | One order | C12 |
| The screen becomes unready, or a safety pause is set, before acceptance | The page says the order could not be placed. The customer can try again shortly | Nothing | C1 |
| The customer closes the browser straight after placing the order | A text with the private link, if texts were chosen | The order. If no text was permitted and the page was not seen to be viewed, it is marked "confirmation view unconfirmed" | E7 |
| The customer never collects | A reminder text, if permitted | An unpaid, uncollected order (UJ-13) | C9, C11 |

### Outcomes

- **Customer:** an accepted order and a private tracking page, with no account and no app.
- **Restaurant:** an accepted order from a verified mobile number, with no staff time spent taking it.

### Dependencies

- **Provider dependency:** an unpaid web order depends entirely on text delivery. Whether a verification code can reach a number that has opted out of texts is unverified (E12, UJ-18).
- **Proposed** requirements used: the period after which the private link stops showing details (E7).

### Observations

- **Verification before the final tap.** **Recommendation:** the code is entered before "Place order", so that the final tap leads straight to an accepted order.
- **The special instructions field costs an order each time it is used.** The customer is warned, and the restaurant gets a call to make. How often it is used should be measured in the pilot. The remedy is better modifiers, set up in UJ-01 and maintained in UJ-20.

## UJ-07. Web or QR order, paid online through Helcim

- **Actor:** a customer; Helcim, as the payment processor; staff, afterward.
- **Trigger:** at checkout the customer chooses to pay online.
- **Preconditions:**
  - Payment configuration B or C (F3).
  - The restaurant has its own Helcim merchant account, and the owner has verified a test transaction in it (F12).
  - A live test payment and its reversal or refund have succeeded, and the restaurant has supplied its no-show and refund policy (F12).

### Normal sequence

1. Steps 1 to 5 of UJ-06. No one-time code is needed for an order paid online (E6).
2. The customer chooses "Pay online", sees the restaurant's no-show and refund policy, and may add a tip (E5, F8, F10).
3. The customer proceeds to payment, having confirmed the order and its total. An open payment form is not an accepted order.
4. The system validates the complete order and records a pending order and a payment reference. The pending order is not shown to the kitchen (F5).
5. Helcim's payment form opens inside the page, for the exact amount, accepting cards only. The customer has ten minutes to pay (**Provisional**, F5).
6. The customer enters the card details in Helcim's form and submits. LogicShades never sees the card.
7. The page says the payment is being confirmed. LogicShades obtains the result from Helcim itself, and checks the merchant, type, amount, currency and outcome (F5).
8. The system revalidates the order, accepts it, and releases it to the kitchen (F5).
9. The confirmation page shows the order number and "Paid online". A customer who chose texts also receives the acceptance text (E7, C9).
10. Staff handle the order as in UJ-08. The order screen shows "Paid online", so the customer is not charged again at the counter (F4).

```mermaid
stateDiagram-v2
    [*] --> FormOpen: Order validated, pending order recorded
    FormOpen --> Checking: A result, a notification, or a check falls due
    FormOpen --> Lapsed: Ten minutes pass, or ordering is paused. The form is removed
    Checking --> Declined: Helcim shows a declined payment
    Checking --> Paid: Helcim shows one approved purchase for the exact amount
    Checking --> Unknown: No conclusive answer yet
    Declined --> FormOpen: Customer tries again
    Unknown --> Paid: Established within five minutes
    Unknown --> Declined: Established as declined
    Unknown --> Expired: Five minutes pass, or ordering is paused
    Paid --> Accepted: Revalidation passes
    Paid --> Returned: No valid order can be accepted
    Lapsed --> Returned: A payment is found later
    Expired --> Returned: A payment is found later
    Lapsed --> [*]: No payment is ever found
    Expired --> [*]: Established as not paid
    Accepted --> [*]
    Returned --> [*]
```

"Returned" means a corrective reversal or refund made automatically (F5). An order reaches the kitchen only from "Accepted".

### Three situations that must not be confused

**Confirmed** (F5).

| Situation | What happens |
|---|---|
| The payment outcome is unknown | It stays under reconciliation. It is not treated as failed, and nothing is returned until the outcome is established |
| The payment is verified, but the order cannot be accepted: the order screen is not ready, a safety pause is set, an item sold out, or the checkout expired | The payment is returned immediately. There is no waiting period |
| The order was accepted, and the restaurant then loses its connection | The order stays accepted and paid. It is never cancelled automatically. The escalation in UJ-08 and UJ-10 applies |

### Alternative and failure paths

| Situation | What the customer experiences | What the restaurant sees | Reference |
|---|---|---|---|
| The card is declined | The page says so. The customer can try again, or choose pay at pickup in configuration B | Nothing | F5 |
| The customer leaves before submitting | Nothing is charged, and no order exists | Nothing | F5 |
| The ten minutes pass before payment | The form disappears, and the customer is asked to review the order again. Nothing has been charged | Nothing | F5 |
| The customer still pays on a lapsed form, for example in another tab | The payment succeeds at Helcim. No order is placed. The payment is returned, and the page says so | A returned payment in the day's records | F5 |
| The outcome is unknown | "We are confirming your payment." No second payment can be started from that checkout | Nothing | F5 |
| Five minutes pass and the outcome is still unknown | The checkout expires. The page says that no order was placed, that the payment is still being verified, that any confirmed charge will be corrected automatically, and that the customer should not pay again yet. It gives a support reference. No retry is offered for that checkout. The five minutes are never taken as proof that the payment failed | Nothing | F5, E7 |
| Ordering is paused while the payment form is open | The checkout expires and the form disappears. A payment that still gets through is returned. The checkout is never revived | Nothing | F5, A4 |
| A payment is found after the checkout expired | It is returned | A returned payment in the day's records | F5 |
| Two payments succeed for one checkout | One order. The additional payment is returned | One order, paid once | F5, F6 |
| The customer refreshes or submits twice | One payment and one order. A customer who returns through the same session or the private link sees the state of that checkout, and cannot pay again while it is unresolved | One order | C12, E3 |
| The customer closes the browser after submitting | Processing continues. The outcome is on the private page when they return, and goes by text if they chose texts | The order, if accepted | F5, C9 |
| Helcim is unavailable | Configuration B offers pay at pickup only. Configuration C says online ordering is unavailable, and is never switched to pay at pickup silently | Nothing | F3 |
| A corrective reversal or refund fails or is uncertain | The page shows the return as started, not as complete | A financial exception for the owner. It goes to LogicShades at the end of the business day (UJ-22) | F5, F9 |

### Customer communication

**Confirmed** (F5, E7, C9). The private checkout and tracking page is the one place that always works. A text is sent only where the customer chose order texts.

| Moment | What the page shows |
|---|---|
| Payment being confirmed | The payment is being confirmed, and the customer should not pay again |
| Order accepted | Order number, "Paid online", pickup estimate |
| Payment declined | No order placed, nothing charged |
| Checkout expired, payment still being verified | No order was placed. Verification continues, and the customer should not pay again yet. A support reference |
| Correction pending | No order was placed, and the charge is being returned. A support reference, and how to contact the restaurant |
| Correction confirmed | The return has been confirmed by the processor. No promise about when the customer's bank shows it |
| Correction failed | The return has not gone through and is being investigated. The support reference |

Where the customer needs to be contacted and no text is permitted, the owner sees a financial exception with the same support reference.

### Outcomes

- **Customer:** an accepted, paid order. Or no order, with any charge returned and a page that says so.
- **Restaurant:** a prepaid order clearly marked as paid, with the money in its own Helcim account.

### Provider dependencies

The journey does not assume any of these. Each is on the verification list in F15.

| # | Unverified Helcim behaviour | How the journey copes without it |
|---|---|---|
| PD-1 | A payment form cannot be shown to be invalidated early. Helcim's token lasts up to 60 minutes | Removing the form from the page is not treated as invalidating it. A lapsed checkout is still checked for a late payment until Helcim's token can no longer be used |
| PD-2 | No documented signal that a customer has submitted a payment | No submission event is assumed. The five-minute clock needs a conservative starting point, defined in technical design |
| PD-3 | The complete invoice-number matching workflow: that LogicShades' reference stays on every transaction, including a declined one, and finds it reliably | Every path that says "a payment is found" relies on this. It is not a confirmed capability. If it fails, this journey needs redesign |
| PD-4 | Whether a declined attempt ends the form, and whether a form can be shown again after a refresh | The journey assumes a new form for each attempt, and a check with Helcim before a new form is issued |
| PD-5 | Reading the batch state and choosing a reversal or a refund. Helcim's documentation shows an open or closed flag on a batch | The state is checked each time. No closing time is assumed. The customer is told the charge "is being returned", with no time promised |
| PD-6 | Which transactions produce a notification | A notification only prompts a check. Nothing relies on one arriving |
| PD-7 | That the card-only setting hides bank payment and Google Pay | Checked in onboarding before a restaurant goes live |
| PD-8 | How a tip is carried and reported | Tipping stays off until verified (F8) |

### Observations

- **Removing the form reduces late payments and does not end them.** A second tab, or a device that slept, can still hold a working form. The corrective path stays essential.
- **A paid order can be lost to a short connection drop at the restaurant.** The owner has decided to keep the immediate return. A recovery window stays a candidate if the pilot shows this happens often (F5).

## UJ-08. Restaurant handling of an accepted order

Every ordering channel ends here.

- **Actor:** restaurant staff, on the shared order screen. The owner, when escalation reaches them.
- **Trigger:** the system accepts an order (C1, step 9).
- **Preconditions:** the order screen was ready at acceptance (ER3).

```mermaid
stateDiagram-v2
    [*] --> Accepted: System accepts the order
    Accepted --> Acknowledged: Staff acknowledge
    Acknowledged --> Ready: Staff mark ready
    Ready --> Collected: Staff mark collected
    Acknowledged --> Collected: Direct collection, customer already present
    Ready --> Acknowledged: Correction, one step back
    Collected --> Ready: Correction, if it had been Ready
    Collected --> Acknowledged: Correction, after direct collection
    Accepted --> Cancelled: Staff cancel, with a reason
    Acknowledged --> Cancelled: Staff cancel, with a reason
    Ready --> Cancelled: Staff cancel, with a reason
    Collected --> [*]
    Cancelled --> [*]
```

"Not collected" is one of the cancellation reasons. "Payment exception" leaves the order Collected. A correction returns an order to the status it actually had (C10).

### Normal sequence

| Step | Staff action | What the customer gets | Reference |
|---|---|---|---|
| 1 | None. The order appears with a sound and a visual alert. It shows the items, modifiers, kitchen notes, pickup name, quoted pickup time and payment situation: "Pay at pickup" with the amount due, or "Paid online" | The acceptance text, if texts are permitted | C1, F4, C9 |
| 2 | **Acknowledge**, in one action. Staff can change the pickup time in the same action | No text. The private order page shows Acknowledged. A text goes only if the time moves 10 minutes or more later than the last one given, or if the customer had been warned | C7, C9 |
| 3 | Prepare the food | Nothing | |
| 4 | **Mark ready** | A "ready for pickup" text. The order page updates | C9 |
| 5 | The customer arrives and gives the pickup name. A pay-at-pickup customer pays through the restaurant's POS (UJ-11). A prepaid customer pays nothing | The food | F4 |
| 6 | One final action: **Collected** for a prepaid order, or **Paid & Collected** for a pay-at-pickup order | Nothing | F4, C2 |

**Direct collection (Confirmed, C2).** When the customer is already at the counter, staff go from Acknowledged straight to Collected. No Ready text and no reminder is sent, and no Ready time is recorded. An unresolved allergy warning still has to be dealt with first.

An order takes two or three actions on the order screen, plus the POS entry for a pay-at-pickup order. A normal order sends the customer two texts: acceptance and Ready.

### Alternative and failure paths

| Situation | What happens | Reference |
|---|---|---|
| Nobody acknowledges | The alert repeats at 1 minute. At 2 minutes the owner is alerted and the safety pause stops new orders on every channel. At 5 minutes, or half the quoted preparation time if earlier, the customer is warned not to travel yet. A customer who was warned is told when staff do acknowledge. All values are provisional | C7, A4, C9 |
| The kitchen is running late | Staff change the pickup time. The customer is told once it is 10 minutes or more later than the last time they were given, counting several small changes together | C6, C9 |
| An order carries an allergy warning | UJ-15 | B7 |
| Ready was pressed by mistake | Staff step the order back. The customer has already been told it is ready, so the screen prompts staff to contact them. No message is repeated | C10 |
| Collected was pressed by mistake | Staff step the order back to the status it actually had. No payment is reversed or repeated, and an external payment record is corrected explicitly | C10, F4 |
| An order is handed over without payment | Staff press **Payment exception**. The order is Collected, and the amount stays in the owner's needs-attention list until the owner resolves it | F4 |
| A request arrives about an existing order: an allergy, a change or a cancellation | It alerts staff like a new order (UJ-16) | C5, B7 |
| Staff are required to call a customer | The call is shown on that order. A safety or financial obligation is never cleared just because the order closes | C9 |
| The customer does not come, or an item runs out | UJ-13 | C11 |
| Staff forget to mark an order collected | It stays on the screen, marked unresolved, after the service period. It is not a financial exception | C10 |
| The order screen loses its connection | UJ-10. An accepted order is never cancelled because of it | ER3, F5 |

### Outcomes

- **Customer:** knows when the kitchen has seen the order, when it is ready, and if it will be late.
- **Restaurant:** every accepted order is either collected or cancelled with a reason. Nothing expires by itself.

### Dependencies

- **Provider dependency:** whether the chosen device can sound an alert when asleep, locked or muted, and whether accepted orders stay visible offline (ER3).
- The rules this journey depends on are decided.

### Observations

- **A one-person kitchen on a Friday night will hit the 2-minute safety pause.** The owner has kept the value for the pilot. The pilot measures how many pauses occur, how long they last, how many locations are affected and how long ordering takes to resume (C7).

## UJ-09. Rush controls: preparation time, sold-out items, pause and resume

- **Actor:** restaurant staff, on the order screen.
- **Trigger:** the kitchen falls behind, an item runs out, or staff need a break in new orders.

| Control | What staff do | Effect | Reference |
|---|---|---|---|
| Rush level | Choose Normal, Busy, Very busy or a custom time | New orders on every channel are quoted the new time. Times already given stay as they are. The level resets after the service period | C6 |
| One order's time | Change it when acknowledging, or later | The customer is told if it moves 10 minutes or more later | C7, C9 |
| Sold out | Mark an item sold out, and restore it | The AI and the page stop offering it. It stays sold out for the business day. Accepted orders are not changed | B5 |
| Pause | Pause new orders for 15, 30 or 60 minutes, or until resumed | Every channel becomes Information only. Open web checkouts expire. Existing orders carry on. A timed pause ends by itself | A4, ER1, F5 |
| Resume | Press Resume on the banner, or resume while acknowledging the last outstanding order | Ordering reopens, unless another restriction applies | A4 |

### Alternative and failure paths

| Situation | What happens | Reference |
|---|---|---|
| An item sells out after an order containing it was accepted | Staff contact the customer, and cancel the order if it cannot be fulfilled (UJ-13) | B5, C11 |
| Staff leave an "until resumed" pause on | Ordering stays closed. Nothing reminds anyone | A4 |
| A safety pause was set and nobody clears it | Ordering stays closed until staff or the owner clear it. The owner was alerted when it was set. The location appears in the administrator's exceptions view (**Proposed**) | A4, C7, J8 |
| A customer confirmed just as a pause began | A telephone order just confirmed is honoured through a routine pause, and not through a safety pause or an emergency closure. An open web payment form is not an order: it expires, and a payment that still arrives is returned | C1, F5 |

### Observations

- **Raise the rush level before pausing** (**Confirmed**, A1). A longer quoted time keeps orders coming, and a pause stops them. The walkthrough teaches this, and never discourages pausing at once for a real safety or operational problem.
- **Three different stops.** A routine pause, a safety pause and an emergency closure differ in who sets them, what they stop and who clears them (A4).
- **A forgotten pause is a silent loss.** The owner removed reminder timers on purpose, to keep the product simple. **Recommendation:** the timed choices are offered first and "until resumed" last. The pilot's pause measures will show whether more is needed.
- These controls are what a single person can do in a few seconds between tickets. Nothing here needs the owner or LogicShades.

## UJ-10. Order screen connectivity loss and recovery

- **Actor:** staff and the owner.
- **Trigger:** the order screen device loses its connection, loses power or fails.

### Normal sequence

1. The device stops contacting the system.
2. After 60 seconds the screen is not ready. Every channel becomes Information only. Callers and web customers are told orders cannot be taken (ER1, ER3).
3. The owner is alerted once for the occurrence. Repeated alerts are avoided if the connection keeps dropping (ER3).
4. Orders already accepted stay accepted. Any that were not yet acknowledged escalate as usual: the owner is alerted at 2 minutes, and the customer is warned at 5 minutes (C7, F5).
5. Staff or the owner restore the connection. The same device is ready again without a new check in the same service period (ER3). Orders accepted before the loss appear with their alert.
6. If a safety pause was set meanwhile, staff clear it to reopen ordering (A4).

### Alternative and failure paths

| Situation | What happens | Reference |
|---|---|---|
| An order is accepted in the last moments before the loss is detected | The order is real and may not be visible at the restaurant. The owner is alerted at 2 minutes, and the customer is warned at 5 | C7 |
| The connection stays down | Staff keep working from what the device still shows, if it shows anything. The owner or staff phone customers they cannot serve, and cancel those orders when the screen is back (UJ-13) | X1 |
| A prepaid order cannot be fulfilled | It is cancelled for a restaurant-related reason, and refunded in full when staff confirm (UJ-13) | C11, F9 |
| The device is lost, broken or revoked | The owner authorizes another device, and makes it the primary alert device | A2, X1 |
| LogicShades itself is down | The restaurant's phone rings as normal in Staff-first. The ordering page is unavailable. LogicShades notifies owners | D3, X1 |

### Working through an outage

**Confirmed** (A2).

1. **The owner's phone.** The owner signs in through a mobile browser and manages live orders: changing a time, cancelling, and calling customers. This does not make the location ready to take new orders.
   - While the primary alert device is unavailable, the owner sees a prominent warning. Looking at an order does not acknowledge it.
   - The owner's acknowledgement stops escalation only after they confirm that the kitchen has actually received the order.
   - If the kitchen cannot be reached, escalation and the customer warning carry on as usual.
2. **Taking over on a second device.** The owner makes a second authorized device on mobile data the primary alert device, by hand. There is only ever one, and every device shows which one receives alerts.
3. The takeover does not resume ordering by itself. A pause that was in force stays in force until someone clears it.
4. An action already taken on one device is not applied again from another.
5. Nothing switches automatically, and nothing works without a connection.

6. The device taking over completes the audible readiness check before it counts as ready (ER3).

### Dependencies

- **Provider dependency:** whether the device keeps showing accepted orders when it is offline, and whether it can alert when asleep or locked (ER3).

### Observations

- **The exposure is bounded.** At most the orders accepted during one 60-second window can be invisible, and the owner hears about the first within two minutes. This is the strongest protection in the product against an order nobody knows about.
- **Pauses during an outage.** An outage often sets a safety pause as well. Taking over on another device leaves that pause in place until someone clears it.

## UJ-11. Taking payment at pickup through the existing POS

- **Actor:** restaurant staff at the counter.
- **Trigger:** the customer arrives to collect.
- **Preconditions:** the restaurant's approach and entry method were chosen and verified at onboarding (H4, UJ-01).

### By approach

| Approach | What staff do at the counter | Reference |
|---|---|---|
| Standalone | Take payment for the total on the order screen in the restaurant's usual way. Press **Paid & Collected** | H4, F4 |
| Single-line entry | Key one "LogicShades Order" line in the POS for the amount the order screen says to enter. Take payment. Press **Paid & Collected** | H4, F4 |
| Itemized entry | Key each item in the POS. Take payment. Press **Paid & Collected** | H4, F4 |
| An order paid online | Take no payment. Where the POS supports it, record the sale against a "LogicShades Prepaid" payment method. Press **Collected** | H4, F4 |

### The amount to enter

**Confirmed** (H4). The order screen shows the amount to key, according to the method verified at onboarding.

| Case | What the order screen shows staff |
|---|---|
| The POS adds tax | The food subtotal. The POS total must equal the order total |
| The POS line is tax-inclusive | The total, tax included |
| The order mixes taxable and non-taxable items, and one line would misstate the tax | One amount for each tax treatment, entered as separate lines (**Proposed** detail of H4's grouped entry) |

### Alternative and failure paths

| Situation | What happens | Reference |
|---|---|---|
| The POS total differs from the order total | The customer pays the accepted total. Staff adjust the POS entry, and the owner checks prices afterwards (UJ-20) | B2 |
| The customer pays cash where there is a cash discount | Staff apply the discount in the POS. LogicShades records the payment as collected externally, at the amount that was due | F7, J2 |
| The customer adds something at the counter | It is rung up in the POS as an ordinary sale. The LogicShades order is not changed | C3 |
| Staff nearly charge a prepaid customer | The order screen shows "Paid online" prominently, and its final action is Collected, not Paid & Collected | F4 |
| The customer leaves without paying | Staff press **Payment exception**. The order is Collected. The owner later resolves it as externally paid or as confirmed unpaid, with a reason. It is the restaurant's matter and does not go to LogicShades | F4 |
| Paid & Collected was pressed for an order that was not paid | Staff correct the external payment record explicitly. No real payment is touched | F4 |
| The POS line prints a kitchen ticket | It should not: the line is kept off kitchen printers at onboarding. If that cannot be done, the restaurant follows its documented procedure | H4 |

### Outcomes

- **Customer:** pays once, the total they were quoted.
- **Restaurant:** the sale is in its own POS and its own card processor, and the order is closed in LogicShades.

### Dependencies

- **Provider dependency:** each restaurant's POS must support a variable-priced item, the right tax setting for it, keeping it off the kitchen printer, and a custom payment method for prepaid orders. These are checked per restaurant (H4). Square's custom payment methods are only partly documented (H2).

### Observations

- **Single-line entry is the least work and the most robust.** Staff key one number that LogicShades gives them, so the POS price list never has to match. Itemized entry repeats the whole order by hand and exposes every price difference. **Confirmed** (H4): verified single-line entry is the pilot default where the POS supports it, and itemized entry is kept where it is required.
- **At the counter it is one POS line, one payment and one tap.** With direct collection, a whole order is two taps on the order screen.
- **A tip on a prepaid order reaches staff through the restaurant's own process.** Nothing in the requirements covers it, and nothing needs to in the MVP.

## UJ-12. End-of-day reconciliation

- **Actor:** the restaurant owner.
- **Trigger:** the end of the business day, or the next morning.
- **Preconditions:** the daily summary report (J4, F11).

### Normal sequence

1. The owner opens the daily summary for the business day.
2. **Open items.** Orders that are neither Collected nor Cancelled are listed. The owner or staff close each one (UJ-13).
3. **Pay at pickup.** "Payments collected externally" is compared with the POS. With single-line entry, that is the day's total for the "LogicShades Order" item.
4. **Online payments.** Gross online payments, refunds and reversals are listed with their Helcim references. The summary shows anything present on one side only (**Proposed**, F11).
5. **Unresolved financial exceptions** are listed with what each one needs (UJ-14, UJ-22).
6. **External payment exceptions** are listed separately. The owner resolves each as externally paid or as confirmed unpaid, with a reason (F4).

### Alternative and failure paths

| Situation | What happens | Reference |
|---|---|---|
| The pay-at-pickup figure does not match the POS | The owner looks for an order marked collected and not rung up, or the reverse. LogicShades holds no POS data, so this is done by eye | H4, F11 |
| A payment appears at Helcim and not in LogicShades | It is shown as a discrepancy. If it belongs to a LogicShades checkout it is corrected under F5. Otherwise it is ignored | F5, F11 |
| A refund was made directly in Helcim | It is recorded against the order when discovered (**Proposed**) | F9 |
| The owner does not look | Genuine financial exceptions still go to LogicShades at the end of the business day. Forgotten Collected taps do not | F9, C10 |

### Observations

- **Helcim's day is not the restaurant's day.** Helcim's default is to settle card batches at 5 PM in the account's time zone, and the merchant can choose another time (F2). A dinner payment can fall into the next day's batch and deposit. **Confirmed** (F11): business-day reporting is kept separate from the processor's settlement and deposit reporting. **Proposed:** the summary reconciles payment by payment, by reference, and says plainly that deposits follow Helcim's batches.
- **The owner should not have to read a report to learn that nothing is wrong.** **Confirmed** (J4): the summary opens with a needs-attention list, which includes external payment exceptions and unresolved callback requests.
- **"Payments collected externally" is the amount that was due**, not what the POS took. A cash discount makes them differ. The label should say so.

## UJ-13. Cancellation: by the customer, by the restaurant, and a no-show

- **Actor:** staff, and the owner for a refund decision.
- **Trigger:** an accepted order will not be fulfilled or collected.

A cancellation is irreversible. It takes a reason and an explicit confirmation that shows its financial consequences (C11). The customer is told by text where permitted. Otherwise the order is flagged for staff to call, unless they were already speaking. A duplicate, a test and an unpaid no-show send nothing (C9).

### The customer asks to cancel

1. The customer reaches staff. The AI and the web page do not cancel orders: the AI offers a person or a callback, and the page gives the restaurant's number (C3, E7).
2. Staff cancel with the reason "customer asked".
3. **Unpaid:** nothing more.
4. **Prepaid:** the restaurant's policy applies. The owner decides a full refund, a partial refund or none, and the reason is recorded (F9, UJ-14). Until then the order stays flagged.

### The restaurant cancels

1. Staff contact the customer first where they can (**Proposed**, B5).
2. Staff cancel with a restaurant-related reason: item unavailable, unable to fulfil, unexpected closure, or operational failure (C11).
3. **Prepaid:** the screen shows the financial consequence before staff confirm. On confirmation the full refund runs automatically, and the owner is notified (F9).

### The customer does not come

1. One reminder text goes 30 minutes after Ready, if permitted (C9).
2. Nothing else happens automatically. Staff close the order as "Not collected" once the pickup opportunity has passed, normally at the close of service (C11).
3. **Unpaid:** the restaurant bears the loss. No cancellation text is sent and no staff call is needed.
4. **Prepaid:** no automatic refund. When staff confirm the order was not collected, the restaurant's disclosed no-show policy is applied and recorded against the order. The customer is told the outcome under the policy, where permitted. Recording the policy does not settle the money: where the policy requires a refund, it stays visible as owed until the owner completes it and the outcome is verified. The owner may also authorize a discretionary refund (F10, C9).

### Alternative and failure paths

| Situation | What happens | Reference |
|---|---|---|
| The owner is not there when a prepaid order is cancelled at the customer's request | The order is cancelled and stays flagged. The customer is told the order is cancelled and that the restaurant will decide the refund under its policy (**Proposed** wording) | C11, F9 |
| Staff cancel the wrong order | The confirmation showed the financial consequences before they confirmed. A cancellation cannot be undone, so the customer orders again | C11 |
| The no-show policy is missing, unclear or disputed by the customer | The order is escalated to the owner | F10 |
| The customer arrives after the order was closed as Not collected | The restaurant serves them at its discretion, through its own sales process. The closed order is not reopened. For a prepaid order the owner decides whether a refund is due | C11, F10 |
| Part of a prepaid order cannot be fulfilled | Staff contact the customer. Nothing is substituted and no price is changed without their agreement. Either the rest is fulfilled and the owner completes the refund owed, or the order is cancelled and refunded in full | B5, F9 |
| The refund fails or is uncertain | The order stays unresolved, and goes to LogicShades at the end of the business day (UJ-22) | F9 |
| The restaurant closes unexpectedly | The owner declares an emergency closure, or staff pause new orders at once. Accepted orders stay visible until each is explicitly resolved. The restaurant contacts those customers, and prepaid orders are refunded. A closure stops anything not already accepted. The owner ends it explicitly, and other pauses stay in place | C1, X1, A4 |
| A LogicShades administrator is asked to cancel | Only in exceptional cases, with the restaurant's authorization and a recorded reason | A6 |

### Observations

- **A prepaid no-show no longer needs the owner each time** (OD-8). An order is never treated as a no-show because the reminder was sent; staff must confirm it. The policy and its use are subject to legal verification before launch.
- Staff can do everything here except decide a discretionary refund. Their cancellations for restaurant-related reasons are guarded by the consequence warning, the confirmation, the recorded reason, the audit history and the notice to the owner. There is no second approval step (C11).

## UJ-14. Refunds: full, partial, pending and unknown outcomes

- **Actor:** the restaurant owner, signed in individually (A2).
- **Trigger:** a prepaid order needs money returned at the owner's discretion.
- **Preconditions:** the order was paid online through Helcim. Automatic corrections are separate and are covered in UJ-07.

```mermaid
flowchart TD
    A["Owner chooses a refund and enters the amount"] --> B["System checks the transaction, the batch state and the refundable balance with Helcim"]
    B --> C{"Full or partial?"}
    C -- "Full" --> D{"Batch open?"}
    D -- "Yes" --> D1["Reversal"]
    D -- "No" --> D2["Full refund"]
    C -- "Partial" --> E{"Batch closed?"}
    E -- "Yes" --> E1["Partial refund"]
    E -- "No" --> E2["Kept as pending"]
    D1 --> F{"Outcome verified?"}
    D2 --> F
    E1 --> F
    F -- "Yes" --> G["Recorded. Customer's page updated"]
    F -- "No" --> H["Unresolved. Never retried blindly"]
```

### Normal sequence

1. The owner opens the order, chooses a refund, and enters a full refund or one amount (F9).
2. The system checks the actual transaction and batch state with Helcim, and the remaining refundable balance. No closing time is assumed (F9).
3. The reversal or refund is made, and its outcome is verified.
4. The refund is recorded with its amount, reason, who authorized it, when, and the outcome. The order's status does not change (C11, F9).
5. The customer's private page shows the return as started, then as confirmed. A text is sent where permitted (F5, E7).

### Alternative and failure paths

| Situation | What happens | Reference |
|---|---|---|
| A partial refund is requested while the batch is still open | It is kept as pending, and shown prominently to the owner with when it becomes eligible. The owner completes it, and the refundable amount is checked again first. The customer is never reversed and charged again to imitate it | F9 |
| A pending refund is not completed by the end of the next business day after it became eligible | It is overdue, visible and escalated | F9 |
| It is not known when a pending refund becomes eligible | It stays visible, and is escalated as a financial exception | F9 |
| The amount exceeds the refundable balance | It is refused, with the balance shown | F9 |
| The outcome is unknown after a timeout | It is not retried. The system checks with Helcim. Until the outcome is established the order is unresolved, and it goes to LogicShades at the end of the business day | F5, F9 |
| The owner refunds directly in Helcim | The refund is recorded against the order when discovered (**Proposed**) | F9 |
| Staff ask for a refund | They cannot make one. The owner does | A2, F9 |
| A no-show policy requires a refund | It is shown as owed until the owner completes it and the outcome is verified | F10 |

### Dependencies

- **Provider dependency:** reading the batch state; whether any partial refund is possible while a batch is open; how the refundable balance is read; how an outcome is established after a lost response (F15).

### Observations

- **For dinner orders, pending may be the normal case.** With Helcim's default settlement time, a payment taken at 7 PM sits in an open batch until the next afternoon. The owner has decided to keep completion by the owner for the MVP (OD-9). Automatic submission stays a future candidate.
- A restaurant can choose its settlement time in Helcim, and can settle a batch by hand (F2). **Recommendation:** at onboarding, discuss a settlement time after closing, so that the evening's payments settle the same night. Its effect on deposits and refunds is unverified.
- Helcim's two pages disagree on when a batch closes with auto-settlement off: 48 hours or 24 (F2). Nothing here relies on either.

## UJ-15. Allergy reported after acceptance, and incorrect orders

### An allergy reported after the order was accepted

- **Actor:** the customer; staff.
- **Trigger:** a customer mentions an allergy after their order exists.

| How it is reported | What happens | Reference |
|---|---|---|
| On the same call | The order is reliably identified. The warning is attached, and the kitchen is alerted at once. The AI says the restaurant has not confirmed any accommodation, and offers a transfer or a callback | B7 |
| On a later call | The AI checks the order number against the contact number. If they match, as above. If not, the caller can still report the concern. It reaches staff at once with the order-style alert, even when the order cannot be identified. The caller is given no order information, and nothing is changed automatically | B7, D4, C5 |
| After a web order | The page cannot change an order. It gives the restaurant's number. Staff use "Flag allergy" when the customer calls | E7, B7 |
| At the counter | Staff use "Flag allergy" | B7 |

Then, at the restaurant:

1. The warning is prominent on the order. It alerts staff, repeats, and reaches the owner on the existing timings if it stays unresolved (B7, C7).
2. Staff cannot mark the order Ready, or hand it over, until they have dealt with the warning. This applies to direct collection too (B7, C2).
3. Staff speak to the customer. Either the order goes ahead as the customer agrees, or staff cancel it for a restaurant-related reason, which refunds a prepaid order in full (UJ-13).
4. The order is never changed or cancelled automatically (B7).

**Confirmed** (B7): a warning is resolved only by one explicit staff action, confirming that the concern was reviewed and appropriately resolved. The device or user, the time and the outcome are recorded. Acknowledging the order, or opening a callback request, does not clear it. **Proposed** detail: the action offers two outcomes, "Spoke to the customer, going ahead" or "Cancel the order".

| Situation | What happens | Reference |
|---|---|---|
| The order is already Ready | Staff are alerted at once, and must deal with the warning before the order is collected | B7 |
| The order is already Collected | **Confirmed** (B7): this is handled by a documented procedure, subject to professional safety review before launch. **Proposed** content: the AI gives no medical advice, tells the caller to seek medical help if anyone is unwell, and takes a callback request for the restaurant | B7 |
| Staff cannot reach the customer | The warning stays. The food is not handed over until staff have spoken to the customer at the counter | B7 |

### An incorrect order

- **Trigger:** the customer or staff find that the order is not what was wanted.

| Situation | What happens | Reference |
|---|---|---|
| Found at the counter, pay at pickup | The restaurant puts it right and charges what is right in its POS. The LogicShades order keeps its original items and total | C3 |
| Found at the counter or afterwards, paid online | The owner decides a full or partial refund (UJ-14) | F9 |
| The AI misheard an item | The restaurant puts it right as above, and reports it | D9 |

### Observations

- **AI errors are reported by a simple manual process** (**Confirmed**, D9). **Proposed** content: the owner reports an error directly to LogicShades, and it is logged by hand.
- An accepted order cannot be edited, so after a correction at the counter the LogicShades record and the POS can differ. This is a known limitation (C3). For pay-at-pickup orders the POS is the financial record.

## UJ-16. Callback request, from creation to outcome

- **Actor:** a customer; staff.
- **Trigger:** something that cannot be handled automatically.

### Where callback requests come from

| Source | Gets the order-style alert? |
|---|---|
| Allergy answer of yes or unsure, by telephone or web | Yes |
| Special instructions entered on the web | Yes |
| An order or cart over the automatic limit | Yes |
| A second unpaid order from the same number | Yes |
| An unsupported pricing or tax scenario | Yes |
| A request about an existing order: an allergy or other safety report, a change or a cancellation | Yes, including when ordering is paused and when the order cannot be identified |
| The caller asked for a person, or a transfer failed | Only if the caller had started an order |
| A status question without an order number; a question the AI could not answer | No |
| A catering inquiry | No. It follows UJ-17 |

### Normal sequence

1. The customer is told plainly that no order has been placed and that the request has been passed to the restaurant. No call time is promised, and the customer is not sent along a route that leads back to the AI (C5).
2. The request appears in the callback list on the order screen, marked unmistakably as an inquiry with no accepted order (C5).
3. **A request carrying a potential food order, or concerning an existing order,** alerts staff at once, and repeats after one minute. The owner is alerted at two minutes only if nobody has opened it. It never sets a safety pause (C5).
4. **Any other request** gives a simple notification.
5. Staff open the request. That marks it seen and stops the repeated alerts. It is not yet resolved, and opening it never resolves an allergy warning (C5, B7).
6. Staff call the customer, and record the outcome: Contacted, Converted, Unreachable, Duplicate or No longer required (C5).
7. If the customer orders, staff take the order through the restaurant's own sales process. It is recorded as a converted callback, separately from orders processed by LogicShades (C5).

### Alternative and failure paths

| Situation | What happens | Reference |
|---|---|---|
| Staff cannot call back during the rush | The request stays visible until it has an outcome, and is flagged at the end of the service period | C5, C10 |
| The customer cannot be reached | Staff record "Unreachable". Nothing further is sent to the customer | C5 |
| An outage leaves the restaurant with no reliable way to receive it | No order-related callback is promised. A safety report about an existing order is still taken, and reaches the owner through the alert | C5, D3 |
| The restaurant takes online payment only | The policy is not bypassed silently. If the owner gave the standing authorization at onboarding, staff may take a confirmed callback order for payment at pickup. If not, staff explain the alternatives or decline. A customer is never sent back to a checkout that would stop them again for the same reason | C5, F3 |
| The request involves an allergy or a special requirement | Staff resolve it with the customer before agreeing to fulfil anything | B7, C5 |
| The request is taken outside ordering hours | It becomes actionable at the next opening. The customer is told the restaurant will see it then | C5 |
| The same customer creates two requests | Staff mark one "Duplicate" | C5 |

### Observations

- **Seen and resolved are different** (OD-7, OD-12). Staff silence a request by opening it, and call the customer when the rush allows. The owner hears only about requests nobody has opened.
- **Callbacks are the product's weak point in a rush.** Every one is an outgoing call by the busiest person in the building. The volume depends on how customers answer the allergy question and how often the web field is used, and neither is known. **Recommendation:** count callback requests by reason for each service period from the first pilot day.
- A converted callback is an order LogicShades never sees. The customer gets no texts and no tracking page for it. This is accepted in C5.

## UJ-17. Catering inquiry, by telephone and by web form

- **Actor:** a customer; the owner.
- **Trigger:** a customer asks about catering, a party, an event or a group order.
- **Preconditions:** the owner has catering switched on (G4).

### Normal sequence

1. **Telephone:** the AI recognizes the request, and asks whether the customer means catering if it could be an ordinary large order. It answers approved catering questions and collects what the customer knows (G1, G3).
2. **Web:** the customer opens the catering form from the ordering page and fills in what they know (G4).
3. The customer is told that an inquiry has been submitted, and that the restaurant must confirm everything (G3).
4. The inquiry appears in the callback list, marked as catering, with the event date and guest count where given. The owner can receive a text for each new one (G5).
5. The owner calls the customer when it suits, agrees the arrangements outside LogicShades, and records the outcome and, if they wish, the value (C5, G6).

### Alternative and failure paths

| Situation | What happens | Reference |
|---|---|---|
| Catering is switched off | The AI and the page say the restaurant does not take catering inquiries here | G4 |
| The customer does not know the details | They are optional. The inquiry is still taken | G2 |
| The customer mentions an allergy | It is recorded with the inquiry. Nothing is confirmed | G2, B7 |
| The customer asks for a price, a date or delivery to be confirmed | The AI does not confirm any of them | G3 |
| The owner's text fails | The inquiry is still in the list | G5 |
| Nobody follows up | The inquiry stays visible across business days until it has an outcome | G5 |

### Observations

- **A catering inquiry should not interrupt a dinner rush.** The event is days away. **Confirmed** (C5, G5): it keeps its simple notification and the optional owner text, and never has the order-style alert in UJ-16.
- The whole journey needs one person, the owner, at a time of their choosing. It adds nothing to a Friday evening.

## UJ-18. Message consent, opt-out, re-subscription and failed delivery

- **Actor:** a customer.
- **Trigger:** an order is placed, or the customer replies to a text.

### Consent

**Confirmed** (C8): ongoing consent for each restaurant is the preferred direction, subject to provider and legal verification. Per-order consent is the pilot fallback. It is one mechanism, differing only in what the customer is asked to agree to.

| Channel | How permission is asked | Reference |
|---|---|---|
| Telephone, first order | The AI asks whether the customer would like text updates about this and future orders from the restaurant. Only a clear yes counts | C8 |
| Telephone, later order | Asked again, until the conditions for reusing a consent are established in provider and legal verification. A matching incoming number never triggers texts by itself | C8 |
| Web and QR | An optional choice at checkout that is not pre-selected and is separate from any terms | E3, C8 |

- A customer who declines still orders. Their status is on the private page for a web order. For a telephone order they have what they heard on the call (C8, C9).
- "Not for this order" leaves ongoing consent in place. An unqualified request to stop texts is an opt-out (C8).
- A consent confirmation is sent where one is required, once, and never suggests an order was accepted (C8).
- A verification code is a separate purpose. Verifying a number is not consent, and a code is never sent around an opt-out (C8, E6).
- Consent lapses after twelve months without an order. This is a provisional policy, and does not settle reassigned numbers (C8).
- No marketing permission is asked, and no marketing message is sent (I5).
- Nothing about earlier consent, earlier orders or the customer is disclosed to an unverified caller (C8).
- A caller whose number has a known opt-out is not asked. The AI says only that text updates are unavailable for that number and how to restore them. The order goes ahead without texts, and delivery is never promised when eligibility is unknown (C8).
- Where ongoing consent cannot be reliably established, per-order consent is used. Where neither is approved, ordering carries on without optional texts (C8).

### Replies

| The customer sends | What happens | Reference |
|---|---|---|
| STOP, or a clear request in ordinary words | Texts stop for that restaurant at once. The order is not cancelled. Remaining notifications follow the "not permitted" column of C9 | D5 |
| CANCEL | It may be treated as an opt-out by the provider. Where no clarification can be sent, the active order is flagged for staff | D5 |
| A supported re-subscription keyword | Texts resume. Only the customer can do this. Telnyx's documentation says it must be sent to the exact number they opted out from | D5, C8 |
| HELP | One reply saying how to contact the restaurant | D5 |
| Anything else, such as "running late" | One reply saying how to contact the restaurant. The customer is never told staff will read it | D5 |

### Failed delivery

A failed text never blocks or cancels an order. What follows depends on the notification: nothing, or a flag for staff to call (C9).

### Dependencies

- **Provider dependency:** which keywords the provider handles itself; whether its automatic replies can be changed; whether each restaurant can have its own sending number; how a reply is attributed to the right restaurant; delivery failure reporting; what happens with a landline (D10).
- **Legal dependency:** messaging consent, opt-outs, carrier registration, and the wording of the permission (Launch preconditions, E12).

### Observations

- **A shared sender would break a decided rule.** D5 says one restaurant's opt-out must not affect unrelated restaurants. Telnyx's documentation applies an opt-out to a whole messaging profile, and asks a customer to text START to the exact number they opted out from (D10). A profile and a number for each restaurant would isolate them. Phase 1E evaluates this, with costs and registration, and no provider is selected yet.
- **A verification code after an opt-out is unresolved.** A provider's block may stop it, and Twilio's policy lists a code as needing consent. An opted-out customer may be unable to place an unpaid web order, and then gets the alternative in E6.
- **Verbal consent is not accepted everywhere.** Twilio's policy asks a platform to make its customers obtain written consent, and Telnyx's guide accepts verbal consent with spoken disclosures (D10). This applies to ongoing and per-order consent alike, and is an input to choosing a provider.
- **None of the customer wording is legally approved.**
- **Every customer without texts is a possible staff phone call** when a pickup time slips or an order is cancelled. **Recommendation:** measure the share of customers who accept texts from the first pilot day.

## UJ-19. Customer information request, and data isolation between restaurants

- **Actor:** a customer; the owner; the LogicShades administrator.
- **Trigger:** a customer asks what is held about them, or asks for a correction or deletion.

### Normal sequence

1. The customer asks the restaurant, which is the primary contact (I7).
2. The owner finds the customer's orders by reference, telephone number, name or date (I3).
3. The owner confirms the request is genuine. A matching name or number is not proof (I3). **Proposed:** the owner calls the number on the order.
4. The owner passes the request to LogicShades.
5. The administrator carries it out by hand, keeps the records that must be kept for financial, dispute or legal reasons, and records what was done (I7, A6).
6. The owner answers the customer.

### Alternative and failure paths

| Situation | What happens | Reference |
|---|---|---|
| The customer writes to LogicShades directly | LogicShades refers them to the restaurant, and helps the restaurant | I7 |
| The customer ordered from two restaurants | Each restaurant holds its own records, and answers only for its own. There is no shared profile | I1 |
| The owner wants the restaurant's records, or closes the account | The administrator prepares an export by hand | I7 |
| Deletion is asked for records that must be kept | They are kept, and the customer is told why | I7 |

### Isolation

- A device or user of one restaurant can never see another restaurant's data (A1, A2).
- An administrator reaches an individual order only through the recorded support view (A6, J8).
- The standard CSV export holds no customer names or telephone numbers (J6).

### Dependencies

- **Legal dependency:** the legal roles of the restaurant and LogicShades, who owns customer data when a restaurant leaves, and retention periods (I7, X2, Launch preconditions).

### Observations

- The process is manual and depends on the founder. Volume should be very low for a pilot. It needs a written procedure, not a feature.

## UJ-20. Menu maintenance and channel controls

- **Actor:** the restaurant owner, signed in individually.
- **Trigger:** a price, item, hour or channel setting needs to change.

| Task | What the owner does | What follows | Reference |
|---|---|---|---|
| Change a price or tax setting | Edits it in the menu editor | The editor asks the owner to confirm the POS charges the same (**Proposed**). The change is recorded | B1, B2 |
| Add an item, category or modifier group, or rename an item | Adds it, with alternative names | A reminder to verify. The owner makes one test call and confirms. Publishing is not blocked | D9 |
| Add a common preference as a modifier | Adds a modifier group, such as spice level | Fewer web orders need the special instructions field | E4 |
| Change regular hours, or add a closure or special hours for a date | Edits the hours | Ordering follows the new hours | B4 |
| Switch a channel | Sets telephone or web to Disabled, Information only or Automated. Each is independent | The channel state rule decides what happens at each moment | A3, ER1 |
| Switch catering or online tipping on or off | Changes the setting | | G4, F8 |
| Close in an emergency | Declares an emergency closure, which takes effect at once | Nothing that is not already accepted is accepted. Accepted orders stay open until the restaurant deals with them (UJ-13). The owner ends the closure explicitly, and other pauses stay in place | C1, X1 |
| Authorize or revoke a device | Does so from the owner account | A revoked device loses access at once | A2 |

### Alternative and failure paths

| Situation | What happens | Reference |
|---|---|---|
| The price is changed in the POS and not in LogicShades | Customers are quoted the old price, and pay it. With single-line entry nothing else goes wrong. With itemized entry the POS total differs (UJ-11) | B2, H4 |
| The owner disables the telephone channel for a long time | Forwarding should be removed at the carrier, or forwarded calls go to the verified staff number or are declined | D3 |
| The owner asks LogicShades to make a menu change | An administrator may, with explicit authorization, fully audited | A6 |
| The payment configuration needs to change | Moving to online payment needs the Helcim steps in UJ-01 first | F12 |

### Observations

- **Prices live in two places.** Until the Square integration, every price change is made twice by hand. This is a known limitation (H4). Single-line POS entry limits the damage.
- **Owners will ask the founder to edit menus.** It is allowed, and it is a workload risk. **Recommendation:** during the pilot the founder helps on request, and tracks how often, to judge whether the editor is good enough.

## UJ-21. Daily review, reports and CSV export

- **Actor:** the restaurant owner.
- **Trigger:** the owner wants to know how the restaurant is doing through LogicShades.

| The owner wants to know | Where | Reference |
|---|---|---|
| Is anything unresolved today? | Daily summary (UJ-12) | J4 |
| How many orders, and worth how much? | Orders and sales, by day, week or month | J2, J4 |
| What are the calls producing? | Telephone performance | J5 |
| What happened to callbacks and catering inquiries? | Callbacks and catering | J4 |
| What happened with one order? | Order lookup by reference, telephone number, name or date | I3 |
| Can I have the data? | CSV export, one row per order, with no customer names or numbers | J6 |

### Points where an owner could misread a figure

- Order value is food ordered through LogicShades. It is not the restaurant's sales (J1).
- Value from telephone orders is a measured total. It is not described as recovered or extra revenue (J5).
- A converted callback is not an accepted order (C5).
- A figure based on telephone numbers is an approximation (I8).

### Observations

- Nothing here is needed on a Friday night. The reports are for a weekly look.
- **Proposed:** during the pilot the founder goes through the reports with each owner by hand. That is where savings and benefits are discussed, because the product shows no estimates of them (J1).

## UJ-22. Platform exceptions and financial escalation

- **Actor:** the LogicShades administrator.
- **Trigger:** an item appears in the exceptions view (J8), or an owner asks for help.

### What reaches the administrator, and when

| Exception | When | Who acts first |
|---|---|---|
| A cancelled prepaid order with no financial outcome | End of the business day | The owner. Then the administrator, if it is still unresolved |
| A failed corrective reversal or refund | End of the business day | LogicShades investigates a failure caused by the platform. The owner performs any action needed in the merchant account. The case stays visible until its resolution is verified |
| An unknown payment or refund outcome | End of the business day | The system keeps checking. The administrator investigates |
| A verified payment with no valid order, or a duplicate successful payment | End of the business day | The system returns it automatically. The administrator checks that it did |
| An unacknowledged order | As it happens | The restaurant and its owner. The administrator sees it and does not act on the order |
| A location unexpectedly unavailable | As it happens | The restaurant and its owner |
| A material notification failure | As it happens | The administrator |

### Normal sequence

1. The administrator opens the exceptions view. It shows no unnecessary customer information (J8).
2. To see one order or payment, the administrator uses the support view. Each use is recorded (A6).
3. The administrator establishes the facts with Helcim's records, contacts the owner where the owner must act, and follows the item until it is resolved (F9).
4. An exception never disappears without a resolution (F9).

### Limits

- The administrator never acknowledges an order or marks one ready (A6).
- The administrator cancels an order only in exceptional cases, with the restaurant's authorization (A6).
- A customer who was charged and has no order is given a support reference on their page. They contact the restaurant, and the owner sees the same reference on a financial exception (F5, E7).

### Pilot measures

The safety pause measures are read here, from the existing pause records: how many automatic pauses, how long they lasted, how many locations, and how long ordering took to resume (C7, J8).

### Observations

- **The founder is not on call for orders.** Every real-time alert goes to the restaurant and its owner. What reaches the founder is financial and arrives at the end of the business day. This holds for Staff-first pilots.
- **Three things do need the founder promptly:** telling owners about an outage (D3), a customer's money stuck in a failed return, and anything that stops a location taking orders for reasons the owner cannot fix. The working assumptions for Phase 1E are set (X4): Staff-first pilots, no promise of continuous founder availability, routine financial support by the next business day, automatic safeguards, immediate visibility of critical exceptions, and fallback procedures the restaurant controls. The commitment itself is finalized in Phase 1E.

## UJ-23. Usage and cost monitoring, and manual subscription administration

- **Actor:** the LogicShades administrator.
- **Trigger:** the monthly cycle, or a change to a restaurant's subscription.

### Monthly cycle

1. The administrator opens the monthly view for each location: subscribed capabilities, order counts, call minutes, telephony and AI usage, text volume, estimated costs and estimated gross profit (J7).
2. The administrator prepares the invoice by hand from the subscription record, and sends it outside the product (A5, J7).
3. Payment is received and recorded outside the product.

### Changes

| Event | What the administrator does | Reference |
|---|---|---|
| A restaurant adds a capability | Sets the entitlement, and completes the onboarding stages for it (UJ-01) | A3 |
| A restaurant does not pay | Notifies the owner. If it is not settled, the subscription becomes inactive and the channels become Disabled, outside business hours and after notice (**Proposed**) | ER1, X1 |
| A location costs more than it pays | Sees it in the monthly view, and talks to the owner. Nothing is throttled automatically | A5, J7 |
| A provider changes its rates | Updates the rate by hand. Earlier months keep their old rates | J7 |
| A restaurant is suspended or leaves | A documented checklist is followed (**Confirmed**, A5). It covers: outstanding orders; callback requests; refunds and financial exceptions, with an authorized way kept open to resolve them; data export; removal of telephone forwarding, done first and checked with a test call; device revocation; and payment-provider access. The ordering page then says ordering is unavailable, since printed QR codes still point to it | A5, D3, E9, I7 |

### Observations

- **A disabled telephone channel with forwarding still on can leave callers with nothing.** In Staff-first without a verified staff number, a forwarded call is declined, and what the caller hears is unverified (D3). Removing forwarding has to be part of any suspension or departure.
- Removing forwarding safely means doing it before the channel is disabled, and checking with a test call that the restaurant's phone rings normally.
- The cost and margin figures are already a candidate for a spreadsheet in Phase 1F. Only usage needs to be recorded in the product from the first day (A5).

## What the journeys show

- **Staff effort per order:** two or three actions on the order screen, plus one POS line for a pay-at-pickup order.
- **Nothing in a normal order needs the owner or LogicShades.** The owner is needed for discretionary refunds, prepaid no-shows, menu changes and the daily look. The founder is needed for onboarding and for financial exceptions the next day.
- **Callbacks are where the product puts work back on staff.** They are the destination for every allergy answer, special instruction, large order and failed transfer.
- **Two rules will stop ordering most often:** the 2-minute safety pause and the 60-second screen contact rule. Both are provisional and both are measured in the pilot.
- **The journeys add no new capability.** Proposals reuse existing alerts, timings, lists and screens.

## Decisions made during Phase 1D

Decided by the owner on 2026-12-19 and recorded in the requirements.

| # | Decision | Where recorded |
|---|---|---|
| OD-1 | A callback request carrying a potential food order alerts staff, repeats at one minute, and can alert the owner at two minutes, with no safety pause | C5 |
| OD-2 | One optional free-text field at checkout, with a warning before submission. None on individual items | E2, E4 |
| OD-3 | A verified payment whose order cannot be accepted is returned immediately. A recovery window is a future candidate | F5 |
| OD-4 | Payment status is on the private page, including where no order exists. The customer's text preference is respected. The owner sees a financial exception when follow-up is needed | F5, E7, C9 |
| OD-5 | Staff can mark an Acknowledged order Collected without Ready | C2, J3 |
| OD-6 | The owner can manage live orders from a mobile browser. A second authorized device can be made the primary alert device by hand, with no automatic switching | A2 |
| OD-7 | Opening a callback request marks it seen and stops the repeated alerts. Seen and resolved are separate. Requests taken outside ordering hours become actionable at the next opening | C5 |
| OD-8 | The restaurant's disclosed no-show policy applies when staff confirm a prepaid order was not collected, and is recorded. The owner may still refund | F10, F9 |
| OD-9 | The owner completes a pending partial refund. It is shown prominently with when it becomes eligible. Automatic submission is a future candidate | F9 |
| OD-10 | Working assumptions for pilot support, to be finalized in Phase 1E | X4 |
| OD-11 | Ongoing consent for order texts, for each restaurant, is the preferred direction, subject to provider and legal verification. Per-order consent is the pilot fallback. One mechanism, not two | C8 |
| OD-12 | The owner is alerted about a callback request at two minutes only if nobody has opened it | C5 |
| OD-13 | A newly designated primary alert device completes the audible check. The same device reconnecting in the same service period does not. Neither removes a pause | ER3, A2 |
| P-1 | One audible readiness check in each service period before automatic ordering | ER3 |
| P-2 | One primary alert device. The owner is alerted once for each outage occurrence. The 60-second threshold is kept | ER3 |
| P-3 | Ready may return to Acknowledged, and Collected to its actual preceding status. No payment or notification is repeated. Cancellation stays final | C10 |
| P-4 | One final action: Collected, Paid & Collected, Payment exception, or Not collected. A Helcim payment is never inferred from it | F4 |
| P-5 | No staff order creation. A converted callback follows the restaurant's own sales process and never silently bypasses an online-payment-only policy | C5 |
| P-6 | No order-related callback is promised in an outage without a reliable receiving path. After-hours callbacks are allowed | C5 |
| P-7 | When verification fails, online payment or a reachable restaurant contact is offered. Verification never establishes identity or text permission | E6 |
| P-8 | The owner can declare an emergency closure, and staff can pause at once. Accepted orders need explicit resolution | C1 |
| P-9 | A pending partial refund is overdue at the end of the next business day after it becomes eligible | F9 |
| P-10 | A simple documented checklist, with the walkthrough and the price and tax confirmation. Prerequisites are checked for each channel. No onboarding system | A1 |
| OD-14 | No text merely because staff acknowledge. A normal order sends an acceptance text and a Ready text. A delay of 10 minutes or more, measured cumulatively, is announced. A warned customer is told when staff acknowledge | C9, C7 |
| OD-15 | Caller ID never authorizes reuse of a consent, and a matching number never triggers texts. The conditions for reuse come from provider and legal verification. Per-order consent is the fallback, and ordering without optional texts is the last resort | C8 |
| OD-16 | An online-payment-only restaurant may give a standing authorization, off by default, for staff to take confirmed callback orders for payment at pickup | C5, F3 |
| JR-01 to JR-20 | The corrections from the consolidated Phase 1D review. Each is listed with its resolution in the review file | Throughout |
| | An acceptance text goes to consenting customers on every channel, with the order reference, total and pickup estimate. It replaces the dropped-call follow-up | C9 |
| | The 2-minute safety pause and the other provisional thresholds are unchanged, and measured in the pilot | C7, J8 |
| | The payment form is removed from the page at ten minutes. No submission event is assumed | F5 |
| | Batch state is verified, not assumed. No reversing and recharging. Invoice-number matching is unconfirmed until verified. Business-day reporting is separate from settlement | F2, F9, F11, F15 |
| | Messaging profiles and sending numbers for each restaurant are evaluated in Phase 1E. No provider is selected | D5, D10 |
| | A staff walkthrough is part of onboarding | A1 |
| | Single-line POS entry is the pilot default. Callbacks are preferred where no reliable transfer destination exists. AI errors are reported by a manual process. A cancellation is irreversible and shows its financial consequences. Suspension and offboarding are documented. Allergy reports after collection are documented, subject to safety review | H4, D3, D9, C11, A5, B7 |
| | The restaurant prospect list is kept outside Git | |

## Decisions required from the owner

None is open. OD-1 to OD-16 and P-1 to P-10 are decided and appear in the table above.

## Contradictions and gaps found

| # | Finding | Journey | Status |
|---|---|---|---|
| G-1 | Nothing said where the owner can act on live orders | UJ-10 | Resolved by OD-6 |
| G-2 | A callback alert had no action that stops it | UJ-16 | Resolved by OD-7 and OD-12 |
| G-3 | A prepaid no-show needed an owner decision each time | UJ-13 | Resolved by OD-8 |
| G-4 | One restaurant's opt-out must not affect another, and a shared sender would do that | UJ-18 | Open, for Phase 1E. Telnyx's documentation puts an opt-out at messaging profile level |
| G-5 | Helcim's settlement day differs from the restaurant's business day | UJ-12 | Resolved: reported separately (F11) |
| G-6 | Staff were never shown the order screen | UJ-01 | Resolved (A1) |
| G-7 | Error reports had no route | UJ-15 | Resolved: a manual process (D9) |
| G-8 | A cancellation cannot be undone | UJ-13 | Resolved: irreversible, with an explicit confirmation (C11) |
| G-9 | What the customer is told when a prepaid order is cancelled and the refund is undecided | UJ-13 | Resolved: a refund owed, initiated and confirmed are distinguished (C9) |
| G-10 | An allergy reported after collection | UJ-15 | Decided as something to document, subject to safety review (B7). The wording is proposed |
| G-11 | Suspension and offboarding were not written down | UJ-23 | Resolved: a documented checklist (A5) |
| G-12 | The owner's alerts go by text to one person, with no fallback | UJ-08, UJ-10 | Accepted risk |
| G-13 | Telephone order status needs an order number most callers will not have | UJ-04 | Eased: the acceptance text now gives consenting customers the number in writing |
| G-14 | "Payments collected externally" is the amount due, not the amount taken | UJ-12 | Open. Labelling |
| G-15 | A payment outcome with no order was flagged for staff to call | UJ-07 | Resolved by OD-4 |
| G-16 | Helcim's two official pages disagree: a batch with auto-settlement off closes after 48 hours, or after 24 | UJ-14 | Recorded in F2. To verify with Helcim |
| G-17 | A verification code after an opt-out | UJ-06, UJ-18 | Decided: a code never silently bypasses an opt-out (C8, E6). Whether one may be sent at all is open, for Phase 1E and legal review |
| G-18 | Each restaurant must be registered as its own sender, with a lead time | UJ-01 | Open. To confirm in Phase 1E |
| G-19 | A converted callback at an online-payment-only restaurant | UJ-16 | Resolved by P-5 and OD-16 |
| G-20 | No "order accepted" text existed | UJ-03 | Resolved: the acceptance text (C9) |
| G-21 | **Verbal consent may not be acceptable to every provider.** Twilio's policy requires a platform to make its customers obtain "prior express written consent". Telnyx's guide accepts verbal consent. This affects ongoing and per-order consent alike | UJ-03 | Open. A provider selection input for Phase 1E |
| G-22 | **Disclosures spoken at the consent question.** Telnyx's verbal example includes message frequency, message and data rates, STOP and HELP. On the telephone this lengthens the first call | UJ-03 | Open. It favours asking once. To verify with the provider and the lawyer |
| G-23 | A stored consent is used, yet consent history is never disclosed | UJ-03, UJ-18 | Decided by OD-15: the conditions for reuse come from provider and legal verification, and the customer is asked each time until then |
| G-24 | A first-time consenting customer receives a consent confirmation and an acceptance text. The owner has decided they stay separate | UJ-03 | Accepted. After that, a normal order sends two texts (OD-14) |

## Remaining dependencies

| Area | What is unverified | Needed for |
|---|---|---|
| Telephone carrier | Forwarding on busy and no answer ahead of voicemail; the no-answer interval; whether the caller's number arrives; what a caller hears when a call is declined | UJ-01, UJ-03, UJ-05 |
| Telephone and speech provider | Simultaneous calls; transfer and voicemail detection; recognition of dish names | UJ-03, UJ-05 |
| Messaging provider | Whether verbal consent is accepted for a platform's users; the disclosures to be spoken; who sends the consent confirmation and the opt-out replies; opt-out scope and whether its state can be read; adding a verbal opt-out to the provider's block; deactivated numbers; a profile and a number for each restaurant; registration lead time and cost; codes to opted-out numbers; delivery failure reporting | UJ-01, UJ-03, UJ-06, UJ-18 |
| Helcim | PD-1 to PD-8 in UJ-07; partial refunds while a batch is open; the refundable balance; the outcome after a lost response; the 24 or 48 hour closure; approval time; fees on returned payments | UJ-07, UJ-14 |
| Each restaurant's POS | A variable-priced item; tax settings; kitchen printer routing; a custom payment method | UJ-11 |
| Order screen device | Alerting when asleep, locked or muted; showing orders when offline | UJ-08, UJ-10 |
| Legal | The consent wording, spoken and written; evidence of verbal consent without audio; the FCC revocation rules in force since 2026-11-25 and the open proposal; California requirements; reassigned numbers; whether any order or payment text may be sent without consent; AI disclosure; data roles, retention and deletion; sales tax; cash discount disclosure; no-show policies; food safety and allergy responsibilities; accessibility; card data responsibilities | UJ-03, UJ-07, UJ-13, UJ-15, UJ-18, UJ-19 |
| Commercial | The support commitment; registration and messaging costs for each restaurant; Helcim partner terms | UJ-22, UJ-23 |

## Risks to reliable operation

| # | Risk | Why it matters | What limits it today |
|---|---|---|---|
| R-1 | The order screen device does not sound when asleep or muted | An accepted order is not noticed | The opening check, the 2-minute owner alert and the 5-minute customer warning. A hardware evaluation is still needed |
| R-2 | A restaurant's carrier cannot forward as needed | The telephone channel cannot work there | Checked at onboarding, before any promise is made |
| R-3 | Text registration or delivery fails | Unpaid web orders, owner alerts and notifications all depend on it | None yet. It gates the first pilot |
| R-4 | Helcim's reference lookup does not work as hoped | Late, duplicate and orphan payments cannot be found | None. Verification is the first Helcim task |
| R-5 | Callback volume in a rush | Staff cannot keep up, and customers who were promised a call are not called | Structured modifiers. Measured in the pilot |
| R-6 | Safety pauses in one-person kitchens | Ordering stops repeatedly at the busiest time | Measured in the pilot, and the threshold reassessed |
| R-7 | The founder is the only person for onboarding, exceptions and outages | Illness or overload stops onboarding and leaves money unresolved | Staff-first pilots. Few pilot restaurants. OD-10 |
| R-8 | Prices drift between the POS and LogicShades | Customers are quoted a price the restaurant no longer charges | Single-line POS entry. The owner's confirmation on each change |
| R-9 | The AI mishears dish names | Wrong orders, found at the counter | Alternative names, onboarding tests and the read-back |
| R-10 | The MVP is broad for one founder | 23 journeys, three provider integrations and per-restaurant POS checks | The delivery sequence to evaluate in Phase 1F |
