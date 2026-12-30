# M1-23: Cart management and customer details

Status: Completed. The owner accepted it on 2026-12-30, and "Completion", at the end, holds the record. It was approved by the owner on 2026-12-29, with the decisions recorded below, and authorized for implementation by Codex within this scope. It was Draft until then. Created on 2026-12-28, when the owner split [M1-06](M1-06-ordering-session-cart-details.md) in two after its pre-implementation review. This task is the cart and the details. On 2026-12-28 the owner accepted the split, the direction and the exact values under "Exact values", with refinements that are applied below. Its pre-implementation review ran on 2026-12-29, and the owner decided its points that day: they are recorded under "The owner's decisions" and applied throughout. The owner approved the corrected specification that day.

| | |
|---|---|
| Depends on | M1-06, completed and merged, for the session, the credential, the forged-request check, the error rows and the limits. M1-05, completed and merged, for pricing |
| Followed by | M1-22, then M1-07 and M1-08 |
| Owner's decisions | Decided on 2026-12-28, in two rounds, and on 2026-12-29, at the pre-implementation review, and recorded below. P-8 is accepted for the values this task uses. The owner approved, later that day, the two values the refinements had added: the supported largest price of one unit and the supported largest tax rate |
| Checkpoint | None of the plan's |
| Branch | `task/M1-23-cart-management-and-customer-details` |
| Estimate | Accepted by the owner on 2026-12-28, as planning figures: founder 11 hours, between 9 and 16. Codex 9 to 12 hours of working time, which covers its feasibility checks, the implementation with focused checks, its static self-review and the one final runtime verification. Review about 3 hours. The corrections of 2026-12-29 add tests and no component, and the figures are not changed |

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
- The merged code: `backend/src/pricing.rs`, `backend/src/menu/mod.rs`, `backend/src/menu/hours.rs`, and what M1-06 merged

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

**Decided on 2026-12-29, at the pre-implementation review.** The review found two contradictions with what M1-06 and M1-26 left on `main`, and eight corrections. The owner decided each point, and then approved the task with 47 acceptance criteria, 13 failure scenarios, 8 feasibility checks, 29 deliberate faults, one browser observation by the owner, and five named changes to inherited assertions.

| # | Decision |
|---|---|
| R1 | A fifth inherited assertion may change, in `backend/tests/foundation/sessions.rs`: the exact body that M1-06's helper expects of a successful session answer gains `details`, with a new session's values. Nothing else in that file changes, and no assertion is weakened or removed |
| R2 | The two settings stay settings. Their names are added to the accepted names in `dev/local.sh`, to `NAMES` in `backend/tests/tooling.rs` and, at closure, to the README, by the rule M1-26 and M1-06 set. No other settings behaviour changes |
| R3 | A field the contract does not name is reported at the nearest known parent: `body` for the root, `lines[i]` for a line. Its name and its value are never returned and never logged |
| R4 | The two behaviours that M1-06's review left without a committed test are tested here: a body over the limit is answered 400 before the credential is looked at, and one request may carry 50 session cookies |
| R5 | An identifier is accepted only in its canonical form: lower case, with hyphens, 36 characters. Whatever else the library would parse is refused |
| R6 | One browser check, observed by the owner, in Chrome and in Safari, on the final candidate. None at feasibility. The cross-origin answers of both routes are tested automatically. It is repeated only when what it depends on changes, and it is never recorded as passed without the owner's own confirmation |
| R7 | A cart that cannot be priced keeps today's failure line: kind `status`, detail `500`. No pricing kind is added to the log |
| R8 | Four improvements are taken: a test of two requests at once that does not depend on timing; no floating point on an amount; stale text corrected; and the growth of superseded quotes recorded for M1-24, with nothing built for it here |
| R9 | **Amending N2.** A number that the JSON library cannot read at all, such as `1e999` or a whole number of 400 digits, is 400 at `body` with `unreadable`. When the body parses, every field keeps its own rule and reason code. No crate, crate feature or hand-written reading of JSON is added. Check V2 stays, with its stop condition |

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
| 4 | The body's size, and everything about its form that needs no database: that it is sent as JSON and is JSON, its fields, their types and ranges, and the number of lines | 400 |
| 5 | The credential | 401 |
| 6 | For C4, what only the menu can show: pricing's own malformed cart | 400 |

A request that ends in a 400 or a 500 after its credential was accepted rolls back, and records no use of the session. A `stale` answer commits, and records one.

**A location or a restaurant that is no longer active when it is read after the lock** is answered 404 `not_found`, as M1-06's step 3 answers it. The request rolls back, writes nothing and records no use. M1-06 checks both before it takes the session's lock, so this is the request that was waiting for the lock while the location was closed. Only C4 reads the location after the lock. C5 and C7 do not read it again, as M1-06 built C7. Criterion 47.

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
  | Cannot be priced | 500 `internal`, with its one failure line, whose kind is `status` and whose detail is `500`, as the request layer writes for any bare 500 (R7). No quote is written. With the quantity bounded as below, no request can cause this by itself: it needs a stored price or rate that is itself a fault |

- **An empty cart is valid** (P-10): no lines and zero amounts. It cannot be confirmed, which M1-08 checks.
- **A location that is closed, or not taking orders now, still prices a cart.** Whether an order can be placed is M1-08's check, at confirmation. The hours are read here only for the business day.
- **The preparation commitment** is the location's `preparation_minutes` when the cart was priced. It is stored with the quote and returned as `pickup_estimate_minutes`.

### The cart's revisions

Decision D4.

**The normalized cart** is the lines in the order they were sent, each with its item, its quantity and its options as a set. The order of options within a line does not matter. The order of lines does.

**The priced snapshot** is everything stored for a revision: for each line, the item, its name, the quantity, the base price, whether it is taxable, each option with its name and addition in the menu's order, the unit price and the line total; then the subtotal, the taxable subtotal, the tax, the total, the tax rate, the method and the preparation minutes; and the list of problems, in order, with everything each carries.

