# Product vision and business objectives

Status: Phase 1A in progress. Last updated 2026-12-19.

Only the sections marked "owner-confirmed" are decisions. Everything else is a candidate, an assumption or an open question.

## Business context (owner-confirmed)

- Solo founder based in Tracy, California. Claude Code designs and reviews; Codex implements.
- Goal: a commercially sustainable product with recurring subscription revenue and manageable operating costs.
- Initial markets: Tracy, Mountain House, Manteca, Lathrop, Livermore, Stockton, Dublin, Pleasanton. Long-term: the whole United States.
- Candidate first customers: independent Indian restaurants, pizza restaurants, quick-service, takeout, small full-service, and restaurants offering catering. No segment has been chosen.

## Product principles (owner-confirmed)

These set direction. Which of them the first release must satisfy is not decided.

- Restaurants can subscribe to individual capabilities without buying the whole platform.
- Restaurants can use AI ordering without replacing their existing POS.
- Ordering channels give a consistent experience where supported, and a customer can move between supported channels without rebuilding the order.
- Channels are managed at two levels: LogicShades (platform restrictions, subscription entitlements) and the restaurant (restaurant and location settings, operating hours, temporary pause).
- A channel can run as fully disabled, information-only, manual, AI-assisted or fully automated.
- A restaurant keeps operating normally when AI services are unavailable.
- Customer consent, privacy, payment safety and order accuracy are essential.

## Candidate capabilities (owner's list, not yet classified)

None of these is an MVP requirement. Classification happens in Phase 1C and 1F.

- **Ordering channels:** direct online ordering, AI phone ordering, SMS ordering, WhatsApp ordering, website AI chat, Facebook Messenger, Instagram messaging, QR code ordering, table ordering, group ordering, smart reordering, cross-channel carts, scheduled ordering.
- **Communication and automation:** AI receptionist, consent-aware missed-call SMS recovery, unified inbox, human takeover, multilingual conversations, customer notifications, restaurant knowledge base, automated workflows.
- **Restaurant operations:** restaurant admin dashboard, LogicShades admin dashboard, menu management, pricing and modifiers, item availability, kitchen capacity and rush controls, native browser-based POS, external POS integrations, kitchen display, receipt and kitchen printing, cash drawer management, employee roles and permissions, payment processing, refunds and reconciliation, catering management, offline store hub.
- **Customer growth:** CRM, loyalty and rewards, marketing automation, website management, digital marketing services, AI menu onboarding, revenue attribution, retention, analytics and reporting, AI owner assistant.
- **Later:** inventory, suppliers, food cost analysis, demand forecasting, employee scheduling, advanced multi-location management.

## Market facts checked on 2026-12-19

Prices change and several sources conflict. Confirm with the vendor before relying on any figure.

| Vendor | Finding | Source quality |
|---|---|---|
| Square | First-party AI voice ordering since October 2025. Works only with Square-provided business numbers, on paid Square tiers. | Square help page, trade press |
| Toast | Phone ordering through partners (Incept AI, SoundHound, Loman). An own "Answering Agent" was reported in October 2026. No public pricing. | Toast support pages, trade press |
| Owner.com | $249 to $499 a month plus a 5% guest fee. AI phone ordering is reported to need Owner's own POS. | Owner pricing page, Capterra; figures conflict |
| ChowNow | Direct online ordering from $229 a month, plus setup and card processing fees. | ChowNow pricing page, listings |
| Popmenu | Plans $159 to $499 a month. AI answering is an add-on from $149 a month, and is reported to send ordering links instead of taking the order. | Popmenu pages, third-party review |
| Slang.ai, Kea, Loman | Standalone AI phone products. Slang $379 to $539 a month, Kea about $450 a month flat, Loman unpublished. | Competitor-authored comparisons; weak |

Reading (assumption, not verified): AI phone ordering is becoming a bundled POS feature, and a single standalone capability sells for roughly $150 to $540 a month.

## Assumptions needing validation with real restaurants

- Target restaurants miss enough phone calls, or pay enough third-party commission, to pay a monthly fee to fix it.
- A meaningful share of target restaurants use a POS whose vendor does not already bundle AI phone ordering.
- Independent Indian restaurants are underserved by existing AI ordering (accents, languages, menu complexity).
- An owner will buy from a local solo vendor over an established brand.

## Open questions (Phase 1A, with the owner)

1. Founder goals and limits: hours per week, runway, the income that counts as sustainable, and bootstrapped versus funded.
2. Product identity: an add-on layer beside the existing POS, or a full platform with a native POS.
3. The first promise: capture missed phone orders, remove third-party commission, or unify communication.
4. Beachhead segment and the founder's access to owners in it, including any design partner.
