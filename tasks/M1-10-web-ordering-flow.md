# M1-10: Web ordering flow and the confirmation page

Status: Draft. Awaiting the owner's approval. Not authorized for implementation. Rewritten in full on 2027-01-01, after its pre-implementation review returned "changes required before approval" and the owner decided its points that day. The owner split the task: the tracking request and the backend's contract changes are now [M1-27](M1-27-order-tracking-and-what-the-page-needs.md), and this task is the page. Later that day the owner accepted the design directions W11 to W19 below, subject to this task's final approval, and asked for the mockups. **Implementation cannot begin until the owner has approved the visual mockups.** An interactive prototype of them exists for the owner's review, and is not approved. Later still that day the owner decided that the public menu stays independent of the session API, W20 to W27 below, and this file was changed to match.

| | |
|---|---|
| Depends on | M1-27, which the owner approved on 2027-01-01 and which is not yet implemented, for the tracking request, the page's address, `option_ids`, `pending_confirmation` and the shared examples. M1-04 and M1-09, completed and merged. **The visual mockups, approved by the owner:** a prototype exists for review, under "Visual direction", and is not approved. Amendments A1 to A4 of M1-27 were approved with that task on 2027-01-01 |
| Followed by | M1-11, and M1-17's scenario suite |
| Owner's decisions | Decided on 2027-01-01, and recorded below. P-8 is settled for this task only when the owner approves "Exact values" and the mockups. P-4 and P-10 as the plan's section 12 has them |
| Checkpoint | C: the owner places a web order and sees it accepted, on its confirmation page. Closure therefore runs one independent gate |
| Branch | `task/M1-10-web-ordering-flow` |
| Estimate | Provisional, and accepted by the owner as provisional on 2027-01-01, before the one menu, the history entries and W20 to W27 were decided: founder 20 to 26 hours, with the review of the mockups inside them. Codex 24 to 36 hours of working time. Review 6 to 8 hours. Estimates, not limits |

## Objective

Let a customer go from the menu to an accepted order in a browser, quickly and on a phone, and come back to that order later through a private link. This is the first point at which the product does what it is for.

For a customer, every screen tells the truth about the order: it is placed, it is not placed, or the page does not know yet and says so. For a restaurant, no order arrives that the customer did not confirm, and none arrives twice.

## References

- [M1-27](M1-27-order-tracking-and-what-the-page-needs.md): C8, the page's address, the two added fields and `ordering-examples.json`
- [interface design](../docs/api/interface-design.md): section 2, C1 to C8, and every outcome of C6
- [security design](../docs/security/security-and-operations.md): section B, the cookie and the private link
- `docs/product/capabilities-and-requirements.md`: E1 to E4, E7, E9 and B7
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2; section 13, "M1-10 reviewed and split on 2027-01-01"
- [M1-04](M1-04-frontend-shell-menu-page.md): the page's quality rules, its visual direction and its rule on automatic requests
- [M1-06](M1-06-ordering-session-cart-details.md), [M1-23](M1-23-cart-management-and-customer-details.md), [M1-08](M1-08-confirmation-and-acceptance.md) and [M1-09](M1-09-completing-a-confirmation.md): C3 to C7, as built. M1-09's table "What each answer of C6 means" governs what this page may say
- The merged code: everything under `frontend/src/` and `frontend/tests/`

## The owner's decisions

Decided on 2027-01-01, on this task's pre-implementation review.

| # | Decision |
|---|---|
| W1 | **The task is split.** This task is the customer's ordering experience and checkpoint C. M1-27 is the backend half, and comes first |
| W2 | **A private link shows neutral wording** for a notice that concerns an allergy. The complete safety warning is shown only in the customer's own session |
| W3 | **Automatic repeats of a confirmation stop 120 seconds after the customer's own press.** `processing` is told apart from a result the page does not know, which is a lost answer, a 500 or a 503. **No automatic request may start an order that was not already recorded,** least of all after the customer has left |
| W4 | **Reload, navigation, reopening the browser, more than one tab, recovery from being offline and the end of the retries are each defined** |
| W5 | **M1-09's durability, idempotency and expiry are preserved.** The page adds no key of its own, and changes no rule of a confirmation |
| W6 | **The traffic is measured** for 1, 5, 10, 20 and 50 customers behind one address: ordering and tracking, with preliminary requests, menu requests, confirmation repeats and tracking reads. Reading an order again is bounded, backs off, handles a 429, and pauses while the page is hidden. The task recommends final limits before any production deployment |
| W7 | **The backend is the authority for the cart and its prices.** The page keeps nothing sensitive in the browser's storage |
| W8 | **A customer is not assumed to wait for a session to end before ordering again.** Starting another order is evaluated in M1-27, and is built here only if the owner decides it |
| W9 | **Visual mockups, approved by the owner, come before any frontend implementation.** The experience is mobile-first, modern, accessible, restaurant-branded and made for a quick checkout. No visual decision is final without the owner's review |
| W10 | **The baseline is the one M1-27 leaves,** and every inherited test is kept by name. The independent gate of checkpoint C is kept |

Decided later on 2027-01-01, as design directions that are final when the owner approves this task.

| # | Decision |
|---|---|
| W11 | **Amendments A1 to A4 of M1-27 are accepted.** The page is specified with `pending_confirmation` and `option_ids` |
| W12 | **Starting another order is deferred to M2,** with the unpaid-order safeguard. It is not built here. This settles W8 for M1 |
| W13 | **A restaurant's identity is what M1 holds:** its name, its location, its address, its number and its hours. Logos, colours and further customisation are deferred |
| W14 | **An order is read again every 30 seconds,** with a control to refresh by hand, bounded reading, recovery from being offline, and a pause while the page is hidden |
| W15 | **The estimates are accepted as provisional.** The shared examples and the traffic measurement for 1, 5, 10, 20 and 50 customers are kept |
| W16 | **One menu.** The menu a customer browses is the menu a customer orders from. No second ordering menu exists |
| W17 | **The browser's Back control moves between the steps.** The cart is kept, and nothing is sent again by it |
| W18 | **A tracking view shows the same general guidance to contact the restaurant on every order,** so that its presence says nothing about an allergy. The complete warning stays in the customer's own session. This replaces the neutral notice of W2 |
| W19 | **The customer's press is not the backend's first recording.** A window of automatic repeats is never begun again after a reload. When the page cannot establish which confirmation it is looking at, or how much time is left, it only reads. It never says that an order failed without proof |

Decided later still on 2027-01-01, after the recheck of those directions. Where these differ from a row above, these stand.

| # | Decision |
|---|---|
| W20 | **The public menu is independent of the session API.** The menu at `/o/{code}` never reads or creates a session by itself |
| W21 | **One menu, with a control for the customer's order that is always there** |
| W22 | **A session is started or resumed when the customer first adds an item, and resumed when the customer opens their order.** No empty session is made only to look for an order |
| W23 | **Once ordering has begun, the tab stays at the ordering address** while the customer goes on browsing the same menu, where practical. A reload there restores the cart and the order from the server |
| W24 | **A pending or an accepted order is identified before any change of a cart is attempted** |
| W25 | **Pricing stays the backend's, a link opens one order and nothing else, and nothing of a customer is kept in the browser's storage** |
| W26 | **The recovery rules stand.** A reload, a move through the history and the browser's Back control never begin or restart a confirmation |
| W27 | **Accepted for the mockups:** an item's own view; Back closes an item and moves between the steps; guidance at once when the allergy answer is yes; one order for a session in M1, with another order deferred to M2; no running price for a customised item in M1; and the same general guidance on every tracking view |

