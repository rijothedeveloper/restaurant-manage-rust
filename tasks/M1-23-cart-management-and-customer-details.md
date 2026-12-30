# M1-23: Cart management and customer details

Status: Draft. Not authorized for implementation. Created on 2026-12-28, when the owner split [M1-06](M1-06-ordering-session-cart-details.md) in two after its pre-implementation review. This task is the cart and the details. On 2026-12-28 the owner accepted the split, the direction and the exact values under "Exact values", with refinements that are applied below. The task stays Draft until the owner approves it for implementation.

| | |
|---|---|
| Depends on | M1-06, completed and merged, for the session, the credential, the forged-request check, the error rows and the limits. M1-05, completed and merged, for pricing |
| Followed by | M1-22, then M1-07 and M1-08 |
| Owner's decisions | Decided on 2026-12-28, in two rounds, and recorded below. P-8 is accepted for the values this task uses. The owner approved, later that day, the two values the refinements had added: the supported largest price of one unit and the supported largest tax rate |
| Checkpoint | None of the plan's |
| Branch | `task/M1-23-cart-management-and-customer-details`. Not created |
| Estimate | Accepted by the owner on 2026-12-28, as planning figures: founder 11 hours, between 9 and 16. Codex 9 to 12 hours of working time, which includes its runtime verification. Review about 3 hours |

## Objective

Let a customer build a cart that the backend prices, and give the details an order needs: a name, a contact number and the answer to the allergy question. The cart is the quote. Every change that matters is a new revision, so that a confirmation can later name exactly what was agreed and what it cost.

For a restaurant, the amount a customer is shown is always the amount the backend worked out from the restaurant's own menu and tax rate. For a customer, a slow connection or a second tab can never quietly replace a newer cart or a newer allergy answer.

Nothing is confirmed or accepted here. That is M1-08.

## References

- [interface design](../docs/api/interface-design.md): section 2, C4, C5 and C7, "Fixed for pricing" and "Stale, repeated and out-of-order requests"
- [data design](../docs/database/domain-and-data-design.md): section 2 for money, section 4 for snapshots, section 5 for the quote and the lock order
- [security design](../docs/security/security-and-operations.md): section B and section E
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2 for lengths and the contact number; decisions P-4, P-10 and P-13; section 13, "M1-05 reviewed on 2026-12-26" and "M1-06 reviewed and split on 2026-12-28"
- `tasks/M1-06-ordering-session-cart-details.md`: everything it builds is used here unchanged
- `tasks/M1-05-pricing-and-tax.md`: the function's contract, "Expected values" and "What later tasks rely on"
- The merged code: `backend/src/pricing.rs`, `backend/src/menu/mod.rs`, `backend/src/menu/hours.rs`, and what M1-06 merges

## The owner's decisions

Decided on 2026-12-28.

| # | Decision |
|---|---|
| D1 | The contracts, messages, limits and lengths are written out in full, and their exact values are presented for the owner's final approval. They are under "Exact values", and the owner accepted them on 2026-12-28 |
| D4 | **Every cart that is sent is priced again.** A revision is reused only when the whole normalized cart and the whole priced snapshot, problems included, are equivalent to the current revision's. Equal totals are not enough. Equality, two changes at once, a stale base, an identical retry, a duplicate and a lost update are each defined |
| D5 | A database column that only a later task needs is left to that task |
| D6 | Each inherited assertion that must change is named. Every other protection is kept |
| D8 | An independent task, with its own implementation, verification, acceptance, closure and pull request |

**Decided on 2026-12-28, at the owner's second review.**

| # | Decision |
|---|---|
| N1 | The contract numbering is preserved: C4 is cart management, C5 customer details, and C7 the session's state |
| N2 | 9999 is the largest quantity a request may carry. The business limit of 50 on a line stays, and so does provisional pricing above it. The largest supported cart is shown not to overflow, and input that cannot be represented has one stated answer. M1-16 carries the same bound |
| N3 | The first defect of a body is chosen by the contract's field order |
| E | The cart's concurrency is covered case by case: two tabs, two requests at once, a retry after a lost answer, different carts with one total, a change of price or availability, details against stale state, and a corrected allergy answer. Nothing is lost silently, and no customer information is reset unintentionally |
| F | The answers of C3 and C7 after this task are defined exactly, and the body limit is shown to fit the supported cart |

**Latitude.** The contracts, the acceptance criteria, the financial rules, the security rules, the feasibility checks and the stop conditions are fixed. Rust names, the shape of the types, the organisation of modules and tests, and equivalent techniques are Codex's to choose, and each equivalent technique is reported.

## Scope

### The three requests

| | Request | Does |
|---|---|---|
| C4 | `PUT /api/v1/o/{code}/session/cart` | Replaces the whole cart. Prices it, and answers with a quote revision and its problems |
| C5 | `PUT /api/v1/o/{code}/session/details` | Sets any of the pickup name, the contact number, the allergy answer and the choice about texts |
| C7 | `GET /api/v1/o/{code}/session` | M1-06 built it. It now also returns the current quote, its problems and the details |

All three need the session's credential, and C4 and C5 need the forged-request check. They join M1-06's session group: its limiter, its body limit, its order of checks, its error rows and `Cache-Control: no-store`. Nothing about those is built again.

**The order of the checks, for C4 and C5.** M1-06's five steps, with two points made exact:

| Step | Check | Refusal |
|---|---|---|
| 4 | The body's size, and everything about its form that needs no database: that it is JSON, its fields, their types and ranges, and the number of lines | 400 |
| 5 | The credential | 401 |
| 6 | For C4, what only the menu can show: pricing's own malformed cart | 400 |

A request that ends in a 400 or a 500 after its credential was accepted rolls back, and records no use of the session. A `stale` answer commits, and records one.

Module `ordering` gains the functions behind them. They take values and return outcomes, and know nothing of HTTP, so that the voice operations of M1-16 call the same ones.

### Pricing a cart

