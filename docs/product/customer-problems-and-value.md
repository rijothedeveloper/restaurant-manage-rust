# Customer segments and customer problems

Status: Phase 1B paused by the owner on 2026-12-19. Customer interviews, market validation and willingness-to-pay research are deferred and will run alongside product development. They do not block design.

No restaurant owner has been interviewed for LogicShades. Apart from the "Owner-confirmed" section, everything here is an unvalidated hypothesis. Requirements built on these hypotheses are to be revisited when the research is done. Competitor and pricing facts are in [vision-and-objectives.md](vision-and-objectives.md). The prospect list is in [target-restaurants.md](target-restaurants.md).

## Owner-confirmed

### Segments

- **Primary:** independent Indian restaurants that are single-location and owner-operated, with significant takeout and telephone ordering, catering opportunities, and missed calls or staffing pressure. The initial focus is around Tracy and Manteca.
- **Secondary:** other independent restaurants with the same problems, whatever the cuisine.
- **Outside the initial market:** multi-location and enterprise restaurants.
- Toast, Clover and other POS users are not excluded. What can work alongside their systems and contracts is evaluated.
- This profile is a starting hypothesis, not a validated segment.

### Evidence

- There is no confirmed customer evidence for restaurant software yet. It stays unconfirmed until the owner reports actual interview findings.
- The owner's meat supply initiative may provide introductions. Those relationships are not validated demand and not confirmed design partners.

### How discovery is run

- The owner conducts the interviews and the test calls. Claude does not contact restaurants or send anything on the owner's behalf.
- Test calls are limited observations. Two calls cannot establish a restaurant's missed-call rate.
- Interviews ask about actual recent experience before the proposed solution is described.
- Each problem is evaluated on: severity and frequency, willingness to pay, existing solutions and their limits, acquisition difficulty, sales cycle, integration requirements, support burden, potential monthly revenue per restaurant, and measurable financial benefit to the owner.

### Founding-customer offer for discovery

A provisional offer, used only to test willingness to pay. Pricing is finalized in Phase 1E.

- $149 per restaurant location per month.
- A 30-day paid pilot once the product is available.
- No setup fee, no long-term commitment and no automatic renewal.
- An optional written, non-binding expression of interest.
- No payments and no binding commitments at this stage.
- Unlimited AI usage is not promised, and commercial terms are not final until unit economics are evaluated.

## Problem hypotheses

| # | Problem | Existing solutions and their limits | How the owner would measure the benefit | Strength of the hypothesis |
|---|---|---|---|---|
| 1 | Calls go unanswered during the rush, and those orders are lost | Owner AI Phone needs Owner's subscription and online ordering. Square's needs a Square number and payment before the order. Standalone products cost about $150 to $540 a month. | Extra orders a week | Plausible; no local evidence |
| 2 | Catering inquiries are missed or followed up late | Owner captures catering requests. Otherwise handled by phone and memory. | Catering orders won, at a much higher ticket than takeout | Plausible, and possibly the most valuable per call |
| 3 | Staff time goes to taking orders and answering the same questions | The same AI phone products | Minutes a day returned to the counter | Weak as a reason to pay if the phone is answered by family |
| 4 | Third-party platforms take a commission on orders the restaurant could take directly | ChowNow, Owner, and the ordering built into most POS products | Commission avoided | Real, but direct ordering alone does not move customers off the apps |
| 5 | Card processing costs more than it needs to | Helcim and other interchange-plus processors; dual pricing programs | Net saving on the monthly statement | Unknown until statements are seen |
| 6 | Callers and menus that generic AI ordering handles badly: accents, dish names, spice levels, dietary rules | Owner lists English and Spanish only. Others unknown. | Order accuracy; fewer call-backs | Plausible; it is the main reason to start with this segment |

Problems 1 and 2 are the owner's priority as sources of measurable return.

## Where the assumptions may be wrong