**Latitude.** The contracts, what each screen may say, the rules for automatic requests, the privacy rules, the acceptance criteria, the feasibility checks and the stop conditions are fixed. Component names, the organisation of files, test mechanics and equivalent techniques are Codex's to choose, within the approved mockups, and each equivalent technique is reported.

## Scope

### The addresses, and what each shows

| Address | Shows |
|---|---|
| `/o/{code}` | **The public menu.** It is M1-04's page, and it sends what that page sends: the configuration, C1 and C2, and nothing else (W20). It gains an item's own view, the control that adds an item, and a control for the customer's order that is always there (W21). It never reads or starts a session by itself |
| `/o/{code}/order`, with nothing after `#` | **The ordering address:** the same menu with the customer's order, the cart, the details, the review, the confirmation and the placed order. It reads the session when it loads |
| `/o/{code}/order#` and a link's secret | **The tracking view.** It reads one order through the link, and never starts, resumes or reads a session |
| `/o/{code}/order#` and anything that has not a secret's form | The tracking view's "link not valid" state, with no request to the API |

**There is one menu** (W16, W21). The public menu and the menu at the ordering address are the same dishes, the same item view and the same layout, built once. They differ in one thing: at the ordering address the page holds the session's state and shows the order with it. The page has no router and needs no new package, and moving between the two addresses loads nothing again.

**The browser's history** (W17, W26). At the ordering address the menu, an open item, the cart, the details and the review are each an entry in the browser's history, so the browser's Back control returns one step and its Forward control goes on one. At the public menu an open item is an entry too, so Back closes it. The step is held in the entry's state, which holds a step's name or an open item's identifier and nothing else. The address is only ever one of those above, and never holds a step, a cart or a detail.

- **When ordering begins, the menu's entry takes the ordering address** (W23). That entry is replaced, and none is added for it, so Back never leads to a second menu that lacks the order. Every entry the tab adds afterwards is at the ordering address. An entry that is left at `/o/{code}`, which Forward can still reach, is the public menu when it is reloaded. Reached without a reload, it takes the ordering address too, by replacement.
- **Moving through the history sends nothing that changes anything,** and begins or restarts no confirmation (W26): no C3, C4, C5 or C6. The cart is the session's. What the customer typed in a step and has not yet sent is kept in the tab's memory while the tab lives, and nowhere else.
- **The session decides what an entry shows, never the entry.** During a confirmation every entry at `/o/{code}/order` with nothing after `#` but the menu's and an open item's shows the confirming view, and after an accepted order every one but the menu's and an open item's shows the order-placed view. So, in the tab that confirmed and after any load, the browser's Back control never returns a customer to a review that can be pressed. Another tab that still shows a review is answered by M1-09: its press is a repeat, and never a second order.
- **A confirmation's window runs whichever entry its tab shows,** the menu at the ordering address included. Going back to the menu during a confirmation stops nothing. While that tab shows the menu, its bar follows the window: it says an order is placed, or leads to the screen the outcome or the end of the window gives. The page does not leave the menu by itself.
- **A confirmation, and each screen that follows one, replaces the review's entry** and adds none.
- **Each step's own Back control** does what the browser's does. Where the tab holds no earlier entry of this page, it shows the step before in place, and the menu at the ordering address at the last.
- **A reload at the ordering address** reads the session, and shows the step its entry names when the session still allows it, and otherwise what the table under "The ordering view" gives. A reload never sends C6.

### Requests, credentials and storage

| Request | Sent with | Never |
|---|---|---|
| The configuration, C1 and C2 | No credentials and no added header, as today | A cookie |
| C3, C4, C5, C6 and C7 | The session cookie, by asking for credentials explicitly, to the API's origin only. `X-LS-Request: 1` on C3, C4, C5 and C6 | The link's secret |
| C8 | The header `X-LS-Link`, to the API's origin only, with credentials omitted | A cookie, and the secret in a path or a query |

- **The link's secret** is read from the part of the address after `#` and is held in memory only. It is never written to a cookie, to the browser's storage, to the address of any request, to a log or to the page's text.
- **The private link** that C3 and C7 return is a path. The page resolves it against its own origin, never the API's.
- **Nothing is stored in the browser** (W7): no `localStorage`, `sessionStorage`, IndexedDB or cookie is written by the page. The cart, the details, the outcome and the order live in the backend, and the page reads them again.
- **Every body is sent as JSON with no spaces,** so that the largest supported cart fits the body limit M1-06 set.
- **The browser keeps no price of its own.** Every amount shown is the display text the backend sent.

### The ordering view

It is everything at the ordering address with nothing after `#`.

**How ordering begins** (W22, W24). The public menu holds no session state, so the first thing a customer does to order is also the first time the page asks.

| The customer | The page |
|---|---|
| Adds an item at the public menu | Sends C3, which starts a session, or resumes the one the browser's cookie names. It reads the answer as it reads C7's, before anything is changed. When the answer shows an accepted order or a pending confirmation, it shows that, by the table below, and **sends no C4.** Otherwise it sends one C4 with the lines the answer holds and the new item, on the revision the answer gives. The menu's entry takes the ordering address once C3 has answered with a session, whatever the C4 then does. A C4 that gets no answer is sent again as it was, by the customer's press, and is not begun again with C3 |
| Presses the control for the order at the public menu | Moves to the ordering address, which reads C7. **No session is made,** and a 401 is shown as the table below has it. When that C7 shows a session, the menu's entry takes the ordering address, as for a first item, and what the table below gives is an entry after it. When it is answered 401 or fails, the public menu's entry is left as it is |
| Opens or reloads the ordering address | Reads C7 |
| Adds a further item, at the ordering address | Sends C4, as "The cart" has it |

**At a load of the ordering address** it reads the configuration, then C1 and C2, and reads the session once with C7, when C1 has answered with the restaurant. It starts no session. The answer of that C7, or of the C3 that began ordering, is the session's whole state and decides what is shown. The first row that applies wins.

| The answer shows | The page shows | And at the menu's entry |
|---|---|---|
| `last_outcome` is `accepted` | **Order placed.** The order's number, total and estimated minutes, "Pay at pickup", the session's notices in full, a link to the tracking view, and the control for a late allergy answer | A bar that says an order is placed and leads to it. No item can be added, and an item's view says why: a session takes one order in M1, and the restaurant's number is given for anything more (W12, W27) |
| `pending_confirmation` is not `null` | **Confirming,** by the rules under "Confirmation". A page that did not take the customer's press only reads | A bar that says an order is being checked and leads to it: words that stay true whatever the backend has since decided. No item can be added |
| `last_outcome` is `needs_staff`, `not_accepted` or `expired` | **That outcome's screen,** as "Confirmation" has it, with the notices the answer gives | The order bar, as for any cart |
| C1 says ordering is not available | **Closed.** M1-04's own words for why and for when ordering resumes, and a link to the menu. Nothing can be added or confirmed | The menu, where an item can be opened and read, and cannot be added |
| A 401 to C7 | "We have no order to show in this browser", a link to the public menu, and one sentence: an order placed earlier is checked through its private link, or by calling the restaurant. Nothing is said about whether one was placed, because a session that ended may have placed one. **No session is made** | There is none: ordering has not begun |
| C7 gets no answer, or is answered 403, 429, 500 or 503 | "We cannot check your order right now", with a control the customer presses, which reads again, and a link to the public menu | There is none |
| A session whose quote has no line | "Your order is empty", with the menu at the ordering address | The menu, with the control for the order |
| Otherwise | **The step the entry's state names,** and the cart when it names none | The order bar: the number of items and the backend's total |