- **Every amount comes from the backend.** A request carries no amount. A field the contract does not name is refused, so a price a page sends is an error and is never read.
- **The function is M1-05's,** `pricing::price`, and nothing here adds a pricing rule.
- **What it is given,** all read in the request's one transaction, after the session is locked, for a location and a restaurant that are active:

  | Input | From |
  |---|---|
  | The menu | `menu::whole_menu` |
  | The business day | `menu::availability`, at the database's time |
  | The tax rate and method | The location's own `tax_rate_thousandths` and `tax_method`, read by a query of this task's in `ordering`. `backend/src/restaurants.rs` is not changed |
  | The most of one item on a line | The setting `CART_LINE_MAX_QUANTITY` |

- **Its three results:**

  | Result | Answer |
  |---|---|
  | Priced | 200, as "The cart's revisions" decides. A cart with a problem is priced provisionally and stored like any other |
  | Malformed | 400 `validation_failed`, with pricing's own field path and reason. No quote is written |
  | Cannot be priced | 500 `internal`, with its one failure line. No quote is written. With the quantity bounded as below, no request can cause this by itself: it needs a stored price or rate that is itself a fault |

- **An empty cart is valid** (P-10): no lines and zero amounts. It cannot be confirmed, which M1-08 checks.
- **A location that is closed, or not taking orders now, still prices a cart.** Whether an order can be placed is M1-08's check, at confirmation. The hours are read here only for the business day.
- **The preparation commitment** is the location's `preparation_minutes` when the cart was priced. It is stored with the quote and returned as `pickup_estimate_minutes`.

### The cart's revisions

Decision D4.

**The normalized cart** is the lines in the order they were sent, each with its item, its quantity and its options as a set. The order of options within a line does not matter. The order of lines does.

**The priced snapshot** is everything stored for a revision: for each line, the item, its name, the quantity, the base price, whether it is taxable, each option with its name and addition in the menu's order, the unit price and the line total; then the subtotal, the taxable subtotal, the tax, the total, the tax rate, the method and the preparation minutes; and the list of problems, in order, with everything each carries.

**Two are equivalent** only when every one of those values is equal. A menu change, a price change, a sold-out mark, a change of rate or a change of preparation time between two sends therefore makes them different, even when the lines sent are the same.

Each C4 is decided in this order, under the session's lock:

| | When | Result |
|---|---|---|
| 1 | The cart and its freshly priced snapshot are equivalent to the current revision's | `priced`. The current revision is returned, whatever the request says it was built on. No quote is written. This is a retry or a duplicate |
| 2 | Otherwise, and `based_on_revision` is the current revision's number, or 0 when the session has no quote | `priced`. A new revision, one higher. The one before becomes superseded |
| 3 | Otherwise | Outcome `stale`. Nothing changes. The answer carries the current revision as stored, or null when there is none |

- **A lost update cannot happen.** A request built on an older revision never replaces a newer one. It can only be told that it is stale.

### Concurrency and retries, case by case

Each case is decided by the two rules above and by the details' rule below. None needs a rule of its own.

| Case | What happens | Shown by |
|---|---|---|
| Two tabs change the same cart | Each sends its whole cart, built on the revision it last saw. The first to arrive becomes the new revision. The other, built on the older revision with a different cart, is `stale` and is given the current revision, which it shows and starts again from. Neither replaces the other silently | Criterion 9, step 7 |
| Two requests at once, built on the same revision | The session's lock puts them in an order. Two different carts give one new revision and one `stale`. Two identical carts give one new revision, in both answers | Criterion 26 |
| The same cart sent again after an answer was lost | The same revision, whatever it says it was built on. No second quote | Criterion 9, steps 2, 3, 8 and 10 |
| Two different carts with the same total | Two revisions. The lines differ, so they are not equivalent | Criterion 9, steps 5 and 6 |
| A price, a sold-out mark, the rate or the preparation time changes between two requests | The cart is priced again every time. Built on the current revision, the same lines give a new revision that shows the change. Built on an older one, they are `stale` | Criterion 9, steps 9, 11 and 12, for a price and a sold-out mark. The rate and the preparation time are shown by the unit test of equivalence, which has a case for each stored value |
| Details sent against a stale version | `stale`. Nothing is stored, and the answer carries the current details | Criterion 14, step 4 |
| A customer corrects an earlier allergy answer | Built on the current version, it is stored: `no` to `yes`, `yes` to `no`, or either to `uncertain`. The version rises, and the time of the answer becomes the time of the correction. An older tab's answer can never replace it, and it can never go back to not answered | Criterion 37 |

**Nothing is reset that the customer did not change.**

- C5 changes only the values it is sent. A value that is not sent keeps its stored value.
- C4 never changes a detail or the details version. C5 never changes the quote or its revision.
- C3 with a valid credential, and C7, change nothing but the session's last use.
- A `stale` answer changes nothing but the session's last use. A 400 and a 500 change nothing at all.
- **A new session starts empty.** When a session has ended and C3 makes a new one, nothing is copied from the old one: no cart, no name, no number and no allergy answer. The page holds the cart on the device (E3) and sends it again, and asks the allergy question again.
- **Two changes at once** are applied one after the other, because each takes the session's lock first. The second sees the first's revision.
- **The database refuses what the code must never do:** a revision number is unique in a session, and a session has at most one current quote.
- `locked`, and the rows of the interface design's table for a revision that was refused, expired or paused, are M1-08's. Nothing here can reach them.

### The details

- **The four details:** the pickup name, the contact number, the allergy answer and the choice about texts. A value that is not sent is left as it was. A value cannot be cleared.
- **The same rule as the cart,** on `details_version`, which starts at 0:

  | | When | Result |
  |---|---|---|
  | 1 | The values sent, after each is normalized, change nothing | `saved`. The current details are returned, whatever version the request was built on. Nothing is written |
  | 2 | Otherwise, and `details_version` is the current one | `saved`. They are stored, and the version rises by one |
  | 3 | Otherwise | Outcome `stale`. Nothing changes. The answer carries the current details |

- **The allergy answer** starts as not answered. It is never set by default, and a missing answer is never "no". It becomes `no`, `yes` or `uncertain` only when a request says so, and the time it was given is kept. It cannot be set back to not answered. The web page offers yes and no (E4). `uncertain` exists for the telephone, and is accepted here too.
- **The choice about texts** is yes or no, and is unset until the customer chooses. The time it was chosen is kept, as the record of consent.
- **The pickup name** is stored and returned as text and never interpreted. Its outer white space, as Unicode defines it, is removed. Its length is counted in Unicode code points, as PostgreSQL counts characters.
- **The contact number** is checked by the plan's rule and stored in its one normalized form.
- The payment choice is pay at pickup throughout M1 and is not stored yet.