**Two are equivalent** only when every one of those values is equal. A menu change, a price change, a sold-out mark, a change of rate or a change of preparation time between two sends therefore makes them different, even when the lines sent are the same. **They are compared as values, never as text.** The stored problems and options are read back from the database as text that PostgreSQL has rewritten, in its spacing and in the order of its keys, so they are parsed and compared field by field.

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
| The same cart sent again after an answer was lost | The same revision, whatever it says it was built on. No second quote | Criterion 9, steps 2, 3, 8, 10, 13 and 17 |
| Two different carts with the same total | Two revisions. The lines differ, so they are not equivalent | Criterion 9, steps 5 and 6 |
| A price, a sold-out mark, the rate or the preparation time changes between two requests | The cart is priced again every time. Built on the current revision, the same lines give a new revision that shows the change. Built on an older one, they are `stale` | Criterion 9: steps 9, 11 and 12 for a price and a sold-out mark, step 14 for the preparation time and step 16 for the rate. The unit test of equivalence keeps a case for each stored value |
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
  | 1 | The values sent, after each is normalized, change nothing | `saved`. The current details are returned, whatever version the request was built on. Nothing is written but the session's last use |
  | 2 | Otherwise, and `details_version` is the current one | `saved`. They are stored, and the version rises by one |
  | 3 | Otherwise | Outcome `stale`. Nothing changes. The answer carries the current details |

- **The allergy answer** starts as not answered. It is never set by default, and a missing answer is never "no". It becomes `no`, `yes` or `uncertain` only when a request says so, and the time it was given is kept. It cannot be set back to not answered. The web page offers yes and no (E4). `uncertain` exists for the telephone, and is accepted here too.
- **The choice about texts** is yes or no, and is unset until the customer chooses. The time it was chosen is kept, as the record of consent.
- **The pickup name** is stored and returned as text and never interpreted. Its outer white space, as Unicode defines it, is removed. Its length is counted in Unicode code points, as PostgreSQL counts characters.
- **The contact number** is checked by the plan's rule and stored in its one normalized form.
- The payment choice is pay at pickup throughout M1 and is not stored yet.

### Customer data

- The name and the number are a customer's personal data. They are never written to a log, an error or a diagnostic. M1-18's rules already keep bodies out of the log, and the tests search the captured output. A field name or a value that a sender invented is never written there either, and is never returned (R3).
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

**The answer, exactly,** by M1-06's rule: status 204, with no body and no `Cache-Control`; `Access-Control-Allow-Origin` with the origin; `Access-Control-Allow-Credentials: true`; `Access-Control-Allow-Methods: PUT`; `Access-Control-Allow-Headers: content-type, x-ls-request`, in exactly that text, whenever the request asked for any header, and absent when it asked for none; `Access-Control-Max-Age: 600`; and `Vary` as M1-19 has it. A request that asks for both headers in either order and any letter case, for one of them, or for none, is approved. One that asks for any other header is 404.

**The answers themselves.** Every answer of C4 and of C5 to an origin on the allowlist carries `Access-Control-Allow-Origin` with that origin and `Access-Control-Allow-Credentials: true`: a 200 of each outcome, and a 400, 401, 403, 404 and 429. To any other origin they carry neither. As M1-06 built it, the credentials header in `backend/src/http/cors.rs` and `Cache-Control: no-store` in `backend/src/http.rs` are sent for the routes those files name, which are M1-06's two. This task adds its two routes to both. Criterion 43 fails if the first is missed, and criterion 1 if the second.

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

These are P-8's values for this task. **The owner accepted them on 2026-12-28,** subject to the refinements recorded above, which are applied. That includes the two questions the independent recheck raised: 9999 as the largest quantity a request may carry, and the contract's field order for choosing a body's first defect. One range was narrowed by those refinements, and the owner approved it later that day: the number of lines can be set from 1 to 50, where 1 to 200 was first proposed. The values added on 2026-12-29 follow from that day's decisions and corrections: the canonical form of an identifier, `null` for a detail, what counts as sent as JSON, the parent's path for a field the contract does not name, and the exact headers of a preliminary answer. Accepting the values was not approval of the task, which the owner gave on 2026-12-29.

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
| A number that cannot be represented: one with a fraction or an exponent, such as `2.0` or `1e2`, or one too large or too small for a signed 64-bit number that the JSON library can still read | 400, with `invalid`, at step 4 |
| A number the JSON library cannot hold at all, such as `1e999` or a whole number of 400 digits | 400, at `body`, with `unreadable`, at step 4. The library refuses the whole body as it parses, so no field can be named. Check V2 establishes what the library does. Decision R9, which amends N2 |
| Anything that is not a number: text, `null`, true or false | 400, with `invalid`, at step 4 |
| Not there | 400, with `missing`, at step 4 |

`based_on_revision` and `details_version` follow the same rule for their own ranges: a value outside the range, or one that cannot be represented, is `invalid`.

**An identifier, exactly** (R5). `item_id` and each entry of `option_ids` is text of exactly 36 characters in the canonical form: 8, 4, 4, 4 and 12 hexadecimal digits, in lower case, joined by hyphens. Anything else is 400 at its path, with `invalid`, at step 4: upper-case letters, no hyphens, braces, a `urn:uuid:` prefix, a space before or after, and a value that is not text. The library's own parsing accepts several of those, so the form of the text is checked before it is parsed. An identifier in the canonical form that names nothing on the menu is pricing's `unknown`, at step 6.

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

A value is left as it was by leaving its key out. `null` is not a way to leave it out: `null` for any of the four is 400 at that field, with `invalid`, and changes nothing. In `contact_number` the space that is removed is U+0020 only, and a digit is an ASCII digit: any other character leaves the number `invalid`.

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

**What a 400 says.** One entry in `fields`. An entry holds a path the contract names and a reason code from the table below, and nothing a sender wrote: never the name of a field the contract does not have, and never a value (R3). **The steps come first:** a defect of step 4 is reported before any that only pricing can find, at step 6, wherever each is in the body. A cart whose first line has a quantity of 0 and whose second has 10000 is answered for the second, with `invalid`. Within step 4, where a body has several defects, the entry is for the first in this order: `body`, for a body that cannot be read; then each field in the order of the request's table above, with lines by their number and, within a line, its named fields in the table's order and then a field of that line that the contract does not name; and last a field of the root that the contract does not name. This is the kind of order the interface design already fixed for a malformed cart, and it does not depend on the order in which a sender wrote the fields. In C5, `details_version` comes first, and then the four details in their table's order. A line that is not an object is `invalid` at `lines[i]`. An object or a list where text or a number is expected is `invalid` at that field, and nothing inside it is read or named.

| Defect | `field` | `problem` |
|---|---|---|
| The body is not JSON, is not an object, is not sent as JSON, or holds a number the JSON library cannot read | `body` | `unreadable` |
| A required field is not there | Its path | `missing` |
| A value of the wrong type, out of range, or not allowed | Its path | `invalid` |
| A name longer than 60 characters | `pickup_name` | `too_long` |
| A field the contract does not name | Its parent's path: `body` for a field of the root, in C4 and in C5, and `lines[i]` for a field of a line. Never the field's own name | `unknown_field` |
| More lines than the limit | `lines` | `too_many` |
| An identifier that is not in the canonical form | Its path | `invalid` |
| `null` for a detail | Its path | `invalid` |
| Pricing's own, unchanged | `lines[i].quantity`, `lines[i].item_id`, `lines[i].option_ids[j]` | `below_one`, `unknown`, `repeated` |