**A cart is changed only from a state the tab has read** (W24).

- **Before a tab's first change,** it has read the session: C3's answer when ordering began with an item, or C7's at a load. An order or a pending confirmation in that answer stops the change, as the tables above have it.
- **After that, every answer is read before the next change.** C4 answers `locked` for a session with an order, and the page then shows the order. One C4 is in flight at a time.
- **A tab that was hidden since its last session answer reads C7 before its next change of a cart,** and sends that change only when the read has answered. Another tab may have confirmed meanwhile. It sends nothing merely because it is shown again, so a stopped screen and a confirmation are not touched by this. If the read fails, the tab shows "We cannot check your order right now" in place of the change, and the change is not sent.
- **What is left is two tabs that act within the same moment.** M1-09 answers it, and this page adds nothing that could defeat it: a cart changed while another tab's confirmation is pending becomes a new revision, the earlier confirmation stays on the superseded one and places no order, and the tab that pressed is shown the current cart to review again. There is never a second order.

**The steps** are the menu, one item, the cart, the details, the review and the confirmation.

- **The menu and an item.** The customer opens an item from the one menu, at either address, in the item's own view, which replaces the list of sizes and options that M1-04 shows under each dish (W27). There the customer chooses its options and its quantity. Each modifier group's least and most are enforced before the item can be added, and a required group with nothing chosen is marked. An item that is sold out, or that cannot be ordered, can be read and cannot be added. **The item's view works out no price** (W27): it shows the menu's own price text for the item and for each option, and the backend prices the cart when the item is added.
- **The cart.** After every change the whole cart is sent with C4, with `based_on_revision` as the revision the page last received, or 0 when there is none. One C4 is in flight at a time: a change made meanwhile is sent when that answer has arrived, as the cart then stands. The page then shows what the answer holds, never its own arithmetic.
  - `priced`: the quote and its problems are shown.
  - `stale`: the quote the answer carries replaces what the page showed, with a short note that the cart was changed elsewhere. The customer keeps their place.
  - `locked`: the order-placed view.
  - **A cart with a problem** is priced provisionally. Its amounts are shown as estimates, each problem is shown on its line in the page's own words for that code, with its alternatives where the answer gives them, and the order cannot be confirmed until no problem is left. A code the page does not know is shown in general words.
  - **A cart refused for its size** has one message, and the cart the customer built stays on screen.
- **The details.** The pickup name and the contact number, each with its rule shown beside the field when the backend refuses a value, by the field the 400 names.
- **The allergy question** is asked on every order, with the answers yes and no. Neither is chosen by the page: the question shows an answer only when the session already holds the customer's own. The order cannot be confirmed until one is chosen. A new session asks again, because it holds none. **When the customer chooses yes, the page says at once** that the restaurant takes such orders by phone, with its number (W27). That is guidance only: the answer is sent as the customer gave it, and the backend still decides at the confirmation.
- **The review** shows the lines, the amounts from the backend's text, the name, the number's last four digits as C7 gives them, the allergy answer and the estimated pickup time, with one control that confirms.
- **Back.** As "The browser's history" has it (W17).

**When the session has ended.** Once the page has held a session, a 401 means only that the session ended. The page says that, and never says because of it whether an order was placed.

| The 401 answers | The page |
|---|---|
| C4 or C5 on the steps, with no confirmation in progress | Sends C3 once, which starts a new session, and reads its answer first, as for a first item, because it can resume a session another tab has since started. If the tab still holds the cart it showed, it sends that cart once. It then asks for the details and the allergy answer again, and says that the session ended and the details are needed again |
| The first session request after a session was started, by that C3 or by a cart's first change | Stops. It says that this browser cannot keep a session, which is what a browser that refuses the cookie looks like, and gives the restaurant's number. Nothing more is sent without a press |
| C5 on the order-placed view | The view stays, with the order it showed. It says that the session ended and that the restaurant must be called about an allergy, with its number. No new session is started |
| C6 or C7 while a confirmation is in progress | Every automatic request stops. The page shows "Your session ended before we could confirm your order": that the order may or may not have been placed; the private link it already holds, as "Check this order", which still works because the link outlives the cookie; and the restaurant's number. It offers "Start a new order" only with the warning that the earlier order may have been placed, or may still be placed in the next two minutes, that "Check this order" shows which, and that a new order would then be a second one. That control leads to the public menu, and the first item added there starts a new session: no empty session is made (W22) |

Nothing of an ended session is carried over by the backend.

But for the read of the session at a load of the ordering address and when a hidden tab is shown again, which "The ordering view" governs, **a 403** is shown as an error with the request's identifier. **A 429** from a session request is shown as "Too many requests, please wait a minute", with a control the customer presses. The page sends nothing again by itself for either.

### Confirmation

The customer's press on the review sends C6 with the revision and the details version the page last received. What the page then shows is fixed by the answer, and it never says more than it knows.

| C6 answers | The page shows | And offers |
|---|---|---|
| `accepted` | The order's number and total from this answer, at once. The page then moves to the private link's address, which is the tracking view, and that view keeps showing them while its own read has not answered | What that view offers |
| `needs_staff` | "No order was placed", and the `call_restaurant` words from the session's notices, with the restaurant's number | "Review my order again", and a link to the menu |
| `not_accepted` | "No order was placed", and the page's words for the reason: outside ordering hours, no hours, or closed by the pickup time, with the next ordering time C1 gave when the page started, where it gave one | "Review my order again", and a link to the menu |
| `reconfirm` | What changed, in the page's words for each code in `changed`, with the quote and the details the answer carries. Nothing is said about an order | The review again, with the new total, to confirm again |
| `incomplete` | The step that holds the first missing thing, with that field marked | That step |
| `expired` | "No order was placed. Your confirmation took too long to complete." | "Review my order again" |
| `processing` | "We are placing your order", by the rules below | Nothing to press |

**"No order was placed" is said only for `needs_staff`, `not_accepted` and `expired`.** It is never said after a lost answer, a 500, a 503, a 401 or any other failure, because none of them proves it.

**"Review my order again"** is offered for those three. A refused revision stays refused for ever, so the control sends the cart the page holds again, which makes a new revision. It then shows the cart, or the closed screen when ordering is not available, and the customer can change the cart or an answer before confirming again.

**The confirmation window** (W3, W19). It belongs to the tab that took the customer's press. It begins at that press, is 120 seconds long, and is measured by the clock, not by counting timers, so a page that was hidden, suspended or asleep finds it over when it wakes. The instant of the press is held in that tab's memory and nowhere else. **A page that did not take the press has no window.** After a reload, in a reopened browser and in another tab it sends no C6 by itself, and follows "Read-only reconciliation" below.