### Customer data

- The name and the number are a customer's personal data. They are never written to a log, an error or a diagnostic. M1-18's rules already keep bodies out of the log, and the tests search the captured output.
- **The number is never sent back whole.** C5 and C7 return its last four digits. The name is returned as given, because it is what the customer sees called out.
- Only the session's holder reads them. Every answer carries `Cache-Control: no-store`.
- Removing them, with the session, is [M1-24](M1-24-customer-data-retention-and-deletion.md)'s. It must be complete before any real customer's data is processed.

### Preliminary requests for the two PUT routes

M1-06's rule, with two more rows.

| Route | Method | Request headers approved | Credentials |
|---|---|---|---|
| `/api/v1/o/{code}/session/cart` | PUT | `content-type`, `x-ls-request` | Yes |
| `/api/v1/o/{code}/session/details` | PUT | `content-type`, `x-ls-request` | Yes |

A preliminary request for any other method on these two, or one that asks for another header, is 404. `/api/v1/o/{code}/session` still takes GET only.

### Limits

| Limit | Value | Past it |
|---|---|---|
| Lines in a cart | 50. The setting can lower it and cannot raise it | 400, at `lines`, with `too_many` |
| Most of one item on a line | 50 | The problem `quantity`, as M1-05 has it. The line is still priced |
| The largest quantity a request may carry | 9999. A fixed value, not a setting | 400, at `lines[i].quantity`, with `invalid` |
| A body | M1-06's limit, 16384 bytes | 400, at `body`, with `too_large` |

**The body limit and the largest cart.** Measured on 2026-12-28, in JSON with no spaces: a line with no options and a four-digit quantity is 83 bytes, and each option identifier adds 39.

| Cart | Bytes | Against 16384 |
|---|---|---|
| 50 lines, no options | 4192 | Fits |
| 50 lines, 5 options on each. Five is the most any seeded item allows, on Masala Dosa | 13892 | Fits |
| 50 lines, 6 options on each | 15842 | Fits |
| 50 lines, 7 options on each | 17792 | Refused for its size |

- **Every valid cart of the seeded menus fits.** The effective limit is the two together: 50 lines, and about 312 option identifiers in the whole cart.
- A cart past that is refused for its size before it is read, with the one answer above. It is never truncated and never priced in part.
- The page sends JSON with no spaces (M1-10). A sender that adds spaces reaches the limit sooner.
- The setting for the number of lines has a range of 1 to 50 for this reason: it cannot promise a cart the body limit would refuse. Raising either limit is a decision of its own. **The owner approved the range, and the default of 50, on 2026-12-28.**
- **Both limits apply, each by itself.** A cart is refused when it has more than 50 lines, whatever its size, and when its body is over 16384 bytes, however few its lines. The body limit is M1-06's and is not changed by this task.

**The calculation cannot overflow for supported values.** Every amount is whole cents in a signed 64-bit number, whose largest value is 9,223,372,036,854,775,807.

| Bound | Value | Enforced by |
|---|---|---|
| Lines | 50 | This task, with a 400 |
| Quantity on a line | 9999 | This task, with a 400 |
| One unit's price at its largest: an item's base price and the additions of every option attached to it, an archived one included | 100,000,000 cents, which is $1,000,000.00. **Approved by the owner on 2026-12-28** | Supported, and not enforced by the database |
| The tax rate | 100,000, which is 100%. **Approved by the owner on 2026-12-28** | Supported, and not enforced by the database |

A customer may choose every option attached to an item, because a cart with too many options, or with an archived one, is priced provisionally. So the bound on a unit is on everything attached to the item, and not on what a valid choice would cost.

- **Nothing about the calculation changes.** `pricing::price` keeps every checked addition and multiplication, and answers an overflow exactly as M1-05 built it. This task changes no line of it.
- **No database constraint is added for these two bounds,** by the owner's decision. This task's migration puts no upper limit on a price or a rate. The bounds are enforced where a price or a rate is first edited, in M2.
- **The largest supported cart:** 50 lines of 9999, each unit 100,000,000 cents, all taxable, at 100%. Its subtotal is 49,995,000,000,000. The largest number the tax calculation forms is that times 100,000, plus 50,000: 4,999,500,000,000,050,000. That is a little over half of what the number can hold. The tax is 49,995,000,000,000 and the total 99,990,000,000,000.
- **The seeded menus are far inside it.** Their largest base price is 1499. The dearest unit a customer could send is Masala Dosa with all ten of its options, 899 and 1325, which is 2224. The largest rate is 9375.
- **No customer can cause an overflow.** A customer chooses only the lines, the quantities and the options, and each is bounded above. So within supported values no request is answered 500 for its arithmetic.
- **A stored price or rate outside those values is a fault in the restaurant's configuration, not a customer's input.** The columns hold any amount from zero, and the owner decided on 2026-12-26 that the rate has no upper bound in M1. Nothing in M1 can write a price or a rate but the seed and a migration. If one is ever outside, pricing refuses the cart as it already does: 500 with its one failure line, no quote, and never a wrong total. That answer is deliberate, and criterion 1 shows it. The menu and tax editors of M2 enforce the two supported values when a price or a rate first becomes editable.

## Exact values

These are P-8's values for this task. **The owner accepted them on 2026-12-28,** subject to the refinements recorded above, which are applied. That includes the two questions the independent recheck raised: 9999 as the largest quantity a request may carry, and the contract's field order for choosing a body's first defect. One range was narrowed by those refinements, and the owner approved it later that day: the number of lines can be set from 1 to 50, where 1 to 200 was first proposed. Accepting the values is not approval of the task, which stays Draft.

**Settings.**

| Setting | Default | Range | Meaning |
|---|---|---|---|
| `CART_MAX_LINES` | `50` | 1 to 50 | Most lines in one cart |
| `CART_LINE_MAX_QUANTITY` | `50` | 1 to 1000 | Most of one item on a line. Passed to pricing |