- **Multilingual may mean accents and dish names, not other languages.** Callers may mostly order in English. If so the hard part is recognizing "paneer tikka masala, medium, no onion", which is an accuracy problem and not a translation feature.
- **Workload reduction may not be worth money.** Where an owner or family member answers the phone, saving their time saves no wages. Captured revenue is likely the stronger reason to pay.
- **High processing fees are assumed, not observed.** Restaurants on dual pricing already pass the fee to the guest.
- **The local pool is small.** See the counts in [target-restaurants.md](target-restaurants.md).
- **Catering may deserve more weight than phone ordering.** One missed catering call can be worth more than many missed takeout calls.

## What can work alongside an existing POS

A first reading of the contract findings in [vision-and-objectives.md](vision-and-objectives.md). It needs checking against each vendor's current agreement.

| Capability | Toast restaurant | Square restaurant | Clover restaurant |
|---|---|---|---|
| AI phone answering, questions and catering inquiry capture | No payment involved; no conflict found | Same | Same |
| Orders shown on a standalone screen, paid at pickup on the existing POS | No conflict found; staff re-enter the order | Same | Same |
| Orders prepaid through Helcim | Risk: Toast's terms require Toast as the exclusive processor. Not yet clear whether that reaches orders taken outside Toast. | Supported as an external payment; a 1% fee applies if the order is pushed in through the Orders API | Uncertain: Clover says third-party processors are generally not allowed |

Reading: the capabilities with the fewest contract obstacles are the ones that do not touch payment, and those where the guest pays at pickup. They also produce no processing saving.

## First customer profile

Accepted by the owner as the starting hypothesis.

**Looks like**

- Independent Indian restaurant with one location and an owner who is on site and makes the buying decision.
- Around Tracy and Manteca, so onboarding and support can be in person.
- Takeout is a large share of sales, and a meaningful share of it arrives by phone.
- Calls go unanswered at dinner and on weekends, or the owner describes staffing pressure.
- Takes catering orders and gets inquiries by phone.
- Willing to share a call log and a processing statement, and to try something unfinished.

**Not a reason to exclude**

- The POS in use. Toast, Clover, Square, legacy or none are all in scope.

**Outside the initial market**

- Multi-location groups and enterprise restaurants.

**How the profile scores, as hypotheses**

- **Acquisition:** easier with a warm introduction and a visit; hard by cold outreach.
- **Sales cycle:** short if the owner decides alone, perhaps one to three visits.
- **Integration:** none needed if a standalone order screen is acceptable; otherwise one integration per POS.
- **Support:** high for the first ten, concentrated on evenings and weekends.
- **Revenue per restaurant:** $149 a month at the provisional discovery price.

## Evidence plan

1. **Target list.** Prepared by Claude from public sources: see [target-restaurants.md](target-restaurants.md).
2. **Test calls.** Made by the owner. Call a restaurant once at peak (Friday or Saturday, 6:30 to 8:00 pm) and once off-peak with a real, short question. Note whether a person answered, how long it rang, and whether the call went to voicemail or a busy tone. Do not record calls: California requires consent from everyone on the call. Treat the result as an observation and a conversation opener, not a measurement.
3. **Interviews.** Conducted by the owner with 8–10 owners, as below.
4. **Documents.** Where an owner agrees: a recent processing statement, a third-party platform statement and the phone system's call log.

Interview notes, statements and call logs are customer data. They are kept outside this repository.

## Interview strategy

- **Who:** the owner or the manager who decides on purchases. Six to eight in the primary segment, and one or two in the secondary segment to see what is specific to Indian restaurants.
- **When and where:** in person, Tuesday to Thursday between 2:00 and 4:30 pm.
- **Which version:** the short questionnaire for a first conversation with a busy owner. The full one when an owner gives 30 minutes, or for a second visit.
- **How:**
  - Ask about what happened last week, not what they would do.
  - Do not describe the product until the closing section.
  - Ask to see things: the phone, the tablets, the POS screen, a statement.
  - Write up notes the same day.