| While the window is open | The page, by itself |
|---|---|
| C6 answered `processing` | Sends the same C6 again after the `retry_after_seconds` the answer gives |
| The session shows `pending_confirmation` for the revision this tab confirmed | Sends the same C6 at once, and then goes on as the first row: the record is durable, so a repeat can only complete it or find it expired |
| C6 got no answer, or a 500, a 503, a 404 or a 429 | **Does not send C6.** It shows "We are checking your order" and reads C7 after 5 seconds. C7 changes nothing |
| That C7 shows an outcome for this revision, or an accepted order | Shows it, by the table above |
| That C7 shows `pending_confirmation` for the revision this tab confirmed | Goes on as the second row |
| That C7 shows neither, for the revision the page confirmed | Keeps reading C7 every 5 seconds, because a commit whose result was not known may still arrive. It also offers "Try again" at once, for the customer to press: by M1-09 that press is a repeat or a new confirmation, and never a second order. The press begins a new window |
| That C7 shows another latest revision, with no pending confirmation | Shows the cart as it now stands, to review again, as for `reconfirm` |
| That C7 shows a pending confirmation for another revision | Only reads, by "Read-only reconciliation" |
| C7 itself fails, is answered 429, or the browser is offline | Keeps trying C7, with the wait doubled after each failure, to 40 seconds at most, and once when the browser reports that it is online again |

- **An automatic C6 is sent only by the tab that took the press, inside its window, and only when that tab knows the confirmation is recorded:** after `processing`, or when C7 shows `pending_confirmation` for the revision it confirmed. So no automatic request can begin a confirmation, and none can place an order the customer did not already have on record (W3).
- **The press and the first recording are different instants** (W19). `first_confirmed_at` is the backend's: the moment it first recorded the confirmation, which a slow request can make later than the press. The page never uses it to begin, to restart or to lengthen a window. It uses it only to stop reading sooner.
- **This table governs every answer to C6,** a 429 and a 404 among them, but a 401 and a 403, which have their own rules. The rule for a 429 under "The ordering view" governs every other session request.
- **The window is measured by the browser's wall clock,** so that time asleep counts. An answer that arrives after the window has ended is still shown.
- **A repeat is the same request:** the same session, by its cookie, and the same revision and details version. The page adds no key of its own (W5).
- **When the window ends** with no outcome, every automatic request stops, and the page shows **"We could not confirm your order"**: that the order may or may not have been placed, that the customer should not assume either, and the restaurant's number. It offers "Try again", which the customer presses, and which begins the whole procedure again with a new window. That C6 is the customer's own act: by M1-09 it is a repeat of a recorded confirmation, or a new one, and never a second order.
- **A 401 during a confirmation** ends the window at once, with the screen "When the session has ended" gives for it. It has no "Try again", because the same request could only be refused again.

**Read-only reconciliation** (W19). A page shows "We are placing your order" and only reads when it finds a pending confirmation that it did not press, or one for a revision other than the one it confirmed, or when it cannot tell how much of a window is left.

- It reads C7 every 5 seconds, with the doubling after a failure that the table above gives, and sends no C6.
- It shows an outcome or an order as soon as a read gives one. If a read shows neither and no pending confirmation, it shows what the session then holds, by the table under "The ordering view".
- It stops reading when 120 seconds, less the age that the first answer's two instants give, have passed on the browser's wall clock since that answer. A confirmation that is already 120 seconds old at that answer is not read again. This is a bound on reading and not a window, and a reload begins nothing again: the age is the backend's, and only grows.
- At a stop with no outcome it shows "We could not confirm your order", as the end of a window does. "Try again" there is the customer's own press. It sends one C6, which by M1-09 repeats the recorded confirmation or finds it expired, and that press begins a window in this tab.
- **When the scheduled call runs,** which `make dev` and `make run` make while `.env` holds `TICK_SECRET`, the backend completes a recorded confirmation without the page, by M1-09's job and its sweep, and reading is enough. **With no scheduled call nothing decides it until a C6 is repeated:** the reading ends at its bound, and "Try again" is that repeat.

**Reload, reopening and other tabs** (W4).

| What happens | The page |
|---|---|
| The page is reloaded, or the browser is reopened, during a confirmation | Starts as the ordering view always does. C7 shows an outcome, a pending confirmation or neither, and the view follows the table under "The ordering view". A pending confirmation is reconciled read-only: this page did not take the press, so it has no window and sends no C6 by itself |
| The customer navigates away and returns | The same |
| A second tab confirms the same cart | That is a press of its own, with a window of its own. It sends the same request. By M1-09 it gets the same order, or the repeat's answer, and there is one order |
| A second tab changes the cart | The first tab's next C4 or C6 is answered `stale` or `reconfirm`, and it shows the current cart |
| A second tab opens the public menu and adds an item | Its C3 resumes the same session. With a cart, the item joins the cart both tabs share, and the first tab's next C4 is answered `stale`. With an order or a pending confirmation, it shows that and sends no C4 |
| A tab at the ordering address is hidden while another tab confirms | Shown again, it sends nothing by itself. Before its next change of a cart it reads C7, and then shows the confirming view or the order in place of the change |
| The browser goes offline outside a confirmation | A request that gets no answer shows "cannot reach", with a control the customer presses. Nothing the customer built is lost from the screen |

### The order-placed view

It is the customer's own session, so it shows what only the customer may see.

- The order's number, its total and "Pay at pickup", from `last_outcome`, and the session's notices in full, `allergy_alert` and its words among them.
- **"Track your order"** leads to the private link.
- **A late allergy answer.** The customer can say that someone has an allergy after all. The page sends it with C5, which answers `locked`. When the answer says the warning was raised, the page shows the `allergy_alert` words, and says that the order itself is unchanged.
- A cart or a details change sent here is answered `locked`, and the view stays.

### The tracking view

It holds the link and nothing else. It reads the configuration, C1 for the restaurant's name, address, contact number and time zone, and C8.

| C8 answers | The view shows |
|---|---|
| An order | Its number, its status as one of the steps Accepted, Acknowledged, Ready and Collected, its lines, its amounts from the backend's text, "Pay at pickup", its pickup time in the restaurant's time zone, the restaurant's name, address and number, and the general guidance below. A status the page does not know is shown as "In progress" |
| No order, with the outcome `needs_staff`, `not_accepted` or `expired` | "No order was placed", with the notice's words where there is one, and the restaurant's number |
| Anything the contract does not allow, such as the outcome `accepted` with no order | As an answer that could not be read: what it last showed, and nothing about an order |
| No order and no outcome | "No order has been placed from this link yet. If you have just confirmed one, it can take up to two minutes to appear here." The view goes on reading |
| 404 | "This link is not valid, or has ended" |
| No answer, a 429, a 500 or a 503 | What it last showed, with "Last updated" and the time, and "cannot reach" when it has shown nothing yet |

- **It offers no way to change anything.** It gives the restaurant's number to call, and one link to the order's address, for the browser that placed the order.
- **Straight after a confirmation** the view already holds the order's number and total from C6's answer, in memory, and shows them until C8 answers and for as long as C8 cannot be read.
- **Reading again** (W6). The view reads C8 again every 30 seconds. An order's status cannot change before M1-12, and at 10 seconds twenty customers behind one address would use the whole public allowance.
  - **It stops** when the status is Collected, when there is no order and the outcome is final, when the answer is 404, and 2 hours after the view was opened. At every stop but Collected and a 404 it shows "Refresh" for the customer to press.
  - **"Refresh" is there at any time** (W14): it is shown whenever the view shows an order that is not Collected, or waits for one. A press sends one read, never sooner than 10 seconds after the last, and after the 2 hours it does not begin the schedule again.
  - **It recovers from being offline:** it reads once when the browser reports that it is online again, by the same 10 seconds.
  - **It backs off.** After a 429, a 500, a 503 or no answer, the wait doubles, to 120 seconds at most, and returns to 30 seconds after an answer.
  - **It pauses while the page is hidden,** and reads once when the page is shown again, never sooner than 10 seconds after its last read.