**C4, the request.**

| Field | Type | Rule |
|---|---|---|
| `based_on_revision` | Whole number | Required. 0 to 2147483647 |
| `lines` | List | Required. May be empty |
| `lines[i].item_id` | UUID | Required |
| `lines[i].quantity` | Whole number | Required. See "A quantity, exactly" below |
| `lines[i].option_ids` | List of UUID | Required. May be empty |

**A quantity, exactly.** One answer for every value that can be sent.

| Sent as `quantity` | Answer |
|---|---|
| A whole number from 1 to 50 | Priced |
| A whole number from 51 to 9999 | Priced, with the problem `quantity`. The line counts in every amount, as M1-05 approved |
| Zero, or a negative whole number that a signed 64-bit number holds | 400, at `lines[i].quantity`, with `below_one`. Pricing finds it, at step 6 |
| A zero written with a sign, `-0` | 400, with `invalid`, at step 4. It is not a whole number in the form the contract takes |
| A whole number above 9999 | 400, with `invalid`, at step 4 |
| A number that cannot be represented: one with a fraction or an exponent, such as `2.0` or `1e2`, or one too large or too small for a signed 64-bit number | 400, with `invalid`, at step 4 |
| Anything that is not a number: text, `null`, true or false | 400, with `invalid`, at step 4 |
| Not there | 400, with `missing`, at step 4 |

`based_on_revision` and `details_version` follow the same rule for their own ranges: a value outside the range, or one that cannot be represented, is `invalid`.

**C4, the answer,** with status 200.

| Field | Type | Meaning |
|---|---|---|
| `outcome` | `priced` or `stale` | |
| `quote` | Object or null | The revision returned. Null only when stale with no quote |
| `quote.revision` | Whole number | From 1 |
| `quote.lines[i]` | | `item_id`; `name`; `quantity`; `options`, the chosen options' names in the menu's order; `line_total_cents` and `line_total_text` |
| `quote.subtotal_cents`, `quote.tax_cents`, `quote.total_cents` | Whole cents | Each with its text beside it: `subtotal_text`, `tax_text`, `total_text` |
| `quote.pickup_estimate_minutes` | Whole number | The preparation commitment |
| `problems` | List | In pricing's order. Empty when there is none |
| `problems[i]` | | `kind`, one of the seven the interface design fixed for M1-05: `unavailable`, `sold_out`, `option_unavailable`, `choice_required`, `too_many_options`, `quantity`, `needs_staff`; `line`, counted from zero; `group_id`, or null; `option_id`, or null; `alternatives`, a list of `{ "item_id", "name" }`, empty unless the kind carries them |

Money and text follow the rules C1 and C2 already use: `$12.48`. No field is ever absent.

**C5, the request.** `details_version` is required, a whole number from 0 to 2147483647. The rest are optional, and none is needed.

| Field | Rule | Stored as |
|---|---|---|
| `pickup_name` | Text. After its outer spaces are removed: 1 to 60 characters, none a control character | The trimmed text |
| `contact_number` | Text. Spaces, hyphens, periods and round brackets are removed. What is left must be ten digits, or `1` and ten digits, or `+1` and ten digits. The area code and the exchange must not begin with 0 or 1 | `+1` and the ten digits |
| `allergy_answer` | `no`, `yes` or `uncertain` | The value, and the database's time |
| `wants_texts` | True or false | The value, and the database's time |

**C5, the answer,** with status 200: `outcome`, which is `saved` or `stale`, and `details`.

**`details`,** in C5's answer and in C7.

| Field | Type |
|---|---|
| `details_version` | Whole number |
| `pickup_name` | Text or null |
| `contact_number_last_four` | Four digits or null |
| `allergy_answer` | `not_answered`, `no`, `yes` or `uncertain` |
| `wants_texts` | True, false or null |

**C7** returns M1-06's answer with `quote` and `problems` filled from the current revision as stored, with no repricing, and with `details` added. C3 answers with the same body, as M1-06 has it.

**Every answer, case by case,** after this task.

| Case | Status | Body |
|---|---|---|
| C3, no valid credential | 201 | `private_link`; `session.expires_at`; `quote` `null`; `problems` `[]`; `details` with `details_version` 0, `pickup_name` `null`, `contact_number_last_four` `null`, `allergy_answer` `not_answered` and `wants_texts` `null`; `last_outcome` `null`; `notices` `[]` |
| C3 with a valid credential, and C7 | 200 | The same seven fields. `quote` is the current revision as stored, or `null` when the session has none. `problems` are that revision's stored problems, and `[]` when there is no quote. `details` are the current details |
| C4, priced | 200 | `outcome`, `quote`, `problems` |
| C4, stale | 200 | `outcome`; `quote`, the current revision as stored, or `null`; `problems`, that revision's, or `[]` |
| C5, saved or stale | 200 | `outcome`, `details` |
| Any of them with no valid credential, an ended session included | 401 | M1-06's error, with its challenge, and with the cookie cleared when one was presented |

- **The numbers that rise.** `quote.revision` starts at 1, and a session with no quote is built on 0. `details.details_version` starts at 0. Neither is ever repeated or lowered, and the session has no number of its own.
- **What can be `null`:** `quote`, `last_outcome`, `pickup_name`, `contact_number_last_four`, `wants_texts`, and in a problem `group_id` and `option_id`. Nothing else, and no field is ever left out.
- **What is a list is always a list:** `problems`, `notices`, `quote.lines`, a line's `options` and a problem's `alternatives` are `[]` when they hold nothing.
- **What is masked.** The contact number is returned only as its last four digits, in C3, C5 and C7 alike. The name is returned as stored. The allergy answer is returned as its one word.
- A quote with no lines has `lines` as `[]` and every amount as 0.

**What a 400 says.** One entry in `fields`. **The steps come first:** a defect of step 4 is reported before any that only pricing can find, at step 6, wherever each is in the body. A cart whose first line has a quantity of 0 and whose second has 10000 is answered for the second, with `invalid`. The field order below applies within a step. Where a body has several defects, the entry is for the first in this order: `body`; then each field in the order of the request's table above, with lines by their number and, within a line, its fields in the table's order; then a field the contract does not name, by its name. This is the kind of order the interface design already fixed for a malformed cart, and it does not depend on the order in which a sender wrote the fields.

