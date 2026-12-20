# Product vision and business objectives

Status: Phase 1A closed by the owner on 2026-12-19. The owner's personal and financial inputs are still outstanding (see Open inputs). The MVP direction was confirmed by the owner later on 2026-12-19 and is recorded under "MVP direction".

Only the "Owner-confirmed" section holds decisions. Everything after it is a candidate, a finding, an assumption or an open question.

## Owner-confirmed

### Business context

- Solo founder based in Tracy, California. Claude Code designs and reviews; Codex implements.
- Long-term market: the whole United States.

### Objectives

- Bootstrapped, with progressive commercial releases.
- Build a sustainable recurring-revenue business with manageable operating costs.
- First year: validate product-market fit, willingness to pay, retention, profitability per restaurant and operational sustainability. The first year is not expected to produce a sustainable income.
- Longer term: $50,000 in monthly recurring revenue, subject to commercial validation.
- Preserve the option to expand nationally.

### Planning targets

Planning assumptions, to be validated against development capacity, acquisition cost and operating expenses. They are not commitments.

- First paying restaurant about four months after development starts. This is a planning objective to be reassessed in Phase 1F, not a guaranteed delivery date.
- 15–25 paying restaurants within 12 months.

### Market entry

- First segment: independent Indian restaurants in Tracy, Manteca and surrounding areas. Then pizza, takeout and other independent restaurants, after validation.
- The first 10 customers are onboarded locally and in person, to learn restaurant workflows, refine onboarding and find the support requirements.
- A repeatable onboarding procedure is documented along the way, so that remote acquisition across the US becomes possible later.
- Interviews with 8–10 restaurant owners remain an important commercial validation activity. They run alongside development. They are not a precondition for Phase 1F, and deferred customer research does not block requirements, architecture or technical design. (Changed by the owner on 2026-12-19; an earlier version required the interviews before MVP scope was finalized.)
- The founder's separate wholesale meat supply initiative is a source of introductions and relationships only. The two businesses stay commercially separate, and LogicShades must be viable without it.

### POS strategy

- LogicShades first operates alongside a restaurant's existing POS.
- A native POS remains a long-term strategic objective. Its timing depends on customer demand and commercial justification. After the commercial MVP, it is evaluated against additional third-party POS integrations, using customer demand, operating costs, processing economics and founder capacity. It has no committed date or milestone (decided by the owner on 2026-12-20; see the MVP scope and delivery plan).
- Three deployment models are intended over time:
  1. Integration with a supported existing POS.
  2. A standalone order acceptance screen with an optional kitchen display.
  3. A complete LogicShades POS, in a future release.
- Evaluating the standalone order acceptance screen and lightweight kitchen display has higher priority: can they make a viable first product with no external POS integration, and how heavy is manual order re-entry?
- Deferred: advanced POS hardware, cash drawer integration, the offline store hub and full-service restaurant capabilities.

### Scope control

- The initial commercial release is limited to two or three high-value capabilities.
- Other capabilities stay in the long-term vision; none is permanently excluded.
- Restaurants buy individual capabilities according to their needs.
- LogicShades administrators and restaurant owners each have appropriate channel management controls.

### MVP direction

Confirmed by the owner on 2026-12-19. This supersedes the earlier classification of web ordering as a future expansion. The requirements are in [capabilities-and-requirements.md](capabilities-and-requirements.md).

- Core product capabilities:
  - AI telephone answering and ordering.
  - Basic direct web and QR ordering.
  - A shared standalone restaurant order screen.
- Supporting capabilities: restaurant onboarding, menu and availability management, order management, transactional SMS notifications, catering inquiry capture, basic reporting and restaurant administration.
- Payments: pay at pickup, and online payment through Helcim. Each restaurant chooses pay at pickup only, online payment only, or both. Helcim is optional for each restaurant; its integration is a confirmed MVP capability.
- First expansion: missed-call SMS recovery with conversational SMS ordering; Square API integration; secure payment links for telephone orders; and automated feedback and review requests.
- A delivery sequence is to be evaluated in Phase 1F: an initial pilot on pay at pickup, then Helcim online payments, refunds and reconciliation. It does not remove Helcim from the commercial MVP.
- Deferred: Stripe and in-person Helcim terminals.
- Phase 1F evaluates implementation effort, commercial viability and opportunities for simplification. It preserves the confirmed core capabilities unless the owner explicitly approves a scope change.
- Basic web ordering is not removed from the MVP without the owner's explicit approval.