- **Nothing here depends on an allergy** (W18). Every tracking view that shows an order shows the same sentence of general guidance: to call the restaurant, with its number, about anything to do with the order, an allergy included. It is the page's own text, it is the same for every order, and C8 carries nothing for it. The complete warning is shown only in the customer's own session.

### Automatic requests: the amendment to M1-04's rule

M1-04 fixed that its page never sends a request again by itself and holds no timer. **That stays true of the public menu at `/o/{code}`, with no exception** (W20): it sends the configuration, C1 and C2 when it loads, and nothing more until a customer adds an item or opens their order. This task amends the rule for the ordering address only, and only for these:

| Automatic request | When | Bounded by |
|---|---|---|
| C6, repeated | In the tab that took the press, when the confirmation is known to be recorded | The 120 seconds of that tab's window |
| C7, read | A confirmation's result is not known, in that window | The same window |
| C7, read | A pending confirmation that this page did not press | The bound of "Read-only reconciliation" |
| C8, read again | The tracking view is open and visible | The schedule, its stops and its backing off |
| C7, read once | C6 answered `needs_staff`, `not_accepted` or `expired`, or C4 or C5 answered `locked` | Once, for the order and the words of the session's notices. If that read fails, or is answered 401, the screen is shown without them |
| C3, then one C4 | C4 or C5 was answered 401 on the steps | Once. A second 401 straight after it stops the page |

Every other request is sent by a person's press, as M1-04 has it. M1-04's deferred observations O1 and O2 return here, because address handling changes and a timer is introduced: the test of a malformed address asserts that "Try again" is absent, and a test moves the clock forward on the menu page and shows that it sends nothing.

### The traffic, measured

Decision W6. The task measures, and changes no limit.

- **The count.** With the built page under `make dev`, one scripted order is made by hand from the menu to the tracking view, and the backend's `request` lines are counted by route and method, preliminary requests included. A second count is taken for a confirmation answered `processing` for its whole window, and a third for a tracking view left open for 30 minutes. A menu that is only read spends nothing of the session counter, and the first count shows it. The first count includes the page hidden and shown once before an item is added, which adds one read.
- **The replay.** A disposable script, which is not committed, then replays the recorded sequence of requests for 1, 5, 10, 20 and 50 customers at once, from one address, against the backend at its default limits: once for customers who all order in the same minute, and once for customers who all watch an order for ten minutes. For each number it records how many requests each counter answered and how many it refused.
- **The table.** From the counts and the replay, for 1, 5, 10, 20 and 50 customers behind one address: the most requests in one minute against the public counter, which holds C1, C2 and C8, and against the session counter, which holds C3 to C7, for customers who all order in the same minute and for customers who all watch an order. Each figure is set beside its limit, 120 and 60.
- **The recommendation.** The report says at how many customers each limit is reached, and recommends the limits, the reading schedule or both for the first deployed environment. The owner decides them in M1-21, where the address a request arrives from is also settled.

## Visual direction

**Proposed, and not approved.** By decision W9 the owner approves mockups before anything is built, and this section is then replaced by a description of them in words, as M1-04's was. Until then it binds nothing, and **nothing is implemented while this section still says "Proposed".**

**The prototype.** On 2027-01-01, at the owner's request, Claude Code made an interactive prototype of every screen below, at a phone's and a desktop's width. It is in `docs/design/m1-10-prototype/`: `index.html` shows every screen and state at both widths, and `app.html` is the journey itself.

- It is static HTML with no dependency. It is not application code, nothing under `frontend/` or `backend/` reads it, and it is not part of this task's candidate.
- It calls no API. Its answers are written into it, and its restaurants and dishes are the development seed's. All Hours' own seed has no required option group, no sold-out item, no description and no dietary label, so the Dosa dishes and the Mango Lassi of the seed's third restaurant are shown on its menu, so that those states can be seen.
- It is not committed. Whether it is kept in the repository is the owner's decision.

**Decided for the mockups, on 2027-01-01:** one menu (W16), whose public address stays off the session API (W20) and carries a control for the order that is always there (W21); the browser's Back control closes an item and moves between the steps (W17, W27); a restaurant's identity is its name, location, address, number and hours, with no logo or colour of its own (W13); an item's own view, with no running price; guidance at once when the allergy answer is yes; one order for a session; and the same general guidance on every tracking view (W27).

**Screens the mockups cover,** each at a phone's width and at a desktop's:

1. The menu and its category navigation, with the way into an order
2. Choosing an item: its sizes, its required and optional groups, its quantity, a sold-out item, and a group left unchosen
3. The cart, and editing it
4. The customer's details and the allergy question
5. The review of the order
6. The confirmation in progress
7. The accepted order, and the tracking view with its status steps
8. A price change, and confirming again
9. A closed restaurant
10. A confirmation that failed, that expired, whose result is not known, and whose session ended

**The direction proposed for them.**

- **One column on a phone,** with the restaurant's identity band from M1-04 kept small at the top, and the page's one next action as a full-width control fixed to the bottom of the screen, within reach of a thumb.
- **A control for the order is always at the bottom of the menu.** At the public menu it says "My order" and shows no count, because the page has read nothing. Once ordering has begun it is the order bar, with the number of items and the backend's total, and it opens the cart. On a desktop the order is a panel beside the menu.
- **An item opens as a sheet** from the bottom on a phone and as a dialog on a desktop, so the menu stays where the customer left it. Required groups are marked before anything is chosen, and the control that adds the item says why it is not yet available.
- **Three named steps,** cart, details and review, shown as a short progress line, so a customer always sees how much is left.
- **The allergy question stands by itself,** as two large choices with neither chosen, never inside a list of optional fields.
- **The confirmation in progress is a quiet, full-screen state,** with what is happening in words, and never a spinner alone.
- **The tracking view is a vertical line of the order's steps,** with the current one marked by more than colour, the pickup time in large type, and the restaurant's number as a control that calls it.
- **The three "no order" screens and the "not known" screens are distinct** in words and in icon, and "not known" never uses the colour or the icon of a failure.
- **M1-04's type, spacing and teal accent are kept,** with no font service, no image of food and nothing about one restaurant written into the page.

**Still the owner's, with the prototype:** the look of each screen, which is what approving the mockups means; and the words of every screen, under P-10. Everything under "Decided for the mockups" is decided. The bullets under "The direction proposed for them" are the look, and are open.

**Quality rules,** which are criteria whatever the mockups show:

- Usable at a width of 320 pixels, with no sideways scrolling.
- Every control has a visible label or an accessible name, and a target of at least 44 pixels.
- A field's error is announced, is tied to its field, and is in words, never by colour alone.
- When a step or a state changes, focus moves to its heading, and a change the customer did not cause, such as an outcome arriving, is announced.
- Text meets the contrast M1-04 required, and motion is reduced for a customer who asks for that.
- A restaurant's text, an item's name and a customer's own name are rendered as text, never as markup.