| Defect | `field` | `problem` |
|---|---|---|
| The body is not JSON, is not an object, or is not sent as JSON | `body` | `unreadable` |
| A required field is not there | Its path | `missing` |
| A value of the wrong type, out of range, or not allowed | Its path | `invalid` |
| A name longer than 60 characters | `pickup_name` | `too_long` |
| A field the contract does not name | Its path | `unknown_field` |
| More lines than the limit | `lines` | `too_many` |
| Pricing's own, unchanged | `lines[i].quantity`, `lines[i].item_id`, `lines[i].option_ids[j]` | `below_one`, `unknown`, `repeated` |

### Worked examples

Every amount below is a literal in a test. None is calculated by the code under test or by a copy of its rule. The seed gives `all-hours` a rate of 9375 and 15 minutes, `night-owl` 8250 and 20, and `closed-cafe` 8000 and 10.

**A first cart,** at `all-hours`, on a new session.

```
PUT /api/v1/o/all-hours/session/cart
{ "based_on_revision": 0,
  "lines": [ { "item_id": "<Idli>", "quantity": 2, "option_ids": ["<Tomato>"] },
             { "item_id": "<Bottled Water>", "quantity": 1, "option_ids": [] } ] }
```

```
{ "outcome": "priced",
  "quote": { "revision": 1,
    "lines": [ { "item_id": "<Idli>", "name": "Idli", "quantity": 2, "options": ["Tomato"],
                 "line_total_cents": 1098, "line_total_text": "$10.98" },
               { "item_id": "<Bottled Water>", "name": "Bottled Water", "quantity": 1, "options": [],
                 "line_total_cents": 150, "line_total_text": "$1.50" } ],
    "subtotal_cents": 1248, "subtotal_text": "$12.48",
    "tax_cents": 103, "tax_text": "$1.03",
    "total_cents": 1351, "total_text": "$13.51",
    "pickup_estimate_minutes": 15 },
  "problems": [] }
```

The stored quote also holds a taxable subtotal of 1098, the rate 9375 and the method `subtotal_half_up`.

**The revisions, in order,** on one session at `all-hours`. A is the cart above. B is one Chana Masala. C is one Dal Tadka. B and C cost the same: 999, with a tax of 94 and a total of 1093.

| Step | Sent | Built on | Result |
|---|---|---|---|
| 1 | A | 0 | `priced`, revision 1 |
| 2 | A again | 1 | `priced`, revision 1. Still one quote |
| 3 | A, from an old tab | 0 | `priced`, revision 1 |
| 4 | A, with the two lines in the other order | 1 | `priced`, revision 2 |
| 5 | B | 2 | `priced`, revision 3. Total 1093 |
| 6 | C | 3 | `priced`, revision 4. Total 1093, and not revision 3 |
| 7 | B | 3 | `stale`, carrying revision 4 |
| 8 | C | 2 | `priced`, revision 4. An exact repeat, on an old base |
| 9 | Dal Tadka's price is changed to 1099 in the database. Then C | 4 | `priced`, revision 5. Total 1202, with a tax of 103 |
| 10 | C | 4 | `priced`, revision 5. A repeat |
| 11 | Dal Tadka is marked sold out. Then C | 4 | `stale`, carrying revision 5 as stored, with no problem |
| 12 | C | 5 | `priced`, revision 6. Total 1202, with the problem `sold_out` |

**Other quotes.**

| Location | Cart | Subtotal | Tax | Total | Minutes | Problems |
|---|---|---|---|---|---|---|
| `night-owl` | Vegetable Biryani, Large, and Kulfi | 1748 | 144 | 1892 | 20 | None |
| `closed-cafe` | Masala Dosa with Potato and Mild, and no size | 899 | 72 | 971 | 10 | `choice_required` for Size |
| `all-hours` | Wedding Tea | 249 | 23 | 272 | 15 | `needs_staff` |
| `all-hours` | No lines | 0 | 0 | 0 | 15 | None |

**Contact numbers.**

| Sent | Result |
|---|---|
| `(415) 555-2671`, `415.555.2671`, `+1 415 555 2671`, `14155552671` | Stored as `+14155552671`. Returned as `2671` |
| `0155552671`, `4151552671`, `415555267`, `41555526710`, `+44 20 7946 0958`, `415-555-CAKE`, an empty text | 400, at `contact_number`, with `invalid` |

**Details, in order,** on one session.

| Step | Sent | Built on | Result |
|---|---|---|---|
| 1 | A name of `  Priya  ` | 0 | `saved`, version 1, name `Priya`, allergy `not_answered` |
| 2 | The same name | 0 | `saved`, version 1. Nothing written |
| 3 | An allergy answer of `no` | 1 | `saved`, version 2 |
| 4 | An allergy answer of `yes`, from an old tab | 1 | `stale`, version 2, answer still `no` |
| 5 | A number, and texts wanted | 2 | `saved`, version 3 |

## Database changes

One migration, with the schema snapshot and the query metadata regenerated and committed. It only adds. Every new column on the existing table is optional or has a default, so the program M1-06 leaves keeps working while it is applied.

**`ordering_session`, added columns**

| Column | Type | Rule |
|---|---|---|
| `pickup_name` | `text` | Null, or 1 to 60 characters |
| `contact_number` | `text` | Null, or `+1` and ten digits in the plan's form |
| `allergy_answer` | `text` | Not null. Default `not_answered`. One of `not_answered`, `no`, `yes`, `uncertain` |
| `allergy_answered_at` | `timestamptz` | Null exactly when the answer is `not_answered` |
| `wants_texts` | `boolean` | Null until chosen |
| `wants_texts_at` | `timestamptz` | Null exactly when `wants_texts` is null |
| `details_version` | `integer` | Not null. Default 0. Never below 0 |

**`quote`**