**Sent as JSON** means exactly one `Content-Type` header whose media type is `application/json`, in any letter case. A parameter after it, such as `charset=utf-8`, is ignored. No such header, two of them, or another media type is `body` with `unreadable`. The body itself is UTF-8.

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

**The revisions, in order,** on one session at `all-hours`. A is the cart above. B is one Chana Masala. C is one Dal Tadka. B and C cost the same: 999, with a tax of 94 and a total of 1093. W is one Bottled Water, which is not taxable: 150, with a tax of 0 and a total of 150.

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
| 13 | C again | 6 | `priced`, revision 6, with the problem `sold_out` as stored. Still six quotes. A repeat of a cart that has a problem |
| 14 | The location's preparation time is changed from 15 to 25 minutes in the database. Then C | 6 | `priced`, revision 7. The amounts and the problem are those of revision 6, and `pickup_estimate_minutes` is 25 |
| 15 | W | 7 | `priced`, revision 8. Total 150, with a tax of 0, and 25 minutes |
| 16 | The location's tax rate is changed from 9375 to 10000 in the database. Then W | 8 | `priced`, revision 9. Every amount is that of revision 8, and the stored rate is 10000 |
| 17 | W | 8 | `priced`, revision 9. A repeat, on an old base |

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
| 2 | The same name | 0 | `saved`, version 1. Nothing written but the last use |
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
- **The two structured columns** are read and written as text through a cast, so that SQLx's JSON feature, which is not approved, is not needed. Check V3 confirms it. A value read back is compared with a freshly priced one as parsed values, never as text, because PostgreSQL does not return the text it was given.
- **Not in this task, by decision D5:** the quote's other statuses, the first-confirmation time, the confirmed details version, the recorded outcome and the kitchen note. Each arrives with M1-08, M1-09 or M1-16.

**What the application's role may do.**

| Table | Granted |
|---|---|
| `ordering_session` | Beside M1-06's: update on the seven added columns |
| `quote` | Select and insert. Update on the one column `status` |
| `quote_line` | Select and insert |

No delete anywhere. A stored line can never be changed, and of a stored quote only its status can.

**Inherited assertions that change (D6, and R1).** Five, and no other. Four are in `backend/tests/isolation/catalogue.rs`:

1. The list of tables that must exist gains `quote` and `quote_line`.
2. The list of expected unique rules gains theirs.
3. The list of tables the application's role may select from gains both.
4. The exact assertion M1-06 wrote for `ordering_session` gains the seven columns, and the same exact assertion is written for `quote` and for `quote_line`: precisely the grants in the table above, nothing further for the application's role, and nothing for the resolver's. For every other table and column the assertion is unchanged.

The fifth is in `backend/tests/foundation/sessions.rs`, by decision R1:

5. The body that M1-06's helper `answer` expects of a 200 and of a 201 gains `details`, with `details_version` 0, `pickup_name` null, `contact_number_last_four` null, `allergy_answer` `not_answered` and `wants_texts` null. No session that M1-06's tests make has a cart or details, so that one literal serves them all. Nothing else in that file changes: its other assertions, its helpers and its eleven tests stay as they are, and none is weakened or removed.

**Transactions and locks.** Each request is one transaction, opened for the path's restaurant and location. The order of locks is the plan's: the session, then the quote.

| Request | In the transaction |
|---|---|
| C4 | Lock the session's row, and check and record its use, as M1-06 does. Read the clock, the location, the hours and the menu. A location or a restaurant that is no longer active ends the request with 404. Price. Lock the current quote, if there is one. Decide by "The cart's revisions". For a new revision: mark the old one superseded, insert the new quote and its lines. Commit |
| C5 | Lock the session's row. Decide by "The details". Save, and raise the version. Commit |
| C7 | Lock the session's row, as M1-06 does. Read the current quote, its lines and the details. Commit |

## Files this task may change

| File | Change |
|---|---|
| One new file in `db/migrations/`, `db/schema.sql`, `backend/.sqlx/` | The columns, the two tables, the snapshot and the metadata |
| The `ordering` module M1-06 made: `backend/src/ordering.rs`, or files under `backend/src/ordering/` if Codex splits it | Replacing the cart, setting details, and the fuller read |
| The files under `backend/src/http/` that M1-06 made for the session group, new files beside them for this task's routes and the reading of their bodies, and `backend/src/http/cors.rs` | The two routes, C7's added fields, the two rows for a preliminary request, and the credentials header on the two routes' answers |
| `backend/src/config.rs` | The two settings |
| `backend/src/http.rs` | Only what a new route or a new entry needs: the two routes among those answered with `Cache-Control: no-store`, and a line that declares a new file under `backend/src/http/` |
| New test files under `backend/tests/` | This task's tests |
| `backend/tests/isolation/catalogue.rs` | The four named changes |
| `backend/tests/foundation/sessions.rs` | The one named change of R1, in the helper `answer`. Nothing else |
| `backend/tests/support/`, and the existing test roots | Additions only, and a line that declares a new test module. A test's setup may change. Its assertions may not |
| `.env.example` | Placeholders for the two settings |
| `dev/local.sh` | The two names added to the accepted names in `read_settings` (R2). Nothing else |
| `backend/tests/tooling.rs` | The two names added to `NAMES`. No assertion changes |

Nothing else. In particular: no change to `backend/src/pricing.rs` or `backend/src/menu/`, no new crate or crate feature, no seed change, nothing under `frontend/`, nothing in `dev/local.sh` but the two names, and no workflow. A new source file is allowed only where it keeps a file to one purpose: none is added for a later need, and nothing is moved or renamed that this task does not change. `README.md` and the design documents are updated by Claude Code at closure, from Codex's report: the two names join the README's list of accepted names, which becomes twenty-three, and the interface design gains the rule for a field the contract does not name.

## Out of scope

- Confirmation, acceptance, `locked`, and pricing a cart again at confirmation (M1-08).
- An allergy disclosed after acceptance (M1-08).
- Verification codes, special instructions, a kitchen note and any payment choice but pay at pickup.
- The page. It first sends a cart in M1-10.
- The telephone's use of these functions (M1-15 and M1-16).
- Removing a session's data (M1-24).

## Acceptance criteria

**The cart and its price**