## Exact values

These are P-8's values for this task, and are approved when the owner approves the task.

| Value | |
|---|---|
| The confirmation window | 120 seconds from the customer's press, in the tab that took it. A reload never begins one |
| Reading a pending confirmation the page did not press | C7 every 5 seconds, for 120 seconds less the age the first answer's two instants give, counted on the browser's wall clock from that answer |
| The wait after `processing` | The answer's `retry_after_seconds` |
| The wait between C7 reads while a result is not known | 5 seconds, doubling after a failure or a 429, to 40 seconds at most |
| Reading an order again | Every 30 seconds |
| The end of reading again | 2 hours after the view was opened |
| Backing off | The wait doubles after each failure, to 120 seconds at most |
| The least time between two reads when the page is shown again | 10 seconds |
| A secret's form | 80 characters: 36 of lower-case hexadecimal digits and hyphens, a period, and 43 of the URL-safe base64 alphabet. Anything else is not a secret |
| The most of one item the page lets a customer choose | The backend's limit for a line. A cart beyond a limit is shown with the problem the backend gives |

**Wording.** Every sentence the page shows is provisional, under P-10, and is fixed with the mockups. The sentences this file quotes are the meaning each screen must keep.

## Database changes

None. Nothing under `backend/`, `db/` or `dev/` changes.

## Inherited assertions that change

The public menu sends what it sent (W20), so no list of requests changes. The item's own view and the controls on each dish change two things M1-04's tests assert. Check F3 shows the whole list before anything is built, and an inherited assertion outside it stops the work and is reported.

1. `frontend/tests/page.test.tsx`, in `example 5 disclosures, group requirements, size prices, additions and no charge`: the assertion that a dish with no choice holds no button. Every dish gains the control that opens it.
2. In the same file, that test, `price text wins over deliberately different cents` and `options without sizes use addition text and an unformatted contact stays intact` reach an item's groups by opening the item, in place of the disclosure under the dish (W27). The assertions about the disclosure's name and its `aria-expanded` go with it. What each asserts about the groups, their requirements and their price text is kept.

No other inherited assertion changes, and every inherited test keeps its name. Every list that the helper `sends` compares stays as it is, and so does `frontend/tests/config.test.ts`. The control for the order adds no navigation landmark and no article.

## Files this task may change

| File | Change |
|---|---|
| The files under `frontend/src/`, with new files beside them | The menu's item view, adding control and order bar; the order's steps; the tracking view; and the calling functions |
| The files under `frontend/tests/`, with new files beside them | This task's component tests. Additions only to the existing files, but for the assertions named under "Inherited assertions that change" |

Nothing else. `docs/design/m1-10-prototype/` is not application code and is not part of this task's candidate. In particular: no change to `frontend/package.json` or its lock file, to `frontend/vite.config.js`, to `frontend/index.html` or to either `config.json`; nothing under `backend/`, `db/` or `dev/`; no new package; no browser test runner; and no workflow. `README.md` and the design documents are updated by Claude Code at closure.

## Out of scope

- Payment, tips, a verification code, special instructions, changing an order after it is accepted, customer accounts and saved carts.
- The question about texts. No text exists until M1-14, which adds the question with its consent wording. This page sends no answer, so the session's answer stays unset.
- A restaurant's own colours, logo or pictures.
- The order screen (M1-13), and the order's later statuses, which M1-12 makes reachable. The tracking view shows whatever status C8 gives.
- A browser test runner. The flow is tested by component tests here, by the owner by hand at checkpoint C, and by M1-17's scenario suite at the request level.
- Any change to a request limit. The task measures and recommends.
- Starting another order. Deferred to M2 by decision W12. Until then a browser that has placed an order cannot place another while its session lives, and the page says so.

## Acceptance criteria

Unless a criterion says "by hand", it is shown by a component test with mocked requests, whose bodies come from M1-27's `ordering-examples.json`.

**Addresses, credentials and storage**

1. `/o/{code}/order` with nothing after `#` reads the session with C7 and sends no C3, and with a well-formed secret sends C8 and never C3 or C7. With a malformed part after `#` it sends nothing to the API and shows "link not valid".
2. C3 to C7 ask for credentials and C1, C2 and C8 do not. `X-LS-Request: 1` is on C3, C4, C5 and C6, and on nothing else.
3. **The secret goes one place.** In every test of the tracking view, the secret appears in the header `X-LS-Link` of requests to the API's origin, and in no request's address, no other header, no other origin and no text the page renders.
4. **Nothing is stored.** After a whole order and a tracking view, `localStorage` and `sessionStorage` are empty and `document.cookie` was never written.
5. The private link the page moves to is the session's `private_link` resolved against the page's own origin.
6. **The public menu is independent of the session** (W20, W21). The menu at `/o/{code}` sends the configuration, C1 and C2, exactly as before this task, and no session request: not when it loads, not with the clock moved forward, not when the page is hidden and shown again, and not when an item is opened and closed. The control for the order is there in every state of the menu that shows dishes, a closed restaurant's included. A malformed address shows no "Try again". These are also M1-04's observations O1 and O2.
6a. **Ordering begins** (W22, W23, W24). The first item added at the public menu sends C3 and then one C4, the address becomes `/o/{code}/order` with no entry added for it, and the menu there shows the order bar. A second item sends C4 alone. When C3's answer holds a cart, the C4 holds that cart's lines and the new item, on the answer's revision. When C3's answer shows an accepted order, and separately a pending confirmation, no C4 is sent and the order-placed view or the confirming view is shown. The control for the order at the public menu sends C7 and no C3, and after a 401 the page shows "We have no order to show in this browser" and has sent nothing that makes a session.
6b. **A reload restores, and a returning tab reads first** (W23, W24). A reload at the ordering address reads C7 and shows the cart the answer holds, at the step its entry names. A tab at the ordering address that was hidden and is shown again sends nothing until the customer changes the cart: it then sends one C7 first, and a change of the cart made before that read has answered is sent only after it. When that read shows an order, the change is not sent.

**The menu, the item and the cart**

7. An item cannot be added while a required group has fewer choices than its least, and no more than a group's most can be chosen. A sold-out item cannot be added.
8. Every cart change sends the whole cart, with no spaces in the body, with `based_on_revision` as the last revision received, and with each line's `item_id`, `quantity` and `option_ids`. Every request with a body is sent with `Content-Type: application/json`.
9. **After a reload the cart can be changed.** Started from a C7 answer that holds a quote with options, the page shows that cart, and a change to one line sends every line with the `option_ids` the answer gave.
10. Every amount on every screen is the backend's display text. A test gives a body whose text and cents deliberately disagree, and the text is what is shown.
11. A cart with a problem shows its amounts as estimates, shows each problem on its line, and offers no confirmation. A problem code the page does not know is shown in general words.
12. `stale` replaces the cart shown with the answer's, and the customer stays on the step they were on. `locked` shows the order-placed view.
12a. **Back** (W17). From the review, the browser's Back control shows the details, then the cart, then the menu at the ordering address, each with what the customer had there, and Forward returns the same way. Each step's own Back control does the same. None of these moves sends C3, C4, C5 or C6, and an entry's state holds a step's name or an item's identifier and nothing else. During a confirmation, and after an accepted order, no entry shows a review that can be pressed: going back shows the confirming view or the order-placed view.
13. A cart refused for its size shows its one message, and the cart stays on screen.
14. Two changes made while one C4 is in flight send one further C4, with the cart as it then stands.