### Positioning

- Lead with increasing direct sales, capturing missed orders and reducing restaurant staff workload through automation.
- Payment processing cost reduction is kept as a strategic commercial differentiator under active evaluation. It is not part of the lead message yet.
- No guaranteed savings claims, and no savings claims at all before actual restaurant processing statements have been validated.
- The three business objectives for the customer are: increase direct restaurant revenue, reduce operational workload through automation, and reduce eligible payment processing expenses.
- Recovered missed orders and recovered catering opportunities get particular attention as measurable sources of return for the restaurant.

### Payment processing

- Payment processing cost reduction is a core business objective and a potential competitive advantage. The aim is for a restaurant to offset some or all of its subscription through processing savings, where commercially achievable.
- Helcim is the preferred processor for all eligible direct orders where LogicShades controls checkout: AI phone, SMS, WhatsApp, website, QR and catering orders. This is a payment policy, not a list of first-release channels.
- Square-integrated orders use Square payments by default.
- A restaurant can keep its existing POS and accept independent LogicShades orders through a standalone order screen.
- Savings are evaluated from actual restaurant statements. They are never guaranteed.
- Stripe remains a future option.
- Native POS development is not brought forward for payment processing alone.
- The standalone order screen and Helcim online payment are in the MVP (see MVP direction).
- A standalone Helcim terminal for in-person payments is an option to investigate, not an approved decision.
- Helcim's integration partner and revenue-sharing program is investigated in Phase 1E. No processing revenue is assumed until commercial terms are confirmed.

Three configurations were compared for in-person payments (see "The three configurations" below): A, the existing POS and processor; B, the existing POS with a standalone Helcim terminal; C, a native POS with Helcim. Under the decisions above, in-person payments on an existing POS stay with that POS's processor; B is tested in the owner interviews, and C waits for the native POS.

### Product principles

These set direction. Which of them the first release must satisfy is not decided.

- Restaurants can subscribe to individual capabilities without buying the whole platform.
- Restaurants can use AI ordering without replacing their existing POS.
- Ordering channels give a consistent experience where supported, and a customer can move between supported channels without rebuilding the order.
- Channels are managed at two levels: LogicShades (platform restrictions, subscription entitlements) and the restaurant (restaurant and location settings, operating hours, temporary pause).
- A channel can run as fully disabled, information-only, manual, AI-assisted or fully automated.
- A restaurant keeps operating normally when AI services are unavailable.
- Customer consent, privacy, payment safety and order accuracy are essential.

## Candidates for the initial release

Recorded during Phase 1A, before the MVP direction was confirmed. The "MVP direction" section above is now authoritative for what is in the MVP.

Named by the owner for evaluation. Not MVP scope; classification happens in Phase 1C and 1F.

- AI phone answering and ordering
- Consent-aware missed-call SMS recovery
- SMS conversational ordering
- WhatsApp conversational ordering
- Direct online ordering
- Shared order management across channels
- Basic revenue attribution
- Catering inquiry capture
- Standalone order acceptance screen and lightweight kitchen display

## Wider candidate list (owner's vision, not classified)

- **Ordering channels:** website AI chat, Facebook Messenger, Instagram messaging, QR code ordering, table ordering, group ordering, smart reordering, cross-channel carts, scheduled ordering.
- **Communication and automation:** AI receptionist, unified inbox, human takeover, multilingual conversations, customer notifications, restaurant knowledge base, automated workflows.
- **Restaurant operations:** restaurant and LogicShades admin dashboards, menu management, pricing and modifiers, item availability, kitchen capacity and rush controls, native browser-based POS, external POS integrations, receipt and kitchen printing, cash drawer management, employee roles and permissions, payment processing, refunds and reconciliation, catering management, offline store hub.
- **Customer growth:** CRM, loyalty and rewards, marketing automation, website management, digital marketing services, AI menu onboarding, retention, analytics and reporting, AI owner assistant.
- **Later:** inventory, suppliers, food cost analysis, demand forecasting, employee scheduling, advanced multi-location management.

## Market facts

