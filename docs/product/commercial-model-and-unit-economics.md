# Commercial model and unit economics

Status: Phase 1E closed on 2026-12-19, under the owner's authorization. Housekeeping decisions and clarifications of 2026-12-20 are recorded. Sections A to K are complete. The prices and the pilot offer in this document are provisional commercial hypotheses approved by the owner for validation. Nothing here selects a provider, publishes a price or commits LogicShades to an offer. Phase 1F has not started.

## How to read this document

- The purpose is to establish whether LogicShades can be run profitably at competitive prices.
- Every figure carries one of these labels:

| Label | Meaning |
|---|---|
| **Verified** | Read from the provider's own published page on 2026-12-19. A published price can change, and none has been confirmed by an account or a quote |
| **Assumption** | A planning input chosen by the author. Not validated with a real restaurant or a real call |
| **Calculated** | Arithmetic from verified prices and assumptions. The formula is given |
| **Founder decision** | A choice the owner has made, or needs to make |
| **Unverified** | Needed for the model and not established |

- All prices are US list prices in USD, pay as you go, before volume discounts and taxes.
- Requirements are cited by identifier, for example C9, from [capabilities-and-requirements.md](capabilities-and-requirements.md).
- No paid call, account, registration or provider contact was made.
- **An actual minute** is a minute of real conversation. **A billable minute** is what a provider charges for. The planning rate of $0.08 is for an actual minute and already allows for rounding. Rounding is never added to it again.

## Headline results

Every figure is a projection from the stated assumptions. None is a forecast of profit, and none is guaranteed.

| Question | Answer |
|---|---|
| Cost of an AI-answered call | **Calculated:** $0.070 an actual minute on Telnyx Voice AI Agents, and $0.056 on OpenAI GPT-Live over SIP. The planning rate is $0.08 |
| Cost of a typical Staff-first restaurant | **Calculated:** about $46 a month in provider costs, of which $29 is AI minutes and $11 is fixed |
| Provisional standard prices (E-7) | Web and QR $79. AI telephone $199 with 500 minutes. Combined $249 with 500 minutes. Extra minutes $0.20. Setup $249 |
| Gross margin at those prices | **Calculated:** about 79% at 100 restaurants, at planning costs |
| Founding pilot offer (E-8) | $149 a month, 250 minutes, 90 days. **Calculated:** 72% margin at typical use |
| Pilot economics | **Calculated:** five restaurants at once for 90 days give about $750 of cash surplus before overhead, and about −$6,000 once 113 founder hours are valued at an illustrative $60. The staggered rollout that is planned needs about $310 of cash before overhead at its lowest point (K2b) |
| Restaurants needed to cover cash costs | **Calculated:** 7 at the standard prices, 11 at $149 |
| Restaurants needed to also cover $9,600 a month of founder time | **Calculated:** 75 to 114 at the standard prices, depending on support time. 130 to 391 at $149 |
| Restaurants for $50,000 of monthly recurring revenue | **Calculated:** 250 at an average of $200. 336 at $149 |
| What a restaurant needs to break even on $199 | **Calculated:** 10 to 13 additional orders a month |
| The largest driver of profit | Support and onboarding hours for each restaurant, and the price restaurants will pay. Not the cost of AI |

## Founder decisions recorded

Decided by the owner on 2026-12-19. All are provisional working assumptions and commercial hypotheses for validation. None is a published price, a binding offer or evidence of what customers will pay.

| # | Decision |
|---|---|
| E-1 | Telnyx is the working commercial assumption for telephony and messaging. It does not finalize the architecture or any contract |
| E-2 | A managed voice approach is used for the initial cost model. Two candidates are evaluated independently: Telnyx Voice AI Agents, and OpenAI GPT-Live-1.1 over SIP. A custom speech pipeline stays a later optimization. No provider is finalized before practical testing |
| E-3 | Planning rates: $0.08 an actual minute for a blended AI telephone call, with $0.04 and $0.15 as the low and high scenarios; $0.01 a billable text segment; about $11 a month of fixed provider cost for each restaurant; about $20 of one-time registration fees, excluding prepaid recurring charges |
| E-4 | Verification codes: the simplest compliant approach after verification. A code never bypasses an opt-out (B6) |
| E-5 | Twilio stays a commercial alternative. Its written-consent requirement is a potential blocker for verbal consent |
| E-6 | One dedicated LogicShades telephone number for each pilot restaurant. The restaurant keeps its public number |
| E-7 | Provisional standard pricing, for each location: web and QR ordering $79 a month; AI telephone ordering $199 a month; combined $249 a month. The telephone and combined plans include 500 AI minutes. Additional AI minutes cost $0.20 each. Setup is $249 once. Capabilities can be bought independently (H7) |
| E-8 | Provisional founding pilot: 90 days; combined web and telephone ordering; Staff-first; $149 a month; 250 included AI minutes; the first three restaurants pay $99 a month during the pilot in exchange for structured feedback every two weeks; the same usage and overage rules for every pilot restaurant; setup waived; cancellation without an early termination fee; no permanent discounts (Section K) |
| E-8 | Usage and spending safeguards: the owner is notified at 80% and 100% of included minutes; a default additional monthly spending limit of $50; only the owner's explicit authorization raises it; no unlimited AI use after the limit; a tested fallback to restaurant-managed answering (H9) |
| E-9 | 250 included AI minutes on the $149 founding plan. A customer-billable AI minute is defined in H8 |
| E-10 | LogicShades reimburses actual unrecovered processing fees where a verified LogicShades platform failure caused an automatic corrective refund (G4) |
| E-11 | Outstanding provider questions are listed, by provider. No provider is contacted without separate approval |
| E-12 | The owner's income target, weekly availability and runway stay unconfirmed. Illustrative scenarios are used and labelled (I9) |
| E-13 | AI-first is not offered under the Staff-first pricing. It stays a candidate for Phase 1F, with a separate price hypothesis (H10) |
| 2026-12-20 | The founding rate of $149 a month continues for twelve months after the pilot, for the first five restaurants only, subject to pilot validation before any contractual commitment (K3) |
| 2026-12-20 | A customer-billable AI minute is actual AI-connected seconds, aggregated over the monthly billing period and rounded up once (H8) |
| 2026-12-20 | Notifications at 80% and 100% of included minutes and of the additional spending limit. A verified operational fallback is required before a spending limit can interrupt AI answering, and reliable telephone fallback is a pilot readiness requirement (H9) |
| 2026-12-20 | Ordinary transactional texts are included in subscriptions during the pilot, with no overage billing (H6) |

## A. Telephony

### A1. Published prices

**Verified** on 2026-12-19.

| Item | Telnyx | Twilio |
|---|---|---|
| Local number | $1.00 a month. "Each number can carry voice, SMS and verification" | $1.15 a month |
| Inbound call to a local number | $0.0032 a minute for SIP trunking, plus a $0.002 a minute Voice API platform fee | $0.0085 a minute |
| Outbound call to a US number | From $0.005 a minute, plus the $0.002 platform fee | $0.0140 a minute |
| Media streaming, needed only when we carry the audio to our own AI service | $0.0035 a minute | $0.0044 a minute |
| Call transfer | $0.10 per transfer | SIP refer $0.10. A bridged call is not priced on the pages read |
| Call recording, which is off by default (X2) | $0.002 a minute. Storage is free | $0.0025 a minute, plus $0.0005 a minute a month to store |
| Simultaneous calls | 500 concurrent calls included on pay as you go | Up to 30 calls a second in the console |
| Monthly minimum | None on pay as you go | None shown |
| Published uptime commitment | Not shown on the pages read | 99.95% for its APIs generally. Voice is not named |