1. Each of the three results of "Pricing a cart" gives its answer, and a malformed cart and one that cannot be priced write no quote. "Cannot be priced" is shown with a stored price large enough to overflow, on an item with no size group, so that pricing itself refuses it, and its failure line has the kind `status` and the detail `500`. Every answer of C4, C5 and C7, an error included, carries `Cache-Control: no-store`.
2. The first worked example gives exactly its answer, field for field, and the stored quote holds 1098, 9375 and `subtotal_half_up`.
3. Every row of "Other quotes" gives its literal amounts, minutes and problems.
4. The tax rate, the method and the minutes are the location's own: the three seeded locations give 9375, 8250 and 8000, and 15, 20 and 10.
5. A request that carries an amount, or any field the contract does not name, is 400 with `unknown_field` at the parent's path: `body` for a field of the root, in C4 and in C5, and `lines[i]` for a field of a line. With an unknown field whose name and value are text the test can recognize, neither appears anywhere in the answer or in the captured log.
6. Each defect in "What a 400 says" gives its entry, and no defect is answered 500. A body with two defects gives the entry the stated order puts first, whichever was written first. A quantity of 9999 is priced and one of 10000 is 400 with `invalid`. A body sent with `Content-Type: application/json; charset=utf-8` is read. One sent as `text/plain`, with no content type, or with two, is `unreadable`.
7. A cart of 50 lines is priced. A cart of 51 is 400 at `lines`.
8. A line of 50 has no problem, and a line of 51 has `quantity` and is priced, with the setting at its default. With the setting at 1, a line of 2 has the problem.

**Revisions**

9. Every step of "The revisions, in order" gives its outcome, its revision, its total and every other value its row states.
10. After step 3 the session has one quote. After step 13 it has six, and after step 17 nine. Each time exactly one of them is current.
11. A stale request changes nothing: the quotes, their lines and their statuses are byte for byte what they were.
12. A superseded quote and every stored line are unchanged by anything that follows, a menu change included.
13. C7 returns the current revision as stored, and does not price it again: after step 11 it shows revision 5 with no problem.

**Details**

14. Every step of "Details, in order" gives its outcome, its version and its values.
15. A new session's allergy answer is `not_answered`, with no time. No request sets it to `no` unless it says `no`. `not_answered` sent in a request is 400. `null` for any of the four details is 400 at that field with `invalid`, and changes nothing.
16. Each row of "Contact numbers" gives its result, and the stored value is the normalized one.
17. A name of 60 characters is saved and one of 61 is 400 with `too_long`, for a name of ASCII letters and for a name whose every character takes four bytes in UTF-8: the count is of code points, in the code and in the database alike. A name of only spaces, and one with a control character, is 400 with `invalid`. A name that holds markup is stored and returned exactly as text.
18. C5 and C7 never return the whole number, in any answer.

**Customer data**

19. With a name and a number saved, read, refused and stale, the captured log holds neither, no body, and no field name that a sender invented.

**Authorization and isolation**

20. C4, C5 and C7 without a valid credential are 401, and with another location's are 401. Nothing is written.
21. One session's credential never reads or changes another session's quote or details, at the same location.
22. A session at one restaurant never reads or changes anything at another, and an item or an option of another restaurant or location in a cart is refused as unknown.
23. C4 and C5 without `X-LS-Request`, or from an origin that is not trusted, are 403, and nothing is written.

**Preliminary requests**

24. A preliminary request for PUT to each of the two routes, asking for `content-type` and `x-ls-request` in either order and any letter case, for one of them, or for none, is 204 with exactly the headers of "The answer, exactly": `Access-Control-Allow-Methods: PUT`, `Access-Control-Allow-Headers: content-type, x-ls-request` when any header was asked for, the origin, the credentials header and `Access-Control-Max-Age: 600`. One asking for GET or POST, or for a third header, is 404. A preliminary request for PUT to `/api/v1/o/{code}/session` is 404.
25. **In a browser, observed by the owner, once** (R6). In Chrome and in Safari on macOS, on the final candidate, with the trusted local HTTPS of M1-25 and `make dev`: from the page at `https://order.logicshades.test:5173`, after a session is started, a cart and then the details are sent with credentials, each after the browser's own preliminary request, and each answer is read by the page. From `https://order.logicshades.test:5174`, the origin that is refused, the cart's answer is not read. No page sends a cart until M1-10, so Codex's implementation record gives the exact script for the page's console, the way to serve the refused origin, and the result to expect at each step. The check is recorded as passed only on the owner's own confirmation. It is made once, and again only if a file it depends on changes: "Definition of done" names them.

**Concurrency**

26. **Two requests at once, without relying on timing.** The test holds the session's row from a second connection, sends two different carts built on the same revision, waits until `pg_locks` shows both requests waiting for that row, and only then releases it. One answer is a new revision and the other is `stale`. With two identical carts, both answers carry the one new revision. The wait has a deadline and is never a fixed delay, so with the session's lock removed the two requests are never both seen waiting and the test fails. Afterwards exactly one quote is current, no revision number is repeated, and `pg_locks` shows no lock, granted or not, on `ordering_session`, `quote` or `quote_line`. A lock that PostgreSQL's own maintenance holds does not count.
27. A cart and a change of details sent together both succeed.

**The database**

28. The grants are exactly the table's. An update of a stored line, of a quote's amount, and any delete are each refused with PostgreSQL's code `42501`.
29. The database itself refuses a second current quote for a session, a repeated revision number, a total that is not the subtotal plus the tax, and an allergy answer with no time.
30. The four named catalogue changes and the one named change in `backend/tests/foundation/sessions.rs` are the only changes to an inherited assertion, and the catalogue test fails if the application's role is given any privilege on the three tables beyond those named.

**Earlier work**

31. Every one of the 147 backend and 60 frontend tests that pass on `main`, 207 in all, is present by name and passes, with no assertion changed but the five named. The tests this task adds are new tests, in new files.
32. `backend/src/pricing.rs` and `backend/src/menu/` are unchanged.

**Added by the owner's refinements of 2026-12-28**