**The details and the allergy question**

15. The allergy question shows neither answer for a session that holds none, and the review cannot be confirmed until one is chosen. A session that holds the customer's answer shows it.
16. A 400 marks the field it names, in words, and the other fields keep what the customer typed.
17. Answering yes and confirming shows the `needs_staff` screen, with "No order was placed" and the `call_restaurant` words.

**Confirmation**

18. Each of C6's seven outcomes shows its own screen, by the table: the words it must say, and the control it offers.
19. **`processing`.** The page sends the same C6 again after the answer's delay, with the same revision and details version and nothing added, and shows the outcome when one arrives.
20. **A result that is not known.** After C6 gets no answer, and separately a 500, a 503, a 404 and a 429, the page sends no further C6, shows "We are checking your order" and reads C7. No screen in these tests holds the words "No order was placed".
21. From that state: a C7 that shows the outcome shows its screen; a C7 that shows `pending_confirmation` for the revision it confirmed makes the page repeat C6, and one for another revision makes it only read; a C7 that shows neither makes it read C7 again, offer "Try again" and still send no C6 by itself; a C7 that shows another latest revision shows that cart to review; and a C7 that fails, or is answered 429, is tried again with the wait doubled, to 40 seconds at most.
22. **The window ends.** With every request failing, or every answer `processing`, the page sends nothing more once 120 seconds have passed since the press, and shows "We could not confirm your order" with the restaurant's number and "Try again". The test moves the clock, and then moves it a further 10 minutes and shows no request.
23. **No automatic request starts an order** (W3, W19). In every test of this task, every C6 the page sent without a press came from a page that had taken a press, within 120 seconds of it, after a `processing` answer or a `pending_confirmation` for the revision that press confirmed. No page that was started from a session's state sent one: not with a pending confirmation, not after the browser reports that it is online again, and not after a hidden page is shown again. A helper the tests share counts them.
24. **A page that slept.** With the clock moved 10 minutes in one step during a confirmation, as a suspended tab sees it, the page sends no C6 and shows "We could not confirm your order".
25. "Try again" on that screen sends one C6, by the customer's press, and begins a new window.
26. `expired`, `needs_staff` and `not_accepted` each say that no order was placed, and "Review my order again" sends the cart and shows the cart of the new revision. With ordering not available it shows the closed screen.
27. `reconfirm` shows the new total and what changed, says nothing about an order, and confirming again sends the new revision and details version.
28. `incomplete` shows the step of the first missing thing, with it marked.

**Reload, tabs and a session that ended**

29. **A reload begins no window** (W19). Started from a C7 answer with `pending_confirmation`, the page shows "We are placing your order", reads C7 and sends no C6. A read that shows the order shows the order-placed view. Started from one recorded 100 seconds before its `as_of`, it reads nothing more once 20 seconds have passed, and shows "We could not confirm your order". Started from one recorded 120 seconds or more before, it reads nothing again and shows that screen at once. "Try again" there sends one C6, by the press. Started from an answer with an accepted order, it shows the order-placed view. Started from one with each of the three refusals, it shows that outcome's screen with the notices C7 gives.
30. **A session that ended.** A 401 from C4 on the steps makes the page send C3, then the cart once, and ask for the details and the allergy answer again, with words that the session ended and none about an order. A 401 to the request that follows makes it stop, with the words about the browser and no further request. A 401 from C5 on the order-placed view leaves the view and its order on screen. A 401 during a confirmation stops every automatic request and shows the link, the number and the warning, and no "Try again". In none of these tests does any screen hold the words "No order was placed".
31. A 429 from C3, C4 or C5, and a 403 from any session request but those two reads of the session, each show their message, and nothing is sent again without a press. A 429 from C6 follows criterion 20.

**The order-placed view and the tracking view**

32. The order-placed view shows the number, the total, "Pay at pickup" and the session's notices. A late allergy answer sends C5, and a `locked` answer that raised the warning shows the `allergy_alert` words and that the order is unchanged.
33. The tracking view shows, for an order: its number, status, lines, amounts, "Pay at pickup", the pickup time in the restaurant's time zone, and the restaurant's name, address and number. A status it does not know is "In progress". It has no control that changes anything. Opened straight after a confirmation with C8 failing, it shows the number and total C6 gave.
34. **The same guidance on every order** (W18). The tracking view is rendered for an order whose session disclosed an allergy and for one whose session did not, from C8 answers that differ only in the order's own values. The guidance to contact the restaurant is on both, in the same words, and nothing else on either view concerns an allergy.
35. A 404 shows "This link is not valid, or has ended", and reading stops. A refused checkout shows "No order was placed" and its notice. An answer with the outcome `accepted` and no order shows neither those words nor an order.
36. **Reading again.** With the clock moved: reads come every 30 seconds; none comes after Collected, after a 404, after a refused checkout or after 2 hours; "Refresh" is shown with an order that is not Collected and at each stop but the first two, and sends one read when pressed, and none within 10 seconds of the last read; one read comes when the browser reports that it is online again; after a 429 the wait doubles to 120 seconds at most and returns after an answer; none comes while the page is hidden, and one comes when it is shown again.

**Quality**

37. Every rule under "Quality rules" holds on every screen, shown by tests where a test can show it, and otherwise by the owner by hand at checkpoint C.
38. Each screen matches its approved mockup, by the owner's own review at checkpoint C.

**The traffic**

39. The report holds the three counts, the replay's answered and refused requests for 1, 5, 10, 20 and 50 customers against each counter, each figure beside its limit, and a recommendation.

**Checkpoint C, by hand, by the owner**

These are made with the scheduled call running, which needs `TICK_SECRET` in `.env`: `make db-up` adds it, and the doctor warns when it is missing.

40. In Chrome and in Safari, under `make dev`, where the page and the API have different origins: a cart with a sized item and an addition, the allergy answer no, a confirmation, and the tracking view with the right number and total. The browser's own tools show the preliminary requests answered, the cookie sent only to the API, and no request whose address holds the part after `#`.
41. The same order under `make run`, where they share an origin.
42. Reloading at the menu of the ordering address, at the cart, at the details and at the review shows what the session holds. Opening `/o/{code}` afresh shows the public menu, and its control for the order leads to the same cart. Opening the private link in a second browser shows the tracking view and offers no way to change anything.
43. The allergy answer yes shows "No order was placed" and the words to call. A restaurant that is closed shows the closed screen.
44. With the backend stopped before the press that confirms, the page shows "We are checking your order" and then "We could not confirm your order", and never "No order was placed". With the backend started again, "Try again" gives one order.

**Earlier work**

45. Every test of the baseline M1-27 leaves is present by name and passes, with no assertion changed but those named under "Inherited assertions that change".
46. No file outside `frontend/src/` and `frontend/tests/` changed, and no package was added.

## Failure scenarios