Checked on 2026-12-19. Prices and features change; confirm with the vendor before relying on any figure.

| Vendor | Finding | Source |
|---|---|---|
| Owner.com | Plans: Flex $249 a month plus a 5% restaurant fee; Flat $499 a month with no restaurant fee. A 5% guest fee applies on both. | Owner pricing page |
| Owner.com | AI Phone can be bought by a location with an eligible Core subscription, "with or without Owner POS". It also needs Owner online ordering live and Owner Phone Routing. Price not published; extra minutes carry a per-minute fee. | Owner Help Center article 18425969, updated about 2026-12-18 |
| Owner.com | AI Phone takes pickup and delivery orders, captures catering requests, speaks English and Spanish, and transfers to staff. The restaurant can keep its number by call forwarding, with a second number for staff. | Same article |
| Owner.com | Payment depends on the POS. Toast: pickup guests pay at pickup; delivery is paid by link before the order reaches Toast. Otter reporting Square: guests pay before the order is sent, which Owner calls a Square limit. | Same article |
| Square | First-party AI voice ordering since October 2025, on paid Square tiers. Every order must be paid by a texted checkout link before it is processed. | Square help article 8568 |
| Square | Works only with Square-provided business numbers. Square suggests forwarding order calls from an existing phone system where forwarding is available. | Square help article 8568 |
| Square | Some merchants report callers hanging up when told they cannot pay at pickup. | Square community forum; anecdotal |
| Toast | Phone ordering through partners (Incept AI, SoundHound, Loman). An own "Answering Agent" was reported in October 2026. No public pricing. | Toast support pages, trade press |
| ChowNow | Direct online ordering from $229 a month, plus setup and card processing fees. | ChowNow pricing page, listings |
| Popmenu | Plans $159 to $499 a month. AI answering is an add-on from $149 a month, reported to send ordering links instead of taking the order. | Popmenu pages, third-party review |
| Slang.ai, Kea, Loman | Standalone AI phone products. Slang $379 to $539 a month, Kea about $450 a month flat, Loman unpublished. | Competitor-authored comparisons; weak |

Correction: an earlier version of this table said Owner's AI Phone required Owner POS, based on an Owner blog post of 2026-12-02 ("AI Phone works with Owner POS today"). The Help Center article is newer and operational, so it takes precedence.

Reading:

- Owner already sells AI phone ordering into Toast and Square restaurants without replacing the POS. Compatibility with an existing POS is not a differentiator.
- Owner's AI Phone is not sold alone. It requires Owner's subscription and online ordering, so its entry cost is at least $249 a month plus fees. Selling capabilities individually remains a real difference.
- Owner lists English and Spanish only. Other languages may be a gap for Indian restaurants; this is an assumption.

## Payment processing: first findings

Published list prices, checked on 2026-12-19. No restaurant statement has been reviewed yet.

| Item | Published figure | Source |
|---|---|---|
| Helcim in person, under $50K a month | Interchange plus 0.40% + 8¢. Helcim's stated average is about 1.78% + 8¢. | Helcim pricing page |
| Helcim online or keyed, under $50K a month | Interchange plus 0.50% + 25¢. Helcim's stated average is about 2.29% + 25¢. | Helcim pricing page |
| Helcim fixed fees | No monthly, setup or PCI fee. | Helcim pricing page |
| Square in person | 2.6% + 15¢ on Free, 2.5% on Plus ($49 a month), 2.4% on Premium ($149 a month). | Square pricing page |
| Square online | 3.3% + 30¢ on Free; 2.9% + 30¢ on Plus and Premium. | Square pricing page |
| Square Orders API with a non-Square payment provider | 1% fee per transaction. | Square developer pricing page |
| Who pays the 1% fee, and on what amount | Reported as billed to the developer on the external payment amount. | Square developer forum; unofficial |

Illustration only, assuming a $40 average ticket and Helcim's own averages:

- **In-person volume of $50,000 a month:** about $1,488 on Square Free against about $990 on Helcim, a difference near $500 a month.
- **Online orders of $8,000 a month taken by LogicShades:** about $292 on Square against about $233 on Helcim, a difference near $59 a month.
- **The same online orders pushed into a Square POS:** the 1% Orders API fee is about $80 a month, which turns the $59 saving into a loss of about $21.

Reading (assumption until statements are reviewed):