- **Review point:** after the first three interviews, drop questions that produce nothing and add what kept coming up.
- **What would count as support (proposed):** at least five of eight describe lost calls or lost catering without being prompted, and at least three give a non-binding expression of interest at the provisional price.

## Short questionnaire (10–15 minutes)

Nine questions. The first seven are about what already happens; the idea is described only before question 8.

1. **Orders.** On a busy Friday, roughly how many takeout orders do you do, and how many of them come by phone?
2. **Missed calls.** Who answers the phone at 7 pm on a Friday? Tell me about the last time a call was not answered. What happened to that order?
3. **Catering.** How do catering inquiries reach you, how many in a month, and what is a typical order worth? Tell me about the last one you did not win.
4. **Peak workload.** At your busiest hour, what takes your staff away from the counter and the kitchen?
5. **Language and menu.** Where do phone orders go wrong: language, accent, dish names, spice level, modifiers?
6. **Workflow.** After a phone order is taken, what happens to it, and when does the customer pay? Show me if you can.
7. **Processing cost.** Who processes your cards, and do you know roughly what you paid in fees last month? Do you add a card fee or offer a cash price?

*Describe the idea in two sentences: the phone is always answered, and orders and catering inquiries appear on a screen in the restaurant.*

8. **Standalone screen.** Orders would appear on a separate screen and your staff would enter them into your POS, as with a delivery tablet. Would that work in your kitchen? What would stop it?
9. **Price and pilot.** It would be $149 a month for the location, with a 30-day paid pilot, no setup fee and no contract. Would you try it when it is ready? If yes, would you sign a non-binding note saying so? If no, what would have to change?

Always close with: who else should I talk to?

## Full questionnaire (about 30 minutes)

**Before the visit (observe, do not ask)**

- Online ordering provider, third-party platforms, catering advertised, and any test call observation.

**The business**

1. Roughly what share of your sales is dine-in, takeout, delivery and catering?
2. On a busy Friday, how many takeout orders do you do, and how do they reach you?

**Phone**

3. Who answers the phone? What else is that person doing at 7 pm on a Friday?
4. Tell me about the last time a call went unanswered. What happened?
5. How many calls a day are orders, and how many are questions? Which questions?
6. Do customers ever order in a language other than English? Which, and how often?
7. Where do phone orders go wrong: the dish, the spice level, the modifiers, the address?
8. After you take a phone order, what do you do with it? Show me.
9. Do phone customers pay when they pick up, or before?

**Catering**

10. How do catering inquiries reach you, and how many in a typical month?
11. Tell me about the last catering inquiry you did not win. Why not?
12. What is a typical catering order worth?

**Third-party platforms and online ordering**

13. Which delivery apps are you on, and roughly what do they take?
14. Do you have your own online ordering? Who provides it and what does it cost?
15. Have you tried to move customers to ordering direct? What happened?

**POS and payments**

16. Which POS do you use, since when, and are you in a contract?
17. Who processes your cards? Do you know your rate, or what you paid in fees last month?
18. Do you add a card fee or offer a cash price?
19. Would you look at a recent statement with me?
20. If a second card terminal saved you money but meant keying the amount twice, would your staff do it?

**Staff**

21. How hard is it to staff the counter and the phone? What does that cost you?

**Buying technology**

22. What software do you pay for every month, and what is the total?
23. What was the last tool you bought for the restaurant? Why that one? Are you still using it?
24. Has anyone offered you AI phone answering? What did you decide, and why?

**Closing (the only part where the idea is described)**

25. If your phone were always answered and orders appeared on a screen in the kitchen, what would have to be true for you to try it?
26. It would be $149 a month for the location, with a 30-day paid pilot, no setup fee and no contract. Would you try it when it is ready?
27. Would you sign a non-binding note saying so?
28. Who else should I talk to?