33. **A quantity.** Every row of "A quantity, exactly" gives its answer, with these literal values among them: 1, 50, 51, 9999, 10000, 0, -1, `-0`, `2.0`, `1e2`, 99999999999999999999, `"2"` and `null`. `1e999` and a whole number of 400 digits are each 400 at `body` with `unreadable`. A cart with 0 on its first line and 10000 on its second is answered for the second.
34. **The largest supported cart.** With a fixture item priced at 100,000,000 cents and a rate of 100,000, a cart of 50 lines of 9999 is priced: subtotal 49,995,000,000,000, tax 49,995,000,000,000 and total 99,990,000,000,000. It is stored and read back with those amounts.
35. **The body limit.** At `closed-cafe`, a cart of 50 lines of Masala Dosa with 6 of its options on each, in JSON with no spaces, is answered 200 with the outcome `priced` and 50 lines in its quote. One with 7 on each is 400 at `body` with `too_large`, and nothing of it is priced. A start with `CART_MAX_LINES` at 51 stops, naming the setting.
36. **Each case of "Concurrency and retries, case by case"** is shown by the criterion its row names. This criterion adds no test of its own.
37. **A corrected allergy answer.** On one session: `no`, then `yes` built on the current version, is `saved`, the version rises by one and the stored time is the later one. Then `no` from a tab holding the first version is `stale`, and the answer is still `yes`. Then `not_answered` is 400.
38. **Nothing is reset.** A C5 that sends only a name leaves the number, the allergy answer, its time and the texts choice byte for byte. A C4 leaves every detail and the details version. A C5 leaves the quote and its revision. A resumed C3 and a C7 change only the last use.
39. **Every row of "Every answer, case by case"** gives its status and its body, field for field, with each `null` and each `[]` where the table has it.
40. **A new session starts empty.** After a session with a cart and details has ended, C3 answers 201 with no quote and the details of a new session, and the ended session's rows are unchanged.
41. **A link changes nothing.** C4 and C5 that present a valid private link in `X-LS-Link`, and no cookie, are 401, and nothing is written.

**Added at the pre-implementation review of 2026-12-29**

42. **A use of the session.** `last_used_at` is exactly what it was after a C4 answered 400 at step 6, for an item the menu does not have, and after a C4 answered 500, for the stored price of criterion 1. It has moved after a C4 answered `priced`, after one answered `stale`, and after a C5 answered `saved` or `stale`.
43. **The cross-origin answers.** From the allowed origin, every answer of C4 and of C5 carries `Access-Control-Allow-Origin` with that origin and `Access-Control-Allow-Credentials: true`: a 200 of each outcome, and a 400, 401, 403, 404 and 429. From any other origin they carry neither. C7's answers keep both, as M1-06 has it.
44. **An identifier** (R5). An item and an option added as a fixture, whose identifiers each hold at least one letter from a to f, are priced when they are named in the canonical form. The seeded identifiers hold digits only, so they cannot show the difference. The same identifiers in upper case, without hyphens, in braces, with a `urn:uuid:` prefix and with a space before or after are each 400 with `invalid`, at `lines[i].item_id` and at `lines[i].option_ids[j]`, and nothing is priced.
45. **A body over the limit, before the credential** (R4). C4, C5 and C7 with a body one byte over the limit and no cookie, and with a cookie that is not valid, are 400 at `body` with `too_large`, and not 401.
46. **Fifty cookies** (R4). One request to C7 that carries 50 session cookies of the longest name and value, with the path's own cookie first, in the middle and last, is answered 200 each time, by the path's own session.
47. **A location that stops being active while a request waits.** With the session's row held, a C4 is sent. The test waits, with a deadline and no fixed delay, until `pg_locks` shows that request waiting for the row. Then the location is made inactive and the row is released: the answer is 404 `not_found`, no quote is written, and `last_used_at` is what it was. Without the check after the lock, the answer would be 200 and the test fails.

## Failure scenarios

1. **A page sends its own price.** Refused. Criterion 5.
2. **Two carts with the same total are taken for one.** Criterion 9, steps 5 and 6.
3. **A delayed request from an old tab replaces a newer cart or a newer allergy answer.** `stale`, and nothing changes. Criteria 9, 11 and 14.
4. **An answer is lost and the same cart is sent again.** The same revision, and no second quote. Criterion 9, steps 2, 3 and 13.
5. **Two changes arrive together.** One after the other. Criterion 26.
6. **The menu, a price or the rate changes between two sends.** A new revision, never the old one returned as if nothing had happened. Criterion 9, steps 9, 12, 14 and 16.
7. **An item was archived, or sold out, after the menu was loaded.** A problem the customer can fix, and a quote priced provisionally. Never an error.
8. **A missing allergy answer is read as "no".** Criterion 15.
9. **A customer's name or number reaches a log.** Criterion 19.
10. **A session reaches another's cart, or another restaurant's menu.** Criteria 21 and 22.
11. **A cart large enough to overflow.** A quantity above 9999 is refused as invalid, so a customer cannot cause it. With a stored price that overflows, 500 with its failure line, and no quote. Never a wrong total.
12. **The page cannot read a cart's answer,** because the cross-origin headers were not extended to the new routes. Every automated answer would still be right. Criterion 43.
13. **A sender's own text comes back in an error, or reaches a log.** A field the contract does not name is reported by its parent's path only. Criteria 5 and 19.

## Feasibility checks

Codex runs these before implementing, in disposable copies with their own database, and removes them afterwards. A check that meets its stop condition stops the work and is reported.

| # | Check | Expected | Stop if |
|---|---|---|---|
| V1 | The preliminary request for PUT, sent with `curl` to a disposable copy of the route rule: asking for both headers, for one, for none and for a third. No browser: the browser is observed once, on the final candidate, by criterion 25 (R6) | 204 with exactly the headers of "The answer, exactly", and 404 for the third header | The rule cannot name a route's method and headers without restructuring what M1-06 built |
| V2 | A body that is not JSON, one of the wrong shape, one with an unknown field, and one sent as plain text, through M1-06's request layer. Then `1e999` and a whole number of 400 digits, to establish what the library does with each | 400 with the stated entry each time, and no failure line. Each literal of "A quantity, exactly" gives its stated answer with the approved JSON library and no added feature, `2.0`, `1e2`, `-0` and a number of twenty digits among them. The library refuses `1e999` and the 400-digit number as it parses, so each is `body` with `unreadable` | Any is answered 500, the layer needs a change this task does not name, a literal needs a library feature that is not approved, or the library takes `1e999` or the 400-digit number as a number. In the last case the owner decides their answer |
| V3 | A quote's problems, one with `alternatives` among them, and a line's options, written as text through a cast to `jsonb` and read back as text | The text read back differs from the text written, in its spacing or the order of its keys, and the parsed values are equal, field for field. The query check passes, with no new crate feature | SQLx's JSON feature is needed, or a value does not survive the round trip. The owner then decides |
| V4 | Two different carts on one session, as the application's role under the policy, with the session's row held by a second connection until `pg_locks` shows both requests waiting for it, and then released. Ten times, and then with two identical carts | Both requests are seen waiting every time, with no fixed delay. Then one new revision and one `stale`, and for identical carts one revision in both answers | A deadlock, two current quotes, a repeated revision, or the waiting cannot be seen. In the last case the owner decides between another technique and repeated runs |
| V5 | Pricing with the menu, the hours and the location read inside the transaction that holds the session's lock | Correct on the three seeded menus, with the time each request took recorded | It needs the menu read outside the transaction |
| V6 | The migration applied to a database that holds M1-06's sessions | Existing sessions keep working, with `not_answered` and version 0 | A session made before the migration is unusable after it |
| V7 | A pickup name of 60 code points and one of 61, of a character that takes four bytes in UTF-8, checked by the rule in Rust and by the column's check in a disposable database. Added on 2026-12-29 | Both agree: 60 is accepted and 61 is refused | They disagree, or either counts bytes or UTF-16 units |
| V8 | What the `uuid` crate already in the lock file parses: the canonical form, upper case, no hyphens, braces and a `urn:uuid:` prefix. Added on 2026-12-29 | The canonical form parses. What the library does with each of the others is listed. Requiring the canonical form takes one check of the text before parsing | It needs another crate or a crate feature |