- Savings large enough to offset a subscription come from in-person card volume.
- Many independents may already pay less than list price, or pass card fees to guests through dual pricing. Either would shrink the saving.

### The three configurations: first assessment

Checked on 2026-12-19 against vendor terms and help pages. Contract terms need rechecking against the current agreement before anyone relies on them.

| | A. Existing POS and processor | B. Existing POS, standalone Helcim terminal | C. Native POS with Helcim |
|---|---|---|---|
| Restaurant's saving | None | In-person saving reachable; about $500 a month in the illustration above | Same saving as B |
| Contract | Nothing changes | Toast: not allowed, its terms require Toast as the exclusive processor. Square: recording "other" payments in the POS is supported and free; Square's terms on exclusivity not yet checked. Clover: staff say third-party processors are generally not allowed; an external tender exists for bookkeeping. | Restaurant must leave its POS and any contract tied to it |
| Hardware | None | Helcim Smart Terminal $349, or $32 a month for 12 months | Not assessed |
| Checkout | One step | Two steps: ring up in the POS, key the amount into the terminal, then record the payment as "other" in the POS | One step |
| Tips, refunds, accuracy | Handled by the POS | Tips are taken on the terminal and are not in the POS; refunds must be made in both; a mis-keyed amount creates a mismatch; POS reports show "other" with no card detail | Handled in one system |
| Daily reconciliation | None | POS "other" total against the Helcim batch, by hand | None |
| Cost to LogicShades | None | None for a standalone terminal: no integration is involved | The cost of building and supporting a POS |
| Revenue to LogicShades | Subscription only | None from the terminal itself, unless Helcim pays a referral; not yet checked | Subscription, and possibly a share of processing; not yet checked |

Separate from all three: when LogicShades itself pushes an order into a Square POS and the payment was taken outside Square, Square's 1% Orders API fee applies, reportedly billed to LogicShades. That is an integration cost to LogicShades, not a cost on the restaurant's in-person volume, and it does not apply to a standalone terminal.

Reading (assumption):

- The owner's challenge holds in part. In-person savings need card acceptance to move to Helcim, and a standalone terminal can do that without a native POS.
- B is closed for Toast restaurants and uncertain for Clover. It is most plausible for Square restaurants and those with a legacy POS or none.
- B adds work at checkout and at close, which cuts against the promise to reduce staff workload. Whether an owner accepts that for the saving is an interview question.
- B involves no LogicShades software, so by itself it earns LogicShades nothing and builds no product.

## Commercial evaluation still to do

Most of this belongs to Phase 1E and needs current provider pricing and real restaurant data.

- AI voice cost per minute, and telephony and messaging costs.
- Average cost per restaurant and gross margin per subscription.
- Customer acquisition cost and support workload.
- Revenue generated or expenses saved for the restaurant.
- Paying customers needed for a sustainable income, and for $50,000 in monthly recurring revenue.
- Differentiation against bundled POS offerings.
- Payment processing: restaurants' actual statements and effective rates, transaction volumes and average ticket, hardware and subscription costs, and the net saving after all fees.
- How much of a restaurant's card volume LogicShades-controlled checkout would actually carry, since that sets the saving available without a native POS.
- The burden of manual order re-entry with a standalone order screen.

## Assumptions needing validation

- Target restaurants miss enough phone calls, or pay enough third-party commission, to pay a monthly fee to fix it.
- Independent Indian restaurants are underserved by existing AI ordering (accents, languages, menu complexity), and their customers use WhatsApp enough to order on it.
- An owner will buy from a local solo vendor over an established brand.
- Staff will accept orders on a separate screen and re-enter them into the POS. Today they take the call and key the order; with AI answering they would only key it.
- Target restaurants pay close to list processing rates and do not already use dual pricing.
- Single capabilities sell for roughly $150 to $540 a month (from weak sources).

## Open inputs

Seven inputs the owner has not yet given. They are unconfirmed, not zero. They do not block customer discovery, and must be revisited before commercial projections, development capacity and MVP delivery timelines are finalized.

1. Weekly hours available.
2. Months of financial runway.
3. Monthly personal income that counts as sustainable.
4. Number of restaurant owners known personally.
5. The POS systems those owners use.
6. Languages the founder speaks.
7. Potential design partners.