| Column | Type | Rule |
|---|---|---|
| `id` | `uuid` | Primary key |
| `restaurant_id`, `location_id`, `ordering_session_id` | `uuid` | Not null. Together they refer to the session's `(restaurant_id, location_id, id)` |
| `revision` | `integer` | Not null. From 1. Unique within a session |
| `status` | `text` | Not null. `current` or `superseded`. At most one `current` for a session |
| `subtotal_cents`, `taxable_subtotal_cents`, `tax_cents`, `total_cents` | `bigint` | Not null, none below 0. The taxable subtotal is no more than the subtotal. The total is the subtotal plus the tax |
| `tax_rate_thousandths` | `integer` | Not null, not below 0 |
| `tax_method` | `text` | Not null. `subtotal_half_up` |
| `preparation_minutes` | `integer` | Not null, not below 0 |
| `problems` | `jsonb` | Not null. A list |
| `created_at` | `timestamptz` | Not null |

Unique on `(restaurant_id, location_id, id)`, for the lines.

**`quote_line`**

| Column | Type | Rule |
|---|---|---|
| `id` | `uuid` | Primary key |
| `restaurant_id`, `location_id`, `quote_id` | `uuid` | Not null. Together they refer to the quote |
| `position` | `integer` | Not null. From 0. Unique within a quote |
| `menu_item_id` | `uuid` | Not null. With the restaurant and the location, it refers to the menu item. It is kept for reporting, and no price is ever read through it |
| `item_name` | `text` | Not null |
| `quantity` | `bigint` | Not null. From 1 |
| `base_price_cents`, `unit_price_cents`, `line_total_cents` | `bigint` | Not null, none below 0 |
| `is_taxable` | `boolean` | Not null |
| `options` | `jsonb` | Not null. A list of the chosen options, each with its identifier, name and addition, in the menu's order |

- Row-level security with the standard policy, on both new tables.
- The migration adds no database function.
- **The two structured columns** are read and written as text through a cast, so that SQLx's JSON feature, which is not approved, is not needed. Check V3 confirms it.
- **Not in this task, by decision D5:** the quote's other statuses, the first-confirmation time, the confirmed details version, the recorded outcome and the kitchen note. Each arrives with M1-08, M1-09 or M1-16.

**What the application's role may do.**

| Table | Granted |
|---|---|
| `ordering_session` | Beside M1-06's: update on the seven added columns |
| `quote` | Select and insert. Update on the one column `status` |
| `quote_line` | Select and insert |

No delete anywhere. A stored line can never be changed, and of a stored quote only its status can.

**Inherited assertions that change (D6).** In `backend/tests/isolation/catalogue.rs`, and nowhere else:

1. The list of tables that must exist gains `quote` and `quote_line`.
2. The list of expected unique rules gains theirs.
3. The list of tables the application's role may select from gains both.
4. The exact assertion M1-06 wrote for `ordering_session` gains the seven columns, and the same exact assertion is written for `quote` and for `quote_line`: precisely the grants in the table above, nothing further for the application's role, and nothing for the resolver's. For every other table and column the assertion is unchanged.

**Transactions and locks.** Each request is one transaction, opened for the path's restaurant and location. The order of locks is the plan's: the session, then the quote.

| Request | In the transaction |
|---|---|
| C4 | Lock the session's row, and check and record its use, as M1-06 does. Read the clock, the location, the hours and the menu. Price. Lock the current quote, if there is one. Decide by "The cart's revisions". For a new revision: mark the old one superseded, insert the new quote and its lines. Commit |
| C5 | Lock the session's row. Decide by "The details". Save, and raise the version. Commit |
| C7 | Lock the session's row, as M1-06 does. Read the current quote, its lines and the details. Commit |

## Files this task may change

| File | Change |
|---|---|
| One new file in `db/migrations/`, `db/schema.sql`, `backend/.sqlx/` | The columns, the two tables, the snapshot and the metadata |
| The `ordering` module M1-06 made | Replacing the cart, setting details, and the fuller read |
| The files under `backend/src/http/` that M1-06 made for the session group, and `backend/src/http/cors.rs` | The two routes, C7's added fields, and the two rows for a preliminary request |
| `backend/src/config.rs` | The two settings |
| `backend/src/http.rs` | Only what a new route or a new entry needs, if anything |
| New test files under `backend/tests/` | This task's tests |
| `backend/tests/isolation/catalogue.rs` | The four named changes |
| `backend/tests/support/`, and the existing test roots | Additions only, and a line that declares a new test module. A test's setup may change. Its assertions may not |
| `.env.example` | Placeholders for the two settings |

Nothing else. In particular: no change to `backend/src/pricing.rs` or `backend/src/menu/`, no new crate or crate feature, no seed change, nothing under `frontend/`, no change to `dev/local.sh` and no workflow.

## Out of scope

- Confirmation, acceptance, `locked`, and pricing a cart again at confirmation (M1-08).
- An allergy disclosed after acceptance (M1-08).
- Verification codes, special instructions, a kitchen note and any payment choice but pay at pickup.
- The page. It first sends a cart in M1-10.
- The telephone's use of these functions (M1-15 and M1-16).
- Removing a session's data (M1-24).

## Acceptance criteria

**The cart and its price**

1. Each of the three results of "Pricing a cart" gives its answer, and a malformed cart and one that cannot be priced write no quote. "Cannot be priced" is shown with a stored price large enough to overflow. Every answer of C4, C5 and C7, an error included, carries `Cache-Control: no-store`.
2. The first worked example gives exactly its answer, field for field, and the stored quote holds 1098, 9375 and `subtotal_half_up`.
3. Every row of "Other quotes" gives its literal amounts, minutes and problems.
4. The tax rate, the method and the minutes are the location's own: the three seeded locations give 9375, 8250 and 8000, and 15, 20 and 10.
5. A request that carries an amount, or any field the contract does not name, is 400 at that field.
6. Each defect in "What a 400 says" gives its entry, and no defect is answered 500. A body with two defects gives the entry the stated order puts first, whichever was written first. A quantity of 9999 is priced and one of 10000 is 400 with `invalid`.
7. A cart of 50 lines is priced. A cart of 51 is 400 at `lines`.
8. A line of 50 has no problem, and a line of 51 has `quantity` and is priced, with the setting at its default. With the setting at 1, a line of 2 has the problem.

**Revisions**