## Required tests

- **Integration, with the database and the built program:** every worked example and table above, the authorization and isolation criteria, the grants and constraints, and the log.
- **Unit:** the equivalence of two carts and two snapshots, with a case for each value that can differ; the details' rule; the contact number and the name; the canonical form of an identifier; the 400 entries.
- **Concurrency:** criterion 26, by holding the session's row until both requests are seen waiting, with no fixed delay, and criteria 27 and 47.
- **In a browser, observed by the owner:** criterion 25, once, in both browsers, on the final candidate.
- **From M1-06's review:** criteria 45 and 46, as committed tests.
- **Inherited tests** keep their names and their assertions, but for the five named changes.

## Verification

The steps are those of `AGENTS.md`, "Development workflow", which the owner adopted on 2026-12-29. This task is the first to follow them.

- **While implementing,** Codex runs the feasibility checks, focused tests as it builds, and `make check` once before it hands off. It does not run the final verification.
- **The final verification, once,** by `$verify-task M1-23`, after Claude Code's static review has passed: on an exact export of the reviewed candidate, in a cleared environment with a disposable database, `make db-up`, `make migrate`, `make prepare` and `make check`. Then a session by hand with `curl`, sending both headers and keeping the cookie: C3, C4, C5 and C7. Its report gives the candidate's tree, the commands and their real output, the table of cases with each expected and actual value, the result of each feasibility check, each equivalent technique, the count of tests by program against the 147 and 60 inherited, and for every row whether it was run or reused.
- **Five kinds of evidence, kept apart in every report:** the inherited tests; the tests this task adds; the feasibility checks; the deliberate faults; and the owner's browser observation.
- **The gate is not run again** by the review, by the acceptance review or by the closure. The closure requires the implementation commit's tree to equal the verified tree. This task completes no plan checkpoint, so no independent gate is owed.
- **After a correction,** Codex runs focused regression tests and the checks the correction affects, Claude Code rechecks, and the final verification is run on the corrected candidate.
- **Evidence is used again only while what it depends on is unchanged,** by the rule in `AGENTS.md`. "Definition of done" names what each demonstration depends on. When the effect of a change is uncertain, the check is made again.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition:

- **No floating point on an amount** (R8). In the files this task changes, an amount, a quantity, a rate and a count are whole numbers from the request to the database and back. None is held in a floating-point type, converted from or to one, or used in floating-point arithmetic. A JSON number is taken as a whole number or refused. Claude Code's review checks this by searching those files. No tool and no dependency is added for it.
- **Each fault below is shown once,** in a disposable copy with that one change, to fail a named test, beside a passing control. None is committed. Each is owed by the final verification. Codex may show one earlier, while it implements, and then records it in its implementation record with the SHA-256 of every file it depends on.

| # | Fault | Where the change is made | Caught by criterion |
|---|---|---|---|
| 1 | An amount in the request used. | Reading the request | 5 |
| 2 | A constant tax rate in place of the location's. | `ordering` | 4 |
| 3 | The same revision returned whenever the totals are equal. | `ordering` | 9, steps 5 and 6 |
| 4 | The same revision returned whenever the lines sent are equal, without pricing again. | `ordering` | 9, steps 9 and 12 |
| 5 | A request built on an older revision allowed to replace the current one. | `ordering` | 9, step 7, and 11 |
| 6 | An identical retry given a new revision. | `ordering` | 9, steps 2, 3 and 13, and 10 |
| 7 | The session's row not locked before the quote is read: neither M1-06's `FOR UPDATE` nor its update of the last use, which locks the row too. Removing one of the two alone changes nothing. | `ordering` | 26 |
| 8 | The old revision left current beside the new one. | `ordering` | 10 and 29 |
| 9 | A stored line rewritten when the menu changes. | `ordering`, with the grant widened in the copy, because the database refuses it otherwise | 12 and 28 |
| 10 | C7 pricing the cart again. | `ordering` | 13 |
| 11 | A malformed cart answered 500. A cart that cannot be priced answered 200. | `ordering` and the handler | 1 |
| 12 | A line with a problem dropped from the quote. | `ordering` | 3, and 9, step 12 |
| 13 | A stale change of details saved. | `ordering` | 14, step 4 |
| 14 | The allergy answer defaulting to `no`. | `ordering`, or the column's default | 15 |
| 15 | The number stored as it was sent. The whole number returned. | `ordering` and the handler | 16 and 18 |
| 16 | A name or a number written to a log line. | The handler | 19 |
| 17 | The line limit not enforced. | Reading the request | 7 |
| 18 | The quantity setting ignored. | `ordering` | 8 |
| 19 | The current quote read by its location without its session, so that one session reads another's quote. | `ordering` | 21 |
| 20 | A preliminary request for PUT approved on the GET route. | `backend/src/http/cors.rs` | 24 |
| 21 | `Cache-Control: no-store` left off a cart's answer. | `backend/src/http.rs` | 1 |
| 22 | A quantity above the bound sent on to pricing. | Reading the request | 33 |
| 23 | `2.0` accepted as a quantity of two. | Reading the request | 33 |
| 24 | A change of details clearing a value that was not sent. | `ordering` | 38 |
| 25 | A change of the cart raising the details version. | `ordering` | 38 |
| 26 | A corrected allergy answer refused. One set back to not answered. | `ordering` | 37 |
| 27 | A new session given the ended session's details. | `ordering` | 40 |
| 28 | The name of a field the contract does not have returned in the error | Reading the request | 5 |
| 29 | The credentials header left off a cart's or a details' answer | `backend/src/http/cors.rs` | 43 |

**What each demonstration depends on.**