Sources: [Telnyx Voice AI Agents](https://telnyx.com/pricing/voice-ai-agents), [Telnyx Voice API](https://telnyx.com/pricing/voice-api), [Telnyx numbers](https://telnyx.com/pricing/numbers), [Telnyx SIP trunking](https://telnyx.com/pricing/elastic-sip), [Twilio voice](https://www.twilio.com/en-us/voice/pricing/us), [Twilio API service level](https://www.twilio.com/en-us/legal/service-level-agreement/twilio-apis).

### A2. What telephony costs for each candidate

**Calculated.**

| Arrangement | Telephony for each minute | Counted once |
|---|---|---|
| Telnyx Voice AI Agents answers the call | $0.0052: trunking and the platform fee | No media streaming is added. The voice engine is priced in Section C |
| OpenAI GPT-Live answers over SIP, with Telnyx as the trunk | $0.0032: trunking only | No media streaming and no Telnyx voice engine. **Unverified** whether the platform fee also applies |
| A transferred call, while bridged to staff | $0.0122 a minute, plus $0.10 once | **Assumption:** the inbound leg stays open and an outbound leg is added |

- **Unverified:** the billing increment for trunk minutes. Neither Telnyx page states it. This model rounds each call up to the minute, which is the cautious reading.
- Forwarding is set at the restaurant's own carrier (D2). **Unverified:** any charge that carrier makes. It falls on the restaurant (D10).

### A3. Staff-first and AI-first

**Founder decision:** Staff-first is the pilot assumption (D2, X4).

| | Staff-first | AI-first |
|---|---|---|
| Calls that reach the AI | Only busy and unanswered calls. **Assumption:** 20% to 50% | Every call |
| Cost of each AI minute | The same | The same |
| Transfers to staff | **Assumption:** 2% of AI calls. Callbacks are preferred (D3) | **Assumption:** 10% of calls |
| Monthly cost for the same restaurant | The baseline | **Calculated** in Section E: about 2.7 times |
| In an outage | The restaurant's phone still rings | No call gets through until forwarding is turned off |

### A4. Other comparisons

| Topic | Telnyx | Twilio |
|---|---|---|
| Registration for inbound voice | None found | None found |
| Integration | HTTP commands, webhooks, SIP, and audio over a WebSocket | The same pattern |
| Rust | **Unverified** whether either publishes an official Rust library. Both are plain HTTP and WebSocket interfaces, so none is required | The same |
| Fallback when a forwarded call cannot be answered | **Unverified** (D10) | **Unverified** |

## B. Messaging

### B1. Published prices

**Verified** on 2026-12-19.

| Item | Telnyx | Twilio |
|---|---|---|
| Outbound text, per segment | $0.004, plus the carrier fee | $0.0083, plus the carrier fee |
| Inbound text, per segment | $0.004, plus the carrier fee | $0.0083, plus the carrier fee |
| Carrier fee on an outbound segment | Pricing page: AT&T $0.0035, T-Mobile $0.0045, Verizon $0.005. Fees article: AT&T $0.003, T-Mobile $0.003, Verizon $0.0045 | AT&T $0.0035, T-Mobile $0.0045, Verizon $0.005, US Cellular $0.005, others $0.0042 |
| Texting on a number | "An additional charge of $0.10 per month applies to add SMS and MMS capabilities to a number" | Included |
| Brand registration | $4.50 once | Not shown |
| Campaign review | $15 for each review | Not shown |
| Monthly campaign fee | Low Volume Mixed $1.50. Mixed, 2FA, Account Notifications, Delivery Notifications and Customer Care $10 each. Sole Proprietor $2 | Not shown. The pages say only that fees vary |
| First charge for a campaign | "Campaign fees are billed for three months initially, then subsequently on a monthly recurring basis" | Not shown |
| Vetting fee | Not stated. One page mentions a one-time enhanced vetting fee without an amount | Not shown |
| Registration lead time | Brand vetting 1 to 7 business days. Campaign review 5 to 10 business days for a platform's customers | Brands typically within minutes. Campaign review up to 5 business days |
| Low-volume campaign limits | Fewer than 6,000 messages a month, 75 a minute to T-Mobile. It "cannot be upgraded to standard" | 2,000 a day to T-Mobile for a low-volume standard brand |
| Segment sizes | 160 characters, or 153 each when split | The same. With any character outside the basic set: 70, or 67 each |
| Verification product | $0.03 for each successful verification, plus the text | $0.05, plus $0.0083 for the text |
| Reassigned number check | Not shown | $0.02 a query for the first 1,000. Updated monthly |

Sources: [Telnyx messaging](https://telnyx.com/pricing/messaging), [Telnyx 10DLC fees](https://support.telnyx.com/en/articles/5634625-10dlc-fees-and-charges), [Telnyx campaign use cases](https://developers.telnyx.com/docs/messaging/10dlc/campaign-use-cases.md), [Telnyx 10DLC limits](https://developers.telnyx.com/docs/messaging/10dlc/10dlc-rate-limits.md), [Telnyx Verify](https://telnyx.com/pricing/verify-api), [Twilio SMS](https://www.twilio.com/en-us/sms/pricing/us), [Twilio 10DLC](https://www.twilio.com/docs/messaging/compliance/a2p-10dlc), [Twilio Verify](https://www.twilio.com/en-us/verify/pricing), [Twilio Lookup](https://www.twilio.com/en-us/user-authentication-identity/pricing/lookup).

Telnyx's two pages disagree on carrier fees. The model uses the higher pricing-page figures.

### B2. Cost of one text

**Calculated.** Formula: provider price plus the average carrier fee. **Assumption:** customers are spread evenly across the three large carriers.

| | Telnyx | Twilio |
|---|---|---|
| One outbound segment | $0.004 + $0.0043 = $0.0083 | $0.0083 + $0.0043 = $0.0126 |
| One inbound segment | $0.0060 | About $0.0103 |
| **Planning rate (E-3)** | **$0.01 a billable segment** | |

### B3. Segments in each message

**Assumption**, to be replaced by the real templates.

| Message | Segments |
|---|---|
| Order acceptance, with the reference, total, pickup time and private link (C9, E7) | 2 |
| Ready, delay, reminder, warning, resolution, cancellation | 1 each |
| Consent confirmation for a new consent (C8) | 1 to 2 |
| Verification code | 1 |
| Owner alert | 1 |

One character outside the basic set, such as a curly quotation mark or an emoji, more than doubles the segments: a 300-character text goes from two segments to five. **Recommendation:** templates use only the basic character set.

### B4. Fixed cost for each restaurant

**Calculated** at Telnyx's published prices. Each restaurant is registered as its own brand (D10).

| | Onboarding cash, once | Each month afterwards |
|---|---|---|
| Brand registration | $4.50 | |
| Campaign review | $15.00, and again if resubmitted | |
| **One-time registration fees** | **$19.50** | |
| First three months of the campaign, prepaid | $4.50 for Low Volume Mixed, or $30.00 for a $10 use case | |
| Number, with texting | $1.10 for the first month | $1.10 |
| Campaign fee | | $1.50 or $10.00 |
| **Total** | **$25.10 to $50.60** | **$2.60 to $11.10** |

- The one-time fees are about $20, as in E-3. The prepaid campaign months are a cash timing item, not an extra cost.
- The planning figure of $11 a month assumes the $10 campaign. A restaurant that fits Low Volume Mixed costs $2.60.
- **Unverified:** whether an ordering service that also sends verification codes can use Low Volume Mixed. Telnyx's page does not say which message types it may combine. A typical restaurant here sends about 530 segments a month, well under its 6,000 limit.
- **Unverified:** any vetting fee, and whether the three prepaid months are refundable.

### B5. One number for calls and texts

**Founder decision (E-6):** one dedicated LogicShades number for each pilot restaurant.

- The number receives the calls forwarded from the restaurant's own line, and sends that restaurant's texts.
- It sits in its own messaging profile, with its own brand and campaign. That gives the opt-out separation D5 requires, because Telnyx applies an opt-out to a messaging profile.
- **Verified:** a number must be assigned to a messaging profile before it is assigned to a campaign.
- **Verified:** Telnyx's numbers page says "each number can carry voice, SMS and verification", with $0.10 a month to add texting. So the combined arrangement is supported in general.
- **Unverified:** our specific configuration: a number registered to one restaurant's brand and campaign, which also receives calls forwarded from that restaurant's own line. If it cannot be combined, a second number adds $1.00 a month.
- Texts come from the LogicShades number, not the restaurant's public number, so each text begins with the restaurant's name.

### B6. Verification codes

Order-notification consent is not assumed to cover a code. A code is sent only when the customer enters a number and asks for one (C8, E6).

| | Through the restaurant's own registration | Telnyx Verify |
|---|---|---|
| Cost of a successful verification | **Calculated:** $0.0083, one segment | **Verified:** $0.03, plus the text. **Calculated:** $0.038 |
| Failed attempts and resends | One segment each | The $0.03 is charged only on success. Each text is still charged |
| 100 unpaid web orders, at 1.2 attempts each | **Calculated:** $1.00 | **Calculated:** $4.00 |
| Sender | The restaurant's own number | **Unverified.** Not stated |
| Registration needed | The restaurant's campaign must permit codes. **Unverified** for Low Volume Mixed. A $10 Mixed campaign allows several message types | **Unverified.** Not stated |
| Opt-out | A STOP to the restaurant's number blocks the code as well. The rule in C8 holds automatically | **Unverified.** A separate sender could reach a number that opted out |
| Abuse prevention | Ours to provide: code expiry, attempt limits and request limits (X5) | **Verified:** built-in protection against enumeration, toll fraud and excessive retries. The example expiry is 300 seconds |
| Delivery reliability | The same route as order texts | **Unverified** |
| Operational responsibility | LogicShades | Shared with Telnyx |

**Recommendation:** send codes through the restaurant's own registration. The money is immaterial either way. The reason is that an opt-out is then respected by construction, and there is one consent and registration arrangement to explain to a lawyer. Telnyx Verify is the fallback if a restaurant's campaign cannot carry codes. No other verification service is materially better.

A customer who has opted out cannot receive a code, and is offered the alternative in E6.

### B7. Consent workflows, by provider

Provider support only. Legal verification is separate (C8).

| Requirement | Telnyx | Twilio |
|---|---|---|
| Verbal consent on an AI telephone order | **Verified:** accepted, with spoken disclosures and a confirmation text | **Verified:** its policy says a platform "must require" its customers "to obtain prior express written consent". A potential blocker (E-5) |
| Opt-out isolation between restaurants | **Verified:** by messaging profile | **Verified:** configured for each messaging service |
| Seeing who has opted out | **Verified:** list retrieval is "coming soon". A blocked send returns an error | A blocked send fails with an error. Reading the list is **unverified** |
| Automatic STOP and START replies | **Verified:** sent by Telnyx by default, and customizable | **Verified:** customizable |
| Reassigned numbers | Not shown | **Verified:** a paid check exists |

### B8. Questions needing direct confirmation

See "Outstanding provider questions" near the end of this document. No provider has been contacted.

## C. AI telephone operating costs

### C1. The two candidates

**Verified** on 2026-12-19.

| | A. Telnyx Voice AI Agents | B. OpenAI GPT-Live-1.1 over SIP |
|---|---|---|
| What is billed | $0.05 a minute for the voice engine: orchestration, speech-to-text and text-to-speech | $0.05 a minute of active audio |
| Billing increment | "The connected duration of each call is rounded up to the next full minute, applied per call." A 15-second call bills as 60 seconds | "GPT-Live bills sessions per second" |
| Silence | Billed, as connected time | Billed: "Active time includes speech, silence before the idle timeout expires, and time spent waiting for backend work" |
| Language model | Billed separately by token. Telnyx's own estimate is $0.0064 a minute. Anthropic and OpenAI models are "billed at provider list rates" | "Backend model and tool usage is billed separately", on a model of our choosing |
| Telephony | Billed separately: $0.0052 a minute | The trunk provider bills separately. No OpenAI charge for the connection is stated |
| Tool calls to our backend | Included in orchestration | Function calling is supported. Tools run on our side |
| Transfer to a person | $0.10 per transfer | A transfer request is supported, and "your provider handles the remaining transfer flow" |
| Limits | 500 concurrent calls on pay as you go | Calls up to 2 hours. Concurrent-session limits exist and the numbers are not stated |
| A lower standby rate | None | $0.02 a minute, for WebRTC sessions only. It does not apply to a telephone call |
| Telnyx's own all-in estimate | "$0.06 per minute", excluding per-call rounding | None given |

Sources: [Telnyx Voice AI Agents](https://telnyx.com/pricing/voice-ai-agents), [OpenAI GPT-Live-1.1](https://developers.openai.com/api/docs/models/gpt-live-1.1), [OpenAI telephony and SIP](https://developers.openai.com/api/docs/guides/voice-sip), [OpenAI latency and cost](https://developers.openai.com/api/docs/guides/voice-latency-cost), [OpenAI pricing](https://developers.openai.com/api/docs/pricing).

### C2. Cost of equivalent calls

**Calculated.** Each component is counted once, on its own billing increment.

- **Telnyx:** billable minutes × ($0.05 + $0.0052), plus actual minutes × $0.0064 for the language model. Billable minutes are the call length rounded up.
- **OpenAI:** actual minutes × ($0.05 + $0.002), plus billable trunk minutes × $0.0032. **Assumption:** $0.002 a minute for backend model calls, from three calls a minute with 7,000 tokens of cached menu context on a small model.

| Call length | Telnyx | OpenAI over SIP | At the $0.08 planning rate |
|---|---|---|---|
| 15 seconds | $0.057 | $0.016 | $0.020 |
| 30 seconds | $0.058 | $0.029 | $0.040 |
| 45 seconds | $0.060 | $0.042 | $0.060 |
| 75 seconds | $0.118 | $0.071 | $0.100 |
| 90 seconds | $0.120 | $0.084 | $0.120 |
| 2 minutes | $0.123 | $0.110 | $0.160 |
| 3 minutes | $0.185 | $0.166 | $0.240 |
| 5 minutes | $0.308 | $0.276 | $0.400 |

- Rounding matters most on short calls. A 15-second hang-up costs 3.5 times as much on Telnyx as on OpenAI.
- From two minutes upward the two are within about 12% of each other.

### C3. Blended cost for a realistic mix of calls

**Assumption:** the mix of calls that reach the AI. It is not from a real restaurant.

| Share of calls | Length | Kind |
|---|---|---|
| 10% | 15 seconds | Hang-up |
| 20% | 45 seconds | Question |
| 15% | 75 seconds | Question |
| 12% | 90 seconds | Abandoned order |
| 8% | 2 minutes | Callback or transfer |
| 22% | 3 minutes | Order |
| 13% | 5 minutes | Order with changes |

**Calculated** from that mix:

| | Value |
|---|---|
| Average actual length | 2.01 minutes |
| Average billable length, rounded up call by call | 2.31 minutes, or 15% more |
| Telnyx, for each call | $0.140, which is $0.070 an actual minute |
| OpenAI over SIP, for each call | $0.112, which is $0.056 an actual minute |
| **Planning rate (E-3)** | **$0.08 an actual minute.** It includes rounding, and leaves about 15% over Telnyx and 43% over OpenAI |
| Low and high scenarios | $0.04 and $0.15 |

### C4. Comparison beyond price

Nothing below has been tested. E-2 requires practical testing before a choice.

| | A. Telnyx Voice AI Agents | B. OpenAI GPT-Live over SIP |
|---|---|---|
| Vendors in the call path | One: number, trunk, speech and orchestration | Two: Telnyx for the number and trunk, OpenAI for the voice |
| Choice of language model | Open. Any listed model | The voice is OpenAI's. Only the backend model is ours to choose |
| Dish-name recognition | **Unverified.** Other speech-to-text engines can be selected at extra cost | **Unverified.** No vocabulary control was found |
| Latency and interruptions | **Unverified** | **Unverified** |
| Short-call cost | Worse, because of rounding | Better |
| Dependency | High on Telnyx for everything | Voice quality depends on one OpenAI model family, which changes often |
| Build effort | Lowest | Low. Call acceptance and tool handling are ours to build |

The architecture rule holds for both: prices, taxes, availability and payment status come from the Rust backend through tool calls, never from the model.

### C5. Other approaches, for reference

**Verified** list prices on 2026-12-19. **Calculated** per-minute ranges use the assumptions in the earlier draft of this section: 21 seconds of caller speech and 24 of AI speech a minute, six responses, and 7,000 tokens of menu context.

| Approach | AI cost for each actual minute | Position |
|---|---|---|
| Custom pipeline: Deepgram speech-to-text $0.0061, a small model about $0.001, text-to-speech $0.006 to $0.014 | $0.013 to $0.036 | A later optimization (E-2). It saves about four cents a minute, and costs the work of building turn-taking and interruption handling |
| OpenAI token-billed speech-to-speech, mini model | $0.02 to $0.06 | Cheap only when caching works. OpenAI describes caching as "best-effort and not guaranteed" |
| OpenAI token-billed speech-to-speech, full model | $0.06 to $0.23 | The widest range. Not recommended for a fixed subscription |
| Other managed layers: Retell $0.073 and up, Deepgram Voice Agent $0.075, Twilio ConversationRelay $0.07 plus the model, ElevenLabs agents $0.08 plus the model | $0.07 to $0.11 | Comparable to candidate A, with a third vendor |
| Fully managed agents: Vapi $0.082 to $0.129, Bland $0.12 to $0.14 | $0.08 to $0.14 | More expensive, and further from our own order logic |

Sources: [Deepgram](https://deepgram.com/pricing), [ElevenLabs agents](https://elevenlabs.io/pricing/agents), [Retell AI](https://www.retellai.com/pricing), [Vapi](https://vapi.ai/pricing), [Bland AI](https://www.bland.ai/pricing), [Twilio conversational AI](https://www.twilio.com/en-us/products/conversational-ai/pricing), [Google AI pricing](https://aistudio.google.com/docs/pricing), [Claude pricing](https://platform.claude.com/docs/en/about-claude/pricing).

OpenAI's older text-to-speech models shut down on 2027-01-06 and its older transcription models on 2027-02-26. Nothing should be built on those.

## D. Cost of each customer interaction

**Calculated**, at the E-3 planning rates: $0.08 an actual minute and $0.01 a segment. The low and high columns use $0.04 and $0.15 a minute. Rounding is already inside these rates.

| # | Interaction | Formula | Low | Planning | High |
|---|---|---|---|---|---|
| 1 | Short information call | 1 minute | $0.04 | $0.08 | $0.15 |
| 2 | Successful telephone order | 3 minutes + 3 segments | $0.15 | $0.27 | $0.48 |
| 3 | Telephone order with several changes | 5 minutes + 3 segments | $0.23 | $0.43 | $0.78 |
| 4 | Unsuccessful telephone order | 2 minutes | $0.08 | $0.16 | $0.30 |
| 5 | Transferred call | 1.5 minutes + $0.10 + 3 bridged minutes at $0.0122 | $0.20 | $0.26 | $0.36 |
| 6 | Callback request | 2 minutes + 1 owner alert | $0.09 | $0.17 | $0.31 |
| 7 | Catering inquiry by telephone | 3 minutes + 1 owner text | $0.13 | $0.25 | $0.46 |
| 7 | Catering inquiry by web form | 1 owner text | $0.01 | $0.01 | $0.01 |
| 8 | Web order, pay at pickup | 1 code + 3 segments | $0.04 | $0.04 | $0.04 |
| 9 | Web order paid through Helcim | 3 segments. The processing fee is the restaurant's (Section G) | $0.03 | $0.03 | $0.03 |
| 10 | Verification code request | 1 segment for each attempt | $0.01 | $0.01 | $0.01 |
| 11 | Standard notification sequence | Acceptance, 2 segments, and Ready, 1 segment (C9) | $0.03 | $0.03 | $0.03 |
| 12 | Delayed or exceptional sequence | Up to 8 segments | $0.05 | $0.08 | $0.08 |

A first-time consent adds one or two segments once.

### D1. Cost of a successful telephone order, counting the calls that fail

**Calculated**, from the call mix in C3. Of 100 calls, 35 become orders averaging 3.74 minutes. The other 65 average 1.08 minutes.

Formula, for each successful order at conversion rate *c*:

> 3.74 × rate + $0.021 of texts + ((1 − *c*) ÷ *c*) × 1.08 × rate + $0.0046 ÷ *c*

- $0.021 is three segments for the 70% of customers assumed to accept texts.
- $0.0046 is each call's share of three transfers and five owner alerts in every 100 calls.

| Share of AI calls that become orders | Cost for each successful order, at $0.08 |
|---|---|
| 10% | $1.15 |
| 15% | $0.84 |
| 20% | $0.69 |
| 25% | $0.60 |
| **35%** | **$0.49** |
| 50% | $0.42 |

At 35% the cost is $0.26 at the low rate and $0.90 at the high rate. One hundred calls cost $17.29 at the planning rate.

**Reconciliation with the earlier draft.** That draft gave $0.50 at 35% and "about $0.75" at 20%.

- The $0.50 used 202.5 minutes and five transfers in 100 calls. The mix in C3 gives 201.25 minutes and three transfers, hence $0.49.
- The $0.75 assumed that every lost order became a 1.5-minute abandoned call. The formula above uses the average non-order call of 1.08 minutes, hence $0.69. Both are valid under their own assumption.
- The earlier draft also showed a separate figure "with rounding". That is withdrawn. The planning rate already includes rounding.

## E. Monthly usage of one restaurant

All of this section is **assumption** until validated with real restaurants. There is no customer evidence yet.

### E1. Inputs

| Input | Low | Typical | High | Unusually heavy |
|---|---|---|---|---|
| Inbound calls a month | 300 | 600 | 1,200 | 2,000 |
| Share reaching the AI, Staff-first | 20% | 30% | 40% | 50% |
| Share reaching the AI, AI-first | 100% | 100% | 100% | 100% |
| Web and QR orders a month | 30 | 100 | 250 | 500 |
| Owner and staff alerts by text | 10 | 20 | 40 | 60 |

Other inputs: average AI call 2.01 minutes (C3); 35% of AI calls become orders in Staff-first, and 30% in AI-first, where more calls are not about orders; 70% of customers accept texts; 30% of web orders are paid online; 1.2 code attempts for each unpaid web order; 30% of consenting orders are from new customers, who get a confirmation; 10% of orders have two extra texts; transfers are 2% of AI calls in Staff-first and 10% in AI-first; average order value $35.

### E2. Derived usage and cost

**Calculated.** Cost = AI minutes × $0.08 + segments × $0.01 + transfers × $0.137 + $11 fixed.

| Profile | AI calls | AI minutes | Telephone orders | Segments | Cost at $0.04 | **Cost at $0.08** | Cost at $0.15 |
|---|---|---|---|---|---|---|---|
| Staff-first, low | 60 | 121 | 21 | 169 | $18 | **$23** | $31 |
| Staff-first, typical | 180 | 362 | 63 | 530 | $31 | **$46** | $71 |
| Staff-first, high | 480 | 966 | 168 | 1,343 | $64 | **$103** | $171 |
| Staff-first, heavy | 1,000 | 2,013 | 350 | 2,703 | $121 | **$202** | $343 |
| AI-first, low | 300 | 604 | 90 | 349 | $43 | **$67** | $109 |
| AI-first, typical | 600 | 1,208 | 180 | 836 | $76 | **$124** | $209 |
| AI-first, high | 1,200 | 2,415 | 360 | 1,845 | $142 | **$239** | $408 |
| AI-first, heavy | 2,000 | 4,025 | 600 | 3,356 | $233 | **$394** | $676 |

- The typical Staff-first restaurant costs $46 a month: $29 of AI minutes, $5 of texts, under $1 of transfers and $11 fixed.
- AI-first costs 2.7 times as much for the same restaurant.
- A heavy AI-first restaurant costs more than any price under discussion.

### E3. Cost of AI minutes alone

**Calculated.** Minutes × rate.

| AI minutes a month | At $0.04 | **At $0.08** | At $0.15 |
|---|---|---|---|
| 100 | $4 | **$8** | $15 |
| 250 | $10 | **$20** | $38 |
| 500 | $20 | **$40** | $75 |
| 750 | $30 | **$60** | $113 |
| 1,000 | $40 | **$80** | $150 |
| 1,500 | $60 | **$120** | $225 |
| 2,000 | $80 | **$160** | $300 |

### E4. What moves the cost most

1. **How many calls reach the AI.** Staff-first against AI-first is a factor of 2.7.
2. **The price of an AI minute.** The range from $0.04 to $0.15 is a factor of 3.75 on the largest cost line.
3. **Call length and short calls.** Per-call rounding adds 15% on Telnyx.
4. **Conversion** changes the cost of each order (D1). It does not change the restaurant's monthly cost.
5. **Texts** are small: $5 of $46.

## F. Infrastructure

### F1. Published prices

**Verified** on 2026-12-19, for Google Cloud's lower-priced US regions. The Cloud SQL table read was not labelled by region and is taken as us-central1.

| Service | Price | Each month |
|---|---|---|
| Cloud Run, always-on instance | $0.000018 a vCPU-second, $0.000002 a GiB-second | **Calculated:** $52.56 for 1 vCPU and 1 GiB |
| Cloud Run, billed by request | $0.000024 a vCPU-second, $0.40 a million requests. A free allowance applies | A few dollars for a development environment |
| Cloud SQL for PostgreSQL, zonal | $0.0413 a vCPU-hour, $0.007 a GiB-hour | **Calculated:** $49.31 for 1 vCPU and 3.75 GiB |
| Cloud SQL, high availability | Twice the zonal rates | **Calculated:** $98.62 for 1 vCPU. $197.25 for 2 vCPU and 7.5 GiB. $394.49 for 4 vCPU and 15 GiB |
| Cloud SQL, shared core, with no service commitment | db-f1-micro $0.0105 an hour | **Calculated:** $7.67 |
| Database storage | $0.17 a GiB zonal, $0.34 with high availability | |
| Database backups | $0.08 a GiB | |
| Application load balancer | $0.025 an hour for a forwarding rule, $0.008 a GiB processed | **Calculated:** $18.25 |
| Internet egress | $0.12 a GiB after the first | |
| Logging | $0.50 a GiB after the first 50 GiB | |
| Monitoring | Google's own metrics are free | |
| Secret Manager | $0.06 for each secret version after the first 6 | |
| Artifact Registry | $0.10 a GiB after the first 0.5 | |
| Cloud Storage | About $0.02 a GiB | |
| Cloud Tasks | The first million operations are free | |
| Cloud DNS | $0.20 a zone | |

Sources: [Cloud Run](https://cloud.google.com/run/pricing), [Cloud SQL](https://cloud.google.com/sql/pricing), [Cloud Storage](https://cloud.google.com/storage/pricing), [network](https://cloud.google.com/vpc/network-pricing), [load balancing](https://cloud.google.com/load-balancing/pricing), [operations](https://cloud.google.com/stackdriver/pricing), [Secret Manager](https://cloud.google.com/secret-manager/pricing), [Artifact Registry](https://cloud.google.com/artifact-registry/pricing), [Cloud Tasks](https://cloud.google.com/tasks/pricing), [Cloud DNS](https://cloud.google.com/dns/pricing).

### F2. An illustrative shape, not an architecture

**Assumption.** One shared deployment and one shared database for every restaurant. No infrastructure is dedicated to a restaurant. No Kubernetes and no additional services.

| | Production | Development |
|---|---|---|
| Backend | One always-on Rust service | Billed by request, idle most of the time |
| AI tool handling | One always-on small service, Python only if justified | The same as above |
| Database | PostgreSQL with high availability and automated backups | Shared-core instance |
| Other | Load balancer, storage, secrets, logging, DNS | Minimal |

### F3. Estimated monthly cost

**Calculated.** Always-on instances: 2, plus one for each 100 restaurants above 50. Database: 1 vCPU up to 50 restaurants, 2 vCPU up to 200, 4 vCPU at 500. Storage: 20 GiB plus 0.5 GiB for each restaurant. Logs: 0.3 GiB for each restaurant. Development: $17.

| Restaurants | Fixed and stepped cost a month | For each restaurant |
|---|---|---|
| 1 | $247 | $247 |
| 5 | $248 | $50 |
| 10 | $249 | $25 |
| 25 | $253 | $10 |
| 50 | $259 | $5 |
| 100 | $422 | $4 |
| 200 | $503 | $3 |
| 500 | $973 | $2 |

- Fixed platform cost is about $250 a month from the first restaurant. Of that, about $230 is production and $17 is development.
- The usage-dependent part is small: storage, logs and egress add well under $1 for each restaurant. The plan margins in Section H allow $1.50.
- A leaner pilot is possible at about $145 a month, with a zonal database and one service. **Recommendation:** keep high availability, because the database holds orders and payment records (AGENTS.md).
- **Assumption:** committed-use discounts are ignored.

### F4. The pilot-scale figure, itemized

**Calculated**, at five restaurants, from the prices in F1. Nothing here is a design.

| Item | Base case | Recommended for the pilot | Leaner |
|---|---|---|---|
| Always-on application services, net of the free allowance | $99.92 for two | $47.36 for one | $47.36 for one |
| PostgreSQL, 1 vCPU and 3.75 GiB | $98.62, high availability | $98.62, high availability | $49.31, one zone |
| Database storage and backups, 22.5 GiB | $9.45 | $9.45 | $5.63 |
| Load balancer | $18.25 | $18.25 | $18.25 |
| Egress, secrets, registry, DNS, object storage, domain | $5.60 | $5.60 | $5.60 |
| Logging and monitoring | $0, inside the free allowance | $0 | $0 |
| Development environment | $16.37 | $16.37 | $16.37 |
| **Total a month** | **$248** | **$196** | **$143** |

- **Base case:** the figure used throughout this document.
- **Recommended for the pilot:** one always-on service in place of two. **Founder decision,** 2026-12-20: about $196 a month is the provisional pilot infrastructure planning baseline. The $248 and $143 cases are kept for comparison. Whether AI tool handling needs its own service is a Phase 2 question, and the deployment architecture is not decided here.
- **Leaner:** also a single-zone database. Automated backups and point-in-time recovery are kept, so recovery is preserved. What is lost is automatic failover: a zone failure means downtime until the database is restored. **Recommendation:** do not take this saving once real orders are flowing. It is $53 a month against the risk of an evening without ordering.
- An internal demonstration needs much less: about $25 a month, with everything billed by request and a shared-core database.
- Over a three-month pilot the three cases cost $745, $587 and $428.


## G. Payment economics

### G1. Helcim's published model

**Verified** on 2026-12-19.

| Item | Helcim |
|---|---|
| Pricing model | "Interchange plus" |
| Margin on keyed and online payments, up to $50,000 a month | 0.50% + $0.25 |
| Margin on in-person payments, same tier | 0.40% + $0.08 |
| Monthly, setup, PCI, statement and cancellation fees | None |
| Stated effective rate for keyed and online | "Below 2.5%" for most merchants |
| Refund | No added fee. The merchant "is still responsible for the processing fees of the original transaction" |
| Void before the batch closes | Recommended by Helcim, to avoid processing fees |
| Chargeback | $15, returned if the merchant wins |
| Deposits | Next business morning |
| Partner program | A referral program and an integration revenue program exist. No amounts are stated |
| Fee to a platform for using the hosted checkout | None stated |
| Passing card fees to the customer | Helcim's "Fee Saver". Not used: the MVP has no surcharges (F1 of the requirements) |

Sources: [Helcim pricing](https://www.helcim.com/pricing/), [Helcim chargebacks](https://learn.helcim.com/docs/what-is-a-chargeback), [Helcim partnerships](https://www.helcim.com/partnerships/), [Helcim Fee Saver](https://www.helcim.com/fee-saver/).

### G2. Who pays what

| Cost | Paid by | Amount |
|---|---|---|
| Card processing on an online order | The restaurant, in its own Helcim account | **Calculated:** about $1.22 on a $38 order. **Assumption:** interchange of 1.8% + $0.10 |
| Card processing on a pay-at-pickup order | The restaurant, through its existing POS and processor | Unchanged by LogicShades |
| Refund of an online order after the batch closes | The restaurant keeps paying the original fees | About $1.22 for each refund |
| Reversal before the batch closes | Nobody, per Helcim's guidance | **Unverified** for our corrective reversals (F15 of the requirements) |
| Chargeback | The restaurant | $15 if lost |
| LogicShades' own cost for each payment | LogicShades | Texts only. No transaction fee and no mark-up (F1 of the requirements) |
| Square's fee, when that integration is built | To be established | 1% on orders paid outside Square. Who is billed is unverified (H2 of the requirements) |

### G3. Comparison for a restaurant

**Calculated** on a $38 online order. The restaurant's own statements are the only reliable test (F13 of the requirements).

| Route | Cost to the restaurant |
|---|---|
| Helcim, through LogicShades | About $1.22 |
| Square Online, paid plans, 2.9% + $0.30 | $1.40 |
| Square Online, free plan, 3.3% + $0.30 | $1.55 |
| ChowNow, 2.95% + $0.29, plus its subscription | $1.41 |
| DoorDash marketplace pickup, 6% of a $35 subtotal, with no processing fee | $2.10 |

- The saving against Square is about $0.20 to $0.35 an order. For 30 online orders a month that is $6 to $10. It is real, small, and not a selling point.
- No saving is guaranteed.

### G4. Baseline treatment

- **Partner revenue is excluded** from every figure in this document. Helcim publishes no amounts.
- **Stripe** remains a future option and is not costed.

### G5. Reimbursing fees after a platform failure

**Founder decision (E-10).** Where a verified LogicShades platform failure caused an automatic corrective refund, LogicShades reimburses the restaurant's actual unrecovered processing fees.

- The actual expense is verified first. A fee the processor already returned is not reimbursed.
- Excluded: restaurant mistakes, ordinary customer refunds, no-shows and discretionary refunds.
- The reason and the credit are recorded.
- In the MVP the credit is applied by hand to the restaurant's next invoice. No automated compensation system is built.

**Calculated** exposure each month. Formula: restaurants × 30 online payments × correction rate × 50% × $1.22. **Assumptions:** 30 online payments a month for each restaurant; half of corrections fall after the batch closes, when fees are not returned; a fee of $1.22.

| Restaurants | 0.5% of payments corrected | 1% | 2% | 5% |
|---|---|---|---|---|
| 5 | $0.46 | $0.92 | $1.83 | $4.58 |
| 25 | $2.29 | $4.58 | $9.15 | $22.88 |
| 100 | $9.15 | $18.30 | $36.60 | $91.50 |
| 500 | $45.75 | $91.50 | $183.00 | $457.50 |

The exposure is small at every size. Even with 5% of payments corrected and no fee ever returned, it is $183 a month at 100 restaurants. The reason for the policy is trust, and the cost does not affect any margin in this document.

### G6. Questions needing direct confirmation from Helcim

See "Outstanding provider questions" near the end of this document.

## H. Subscription and packaging

### H1. What each offering costs to serve

**Calculated**, for the typical profile in E2, at planning rates. "Direct cost" is provider cost plus $1.50 of usage-dependent infrastructure.

| Offering | Usage assumed | Direct cost a month |
|---|---|---|
| 1. Web and QR ordering | 100 web orders | $16 |
| 2. AI telephone answering and ordering | 362 AI minutes, 63 orders | $44 |
| 3. Combined | Both | $47 |

The order screen, order management, notifications, callbacks, catering inquiries, reports and the manual POS workflow are needed by every offering. **Recommendation:** include them in all three. Selling them separately would add billing complexity for no revenue.

### H2. The owner's price hypotheses, tested

**Calculated.** Margin = 1 − direct cost ÷ price. Usage is taken at the included minutes.

| Price | Minutes used | Direct cost | Margin at $0.08 | Margin at $0.15 | Margin at $0.04 |
|---|---|---|---|---|---|
| $149 | 250 | $34 | 77% | 65% | 84% |
| $149 | 500 | $56 | 63% | 39% | 76% |
| $199 | 250 | $34 | 83% | 74% | 88% |
| $199 | 500 | $56 | 72% | 54% | 82% |
| $249 | 250 | $34 | 86% | 79% | 90% |
| $249 | 500 | $56 | 78% | 64% | 86% |

Web-only, at 100 and at 250 web orders: $79 gives 80% and 73%. $99 gives 84% and 78%.

**Reading:**

- **$149 with 500 minutes is too thin** until the cost of a minute has been measured: 63% at planning cost, and 39% if the high scenario is right.
- **$149 with 250 minutes holds**: 77% and 65%.
- **$199 with 500 minutes holds** at planning cost, at 72%, and is exposed at the high cost.
- **Web ordering at $79 to $99 is profitable** and hard to sell alone. Square gives its own restaurants online ordering for $0 a month. See Section J.

### H3. The most minutes a price can include

**Calculated.** Minutes = (price × (1 − target margin) − $12.50) ÷ $0.0865. The $12.50 is the fixed provider cost and infrastructure. The $0.0865 is a minute plus its share of texts.

| Price | 60% margin | 70% margin | 80% margin | 70% margin if a minute costs $0.15 |
|---|---|---|---|---|
| $99 | 313 | 198 | 84 | 109 |
| $149 | 544 | 372 | 199 | 205 |
| $199 | 775 | 545 | 315 | 301 |
| $249 | 1,006 | 719 | 431 | 397 |
| $299 | 1,238 | 892 | 546 | 493 |
| $399 | 1,700 | 1,239 | 778 | 684 |

### H4. Extra minutes

**Calculated.** Margin on an extra minute = 1 − cost ÷ price, with a cost of $0.0865 at planning rates and $0.1565 in the high scenario.

| Price of an extra minute | Margin at planning cost | Margin at high cost |
|---|---|---|
| $0.15 | 42% | −4% |
| $0.20 | 57% | 22% |
| $0.25 | 65% | 37% |
| $0.30 | 71% | 48% |

$0.15 loses money if the high scenario is right. $0.20 is the lowest price that is safe in every scenario.

### H5. The $149 founding plan

**Founder decision (E-9):** 250 included minutes. **Calculated**, with extra minutes at $0.20 and the $50 spending limit in H9, which stops AI answering at 500 minutes.

| AI minutes used in the month | Extra-minute charge | Revenue | Direct cost | Margin at $0.08 | Margin at $0.15 |
|---|---|---|---|---|---|
| 250 | $0 | $149 | $34 | 77% | 65% |
| 362, the typical restaurant | $22 | $171 | $47 | 72% | 58% |
| 500, the spending limit | $50 | $199 | $56 | 72% | 54% |

- With 500 included minutes instead, the typical restaurant would pay $149 and the margin would be 68%. At the 500-minute point it would be 63%, and 39% in the high-cost scenario.
- The typical restaurant's bill is about $171, not $149. This is said plainly when the plan is offered, and the alerts in H9 make it visible during the month.

### H6. Pricing structures compared

| Structure | Assessment |
|---|---|
| Fixed monthly subscription, no usage limit | Simple, and unsafe. One heavy AI-first restaurant costs $394 a month |
| Subscription with included AI minutes | **Adopted** (E-7) |
| Included minutes with extra-minute charges | **Adopted**, with alerts and a spending limit (E-8) |
| Flat-rate unlimited usage | Not offered. A5 of the requirements already says no unlimited-usage promise |
| Setup fee | **Adopted** at $249 (E-7), waived for founding customers. It covers the $25 to $51 of cash and about 3.5 hours at an illustrative $60. It does not cover 10 hours of onboarding |
| Founding-customer discount | Time-limited, never permanent (E-8) |
| Annual subscription | Later. Not in the pilot, where neither side should be locked in |
| Included texts | **Founder decision:** ordinary transactional text usage is included in subscriptions during the pilot. There is no text overage billing in the pilot. Actual usage, segments, verification attempts and unusual traffic are measured. Abuse prevention stays in force (X5 of the requirements). An essential customer or operational notification is never silently suppressed because of a commercial threshold. The allowance is reassessed after real pilot evidence |

### H7. Provisional standard pricing

**Founder decision (E-7).** Commercial hypotheses for validation. They are not published prices, binding offers or evidence of willingness to pay.

| Offering | Price for each location | Includes |
|---|---|---|
| Web and QR ordering | $79 a month | The order screen and all supporting capabilities |
| AI telephone answering and ordering, Staff-first | $199 a month | The same, and 500 AI minutes |
| Combined | $249 a month | The same, and 500 AI minutes |
| Additional AI minutes | $0.20 each | Billed in arrears on the monthly invoice |
| Setup | $249 once | Onboarding, registration and the staff walkthrough |

- Each capability can be bought independently (A5 and E9 of the requirements).
- Billing stays manual (A5 of the requirements). Three prices, one extra-minute rate and one setup fee are few enough to invoice by hand. No usage-based billing platform is introduced.

### H8. What a customer-billable AI minute is

**Founder decision,** 2026-12-20: actual AI-connected seconds, aggregated over the monthly billing period and rounded up once.

- **It starts** when the AI answers a call for the restaurant.
- **It ends** when the AI's participation ends: the caller hangs up, the AI ends the call, or a transfer to staff is completed.
- **It is measured in seconds**, added up over the monthly billing period, and rounded up once, at the end of the period, to the next whole minute.
- **Every AI-answered call counts:** orders, questions, callbacks, catering inquiries, abandoned calls, short calls, and the time before a transfer.
- **Not counted:** ringing; time spent speaking only with restaurant staff after a transfer; calls the AI never answered; web orders; texts.

Treatment of three special cases. The principle is decided, and the thresholds are **proposed**:

| Case | Treatment |
|---|---|
| A platform failure | A call that a LogicShades or provider failure cut short, or on which the AI could not function, is not billed. It is recorded with its reason |
| Test calls | Calls made during onboarding, and test calls made by LogicShades, are not billed. A call the restaurant makes to its own line after go-live is an ordinary call |
| Immediately disconnected calls | A call that ends within 5 seconds of the AI answering is not billed. **Founder decision,** provisional |

Customer billing and provider billing are separate:

| | Customer | Provider |
|---|---|---|
| Unit | Actual seconds, added up for the period | Telnyx: each call rounded up to a minute. OpenAI: seconds |
| A 15-second hang-up | 15 seconds | 60 seconds on Telnyx |
| Calls the customer is not billed for | Failures, tests and immediate disconnections | Still charged by the provider |
| Effect | The customer never pays for rounding | Rounding and unbilled calls are LogicShades' cost. They are inside the $0.08 planning rate, and are not added again |

On the call mix in C3, Telnyx bills 15% more minutes than the customer is charged for. Unsuccessful conversations, transfers, short calls and abandoned calls are all in the platform cost.

**Short calls as a cost and an abuse risk. Calculated.** A call under 5 seconds earns nothing and still costs about $0.057 on Telnyx, which bills a full minute, or under $0.01 on OpenAI.

| Unbilled short calls in a month | Cost on Telnyx |
|---|---|
| 18, which is 10% of a typical restaurant's AI calls | $1.02 |
| 100 | $5.68 |
| 500, which would be nuisance or automated calling | $28.40 |

At ordinary levels the cost is negligible. The pilot counts short calls for each restaurant. A sustained pattern is treated as abuse (X5 of the requirements), and is a reason to prefer per-second billing when the voice candidate is chosen.

### H9. Usage alerts and the spending limit

**Founder decision** (E-8, and 2026-12-20).

| Point | What happens |
|---|---|
| 80% of included minutes | The owner is notified |
| 100% of included minutes | The owner is notified. Additional minutes cost $0.20 |
| 80% of the additional spending limit | The owner is notified |
| 100% of the additional spending limit. The default is $50, which is 250 additional minutes | The owner is notified. AI answering of new calls stops, where the condition below is met. Usage is not unlimited beyond it |
| Raising the limit | Only on the owner's explicit authorization, which is recorded |

When the limit takes effect:

- Calls in progress are completed safely.
- Existing accepted orders and their notifications are unaffected. Web and QR ordering continue.
- New calls return to restaurant-managed answering through a fallback that was tested at onboarding.
- A caller is never silently disconnected or left without a defined destination.

**A verified fallback is required first.** A spending limit may interrupt AI answering automatically only for a restaurant that has a verified operational fallback.

- Forwarding is set at the restaurant's own carrier, and LogicShades cannot remove it (D2 of the requirements).
- It is not assumed that declining a forwarded call returns it to restaurant staff. What the caller hears is unverified (D10 of the requirements).
- **Reliable telephone fallback is a pilot readiness requirement.** A restaurant does not go live on the telephone channel until its fallback has been tested: a verified staff number that does not forward back to the AI, or another route proven on that restaurant's carrier.
- Because every pilot restaurant then has a verified fallback, the limit can always be enforced, and LogicShades has no uncapped exposure.

### H10. AI-first, as a Phase 1F candidate

**Founder decision (E-13):** AI-first is not offered under the Staff-first pricing. The following is a **proposed** hypothesis only, and not an MVP commitment.

**Calculated** for the typical AI-first restaurant in E2: 1,208 AI minutes and a direct cost of $126 a month.

| Structure | Bill for the typical restaurant | Margin at $0.08 | Margin at $0.15 |
|---|---|---|---|
| The combined plan at $249 with 500 minutes, and extra minutes at $0.20 | $391 | 68% | 46% |
| An AI-first plan at $399 with 1,250 minutes | $399 | 69% | 47% |
| An AI-first plan at $449 with 1,500 minutes | $449 | 72% | 53% |

- A 70% margin needs about $419 a month from the typical AI-first restaurant.
- **Proposed hypothesis:** $399 a month with 1,250 AI minutes, and the same $0.20 for additional minutes.
- AI-first also needs a verified staff number, transfers, and a plan for outages (D3 of the requirements). Its cost is not only minutes.

## I. Business profitability

### I1. Assumptions

All **assumptions**. None is a founder-confirmed fact.

| Input | Value |
|---|---|
| Standard mix of customers | 20% web at $79, 30% telephone at $199, 50% combined at $249. Average $200 |
| Founding case | Every customer on $149 combined |
| Extra-minute and setup revenue | Excluded |
| Direct provider cost for each restaurant | Web $14.55, telephone $42.32, combined $45.77. Blended $38.49 |
| Infrastructure | Section F |
| Collecting payment | 1% of revenue |
| Fixed overhead: software, insurance, accounting, legal | $750 a month up to 25 restaurants, $1,000 at 50, $1,500 at 100, $2,500 at 200, $5,000 at 500 |
| Support effort | 1.5 hours a month for each restaurant |
| Onboarding effort | 10 hours for each new restaurant |
| Churn | 3% of restaurants a month, replaced by new ones |
| Customer acquisition | $150 of cash for each new restaurant, sold by the founder in person |
| Founder's capacity for support and onboarding | 60 hours a month. Hours beyond that are staffed at $35 an hour |
| Economic cost of the founder's time | $9,600 a month: 160 hours at $60. Illustrative only |

**The $750 of fixed overhead, itemized.** Every line is an **assumption**. None is a quote, and the owner's actual costs may differ.

| Item | Each month | Kind |
|---|---|---|
| AI coding tools used to build and maintain the product | $250 | Mandatory for this way of working |
| Business email, domain and code hosting | $25 | Mandatory |
| State business registration and minimum annual taxes, spread monthly | $67 | Mandatory once a company exists. **Unverified** amount |
| Legal review, about $1,300 once, spread over a year. Provisional: the matters to review are listed in Section I7 of the MVP scope and delivery plan, and the real fee may be several times this. No clearance is assumed and no expenditure is authorized | $110 | Mandatory before the pilot (Launch preconditions) |
| Business insurance: general liability and cyber or errors and omissions | $150 | Can wait until the first live restaurant. Strongly advisable from then. **Unverified** amount |
| Accountant and tax filing, spread monthly | $70 | Mandatory once there is revenue |
| Accounting software | $30 | Can be deferred while invoices are few |
| Error tracking and uptime monitoring beyond what Google Cloud includes | $20 | Optional. Can be deferred |
| Test devices and mobile data | $28 | Mandatory for the pilot: a test tablet and a backup connection |
| **Total** | **$750** | |

- Mandatory from the start: about $340. Mandatory before or at the pilot: about $330 more. Deferrable or optional: about $80.
- **Infrastructure and overhead are not counted twice.** Cloud costs are only in the infrastructure line (Section F). Telephony, AI and text costs are only in provider cost. The $750 holds none of them.
- AI coding tools are a cost of building the product. They are not the AI that answers calls.

### I2. Standard mix, average $200

**Calculated.** Operating profit = revenue − provider cost − infrastructure − collection − overhead − staff − acquisition.

| Restaurants | MRR | ARR | Provider | Infra | Gross margin | Hours a month | Staff | Operating profit, cash | After founder's time |
|---|---|---|---|---|---|---|---|---|---|
| 1 | $200 | $2,400 | $38 | $247 | −43% | 2 | $0 | −$842 | −$10,442 |
| 5 | $1,000 | $12,000 | $192 | $248 | 56% | 9 | $0 | −$223 | −$9,823 |
| 10 | $2,000 | $24,000 | $385 | $249 | 68% | 18 | $0 | $551 | −$9,049 |
| 25 | $5,000 | $60,000 | $962 | $253 | 76% | 45 | $0 | $2,872 | −$6,728 |
| 50 | $10,000 | $120,000 | $1,925 | $259 | 78% | 90 | $1,050 | $5,442 | −$4,158 |
| 100 | $20,000 | $240,000 | $3,849 | $422 | 79% | 180 | $4,200 | $9,379 | −$221 |
| 200 | $40,000 | $480,000 | $7,699 | $503 | 80% | 360 | $10,500 | $17,499 | $7,899 |
| 500 | $100,000 | $1,200,000 | $19,247 | $973 | 80% | 900 | $29,400 | $42,130 | $32,530 |

Contribution margin, after provider cost and collection, is 80% at every size.

### I3. Founding case, every customer at $149

**Calculated**, on the same basis.

| Restaurants | MRR | Gross margin | Operating profit, cash | After founder's time |
|---|---|---|---|---|
| 1 | $149 | −97% | −$900 | −$10,500 |
| 5 | $745 | 36% | −$512 | −$10,112 |
| 10 | $1,490 | 53% | −$27 | −$9,627 |
| 25 | $3,725 | 63% | $1,428 | −$8,172 |
| 50 | $7,450 | 66% | $2,553 | −$7,047 |
| 100 | $14,900 | 66% | $3,602 | −$5,998 |
| 200 | $29,800 | 68% | $5,945 | −$3,655 |
| 500 | $74,500 | 68% | $13,245 | $3,645 |

Contribution margin is 68%.

### I4. Break-even and targets

**Calculated.**

| Question | Standard mix | $149 for everyone |
|---|---|---|
| Restaurants to cover cash costs | 7 | 11 |
| Restaurants to also cover $9,600 a month of founder's time, at 90 minutes of support | 114 | 391 |
| The same, at 30 minutes of support (I8) | 75 | 136 to 152 |
| Restaurants to pay the founder $8,000 a month in cash | 85 | 344 |
| Restaurants for $50,000 MRR | 250 | 336 |

- $50,000 of MRR is revenue, not income. **Calculated** at 250 restaurants on the standard mix: provider cost $9,623, infrastructure $772, staff $13,650 and overhead $5,000 leave about $19,300 a month of operating profit before tax and before the founder's pay. At $149 and 336 restaurants the same calculation leaves about $7,700.
- At $249 for every customer, $50,000 MRR needs 201 restaurants.
- **The founder's income target is unconfirmed** (E-12), so the $8,000 and $9,600 figures are illustrations.
- These are projections from assumptions, not forecasts. No profit is guaranteed.

### I5. Gross margin targets

**Calculated.** The most that provider and infrastructure cost can be for each restaurant:

| Target gross margin | At an average of $200 | At $149 |
|---|---|---|
| 60% | $80 | $60 |
| 70% | $60 | $45 |
| 80% | $40 | $30 |

- On the standard mix, the average restaurant costs about $42 at 100 restaurants: $38 of provider cost and $4 of infrastructure. That is 79% at $200.
- A combined customer at $149 costs about $50: $46 of provider cost and $4 of infrastructure. That is 66%.
- 80% is reachable at $200 and scale. It is not reachable at $149 with the typical usage.
- Below about 25 restaurants the fixed infrastructure alone keeps gross margin under 76%.

### I6. Sensitivity

**Calculated**, at 100 restaurants on the standard mix. Base: gross margin 79%, cash operating profit $9,379.

| Change | Gross margin | Cash operating profit | Change in profit |
|---|---|---|---|
| AI minute costs 25% more, at $0.10 | 76% | $8,799 | −$580 |
| AI minute at the high scenario, $0.15 | 69% | $7,350 | −$2,029 |
| Heavy callers: 750 minutes on average, not 362 | 66% | $6,897 | −$2,482 |
| Average revenue $149, not $200 | 71% | $4,330 | −$5,049 |
| Churn 6% a month, not 3% | 79% | $7,879 | −$1,500 |
| Support 3 hours for each restaurant, not 1.5 | 79% | $4,129 | −$5,250 |

**The two largest risks are price and support hours, not the cost of AI.** Doubling support time costs more than the AI's high scenario and heavy callers together. Low conversion does not appear here, because it does not change the restaurant's monthly cost. It reduces the restaurant's benefit, and so raises churn.

### I7. Workload and staffing in the base case

| Restaurants | Hours a month, support and onboarding | Who |
|---|---|---|
| Up to 25 | Up to 45 | The founder, alongside development |
| 50 | 90 | The founder, plus about 30 staffed hours |
| 100 | 180 | One part-time person |
| 200 | 360 | About two people |
| 500 | 900 | About five people |

**Reconciliation at the break-even point.** At 114 restaurants, support is 171 hours a month and replacement onboarding is 34 hours: 205 hours in all.

- The founder supplies 60 of them. Those 60 hours are part of the 160 founder hours valued at $9,600, alongside development, sales and administration.
- The other 145 hours are staffed, at $35 an hour: $5,082 a month. That cost is inside the operating profit in I2.
- No hour is counted twice. The founder is not assumed to deliver 171 hours of support.
- So "break-even at 114" means: 114 restaurants pay every cash cost, pay for 145 hours of staff, and leave $9,600 for 160 founder hours.

### I8. Support and onboarding scenarios

**Calculated**, on the standard mix, with staff at $35 an hour beyond 60 founder hours. **Assumption:** $35 is a realistic loaded cost for part-time local support. It is not a quote.

| Support for each restaurant a month | Onboarding for each new restaurant | Hours at 100 restaurants | Staff cost at 100 | First restaurant count needing staff | Restaurants to cover $9,600 of founder time | The same at $149 |
|---|---|---|---|---|---|---|
| 15 minutes | 2 hours | 31 | $0 | 194 | 75 | 130 |
| 15 minutes | 10 hours | 55 | $0 | 110 | 75 | 135 |
| 30 minutes | 2 hours | 56 | $0 | 108 | 75 | 136 |
| 30 minutes | 5 hours | 65 | $175 | 93 | 75 | 141 |
| 30 minutes | 10 hours | 80 | $700 | 76 | 75 | 152 |
| 60 minutes | 5 hours | 115 | $1,925 | 53 | 83 | 185 |
| 60 minutes | 10 hours | 130 | $2,450 | 47 | 87 | 257 |
| 90 minutes | 5 hours | 165 | $3,675 | 37 | 97 | 339 |
| **90 minutes, the base case** | **10 hours** | **180** | **$4,200** | **34** | **114** | **391** |
| 180 minutes | 5 hours | 315 | $8,925 | 20 | 297 | Not reached |
| 180 minutes | 10 hours | 330 | $9,450 | 19 | 339 | Not reached |

- At 30 minutes of support, the founder's 60 hours cover 76 to 108 restaurants before staff are needed, and 75 restaurants cover the illustrative founder cost.
- At 180 minutes, staff are needed from 20 restaurants, and $149 never covers the founder at any size.
- Onboarding time matters much less than support time in steady state. It matters most during growth: ten new restaurants in a month take 20, 50 or 100 hours.
- A sustainable founder income is claimed nowhere in this document without the staff cost that goes with it.

**Provisional product objectives, for evaluation in Phase 1F.** Recorded at the owner's direction. No MVP capability is added solely to reach them.

- Reduce routine onboarding toward 2 to 4 hours.
- Reduce ongoing support toward 30 minutes for each restaurant a month.
- Allow owners to perform routine operational tasks independently.
- Avoid dependence on founder intervention during restaurant service hours.

### I9. Founder capacity

**Founder decision (E-12):** the owner's income target, weekly availability and runway are unconfirmed. Everything here is an **illustrative scenario**, not a statement about the owner.

**Assumptions.** A month is 4.33 weeks. In operation, each month reserves 40 hours for product development and maintenance, 10 for administration, and 5 for operational incidents plus 3 minutes for each restaurant. Sales take 6 hours for each new restaurant. Churn is 3% a month, and each lost restaurant is replaced.

| Founder availability | Hours a month | Left for sales, onboarding and support |
|---|---|---|
| 15 hours a week | 65 | 10 |
| 25 hours a week | 108 | 53 |
| 40 hours a week | 173 | 118 |
| 50 hours a week | 216 | 162 |

**Calculated:** the most restaurants the founder can run alone in steady state, with no growth beyond replacing churn. Each restaurant needs support + 3% × (onboarding + 6 sales hours) + 3 minutes of incidents.

| Founder availability | 90 minutes support, 10 hours onboarding | 60 minutes, 5 hours | 30 minutes, 5 hours | 30 minutes, 2 hours | 15 minutes, 2 hours |
|---|---|---|---|---|---|
| 15 hours a week | 4 | 7 | 11 | 12 | 18 |
| 25 hours a week | 26 | 38 | 60 | 67 | 98 |
| 40 hours a week | 58 | 85 | 134 | 149 | 218 |
| 50 hours a week | 79 | 117 | 183 | 204 | 299 |

- **At 15 hours a week the founder cannot reasonably run more than a small pilot alone**: 4 to 18 restaurants, with no time left to grow.
- **At 25 hours a week**, 26 restaurants on the base assumptions, and about 60 if support falls to 30 minutes.
- **At 40 hours a week**, 58 on the base assumptions. That is below the 114 needed to cover the illustrative founder cost, so staff are needed before break-even unless support time falls.
- Growth takes hours from the same pool. Each new restaurant costs 16 hours of sales and onboarding at 10 hours of onboarding, 11 at 5 hours, and 8 at 2 hours.
- Before launch, development takes far more than 40 hours a month. This table describes operation, not the build.

## J. Restaurant economic benefit

### J1. What an additional order is worth

**Assumption:** an average order of $35, and a contribution of 60% on an additional pickup order after food and packaging, with no added labour. That is $21. A cautious case uses 45%, or $15.75.

**Calculated:** additional orders needed each month to cover the subscription.

| Subscription | At $21 an order | At $15.75 an order |
|---|---|---|
| $79 | 4 | 5 |
| $149 | 8 | 10 |
| $199 | 10 | 13 |
| $249 | 12 | 16 |

### J2. Sources of benefit

| Source | Estimate | What must not be assumed |
|---|---|---|
| Telephone orders taken when staff could not answer, Staff-first | **Calculated:** the typical restaurant takes 63 orders through the AI. If 25%, 50% or 75% are orders it would otherwise have lost, that is $331, $662 or $992 a month of contribution | That every AI order is additional. Some callers would have called back (J5 of the requirements) |
| Staff time, AI-first | **Calculated:** 600 calls at 2 minutes is 20 hours. At $18 an hour, $360 | That hours are actually cut. In Staff-first there is no saving, because those calls were not being answered |
| Direct web ordering | A new channel for customers who prefer not to call | That it adds orders. Many will come from the telephone |
| Marketplace commission avoided | **Calculated:** DoorDash pickup is 6%, or $2.10 on $35. Against about $1.22 of card fees on a direct online order, the saving is about $0.90. For 50 orders that move, $45 a month | That DoorDash customers move. They were found through DoorDash. Delivery orders, at 15% to 30%, cannot move at all, because the MVP has no delivery |
| Payment processing | $6 to $10 a month (G3) | Any saving |
| Catering inquiries | **Assumption:** one extra catering order of $500 each quarter, at 40%, is about $67 a month | That an inquiry becomes an order |

These must not be added together. An order counted as an additional telephone order cannot also be counted as a saved commission.

### J3. Break-even for a restaurant

- At $199, the restaurant needs 10 to 13 genuinely additional orders a month. That is one every two or three days.
- The typical Staff-first restaurant takes 63 orders through the AI. The subscription is covered if about one in five of those is an order it would have lost.
- A low-volume restaurant, with 21 AI orders, needs half or more of them to be additional. **The offer is weak for a restaurant that misses few calls.** Missed-call volume is the first thing to establish before selling.

### J4. Competitor prices

**Verified** on 2026-12-19 unless marked.

| Provider | What it offers | Published price |
|---|---|---|
| DoorDash marketplace | Pickup and delivery through its marketplace | Pickup 6% on every plan. Delivery 15%, 25% or 30%. No monthly fee, and no processing fee on marketplace orders |
| DoorDash online ordering | Commission-free ordering on the restaurant's own site | A processing fee applies. The rate is not shown |
| Square Online | Online ordering for Square restaurants | $0, $49 or $149 a month. Processing 3.3% + $0.30 on the free plan, 2.9% + $0.30 on paid plans |
| Square for Restaurants | The POS | $0, $49 or $149 a month |
| Owner.com | Website, online ordering and marketing | $249 a month plus 5% of each order, or $499 flat. Guests also pay a 5% fee. AI phone ordering has a waitlist and no published price |
| ChowNow | Online ordering | $249, $349 or $449 a month, plus 2.95% + $0.29 an order, and a setup fee of $119 to $499 |
| Slang AI | AI phone answering | From $399 a month, or $599 for its premium plan |
| Toast, Kea, Popmenu | | Could not be read. Their sites refused automated access |
| Loman, SoundHound | AI phone ordering | No published price |

Sources: [DoorDash](https://merchants.doordash.com/en-us/pricing), [Square Online](https://squareup.com/us/en/online-store/plans), [Square for Restaurants](https://squareup.com/us/en/point-of-sale/restaurants/pricing), [Owner.com](https://www.owner.com/pricing), [ChowNow](https://get.chownow.com/pricing/), [Slang AI](https://www.slang.ai/pricing).

**Reading. These are not like-for-like.**

- **AI telephone ordering at $199 is half the price of Slang's entry plan.** Slang is an established product with reservations and other features. LogicShades is unproven.
- **Combined at $249 matches Owner.com's entry price without its 5% order fee.** Owner.com includes a website and marketing, which LogicShades does not.
- **Web ordering at $79 competes with free** for any restaurant on Square. It is a credible standalone product only for restaurants whose POS has no online ordering. For the rest it is the smaller half of the combined plan.
- DoorDash charges nothing until an order arrives. A subscription asks a restaurant to pay before it has seen a result. That is the strongest argument for a low-risk pilot offer.

## K. Pilot commercial model

### K1. The founding offer

**Founder decision (E-8).** A provisional pilot structure. It is not a binding commitment to any restaurant.

| Term | Provisional |
|---|---|
| Who | The first restaurants, onboarded locally and in person |
| What is included | Combined web, QR and AI telephone ordering, in Staff-first, with the order screen and all supporting capabilities |
| Duration | 90 days |
| Price | $149 a month |
| First three restaurants | $99 a month during the pilot, in exchange for structured feedback every two weeks |
| Included usage | 250 AI minutes a month. The same usage and overage rules for every pilot restaurant |
| Additional minutes | $0.20 each, with the alerts and the $50 default spending limit in H9 |
| Setup | Waived |
| Cancellation | Permitted, with no early termination fee |
| Discounts | None is permanent |
| Onboarding | In person: menu, price and tax verification, telephone forwarding with a tested fallback, the device, and the staff walkthrough (A1 of the requirements) |
| Hardware | The restaurant provides a tablet, its power and its internet. A backup device on mobile data is recommended |
| Payment processing | The restaurant's own. LogicShades holds no funds and adds no mark-up |
| Support | Working assumptions from X4 of the requirements: no promise of continuous availability, and routine financial support by the next business day |
| Restaurant's responsibilities | Keep the menu and prices current; acknowledge orders; do the opening check; call customers back; report errors; give the agreed feedback |

### K2. Pilot economics: five restaurants, three months

**Calculated.** Three restaurants at $99 and two at $149, all on the typical profile of 362 AI minutes. **Assumptions:** onboarding 10 hours each; support 3 hours a month each, which is double the base case because pilots need more; six one-hour feedback sessions for each of the three discounted restaurants; founder time at an illustrative $60 an hour.

| Line | Amount | How |
|---|---|---|
| Base subscription revenue | $894 | 2 × $149 × 3 months |
| Discounted restaurant revenue | $891 | 3 × $99 × 3 months |
| Expected overage revenue | $337 | 112 extra minutes × $0.20 × 15 restaurant-months |
| **Revenue** | **$2,122** | |
| Registration expenses | $98 | 5 × $19.50 |
| Prepaid campaign charges | $150 | 5 × 3 months × $10. These are the campaign fees for the pilot's three months, and are not counted again below |
| Recurring provider costs | $538 | 15 restaurant-months × ($34.77 of usage + $1.10 for the number) |
| Infrastructure | $745 | 3 × $248 |
| **Direct cash costs** | **$1,530** | |
| **Cash surplus, before overhead** | **$592** | |
| Fixed overhead for three months, which exists whatever the pilot does | $2,250 | 3 × $750 |
| **Cash result, after overhead** | **−$1,658** | |
| Onboarding labour | 50 hours | 5 × 10 |
| Support labour | 45 hours | 15 × 3 |
| Feedback sessions | 18 hours | 3 × 6 |
| **Founder time** | **113 hours, $6,780** | At $60 an hour, illustrative |
| **Economic result, before overhead** | **−$6,188** | |
| **Economic result, after overhead** | **−$8,438** | |

**Scenarios. Calculated**, before overhead.

| Scenario | Revenue | Cash surplus | Economic result |
|---|---|---|---|
| Base | $2,122 | $592 | −$6,188 |
| Campaign fee is $1.50, not $10 | $2,122 | $719 | −$6,061 |
| Two $149 restaurants cancel after one month | $1,436 | $49 | −$6,011 |
| Three restaurants cancel after one month | $1,293 | −$22 | −$5,722 |
| Every restaurant reaches the 500-minute spending limit | $2,535 | $809 | −$5,971 |
| Every restaurant is low-volume, at 121 minutes | $1,785 | $597 | −$6,183 |
| An AI minute costs $0.15, not $0.08 | $2,122 | $212 | −$6,568 |

**The 113 founder hours, by activity.**

| Activity | Hours | How |
|---|---|---|
| Onboarding | 50 | 5 restaurants × 10 hours: menu entry, price and tax verification, telephone forwarding and fallback test, device, walkthrough |
| Support | 45 | 15 restaurant-months × 3 hours |
| Structured feedback sessions | 18 | 3 discounted restaurants × 6 sessions × 1 hour |
| **Total** | **113** | |

Not included: selling to the five restaurants, about 30 hours at 6 each; product development; administration. Those hours exist whether or not the pilot is profitable.

**Results, with and without overhead.**

| | Before overhead | Including $2,250 of overhead |
|---|---|---|
| Cash result, base infrastructure at $248 a month | $592 | −$1,658 |
| Cash result, recommended pilot infrastructure at $196 | $750 | −$1,500 |
| Cash result, leaner infrastructure at $143 | $909 | −$1,341 |
| Economic result, base infrastructure, with 113 hours at $60 | −$6,188 | −$8,438 |

- The pilot covers its direct cash costs in every scenario except heavy early cancellation, where it loses about $22.
- It does not pay for the founder's time, and is not meant to. Its purpose is the evidence listed under "Assumptions the pilot must validate".
- High usage does not hurt, because the spending limit stops AI answering at 500 minutes and each extra minute earns more than it costs.
- An early cancellation leaves the registration fees and the prepaid campaign months spent.

### K2a. Revised planning figures

**Why 45 support hours and not 22.5.** The general model assumes 90 minutes a month for each restaurant (I1). Five restaurants for three months at that rate is 22.5 hours. The pilot deliberately assumes three hours, which is 45 hours. The first restaurants meet every problem for the first time, the staff are new to the order screen, and the founder will be watching every order. 90 minutes is the steady state that the pilot is meant to reach, not where it starts.

**Calculated**, for five restaurants over three months, on the provisional infrastructure baseline of $196:

| | Pilot support at 3 hours, the planning case | Support at 90 minutes |
|---|---|---|
| Revenue | $2,122 | $2,122 |
| Direct cash costs | $1,372 | $1,372 |
| **Cash result, before overhead** | **$749** | **$749** |
| Cash result, including $2,250 of overhead | −$1,501 | −$1,501 |
| Founder hours: onboarding, support, feedback | 50 + 45 + 18 = 113 | 50 + 22.5 + 18 = 90.5 |
| Economic result at $60 an hour, before overhead | −$6,031 | −$4,681 |
| Economic result, including overhead | −$8,281 | −$6,931 |

The earlier table, on $248 of infrastructure, is kept above for comparison.

### K2b. The staggered rollout

**Founder decision:** the pilot starts with one restaurant and expands gradually toward five. The five-at-once model above is a comparison, not the plan.

**Assumption**, for illustration only: the first restaurant starts in month 1; the second and third in month 3; the fourth in month 4; the fifth in month 5. The first three pay $99 during their own 90 days. Each restaurant moves to $149 after its pilot. Usage is typical, and infrastructure is $196.

**Calculated:**

| Month | Restaurants | Revenue | Direct cost | Net | Cumulative | Cumulative, including $750 of overhead |
|---|---|---|---|---|---|---|
| 1 | 1 | $121 | $281 | −$160 | −$160 | −$910 |
| 2 | 1 | $121 | $232 | −$110 | −$270 | −$1,770 |
| 3 | 3 | $364 | $402 | −$38 | −$308 | −$2,558 |
| 4 | 4 | $586 | $399 | $187 | −$120 | −$3,120 |
| 5 | 5 | $757 | $434 | $323 | $202 | −$3,548 |
| 6 | 5 | $857 | $405 | $452 | $655 | −$3,845 |
| 7 | 5 | $857 | $415 | $442 | $1,097 | −$4,153 |

| | Five at once, 3 months | Staggered, first 3 months | Staggered, 7 months until the fifth pilot ends |
|---|---|---|---|
| Restaurant-months | 15 | 5 | 24 |
| Revenue | $2,122 | $606 | $3,665 |
| Direct cash costs | $1,372 | $915 | $2,568 |
| Cash result, before overhead | $749 | −$308 | $1,097 |
| Onboarding hours | 50 | 30 | 50 |
| Support hours at 3 hours a month | 45 | 15 | 72 |
| Feedback hours | 18 | 10 | 18 |
| Founder hours | 113 | 55 | 140 |

- **Revenue arrives later.** The first three months bring about $600, not $2,100.
- **The cash need is small.** The lowest point before overhead is about −$310, in month 3. Including overhead, the rollout needs about $4,150 over seven months.
- **Fixed infrastructure is the reason for the early deficit.** One restaurant cannot cover $196 a month.
- **Month 1 includes $51 that is paid before the first order:** the first restaurant's registration, prepaid campaign months and number. The same $51 is in the pre-revenue cash estimate in the MVP scope and delivery plan (G6). It is counted once when the two are added together.
- **The workload is spread out,** which is the purpose: 55 hours in the first three months, against 113.
- **The evidence arrives sooner than the revenue.** The first restaurant alone tests support time, missed calls, conversion and the cost of a minute.

### K3. The founding rate after the pilot

**Founder decision,** 2026-12-20. The first five restaurants keep $149 a month for twelve months after their pilot. This is subject to pilot validation before any contractual commitment is made.

- 250 included AI minutes.
- The existing price for additional minutes and the spending safeguards in H9.
- No permanent discount. The standard pricing that follows is disclosed clearly when the rate is offered.

**Calculated**, for a typical restaurant kept on $149 with 250 minutes, against the standard combined price of $249:

| | Each month | Each year |
|---|---|---|
| Revenue at the founding rate, with typical extra minutes | $171 | $2,057 |
| Direct cost | $47 | $567 |
| Contribution | $124 | $1,490 |
| Margin | 72%, or 58% if a minute costs $0.15 | |
| Revenue forgone against $249 | $78 | $931 |

For five restaurants, the year forgoes $4,653 of revenue and still earns $7,451 of contribution.

- It is sustainable for each restaurant: about $124 a month of contribution, and a margin above 58% even in the high-cost scenario.
- It is not sustainable as the general price: at $149 the business needs 130 to 391 restaurants to cover the illustrative founder cost (I8).

## Proposals still open

One, which is settled in Phase 1F: AI-first is deferred to the first expansion, and its price hypothesis of $399 with 1,250 minutes (H10) stays a proposal until then.

## The five assumptions most likely to make the business unsustainable

| # | Current assumption | Adverse scenario | Financial consequence | How the pilot measures it | Response if it fails |
|---|---|---|---|---|---|
| 1 | Support takes 90 minutes a month for each restaurant, and onboarding 10 hours | Support takes 180 minutes | Operating profit at 100 restaurants falls from $9,379 to $4,129. Restaurants needed to cover the founder rise from 114 to 339 (I8) | A log of every support contact and every onboarding hour, by restaurant | Fix the most frequent causes before adding restaurants. Hold the pilot size. Reconsider the price |
| 2 | Restaurants will pay $199 to $249 | They will pay only $149 | Operating profit at 100 restaurants falls by $5,049. Restaurants needed to cover the founder rise from 114 to 391 (I4, I6) | Whether pilot restaurants convert to the standard price at the end, and what they compare it with | Keep $149 only with support near 30 minutes (I8). Otherwise narrow the offer to restaurants with a clear missed-call problem |
| 3 | A typical restaurant misses enough calls: 180 reach the AI, and 63 become orders | A restaurant misses few calls, or few of the AI's orders are additional | No direct cost to LogicShades. The restaurant sees no benefit and leaves: churn of 6% a month costs $1,500 a month at 100 restaurants, and the founding cohort shrinks (J3, I6) | Calls reaching the AI, orders taken, and the owner's own estimate of how many were additional | Qualify restaurants on missed-call volume before selling. Do not sell to restaurants that answer their phone |
| 4 | An AI minute costs $0.08, and the call quality is acceptable | It costs $0.15, or dish names are not recognized and a dearer service is needed | Gross margin at 100 restaurants falls from 79% to 69%. $199 with 500 minutes falls to 54% (H2, I6) | Actual and billable minutes, the provider invoices, and an error log from the restaurants | Test the second voice candidate. Reduce included minutes before raising prices |
| 5 | The founder can sell, onboard and support alone | The founder has 15 to 25 hours a week | The founder can run 4 to 26 restaurants alone on the base assumptions, well short of break-even (I9) | Hours actually spent in each category each week | Decide the weekly commitment before the pilot. Plan for part-time help from about 35 restaurants |

Other risks, already described: verbal consent may not be accepted, so telephone customers get no texts (B7); registration for each restaurant delays go-live by one to three weeks (B1); web ordering alone competes with a free product (J4); a provider changes a price or retires a model (C5).

## Implications for Phase 1F

Observations for scope evaluation. No approved capability is removed here, and none is added.

| Effect | Capabilities | Why |
|---|---|---|
| Directly supports customer acquisition | AI telephone ordering in Staff-first; the acceptance and Ready texts; the telephone performance report | The missed-call problem is the one a restaurant can see and pay for (J3). The report is the proof at renewal |
| Directly improves retention | The owner's reports and daily summary; the private tracking page; reliable order alerts and escalation | A restaurant that cannot see the orders it gained will not renew. An order nobody noticed loses the customer |
| Reduces support costs | The owner-facing menu editor; rush controls, pause and sold-out on the order screen; the needs-attention list; the documented fallback procedures | Each is something an owner can do without calling the founder (I8) |
| Reduces onboarding effort | Assisted onboarding from a checklist; single-line POS entry as the default; one number and one registration for each restaurant | Fewer verifications for each restaurant. Itemized POS entry and unusual tax cases add hours |
| Protects commercial margins | Usage tracking from the first day; the 80% and 100% alerts; the spending limit; counting AI minutes in seconds | Without them a heavy caller is an unlimited cost (E2) |
| Disproportionate implementation cost for its commercial return | Helcim online payment with its correction and refund paths; partial refunds; web ordering as a separate product; AI-first; telephone order status | Helcim adds the most failure handling and earns no revenue (Section G). Web ordering alone competes with free. AI-first triples minutes. These are observations for Phase 1F, where the delivery sequence is already to be evaluated |

Three questions for Phase 1F that this model raises:

1. Does the delivery sequence start with AI telephone ordering and pay at pickup, which carry the commercial case, and add Helcim afterwards?
2. Is usage tracking with alerts and a spending limit in the first release? The pilot offer depends on it.
3. Which support-reducing capabilities must be in the first release for the 30-minute support objective to be realistic?

## Outstanding provider questions

**Founder decision (E-11).** None has been asked. Contacting a provider needs separate approval. No account has been opened and nothing has been bought.

### Telnyx

| Kind | Question |
|---|---|
| Commercial | Is there a brand vetting fee, and are the three prepaid campaign months refundable on early cancellation? |
| Commercial | Which campaign type fits order notifications together with verification codes: Low Volume Mixed at $1.50, or Mixed at $10? |
| Commercial | What is the billing increment for trunk minutes? Is the $0.002 platform fee charged when a call is passed to an outside SIP destination? |
| Commercial | How is a transferred call billed: the $0.10 fee, and which call legs? |
| Operational | Can one local number carry forwarded voice calls and registered messaging at once, for a restaurant registered as its own brand? The numbers page says each number "can carry voice, SMS and verification" |
| Operational | Who sends the consent confirmation, and can the automatic STOP and START replies be changed or switched off? |
| Operational | Can the opt-out list be read, and can an opt-out given verbally be added to it? |
| Operational | Does Verify respect an opt-out on the restaurant's messaging profile, and which sender does it use? |
| Operational | Does Telnyx supply deactivated or reassigned numbers? |
| Technical | What does a caller hear when a forwarded call is declined or cannot be answered? |
| Technical | Does the voice AI product support the tool calls an order needs, and what are its measured latency and dish-name accuracy? These need testing, not an answer |

### Twilio

| Kind | Question |
|---|---|
| Commercial | What are the brand, campaign and monthly registration fees? Its pages do not show them |
| Operational | Does the requirement that a platform's customers obtain "prior express written consent" rule out verbal consent on a telephone order? |
| Operational | Can opt-out state be read for each messaging service? |

### Helcim

| Kind | Question |
|---|---|
| Commercial | What are the terms and amounts of the integration revenue program? |
| Commercial | Are processing fees returned on a same-day reversal made through the API, and on a refund? |
| Commercial | Is a platform charged anything for hosted checkout or API use? |
| Operational | How long does merchant approval take, and does a restaurant's POS contract usually allow a second processor? |
| Operational | With auto-settlement off, does a batch close after 24 or 48 hours? |
| Technical | The items in F15 of the requirements: early invalidation of a payment form, a reference on each transaction, batch state, and notification coverage |

### OpenAI

| Kind | Question |
|---|---|
| Commercial | Are long instructions and tool definitions included in the per-minute price of GPT-Live, or billed separately? |
| Commercial | What are the concurrent-session limits for GPT-Live-1.1, and how are they raised? |
| Technical | Which audio formats does the SIP connection negotiate with a US trunk? |
| Technical | How long is GPT-Live-1.1 expected to be available, given that older speech models are being retired? |

## Assumptions the pilot must validate

In order of their effect on the model.

1. Support hours for each restaurant, and onboarding hours.
2. Whether restaurants accept the price at the end of the pilot.
3. Missed calls: how many calls reach the AI in Staff-first.
4. Conversion: the share of AI calls that become orders, and the share of those that are genuinely additional.
5. Actual and billable minutes for each call, and the real cost of a minute on each candidate.
6. Dish-name recognition, latency, interruptions and tool execution on each candidate (E-2).
7. Text consent rates, segments for each order, and code attempts.
8. Web order volume, and the share paid online.
9. Churn after the pilot.

## Unverified dependencies carried forward

Assigned to later phases. None blocks Phase 1F.

| Dependency | Phase |
|---|---|
| The provider questions above | Before the pilot, once contact is authorized |
| Practical testing of the two voice candidates (E-2) | Technical evaluation |
| Cache behaviour and real backend-model cost | Technical evaluation |
| Any forwarding charge from a restaurant's own carrier, and what a declined caller hears | Each onboarding (D10 of the requirements) |
| Every legal question in C8 of the requirements. Provider acceptance does not answer them | Before the pilot |
| Customer validation of prices, usage and benefit | The pilot |
| The owner's income target, weekly availability and runway | The owner, before a growth plan is made |

## Arithmetic and consistency check

Every calculated figure was produced from the formulas stated in its section, in one pass, and recomputed for the closure review. The summary figures agree with the detailed tables. Three corrections were made during that review, and are noted where they apply: the pilot offer's cap now stops AI answering (H9); the pilot economics separate prepaid campaign months from recurring costs (K2); and the founder break-even is shown as a range, by support time (I8).

Identities checked:

- **Call cost (C3):** 2.31 billable minutes × $0.0552 + 2.01 actual minutes × $0.0064 = $0.140 for a Telnyx call.
- **Cost per order (D1):** 35 orders × $0.494 = $17.29 for 100 calls.
- **Typical restaurant (E2):** 362 × $0.08 + 530 × $0.01 + 3.6 × $0.137 + $11 = $45.77.
- **Founding margin (H5):** typical use gives $149 + 112 × $0.20 = $171.45 of revenue and $47.27 of cost, so 72%. At 250 minutes: 250 × $0.0865 + $12.50 = $34.12, so 77%.
- **Standard margin (H2):** 500 × $0.0865 + $12.50 = $55.75, so 72% at $199 and 78% at $249.
- **Extra minutes (H4):** $0.20 of revenue against $0.0865 of cost, so 57%.
- **Customer and provider minutes (H8):** the customer is charged 2.01 minutes for the average call and Telnyx charges 2.31. The $0.08 rate is for the customer's minute and contains the difference.
- **Registration and recurring charges (B4):** $19.50 once; three campaign months prepaid; $2.60 to $11.10 a month. The pilot counts the prepaid months once (K2).
- **Infrastructure (F3):** about $250 fixed. The stepped increases are in the table, and $1.50 for each restaurant is allowed in plan margins.
- **Average revenue (I1):** 0.2 × $79 + 0.3 × $199 + 0.5 × $249 = $200. Setup and extra-minute revenue are excluded from recurring revenue.
- **Gross and operating margin (I2):** at 100 restaurants, gross margin is ($20,000 − $3,849 − $422) ÷ $20,000 = 79%. Operating profit is $20,000 − $3,849 − $422 − $200 − $1,500 − $4,200 − $450 = $9,379, which is 47% of revenue before the founder's time.
- **Founder and staff (I7):** at 114 restaurants, 205 hours are needed, 60 from the founder and 145 from staff at $5,082. Operating profit is then $9,611 against $9,600 of founder time.
- **Churn (I1):** 3% a month means 3 replacements at 100 restaurants: 30 onboarding hours and $450 of acquisition cost, both inside I2.
- **$50,000 MRR (I4):** 250 × $200. Operating profit of about $19,300 before the founder's pay, after $13,650 of staff.
- **Pilot (K2):** $894 + $891 + $337 = $2,122 of revenue; $98 + $150 + $538 + $745 = $1,530 of cost; $592 of surplus, to the nearest dollar.
- **Infrastructure itemized (F4):** $99.92 + $98.62 + $9.45 + $18.25 + $5.60 + $16.37 = $248.21.
- **Overhead itemized (I1):** $250 + $25 + $67 + $110 + $150 + $70 + $30 + $20 + $28 = $750.
- **Pilot hours (K2):** 50 + 45 + 18 = 113.

No supporting spreadsheet was created. The formulas are in the document so that any figure can be recomputed.

## Closure

Phase 1E was closed on 2026-12-19 under the owner's authorization, after a focused final review of this model. The calculations reconcile, and no material commercial planning blocker remains. Provider verification, customer validation, legal review and the owner's personal financial inputs stay open, assigned to the phases shown above.