1. **The page tells a customer that no order was placed, and one was.** Criteria 20 to 24 and 44.
2. **The page tells a customer the order is placed, and it is not.** Criterion 18: `accepted` alone leads to the tracking view.
3. **An order is placed after the customer left,** by a request the page sent by itself. Criteria 22 to 24.
4. **Two orders from two tabs, or from a repeat.** M1-09 prevents it, and criteria 19 and 25 show that the page adds nothing that could defeat it.
5. **A price changes on the review.** Criterion 27.
6. **A reloaded page cannot change its cart, or loses it.** Criteria 9 and 29.
7. **A session ends while the customer is ordering.** Criterion 30.
8. **The link's secret leaks** into an address, another origin, the browser's storage or the page's text. Criteria 3 and 4.
9. **A link holder learns about an allergy.** Criterion 34, with M1-27's own criteria.
10. **The customer's cookie is sent with a tracking read,** or the link with a session request. Criterion 2.
11. **Many customers behind one address stop each other ordering** by watching their orders. Criteria 36 and 39.
12. **An open tab reads for ever.** Criterion 36.
13. **A total on a screen differs from the order's.** Criterion 10.
14. **A customer confirms without answering the allergy question.** Criterion 15.
15. **The browser refuses a request** across the two origins. Criterion 40.
16. **A refused order can never be tried again,** because its revision stays refused. Criteria 26 and 29.
17. **A customer whose order was just accepted sees no order,** because the tracking read failed. Criterion 33.
18. **A session ends, and the page says no order was placed,** or offers a control that can only fail. Criterion 30.
19. **A reloaded page begins the 120 seconds again,** and repeats a confirmation long after the customer's press. Criteria 23 and 29.
20. **The browser's Back control returns to a review that can be pressed,** or loses the cart. Criterion 12a.
21. **A person who only reads the menu is given a session,** or the menu fails when the session route does. Criterion 6.
22. **A cart is changed over a placed order, or over a confirmation another tab has pending.** Criteria 6a and 6b.
23. **A customer who reloads loses the order from view.** Criteria 6b and 42.

## Feasibility checks

Codex runs these before implementing, in disposable copies, and removes them afterwards. A check that meets its stop condition stops the work and is reported. **Nothing is implemented while "Visual direction" still says "Proposed".**

| # | Check | Expected | Stop if |
|---|---|---|---|
| F1 | `/o/{code}/order` requested from Vite's development server over HTTPS, and under `make run`, with and without a part after `#` | The page loads in both, and reads the part after `#` | Either answers 404, or a configuration file must change |
| F2 | A component test that moves the clock through a repeated request and a hidden page, and that goes back and forward through the history with that clock installed, with the packages already installed | Deterministic, with no real waiting | A package must be added |
| F3 | The inherited frontend tests with the new address, the control for the order and the item's view in place | Only the assertions named under "Inherited assertions that change" differ | Any other must change |
| F6 | Entries added to the browser's history for an open item and for each step, at the two addresses, in Chrome and in Safari, with the packages already installed: Back, Forward and a reload at each | Each returns the step named, with the cart, and no request that changes anything is sent | A package or a router must be added, or a reload loses the step's entry |
| F4 | In Chrome and in Safari, from the page's origin under `make dev`: C3 with credentials and `X-LS-Request`, then C4 and C6 with a JSON body, then C7 | The cookie is set by the API, sent back to it, and never sent to the page's own server. Each preliminary request is answered | Either browser withholds the cookie, sends it to the page's server, or has a preliminary request refused |
| F5 | A page hidden for 10 minutes during a repeated request, in Chrome and in Safari | On return the clock shows the window over, and no request was sent late | A request is sent after the window |

## Required tests

- **Component tests,** with mocked requests, fake timers and the shared examples: every criterion that does not say "by hand".
- **No test depends on real waiting.** Every wait is the test's own clock.
- **The examples are the contract.** A mocked body is taken from M1-27's file, or made from one of its examples by changing named values, and is never written whole by hand in a test, but to give a deliberately wrong one. C1, C2 and the configuration come from the existing `examples.json`, as M1-04's tests have them.
- **Inherited tests** keep their names, and their assertions but for those named under "Inherited assertions that change".

## Verification

The steps are those of `AGENTS.md`, "Development workflow".

- **While implementing,** Codex runs the feasibility checks, focused tests as it builds, and `make check` once before it hands off.
- **The final verification, once,** by `$verify-task M1-10`, after Claude Code's static review has passed: on an exact export of the reviewed candidate, `make db-up`, `make migrate`, `make prepare` and `make check`, and then the counts of "The traffic, measured".
- **Checkpoint C is the owner's,** by criteria 40 to 44 and 38, on the verified candidate and last of all.
- **One independent gate by Claude Code at closure,** because this task completes checkpoint C.
- **After a correction,** Claude Code rechecks, with independent reinspection where the correction touches what the page says about an order, a credential or the link.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition, each fault below is shown once, in a disposable copy with that one change, to fail a named test beside a passing control. None is committed.

| # | Fault | Caught by criterion |
|---|---|---|
| 1 | "No order was placed" shown after a 503 on C6 | 20 |
| 2 | C6 sent again by itself after a lost answer | 20 and 23 |
| 3 | The window counted in timers, so that a page that slept goes on | 24 |
| 4 | Repeats that never stop | 22 |
| 5 | A repeat that sends a new revision, or an added key | 19 |
| 6 | The tracking view sending C3, or sending credentials with C8 | 1 and 2 |
| 7 | The secret put in the request's address | 3 |
| 8 | The cart, or the secret, written to the browser's storage | 4 |
| 9 | A total worked out in the browser | 10 |
| 10 | An allergy answer chosen by the page | 15 |
| 11 | `accepted` shown for `processing` | 18 |
| 12 | "No order was placed" shown after a 401 | 30 |
| 13 | C6 sent by a page that was started from a pending confirmation | 23 and 29 |
| 14 | The tracking view's guidance shown only when C8 gives a notice | 34 |
| 15 | A session request sent by the public menu when it loads | 6 |
| 16 | C4 sent with the first item without reading C3's answer for an order or a pending confirmation | 6a |

**What each demonstration depends on.**

- **A fault** depends on the source file it changes, on the test file that catches it, on `frontend/package.json` and its lock file, on `frontend/vite.config.js`, and on M1-27's `ordering-examples.json`.
- **The owner's observations at checkpoint C** depend on everything under `frontend/src/`, `frontend/index.html`, `frontend/vite.config.js`, the lock file, both `config.json` files, the session, cross-origin and tracking files under `backend/src/http/`, `backend/src/ordering.rs`, `backend/examples/development.rs`, `dev/local.sh` and the seed. They are made last, on the verified candidate.
- **The traffic's counts** depend on the same files.
- **The independent gate** depends on the whole candidate.

## Pending after this task

- **M1-11 and M1-13** show the order on the restaurant's screen.
- **M1-12** makes the later statuses reachable, which the tracking view already shows.
- **M1-14** adds the question about texts, with its consent wording, and its simulated text.
- **M1-17** runs the scenarios at the request level.
- **M1-21** decides the final request limits from this task's measurement, and serves the page's address from the hosting platform.
- **A later task** gives a restaurant its own colours and logo.

## Carried from earlier closures

- **M1-04's O1 and O2** are taken here, under "Automatic requests" and criterion 6.
- **M1-08's decision Q7:** this task is the first to observe a confirmation in a browser, with its preliminary request, by criterion 40.
- **The plan's notes for this task** are met by: how a provisional total is shown, criterion 11; `problem` read as a code, criterion 11; credentials asked for explicitly and only where a call needs them, criterion 2; the session limit measured, criterion 39; carts sent with no spaces, criterion 8; and an ended session replaced without an error, criterion 30.