- **A fault** depends on the source file it changes, on the test file that catches it, and on the inputs that all of them share: this task's migration, `db/schema.sql`, `backend/.sqlx/`, `backend/Cargo.toml`, `backend/Cargo.lock`, `backend/src/pricing.rs`, `backend/src/menu/`, `backend/src/config.rs`, the seed files under `dev/` and `backend/tests/support/`. "Reading the request" and "the handler" are the session group's files under `backend/src/http/`. A correction that changes none of a fault's files leaves its record usable. One that changes a shared input means every fault is shown again.
- **The browser observation of criterion 25** depends on `backend/src/http/cors.rs`, the session group's files under `backend/src/http/`, `backend/src/http.rs`, `backend/src/config.rs`, `backend/examples/development.rs` and `dev/local.sh`: on the cookie, the cross-origin headers and the preliminary answer staying as they were observed. A change to any of them after the observation means the owner observes again, or accepts the limit by name.
- **A feasibility check** is made before implementing and is not repeated, unless the library or the file it examined changes.

## Pending after this task

- **M1-08** adds confirmation, the quote's other statuses, `locked`, and the allergy disclosed after acceptance. It prices the cart again and compares it by this task's equivalence.
- **M1-10** has the page send the cart and the details, and decides how a provisional total is shown.
- **M1-15 and M1-16** call the same functions for the telephone. M1-16 applies the same bounds to what a caller's cart may carry, by the owner's decision of 2026-12-28: 9999 as the largest quantity, and the same answer for a value that cannot be represented.
- **The menu and tax editors of M2** enforce the two supported values when a price or a rate first becomes editable, as the owner approved on 2026-12-28: 100,000,000 cents for an item's base price with every option attached to it, and 100,000 for the rate. The owner decided on 2026-12-26 that the rate has no upper bound in M1, and nothing here changes that.
- **[M1-24](M1-24-customer-data-retention-and-deletion.md)** removes ended sessions, their quotes and the details they hold. Superseded quotes are kept until then: every changed cart writes a quote and its lines, and one address at the session limit could write about 86,000 in a day. That is recorded in M1-24 for its own review, and nothing is built for it here.
- **M1-22** follows this task. Its baseline is what `main` holds then.
- **At closure,** Claude Code adds to the interface design the rule for a field the contract does not name, and to the README the two setting names.

## How this task moves

It is Approved. The owner accepted its values on 2026-12-28, decided the points of its pre-implementation review on 2026-12-29, and approved it as a task that day. M1-06 is merged.

It follows the thirteen steps of `AGENTS.md`, "Development workflow". Codex checks feasibility and implements on the branch above, with focused checks and `make check` once, and reviews its own work statically. Claude Code reviews it statically with its independent reviewer, Codex corrects what is required, and Claude Code rechecks. Codex then runs the one final runtime verification, the owner makes the browser observation of criterion 25, and Claude Code's acceptance review validates the evidence. One message from the owner accepts the task and authorizes its closure. Claude Code commits the verified candidate, documents it, pushes the task branch and opens one pull request. The owner merges it by hand in GitHub, and Claude Code then verifies the merge and brings local `main` up to date.

## Carried from M1-06's closure, on 2026-12-29

For this task's pre-implementation review, which ran on 2026-12-29. Nothing here changed its scope.

- **The baseline.** `main` holds 147 backend and 60 frontend tests, 207 in all, once it holds M1-06.
- **How a 400 names its fields, as M1-06 built it.** A handler answers with `validation_failed` in `backend/src/http.rs` and its own list of entries, each a field path and a reason code held as text, and the request layer carries the list into the error. This task adds entries and does not change the type. An entry holds a path and a short code only: never a sentence, and never a value a customer sent. Nothing in the type enforces that, so this task's review checks it. The review did, and decision R3 follows from it.
- **The session group, as built.** One handler serves both of M1-06's routes, and tells them apart by the method. The preliminary-request rule knows those two routes. The routes that take PUT need both opened up, which "Files this task may change" allows.
- **Deferred to this task by the owner, from M1-06's review (O3).** Two behaviours are correct and have no committed test: a body over the limit is answered 400 before the credential is looked at on the session's read, and one request may carry 50 session cookies of the longest name and value. Both were shown live when M1-06 was verified. This task changes the same handler. **Decided on 2026-12-29 (R4): both are tested here,** by criteria 45 and 46.

## Completion

**Completed, and accepted by the owner, on 2026-12-30,** on the acceptance review's verdict, "ready with minor issues". This section records the outcome. When the task was closed, the text above this section was changed in two places only: the status line and the branch's row. This is the first task closed under the workflow of `AGENTS.md` as amended on 2026-12-29: one runtime verification, tied to a Git tree, and no gate at closure.

- **Specification commit:** `6354d62654ec17738f3ed7cae3c2f861ca684412`, "docs: approve M1-23 cart management and customer details". It was local on `main` and is published with this task's branch.
- **Implementation commit:** `f2f2cdb111ec8316af2ef91e6087e9f6812c0696`, "feat(ordering): add cart management and customer details (M1-23)", on the branch above. Thirty paths: twelve changed and eighteen new. Its tree is `c843ef8505b17fd6748887d6da4977f6c8518287`, which is the tree that was reviewed, verified and accepted, and its parent is the specification commit.
- **What was built.**
  - **C4,** `PUT /api/v1/o/{code}/session/cart`. `backend/src/ordering/cart.rs` reads the location, the hours and the menu in the request's transaction, after the session's lock, prices the cart with `pricing::price`, and decides by "The cart's revisions": equivalent, new, or stale. Equivalence is the equality of the whole priced snapshot, with the stored problems and options parsed and compared as values.
  - **C5,** `PUT /api/v1/o/{code}/session/details`. `backend/src/ordering/details.rs` holds the rule on `details_version`, the name's and the number's rules, and the two times.
  - **C7 and a resumed C3** return the current quote as stored, its problems and the details.
  - **Reading a body** is in `backend/src/http/changes.rs`: sent as JSON, the contract's field order, the canonical identifier, the bound of 9999, and a field the contract does not name reported at its parent's path. Only a path the contract names can leave that file in an error.
  - **The session group.** One handler in `backend/src/http/sessions.rs` serves all four routes. The two PUT routes are added to the preliminary-request rule and the credentials header in `backend/src/http/cors.rs`, and to `Cache-Control: no-store` in `backend/src/http.rs`.
  - **The database.** Migration `202612300001_cart.sql` adds seven columns to `ordering_session`, and the tables `quote` and `quote_line` with row-level security, the unique rules and the grants of "Database changes". No delete is granted.
  - **Two settings,** `CART_MAX_LINES` and `CART_LINE_MAX_QUANTITY`, in the configuration, the example settings, the script's list and the tooling test's list.
  - No new crate or crate feature, nothing in `backend/src/pricing.rs` or `backend/src/menu/`, no seed change, nothing under `frontend/`, and no workflow.