9. Every step of "The revisions, in order" gives its outcome, its revision and its total.
10. After step 3 the session has one quote. After step 12 it has six, exactly one of them current.
11. A stale request changes nothing: the quotes, their lines and their statuses are byte for byte what they were.
12. A superseded quote and every stored line are unchanged by anything that follows, a menu change included.
13. C7 returns the current revision as stored, and does not price it again: after step 11 it shows revision 5 with no problem.

**Details**

14. Every step of "Details, in order" gives its outcome, its version and its values.
15. A new session's allergy answer is `not_answered`, with no time. No request sets it to `no` unless it says `no`. `not_answered` sent in a request is 400.
16. Each row of "Contact numbers" gives its result, and the stored value is the normalized one.
17. A name of 60 characters is saved and one of 61 is 400 with `too_long`. A name of only spaces, and one with a control character, is 400 with `invalid`. A name that holds markup is stored and returned exactly as text.
18. C5 and C7 never return the whole number, in any answer.

**Customer data**

19. With a name and a number saved, read, refused and stale, the captured log holds neither, and no body.

**Authorization and isolation**

20. C4, C5 and C7 without a valid credential are 401, and with another location's are 401. Nothing is written.
21. One session's credential never reads or changes another session's quote or details, at the same location.
22. A session at one restaurant never reads or changes anything at another, and an item or an option of another restaurant or location in a cart is refused as unknown.
23. C4 and C5 without `X-LS-Request`, or from an origin that is not trusted, are 403, and nothing is written.

**Preliminary requests**

24. A preliminary request for PUT to each of the two routes, asking for `content-type` and `x-ls-request` in any order and letter case, is 204 with each header at its exact value and the credentials header. One asking for GET or POST, or for a third header, is 404.
25. In Chrome and in Safari on macOS, recorded: from the page on `http://127.0.0.1:5173`, a cart is sent with credentials after the browser's own preliminary request, and its answer is read. From `http://localhost:5173` it is not. **From 2026-12-28, by the owner's approval of [M1-25](M1-25-trusted-local-https-and-development-domains.md):** the page is at `https://order.logicshades.test:5173`, and the origin that is refused is `https://order.logicshades.test:5174`. This task's check V1 uses the same addresses.

**Concurrency**

26. Two different carts sent together on one session, both built on the same revision, give one new revision and one `stale`, in every one of 50 runs. Two identical carts give one new revision in both answers. No run leaves two current quotes, a repeated revision number or a waiting transaction.
27. A cart and a change of details sent together both succeed.

**The database**

28. The grants are exactly the table's. An update of a stored line, of a quote's amount, and any delete are each refused with PostgreSQL's code `42501`.
29. The database itself refuses a second current quote for a session, a repeated revision number, a total that is not the subtotal plus the tax, and an allergy answer with no time.
30. The four named catalogue changes are the only changes to an inherited assertion, and the catalogue test fails if the application's role is given any privilege on the three tables beyond those named.

**Earlier work**

31. Every backend and frontend test that passes on `main` when the task starts is present by name and passes, with no assertion changed but the four named. The count is what `main` holds then: 112 and 59 on 2026-12-28, 118 and 60 once it holds M1-25, 127 and 60 once it holds M1-26, and 147 and 60, 207 in all, once it holds M1-06.
32. `backend/src/pricing.rs` and `backend/src/menu/` are unchanged.

**Added by the owner's refinements of 2026-12-28**

33. **A quantity.** Every row of "A quantity, exactly" gives its answer, with these literal values among them: 1, 50, 51, 9999, 10000, 0, -1, `-0`, `2.0`, `1e2`, 99999999999999999999, `"2"` and `null`. A cart with 0 on its first line and 10000 on its second is answered for the second.
34. **The largest supported cart.** With a fixture item priced at 100,000,000 cents and a rate of 100,000, a cart of 50 lines of 9999 is priced: subtotal 49,995,000,000,000, tax 49,995,000,000,000 and total 99,990,000,000,000. It is stored and read back with those amounts.
35. **The body limit.** A cart of 50 lines with 6 options on each, in JSON with no spaces, is not refused for its size. One with 7 on each is 400 at `body` with `too_large`, and nothing of it is priced. A start with `CART_MAX_LINES` at 51 stops, naming the setting.
36. **Each case of "Concurrency and retries, case by case"** gives its result.
37. **A corrected allergy answer.** On one session: `no`, then `yes` built on the current version, is `saved`, the version rises by one and the stored time is the later one. Then `no` from a tab holding the first version is `stale`, and the answer is still `yes`. Then `not_answered` is 400.
38. **Nothing is reset.** A C5 that sends only a name leaves the number, the allergy answer, its time and the texts choice byte for byte. A C4 leaves every detail and the details version. A C5 leaves the quote and its revision. A resumed C3 and a C7 change only the last use.
39. **Every row of "Every answer, case by case"** gives its status and its body, field for field, with each `null` and each `[]` where the table has it.
40. **A new session starts empty.** After a session with a cart and details has ended, C3 answers 201 with no quote and the details of a new session, and the ended session's rows are unchanged.
41. **A link changes nothing.** C4 and C5 that present a valid private link in `X-LS-Link`, and no cookie, are 401, and nothing is written.

## Failure scenarios

1. **A page sends its own price.** Refused. Criterion 5.
2. **Two carts with the same total are taken for one.** Criterion 9, steps 5 and 6.
3. **A delayed request from an old tab replaces a newer cart or a newer allergy answer.** `stale`, and nothing changes. Criteria 9, 11 and 14.
4. **An answer is lost and the same cart is sent again.** The same revision, and no second quote. Criterion 9, steps 2 and 3.
5. **Two changes arrive together.** One after the other. Criterion 26.
6. **The menu, a price or the rate changes between two sends.** A new revision, never the old one returned as if nothing had happened. Criterion 9, steps 9 and 12.
7. **An item was archived, or sold out, after the menu was loaded.** A problem the customer can fix, and a quote priced provisionally. Never an error.
8. **A missing allergy answer is read as "no".** Criterion 15.
9. **A customer's name or number reaches a log.** Criterion 19.
10. **A session reaches another's cart, or another restaurant's menu.** Criteria 21 and 22.
11. **A cart large enough to overflow.** A quantity above 9999 is refused as invalid, so a customer cannot cause it. With a stored price that overflows, 500 with its failure line, and no quote. Never a wrong total.