- **Independent review:** Claude Code's static review with the `architecture-reviewer`, finished on 2026-12-30. Its verdict was PASS WITH MINOR ISSUES: no required finding, so nothing was corrected and no recheck was needed. Of the 60 rows of its table, 58 were supported by inspection and two needed a run, criteria 25 and 31. One optional finding, O1, is below. The review found that Codex's one gate while implementing, with 168 backend tests, predated the last change to `backend/tests/foundation/carts/quotes.rs`, which added one test. The final verification ran on the reviewed tree and supersedes it.
- **Runtime verification by Codex, once,** on 2026-12-30 from 16:41 to 16:55 UTC, on an exact export of the candidate tree, with an empty home folder, a build from nothing, offline, and a database project of its own.
  - **All 47 acceptance criteria, the 13 failure scenarios, the 8 feasibility checks and the 29 deliberate faults were supported. Every one was run, and none was reused.**
  - **The gate,** `make db-up`, `make migrate`, `make prepare` and `make check`, passed once, with 169 backend tests (49 in the library, 8 development, 72 foundation, 13 isolation, 16 menu and 11 tooling) and 60 frontend tests, none failed, ignored, skipped or filtered.
  - **All 207 inherited tests are present by name,** with no assertion changed but the five named. Twenty-two are new: five unit tests and seventeen in `backend/tests/foundation/carts/`.
  - **By hand, with `curl`,** at each of the three seeded locations: C3 201, C4 200 `priced`, C5 200 `saved`, and C7 200 with both.
  - **A session made under M1-06's schema** kept its link after this task's migration, with `not_answered` and version 0.
  - **Each fault** failed its named test in a disposable copy, and the restored files then passed all seventeen of the task's integration tests.
  - After each `make` command all 200 exported files were byte for byte the same, the schema snapshot and the query metadata among them.
- **Criterion 25, observed by the owner on 2026-12-30,** in Chrome and in Safari on macOS, on the candidate with `make dev` and the trusted local HTTPS: from port 5173 a session was started with 201, the cart was answered 200 `priced` and the details 200 `saved`, each after the browser's own preliminary request, and from port 5174 the read was blocked. The owner confirmed it in the acceptance.
- **Acceptance review by Claude Code, on 2026-12-30.** It validated the evidence and ran nothing. The identity script built the same candidate tree from the checkout as the runtime report records, and the report's review digest was the digest of the review on disk.
- **No gate at closure.** The staged index and then the implementation commit were each required to have the candidate tree, and did. This task completes no plan checkpoint.
- **Failures and retries, none of them a fault of the product.**
  - The first series of faults stopped in the test harness, because the disposable copies lacked the generated private settings. Those runs are excluded, and the series was run again after the restored suite passed.
  - Fault 16's first attempt passed, because the injected line used a logging target the capture does not record. With the operational target the log assertion failed as intended.
  - The last request of check V2 was answered 429: the series had sent 61 requests in the limiter's window of 60. After a restart with the same settings it was answered 400 at `body` with `unreadable`, as the gate also shows.
  - The first variants of faults 1 and 3 failed another assertion than the named one. A second, narrower variant of each failed the named criterion.
- **The owner's decisions at acceptance, on 2026-12-30.**
  - **The candidate tree is accepted,** and one message authorized the closure: both commits, the two deferral notes, the push of the task branch and one pull request.
  - **Criterion 25 is confirmed by the owner,** as above.
  - **The four recorded limits are accepted.** They are under "Limitations" below.
  - **O1 is deferred to M1-08,** and a reminder about the allergy answer's values goes to M1-16, as the table below has them.
  - **The regression baseline for later tasks** is 169 backend and 60 frontend tests, 229 in all. Criterion 31 above names the 147 and 60 that this task inherited.
- **Limitations.**
  - Criterion 25 was observed by a slightly different method than the implementation record gave: the page on port 5173 imported a probe script served from port 5174, where the record had the script pasted into the console. The requests still came from the page's own origin, and the API's policy was unchanged.
  - The server's log cannot say which browser sent each API request. That both browsers behaved as required rests on the owner's confirmation.
  - Faults 8, 15a and 26b were caught by the database's own refusal, answered 500, and not by a direct assertion. Each still failed for its intended reason.
  - Codex's gate while implementing covered 29 of the 30 files and is superseded by the final verification.
  - Beside those four: verified on macOS, on the founder's computer, only.
- **Publication.** On 2026-12-30 the owner authorized pushing this branch, with the specification commit beneath it, and opening one pull request into `main`. The task is published on its branch by that pull request, and the owner merges it in GitHub.

### Deferred, and when each returns

By the owner's decision of 2026-12-30. Neither blocks this task.

| Item | What it is | Returns |
|---|---|---|
| O1 | The order in which a cart's defects are reported is right, and is tested for one pair only. No test sends a cart with a defective line together with a field the contract does not name, on that line, on an earlier line or on the root, or more lines than the limit together with a defective line. The unit test `contract_order` covers C5's reader only | M1-08, when it next changes the reading of a request body |
| The allergy answer's values | `no`, `yes` and `uncertain` are checked where the HTTP body is read, in `backend/src/http/changes.rs`. `ordering::details::save` takes the value it is given, and the database's check is the only guard behind it | M1-16, at its pre-implementation review, which gives the voice operation its own check |

### What later tasks rely on

- **The functions know nothing of HTTP.** `ordering::cart::replace` and `ordering::cart::current`, and `ordering::details::save` and `ordering::details::read`, take values and return outcomes. They run inside the caller's transaction, after the session's row is locked.
- **The bounds are applied where the body is read,** not in those functions: the 9999 quantity, the number of lines, the canonical identifier and the allergy answer's values. A new caller applies its own, as "Pending after this task" has it for M1-16.
- **Equivalence** is the equality of the whole priced snapshot. M1-08 compares by it.
- **`ordering::cart::current` locks the current quote's row,** for a read as for a change. The order of locks stays the session, then the quote.
- **A new route with a body** extends `backend/src/http/changes.rs` and the preliminary-request rule. An entry of a 400 holds a path the contract names and a reason code, and never a sender's text.
- **Two settings** joined the list a development command accepts, which makes twenty-three.
- **The helper `check`** in `backend/tests/foundation/carts.rs` asserts `no-store`, the cross-origin headers and the absence of the private markers on every answer a test receives.
- **Superseded quotes are never removed here.** M1-24 removes them.