## Feasibility checks

Codex runs these before implementing, in disposable copies with their own database, and removes them afterwards. A check that meets its stop condition stops the work and is reported.

| # | Check | Expected | Stop if |
|---|---|---|---|
| V1 | The browser's own preliminary request for PUT with both headers, from the page on port 5173, in Chrome and Safari | 204, and the PUT follows with the cookie | It needs a header or a method this task does not approve |
| V2 | A body that is not JSON, one of the wrong shape, one with an unknown field, and one sent as plain text, through M1-06's request layer | 400 with the stated entry each time, and no failure line. Each literal of "A quantity, exactly" gives its stated answer with the approved JSON library and no added feature, `2.0`, `1e2`, `-0` and a number of twenty digits among them | Any is answered 500, the layer needs a change this task does not name, or a literal needs a library feature that is not approved |
| V3 | A quote's problems and a line's options written and read as text through a cast to and from `jsonb` | Round trips exactly, with the query check passing and no new crate feature | SQLx's JSON feature is needed. The owner then decides |
| V4 | Two carts on one session, 50 pairs, as the application's role under the policy | One new revision and one `stale`, or one revision twice, every time | A deadlock, two current quotes, or a repeated revision |
| V5 | Pricing with the menu, the hours and the location read inside the transaction that holds the session's lock | Correct on the three seeded menus, with the time each request took recorded | It needs the menu read outside the transaction |
| V6 | The migration applied to a database that holds M1-06's sessions | Existing sessions keep working, with `not_answered` and version 0 | A session made before the migration is unusable after it |

## Required tests

- **Integration, with the database and the built program:** every worked example and table above, the authorization and isolation criteria, the grants and constraints, and the log.
- **Unit:** the equivalence of two carts and two snapshots, with a case for each value that can differ; the details' rule; the contact number and the name; the 400 entries.
- **Concurrency:** criterion 26, run 50 times, and criterion 27.
- **By hand, recorded:** criterion 25, in both browsers.

## Verification

`make migrate`, `make prepare` and `make check`, on a fresh database. Then a session by hand with `curl`, sending both headers and keeping the cookie: C3, C4, C5 and C7. The report gives the commands and their real output, the table of cases with each expected and actual value, the result of each feasibility check, the browsers and their versions, each equivalent technique, and the count of tests by program.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition, each fault below is shown, in a disposable copy with that one change, to fail a named test, beside a passing control. None is committed.

1. An amount in the request used.
2. A constant tax rate in place of the location's.
3. The same revision returned whenever the totals are equal.
4. The same revision returned whenever the lines sent are equal, without pricing again.
5. A request built on an older revision allowed to replace the current one.
6. An identical retry given a new revision.
7. The session's lock removed.
8. The old revision left current beside the new one.
9. A stored line rewritten when the menu changes.
10. C7 pricing the cart again.
11. A malformed cart answered 500. A cart that cannot be priced answered 200.
12. A line with a problem dropped from the quote.
13. A stale change of details saved.
14. The allergy answer defaulting to `no`.
15. The number stored as it was sent. The whole number returned.
16. A name or a number written to a log line.
17. The line limit not enforced.
18. The quantity setting ignored.
19. The current quote read by its location without its session, so that one session reads another's quote.
20. A preliminary request for PUT approved on the GET route.
21. `Cache-Control: no-store` left off a cart's answer.
22. A quantity above the bound sent on to pricing.
23. `2.0` accepted as a quantity of two.
24. A change of details clearing a value that was not sent.
25. A change of the cart raising the details version.
26. A corrected allergy answer refused. One set back to not answered.
27. A new session given the ended session's details.

## Pending after this task

- **M1-08** adds confirmation, the quote's other statuses, `locked`, and the allergy disclosed after acceptance. It prices the cart again and compares it by this task's equivalence.
- **M1-10** has the page send the cart and the details, and decides how a provisional total is shown.
- **M1-15 and M1-16** call the same functions for the telephone. M1-16 applies the same bounds to what a caller's cart may carry, by the owner's decision of 2026-12-28: 9999 as the largest quantity, and the same answer for a value that cannot be represented.
- **The menu and tax editors of M2** enforce the two supported values when a price or a rate first becomes editable, as the owner approved on 2026-12-28: 100,000,000 cents for an item's base price with every option attached to it, and 100,000 for the rate. The owner decided on 2026-12-26 that the rate has no upper bound in M1, and nothing here changes that.
- **[M1-24](M1-24-customer-data-retention-and-deletion.md)** removes ended sessions, their quotes and the details they hold.
- **M1-22** follows this task. Its baseline is what `main` holds then.

## How this task moves

It is Draft. The owner accepted its values on 2026-12-28. It still needs the owner's approval as a task. After the owner's approval, and after M1-06 is merged, Codex runs the feasibility checks, implements on the branch above, and reports. Claude Code reviews the changes and the evidence. The owner accepts. With the owner's authorization the branch is pushed, a pull request is opened and merged into `main`, and the task is closed.

## Carried from M1-06's closure, on 2026-12-29

For this task's pre-implementation review. Nothing here changes its scope, and the task stays Draft.

- **The baseline.** `main` holds 147 backend and 60 frontend tests, 207 in all, once it holds M1-06.
- **How a 400 names its fields, as M1-06 built it.** A handler answers with `validation_failed` in `backend/src/http.rs` and its own list of entries, each a field path and a reason code held as text, and the request layer carries the list into the error. This task adds entries and does not change the type. An entry holds a path and a short code only: never a sentence, and never a value a customer sent. Nothing in the type enforces that, so this task's review checks it.
- **The session group, as built.** One handler serves both of M1-06's routes, and tells them apart by the method. The preliminary-request rule knows those two routes. The routes that take PUT need both opened up, which "Files this task may change" allows.
- **Deferred to this task by the owner, from M1-06's review (O3).** Two behaviours are correct and have no committed test: a body over the limit is answered 400 before the credential is looked at on the session's read, and one request may carry 50 session cookies of the longest name and value. Both were shown live when M1-06 was verified. This task changes the same handler, and its review decides whether to add the two tests.
