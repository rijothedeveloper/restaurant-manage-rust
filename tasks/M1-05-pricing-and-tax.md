# M1-05: Pricing and tax

Status: Completed. Accepted by the owner on 2026-12-28. It was approved by the owner on 2026-12-26 and implemented by Codex within this scope. "Completion", at the end, records the outcome. Independently reviewed on 2026-12-26, against M1-03 and M1-04 as merged, and rewritten with the owner's decisions of that day.

| | |
|---|---|
| Depends on | M1-03, completed and merged into `main` on 2026-12-24 |
| Owner's decisions | P-8 approved on 2026-12-26 for the parts this task uses, with decisions 2, 3 and 5 below. P-10 approved. P-12 approved provisionally, and extended by decisions 3 and 6. Recorded in the plan's sections 12 and 13 |
| Checkpoint | None |
| Branch | `task/M1-05-pricing-and-tax` |
| Estimate | Founder 6 hours. Codex 4 to 6 hours of working time. Review about 2 hours, more for a correction round. The founder's hours already include approving the task and reading the review. Codex's and the review's time are not founder hours and are not added |

## Objective

Calculate what a cart costs, in one place, in whole cents, so that the web page, the telephone and the accepted order can never disagree. The backend is the only authority for an amount.

For a restaurant, this is the difference between a total the customer was told and the total the kitchen's own till would ring up. For a customer, it is one price, whichever way they order.

## References

- [data design](../docs/database/domain-and-data-design.md): section 2 "Money, percentages and rounding"; section 4 for modifiers, sizes (D-9) and an item that cannot be ordered
- [interface design](../docs/api/interface-design.md): section 1 "Errors"; section 2, C4 and "Fixed for pricing"
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2 for tax, the kinds of cart problem and the most of one item; section 13, "M1-05 reviewed on 2026-12-26"
- `AGENTS.md`: "Financial correctness"
- [delivery plan](../docs/product/mvp-scope-and-delivery-plan.md): release matrix B2, B3
- The merged code this task builds on: `backend/src/menu/mod.rs`, `backend/src/menu/hours.rs`, `backend/src/http/ordering.rs`

## The owner's decisions

Decided on 2026-12-26, after the independent review. The plan's section 13 records the review. The owner approved this task the same day, with the corrections, the feasibility checks, the estimate, the permitted files and the deferrals below.

| # | Subject | Decision |
|---|---|---|
| 1 | P-8 for this task | Approved: the kinds of cart problem as amended by decisions 2, 3 and 5, and 50 as the most of one item on a cart line |
| 2 | A quantity below one | Malformed: 400 on the web and `invalid` by telephone, as the interface design's own example shows. A quantity above the most is the problem `quantity`, and the line is priced as it was sent |
| 3 | An item or an option that is no longer offered | Two new kinds. `unavailable` for an item that cannot be ordered, with alternatives. `option_unavailable` for a chosen option that is archived, naming the group. `sold_out` keeps its plain meaning. `choice_required` is never given for a choice that cannot be made |
| 4 | Where the rule lives | The rule for whether an item can be ordered moves into `menu`, as one pure function. The public menu and pricing both call it. The public menu's behaviour and every existing assertion are unchanged |
| 5 | An option sent twice in one line | Malformed |
| 6 | Alternatives | An item marked as needing staff is never offered as an alternative |
| 7 | Estimate | Codex 4 to 6 hours and about 2 hours of review. The founder's 6 hours stay |
| 8 | Unchecked arithmetic | A lint against it is included if feasibility check V5 proves it practical with no allowance and no unrelated change |
| 9 | The taxable subtotal | It is part of the result |
| 10 | An upper bound on the tax rate | Deferred to M2, with the tax setting's editor. This task rejects a negative value and checks every step |
| 11 | An empty cart | P-10 stands. An empty cart is valid: no lines, a subtotal, a taxable subtotal, a tax and a total of zero, and no problem. It cannot be confirmed, which M1-08 checks for itself |
| 12 | Provisional pricing | Approved exactly as "A cart with a problem is priced provisionally" states it. How the page presents a provisional total is for M1-10's review |
| 13 | Latitude | Acceptance criteria, financial rules, security boundaries and stop conditions are fixed. So are the names of the kinds, the reasons and the field paths below, because other tasks and the interface read them. Rust names, the shape of the types and how the tests are organised are Codex's to choose. Equivalent implementation and test techniques are allowed, and each is reported |

**The tax policy is unchanged.** Whole cents. Tax is added to the selling price. One rate for a location. An option is taxed as its item is. Tax is rounded half up, once, on the order's taxable subtotal. Every step of the calculation is checked. No floating point.

## Scope

### The function

Module `pricing`: one function, with no other entry point.

**It takes:**

| Input | What it is |
|---|---|
| The cart | An ordered list of lines. Each line is an item identifier, a quantity as a signed 64-bit whole number, and a list of option identifiers. A line carries no amount of any kind |
| The menu | What `menu::whole_menu` returns for the location, with everything it keeps: archived categories, items and options, and sold-out marks |
| The business day | A date, as `menu::availability` gives it for the moment the caller read |
| The tax rate | A whole number of thousandths of a percent. 9.375% is 9375 |
| The most of one item on a line | A whole number of at least one. The caller passes 50 |

**It returns exactly one of three results:**

1. **Priced.** The lines, the subtotal, the taxable subtotal, the tax, the total and the list of problems.
2. **Malformed.** One field path and one reason. Nothing is priced.
3. **Cannot be priced.** One reason. Nothing is priced.

The function is pure. It reads no database, no clock, no setting and no environment. It makes no request, and knows nothing of HTTP, JSON, the telephone, a payment or a channel. The same inputs give an equal result every time, and the priced result can be compared for equality, which M1-06 and M1-08 need.

It may use `menu`'s types and `menu`'s pure rules. It calls nothing else.

### Malformed

A cart is malformed when a line could not have come from this location's menu. The whole cart is refused. The lines are examined in order, and within a line in the order of the table. The first defect found is the one reported.

| Defect | Field path | Reason |
|---|---|---|
| A quantity below one | `lines[i].quantity` | `below_one` |
| An item that is not in the menu supplied | `lines[i].item_id` | `unknown` |
| An option that is not an option of one of this item's groups | `lines[i].option_ids[j]` | `unknown` |
| An option that appeared earlier in the same line | `lines[i].option_ids[j]`, the later place | `repeated` |

- `i` and `j` count from zero, as the interface design's example does.
- An item or an option of another location, or of another restaurant, is not in the menu supplied. It is refused exactly as an identifier that never existed is, so nothing reveals that it exists elsewhere.
- An archived item, an item in an archived category and an archived option are in the menu supplied. They are not malformed. They are problems, below.
- An option of a group that two items share belongs to each of those items.
- **An empty cart is not malformed.** It is priced: no lines, zero for every amount, and no problem. It cannot be confirmed, which M1-08 enforces with `incomplete` (P-10). A customer who removes their last line must be able to send it.
- **A path without a line number.** Every defect this function finds is inside a line, so every path it returns names one. The path's form is the interface design's, and a defect of the cart as a whole is written `lines`, with no number. The only such defects are a missing or unreadable list, and they are found by the task that reads the request, M1-06, before pricing is called.
- The receiving tasks answer a malformed cart: 400 with `validation_failed` on the web (M1-06), and the outcome `invalid` by telephone (M1-16). Neither adds a rule of its own.

### Cannot be priced

| Reason | When |
|---|---|
| `invalid_input` | A negative rate. A most-of-one-item below one. A negative base price or addition on an item or option that a line uses |
| `overflow` | Any step whose exact result does not fit in a signed 64-bit whole number |

The database's constraints prevent the first three, so they mean a fault, never a customer's mistake. The result is an error value. It is never a panic, a wrapped number, a saturated number or a total. The receiving task answers it as an unexpected failure.

A malformed cart is found before anything is calculated, so it is reported in preference to this.

### Prices

- **One unit of a line** costs the item's base price, plus the stored addition (`price_added_cents`) of each option the line sent.
- **A size is an option like any other in this calculation.** Its stored addition is added once. `size_price_cents` on the menu's types is the full price for display, and already includes the base price. Pricing never reads it.
- **A line's total** is the unit price times the quantity.
- **The subtotal** is the sum of the line totals.
- **The taxable subtotal** is the sum of the line totals of the items marked taxable. An option adds to its item's line, so it is taxed exactly as its item is.
- **The tax** is the taxable subtotal times the rate, plus 50000, divided by 100000, keeping the whole part. That is half up to the cent, for amounts that are never negative. It is calculated once, for the order.
- **The total** is the subtotal plus the tax.
- **Every addition and multiplication is checked.** A wider whole-number type may hold the product of the taxable subtotal and the rate, and the result is then shown to fit. Nothing wraps, saturates or panics.

### What a priced line carries

- The item's identifier, its name, the quantity, its base price, whether it is taxable, the unit price and the line total.
- Each chosen option's identifier, name and stored addition. They are listed in the menu's order: the item's groups in their order, and each group's options in theirs. The order the request named them in changes nothing.
- The base price plus the listed additions equals the unit price.

This is the snapshot M1-06 stores on a quote line and M1-08 copies to an order line.

### Whether an item can be ordered

One pure rule, in `menu`:

> An item can be ordered when its category is not archived, the item is not archived, and every group whose least is one or more has at least that many options that are not archived.

It is the rule the public menu already applies, which M1-03 built inside `backend/src/http/ordering.rs`. This task moves it into `menu`, and `visible` and `public_item` call it. What the public menu shows does not change, and no existing assertion changes. This takes up the filter half of M1-03's deferred finding O1. The read of the current moment stays where it is.

### Problems

A priced result lists what stops the cart being ordered as it is.

| Kind | Who must act | Exactly when | Carries |
|---|---|---|---|
| `unavailable` | The customer | The line's item cannot be ordered, by the rule above | The line, and alternatives |
| `sold_out` | The customer | The item can be ordered, and `menu::sold_out` is true for it on the business day | The line, and alternatives |
| `option_unavailable` | The customer | The line has neither problem above, and a chosen option is archived | The line, the group and the option |
| `choice_required` | The customer | The line has neither item problem, and it sent fewer options of a group than the group's least | The line and the group |
| `too_many_options` | The customer | The line has neither item problem, and it sent more options of a group than the group's most | The line and the group |
| `quantity` | The customer | The line has neither item problem, and its quantity is above the most of one item | The line |
| `needs_staff` | Staff | The line has neither item problem, and its item is marked as needing staff | The line |

**Precedence, for one line.**

1. `unavailable`, when it applies, is the line's only problem.
2. Otherwise `sold_out`, when it applies, is the line's only problem.
3. Otherwise, for each of the item's groups in their order: one `option_unavailable` for each archived option chosen, in the group's order, and then `choice_required` or `too_many_options` for that group.
4. Then `quantity`.
5. Then `needs_staff`.

**Across lines,** problems are listed by line, in the cart's order, and within a line in the order above. The same inputs always give the same list.

**Counting.** The options a line sent for a group are counted as sent, whether archived or not. An archived one is reported by `option_unavailable` and is never removed from the count.

**`choice_required` always means a choice exists.** An item with a required group that has too few options left is `unavailable`, by step 1, and its groups are not examined.

**The large-order limit is not a pricing problem.** M1-08 compares the total with the location's automatic acceptance limit. This function is not given it.

**Alternatives** (P-12, with decisions 3 and 6). Up to three items of the same category, in the menu's order, each of which can be ordered, is not sold out on the business day, is not marked as needing staff, and is not the item itself. Each is an item identifier and a name. The list may be empty. It is empty when the category is archived.

### A cart with a problem is priced provisionally

- **Every line is kept and priced exactly as it was sent.** Its unit price is the base price plus the stored addition of every option it sent, an archived one included. Its total is that times the quantity it sent, a quantity above the most included.
- **Nothing is substituted and nothing is assumed.** A line with no size is priced with no size's addition. No option is replaced by another, no default is chosen, and no line or option is dropped.
- **The subtotal, the taxable subtotal, the tax and the total include every line,** including a line whose item is `unavailable` or `sold_out`. The identities in the criteria hold for every priced result.
- **Such amounts are provisional.** They describe the cart as sent, and they may be a price nobody could pay: Vegetable Biryani with no portion is 999, and its cheapest portion is 1099. A quote with a problem the customer must change cannot be confirmed, and M1-08 answers `incomplete`. A quote with only `needs_staff` is priced finally, and confirming it gives `needs_staff`.
- The result needs no separate mark for this. The list of problems says it.

### Quantity

- The most of one item applies to a line. A line of 50 has no `quantity` problem. A line of 51 has one, and is priced at 51.
- Two lines of 30 of the same item each satisfy the rule. The order-wide safeguard is M1-08's automatic acceptance limit, and it is preserved there.

### Lints

- No floating-point type, literal, cast or operation appears in the module, and the lint step of `make check` fails when one is added. Feasibility check V1 proves the mechanism.
- A lint against unchecked arithmetic in the module, if V5 proves it practical (decision 8).

## Files this task may change

| File | Change |
|---|---|
| `backend/src/pricing.rs`, or a `backend/src/pricing/` folder | New. The module and its unit tests |
| `backend/src/lib.rs` | One line that declares the module |
| `backend/src/menu/mod.rs` | The one rule for whether an item can be ordered. Nothing else in the file changes |
| `backend/src/http/ordering.rs` | `visible` and `public_item` call the rule in place of their own conditions. Their output is unchanged, and the file's unit tests are unchanged |
| `backend/tests/menu/pricing.rs` | New. The tests over the seeded menu |
| `backend/tests/menu.rs` | One declaration of the new test module, with its path attribute. Nothing else changes |
| `backend/clippy.toml` | New, only if V1 shows that it is needed |

Nothing else changes. In particular: no migration, no change to `db/schema.sql`, no change under `backend/.sqlx/`, no seed change, no change to `backend/Cargo.toml` or `backend/Cargo.lock`, no change to `dev/local.sh` or the `Makefile`, nothing under `frontend/`, and no change to any other test or support file.

## Out of scope

- Storing a quote, reading the location's tax rate and method, the named setting for the most of one item, a limit on the number of lines, and answering a malformed cart over HTTP. These are M1-06.
- Pricing a cart again at confirmation, the automatic acceptance limit, and keeping the accepted amounts. These are M1-08.
- The telephone's `invalid` outcome. That is M1-16.
- Discounts, tips, fees, more than one tax rate, tax-inclusive pricing, a second rounding method, and an upper bound on the rate.
- Any display text for an amount. The receiving tasks format it.

## Database changes

None.

## Interface

None over HTTP. The names of the kinds, the reasons and the field paths above are what M1-06 and M1-16 send, and are fixed.

## Acceptance criteria

**The contract**

1. The function takes exactly the five inputs above and returns exactly one of the three results.
2. The same inputs give an equal priced result, and the options named in a different order give an equal result.
3. The module has no database, clock, setting, request, HTTP or JSON dependency, and no `async` function.

**Prices**

4. Every row of "Unit prices" below gives its literal amount.
5. A size's addition is counted once: Masala Dosa, Large is 1199 and never 2098. Vegetable Biryani, Regular is 1099 and never 999.
6. A line's total is its unit price times its quantity, shown at quantities of 1, 2, 3, 50 and 51.
7. An item with a base price of zero, and an option with an addition of zero, are priced with no special case.
8. Each priced line carries what "What a priced line carries" lists, with its options in the menu's order.

**Tax**

9. Every row of "Tax and totals" below gives its literal taxable subtotal, tax and total.
10. A non-taxable item adds nothing to the taxable subtotal, and neither does a paid option on it.
11. A rate of zero gives a tax of zero.
12. The same items as one line of two, and as two lines of one, give the same tax and total.
13. For every priced result in the tests, the subtotal equals the sum of the line totals, the taxable subtotal equals the sum of the taxable lines' totals, and the total equals the subtotal plus the tax. These identities are checked beside the literal amounts, never in place of them.

**Problems**

14. Each kind is produced by exactly its condition, and each is shown beside a cart that does not produce it.
15. An item with a required group that has too few options left is `unavailable`, with and without an option sent, and is never `choice_required`.
16. An archived item, and an item in an archived category, are `unavailable`.
17. An archived option chosen on an item that can be ordered is `option_unavailable` for its group, and the line has no `choice_required` for that group when the count is met.
18. A sold-out mark for business day D is `sold_out` on D and is no problem on D + 1. A mark of sold out until restored is `sold_out` on every day.
19. An item-level problem is its line's only problem.
20. A line with several defects lists them in the stated order, and two lines list theirs in the cart's order.
21. Alternatives are at most three, in the menu's order, and never include the item itself, an item that cannot be ordered, an item sold out that day, or an item marked as needing staff. An archived category gives none.
22. A cart with a problem is priced with every line kept as sent, with the amounts in "Provisional amounts" below.
23. A line of 50 has no `quantity` problem. A line of 51 has one and is priced at 51. Two lines of 30 have none.
24. `needs_staff` is produced exactly when the item is marked, and the line is priced.

**Malformed**

25. Each row of the malformed table gives its field path and reason, and nothing is priced.
26. A quantity of zero and a quantity of -3 are both malformed.
27. An item of the same restaurant's other location, an item of another restaurant, and an identifier that never existed give the same result.
28. With several defects, the first by line, and then by the table's order, is the one reported.
29. An empty cart is priced, by a test of its own: the result is priced and not malformed, with no lines, a subtotal of 0, a taxable subtotal of 0, a tax of 0, a total of 0 and no problem. It is shown at a rate of zero and at a rate of 9375.

**Arithmetic**

30. Each of the six steps returns `overflow` as a value when its exact result does not fit: the unit price, the line total, the subtotal, the taxable subtotal, the tax's product with its rounding term, and the total. No test uses an expected panic.
31. A negative rate, a negative price or addition in use, and a most-of-one-item below one each return `invalid_input`.
32. No floating-point type, literal, cast or operation is in the module, and the lint step fails when one is added.

**Earlier work**

33. All 98 backend tests and all 59 frontend tests that pass on `main` are present by name and pass, with no assertion changed.
34. The public menu's answers are byte for byte what they were: `exact_contract_examples` and `only_satisfiable_groups` pass unchanged.
35. `db/schema.sql` and the files under `backend/.sqlx/` are unchanged after `make check`.

## Expected values

Every amount here is a literal in a test. No expected value is calculated by the function under test, by another production function, or by a copy of its formula. The rate in each case is the literal shown. Reading a location's rate is M1-06's.

### Unit prices, from the seeded menu

| Selection | Calculation | Cents |
|---|---|---|
| Masala Dosa, Large, Paneer, Hot, Extra sambar, Ghee | 899 + 300 + 150 + 0 + 100 + 75 | 1524 |
| Masala Dosa, Regular, Potato, Mild | 899 + 0 + 0 + 0 | 899 |
| Masala Dosa, Regular, Paneer, Mild | 899 + 0 + 150 + 0 | 1049 |
| Mango Lassi, Large | 399 + 150 | 549 |
| Plain Dosa | 749, with `sold_out`, and Masala Dosa as its only alternative | 749 |
| Vegetable Biryani, Large | 999 + 400 | 1399 |
| Vegetable Biryani, Regular | 999 + 100 | 1099 |
| Idli, with Tomato chutney | 499 + 50 | 549 |
| Vada, with Tomato chutney, from the group it shares with Idli | 399 + 50 | 449 |

### Tax and totals

| Case | Rate | Cart | Subtotal | Taxable | Tax | Total |
|---|---|---|---|---|---|---|
| Fully taxable | 8000 | 1 Masala Dosa at 1524 | 1524 | 1524 | 122 | 1646 |
| Quantities and options | 8000 | 2 Masala Dosa at 1049, 1 Mango Lassi Large | 2647 | 2647 | 212 | 2859 |
| Fully non-taxable | 9375 | 3 Bottled Water | 450 | 0 | 0 | 450 |
| Mixed | 9375 | 2 Idli with Tomato chutney, 1 Bottled Water | 1248 | 1098 | 103 | 1351 |
| Mixed, one of each | 9375 | 1 Idli, 1 Bottled Water | 649 | 499 | 47 | 696 |
| Fractional rate | 8250 | Vegetable Biryani Large, Kulfi | 1748 | 1748 | 144 | 1892 |
| Zero rate | 0 | 1 Masala Dosa at 1524 | 1524 | 1524 | 0 | 1524 |
| Just below a half cent | 9375 | A constructed item at 1647 | 1647 | 1647 | 154 | 1801 |
| Exactly a half cent | 9375 | Palak Paneer, Salt Lassi | 1648 | 1648 | 155 | 1803 |
| Just above a half cent | 9375 | A constructed item at 1649 | 1649 | 1649 | 155 | 1804 |
| Small, just below | 9375 | A constructed item at 47 | 47 | 47 | 4 | 51 |
| Small, exactly a half | 9375 | A constructed item at 48 | 48 | 48 | 5 | 53 |
| Small, just above | 9375 | A constructed item at 49 | 49 | 49 | 5 | 54 |
| Rounding by line would differ | 9375 | Chana Masala, Lemon Rice | 1698 | 1698 | 159 | 1857 |
| One line of two | 9375 | 2 Filter Coffee on one line | 698 | 698 | 65 | 763 |
| Two lines of one | 9375 | Filter Coffee twice, on two lines | 698 | 698 | 65 | 763 |
| Two of an item | 9375 | 2 Vada | 798 | 798 | 75 | 873 |
| Three of an item | 9375 | 3 Filter Coffee | 1047 | 1047 | 98 | 1145 |
| A line at the most | 9375 | 50 Filter Coffee | 17450 | 17450 | 1636 | 19086 |
| A line above the most | 9375 | 51 Filter Coffee, with `quantity` | 17799 | 17799 | 1669 | 19468 |
| Two lines of 30 | 9375 | 30 Filter Coffee, twice | 20940 | 20940 | 1963 | 22903 |
| A paid option on a non-taxable item | 9375 | A constructed non-taxable item at 150 with an option adding 50 | 200 | 0 | 0 | 200 |

Why these discriminate: at 1648 and at 48 the exact tax ends in a half cent whose lower cent is even, so truncation and half-to-even both give one cent less. Rounding by line gives 160 for Chana Masala with Lemon Rice, 66 for the coffee on two lines and 74 for two Vada. Rounding by unit gives 99 for three coffees. Taxing the water gives 61 in the fifth row.

### Provisional amounts

| Cart, at the cafe's menu and a rate of 8000 unless stated | Line total | Problems, in order |
|---|---|---|
| Masala Dosa with Potato and Mild, and no size | 899 | `choice_required` for Size |
| Masala Dosa with Regular, Large, Potato and Mild | 1199 | `too_many_options` for Size |
| Masala Dosa with Family, Potato and Mild. Family is archived | 1599 | `option_unavailable` for Size, naming Family. No `choice_required` |
| Masala Chai with Jaggery. Jaggery is archived, and its group is optional | 274 | `option_unavailable` for Sweetener |
| Mini Dosa with nothing chosen. Both its sizes are archived | 499 | `unavailable`, with Masala Dosa as its only alternative. No `choice_required` |
| Mini Dosa with Single, an archived size | 499 | `unavailable` alone, with the same alternative |
| Rava Dosa. Its required Batter group has no option left | 949 | `unavailable` alone, with the same alternative |
| Paper Dosa, an archived item | 799 | `unavailable`, with Masala Dosa as its only alternative |
| Pumpkin Halwa, in the archived Seasonal category | 599 | `unavailable`, with no alternative |
| Plain Dosa, sold out until restored | 749 | `sold_out`, with Masala Dosa as its only alternative |
| Vegetable Biryani with no portion, at the night-owl menu and a rate of 8250 | 999 | `choice_required` for Portion |
| Wedding Tea, at the all-hours menu and a rate of 9375. It needs staff | 249 | `needs_staff` alone |

Each line total is also its cart's subtotal, and the tax and total follow from the rule: for example 1599 gives a tax of 128 and a total of 1727.

### Malformed, over the seeded menu

Priced against the cafe's menu:

| Line | Result |
|---|---|
| Appam, an item of another restaurant's inactive location | `lines[0].item_id`, `unknown` |
| Idli, an item of another restaurant | `lines[0].item_id`, `unknown` |
| An identifier that never existed | `lines[0].item_id`, `unknown` |
| Masala Dosa with Small, an option of Mango Lassi's size group | `lines[0].option_ids[j]`, `unknown`, at the place it was sent |
| Masala Dosa with Ghee named twice | `lines[0].option_ids[j]`, `repeated`, at the second place |
| Masala Dosa with a quantity of 0 | `lines[0].quantity`, `below_one` |

Priced against the all-hours menu, Appam, an item of the same restaurant's other location, is `lines[0].item_id`, `unknown`.

## Failure scenarios

1. **A size is charged twice,** because the full display price was added to the base price. The seeded test fails: 1524 is not 2423.
2. **A withdrawn item is priced with no problem.** The Mini Dosa and Rava Dosa cases fail.
3. **A stale page sends an archived option.** It is a problem the customer can fix, never a 400 and never a silent removal.
4. **A sold-out mark for yesterday still blocks today.** The business-day case fails.
5. **Tax is rounded by line, by unit, down, or half to even.** A row of the tax table fails.
6. **Amounts large enough to overflow.** An error value at each step, never a wrong total.
7. **A negative amount reaches the function.** An error value, never a negative total.
8. **An identifier from another location or restaurant.** Refused exactly as an unknown one.
9. **An empty cart.** Zero for every amount and no problem. Pricing never refuses it. That it cannot become an order is M1-08's own check, which does not depend on pricing reporting anything.

## Feasibility checks

Codex runs these before implementing, in disposable copies, and removes them afterwards. A check that meets its stop condition stops the work and is reported. V5 is optional.

| # | Check | Expected | Stop if |
|---|---|---|---|
| V1 | Choose the float mechanism. In a disposable copy, add four probes to the module, one at a time: a value with a written floating-point type; a floating-point literal with no written type; a cast to a floating-point type; a multiplication of two floating-point values | Each probe fails the lint step of `make check`. The tree without a probe passes. `dev/local.sh` is unchanged and no dependency is added | A probe passes. Existing code or a macro's expansion is flagged. `dev/local.sh` would have to change. Or the only mechanism that works also binds code outside the module, which is then the owner's decision |
| V2 | Move the rule into `menu` and have the public menu call it | All 98 backend tests pass, with no assertion changed | Any existing test or assertion would have to change |
| V3 | Place the seeded-menu tests in the menu test program | The lint step passes over every target, with no lint allowed off and no unused item | A shared support file or an existing helper would have to change |
| V4 | After `make check` on the finished work | `db/schema.sql` and `backend/.sqlx/` are unchanged, and the 98 backend and 59 frontend tests are present by name | Query metadata or the snapshot is regenerated |
| V5 | Optional. Turn on the lint against unchecked arithmetic for the module | Plain operators on whole numbers are flagged and checked ones are not, with no allowance anywhere and no change outside the module | It needs an allowance or an unrelated change. It is then left out, and the report says so |

## Required tests

- **Unit, as tables of cases,** on menus the tests construct: the tax table's constructed rows, each rounding boundary, taxable and non-taxable mixes, a zero rate, zero prices, each problem with its positive and negative control, the precedence and the ordering, alternatives, the quantity cases, the business day, each malformed defect and their precedence, an empty cart, each overflow step, each invalid input, and the identities across every priced case.
- **Over the seeded menu,** read through `menu::whole_menu` as the application's role: the unit prices, the tax rows that name seeded items, the provisional amounts, and the malformed rows. Hand-built items do not carry a size's full display price, so only the real read can show a double charge.
- **The public menu,** unchanged: the existing tests are the proof.

## Verification

`make check`, on a freshly migrated database. The report gives the exact commands and their real output, the table of cases with each expected and actual value, the result of each feasibility check, each equivalent technique used, and the count of tests by program.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition, each fault below is shown to fail a named test, or the lint step, in a disposable copy with that one change. None is committed.

1. The base price added to a size's full display price.
2. A size's addition ignored.
3. Another option's addition ignored.
4. The quantity ignored.
5. A non-taxable item taxed.
6. The tax truncated.
7. The tax rounded half to even.
8. The tax rounded for each line and then added.
9. A divisor of 10000 in place of 100000.
10. One step's checked arithmetic replaced by wrapping arithmetic.
11. A floating-point value added to the module.
12. The rule for whether an item can be ordered removed from pricing, so that a hidden item is accepted.
13. Every state other than available treated as sold out, whatever the business day.
14. An archived option accepted with no problem.
15. `choice_required` given for an item whose required group cannot be satisfied.
16. An unknown identifier skipped in place of refusing the cart.
17. The options listed in the order the request named them.

## For later reviews

Recorded by the owner on 2026-12-26. None is built here. The plan's section 13 holds the list, with what each of M1-06, M1-08, M1-10 and M1-16 must settle at its own review, and what must be checked before the first restaurant pilot.

## How this task moves

As the plan's section 11 sets out, and with the owner's existing review, verification and closing procedures. The owner approved this task on 2026-12-26. Codex runs the feasibility checks, implements on the branch above and reports. Claude Code reviews the changes and the evidence. The owner accepts. With the owner's authorization the branch is pushed, a pull request is opened and merged into `main`, and the task is closed.

## Completion

**Completed, and accepted by the owner, on 2026-12-28.** This section records the outcome. When the task was closed, nothing above it was changed except the status line. Criterion 33 and checks V2 and V4 had been changed once before, on 2026-12-28, from 92 and 30 tests to 98 and 59, when M1-19 closed.

- **Specification commit:** `a48cc79d920ebb5e8cfdb7c3f9334d9f4571f1bd`, "docs: approve M1-05 pricing and tax specification". It was published and merged with M1-19, through pull request 4.
- **Implementation commit:** `a9ebdc6ffa2b5fe00d4a2c0d65a0fba149921ee6`, "feat(backend): add pricing and tax calculation (M1-05)", on the branch `task/M1-05-pricing-and-tax`. Six paths: 2 new files and 4 changed files. This is the commit that was verified.
- **What was built.** `backend/src/pricing.rs` holds the module, with one public function, `price`, which takes the five inputs and returns a priced result or one of two refusals: malformed, or cannot be priced. `menu::orderable`, in `backend/src/menu/mod.rs`, is the one rule for whether an item can be ordered, and the public menu's `visible` and `public_item` call it. Ten unit tests are in the module, and four tests over the seeded menu are in `backend/tests/menu/pricing.rs`. No crate, crate feature, migration, seed or frontend file changed, and there is no `backend/clippy.toml`.
- **M1-03's deferred finding O1.** Its filter half is taken up: the rule now lives in `menu`. The read of the current moment stays in `backend/src/http/ordering.rs`.
- **Equivalent techniques, under decision 13.**
  - Written floating-point types are refused by a scan of the file's own bytes, which runs under the lint step only, beside four lints for a literal with no written type, a cast, an operation and unchecked arithmetic. This kept the ban inside the module, with no package-wide setting.
  - The tax's product is held in a signed 64-bit number, with a checked multiplication and a checked addition of the rounding term. No wider type is used. A product or a sum that does not fit is returned as `overflow`.
- **Feasibility checks.** All five passed, V5 included, so the lint against unchecked arithmetic is on. Each of V1's four probes failed the lint step, and the file without a probe passed.
- **Independent review:** Claude Code's static review with the `architecture-reviewer`, on 2026-12-28. It found no required finding. Two advisory findings, O1 and O2, need no change and are deferred below. The committed files are byte for byte the ones reviewed. The review report is not kept in the repository.
- **Runtime verification by Codex,** on 2026-12-28 from 23:18 to 23:23 UTC: on a copy of the reviewed files, 86 build inputs, with its own database. All 35 acceptance criteria, the 9 failure scenarios, the 5 feasibility checks and the 17 deliberate faults passed. `make check` passed twice, each time with 112 backend tests (39 in the library, 44 in the foundation tests, 13 in the isolation tests and 16 in the menu tests) and 59 frontend tests, none failed, ignored, skipped or filtered. All 157 tests inherited from the earlier tasks passed by name, with no assertion changed. One step failed first and was a fault of the verification harness: it left a restrictive file mask in place, so the regenerated query metadata files were readable by their owner alone. A fresh copy with the mask restored kept their normal permissions, and their contents were identical throughout. The report is kept outside the repository.
- **Clean checkout by Claude Code, 2026-12-28:** in an export of the implementation commit, with its own database, volume and port, a cleared environment and a build from nothing. Its 86 build inputs were compared first: the six changed files had the reviewed fingerprints, and the other 80 were those of the commit beneath. `make db-up`, `make migrate`, `make seed` and `make check` then passed, with the same 112 backend and 59 frontend tests by name as Codex's gate. The seed wrote 105 rows. The schema snapshot and the twelve query metadata files were byte for byte the same afterwards.
  - **The public answers.** The commit beneath was started beside the implementation, on the same database. For the three seeded restaurants the menu route answered byte for byte the same from both. The profile route answered the same apart from the time of the answer, and an unknown code answered 404 the same apart from the request identifier.
  - **Afterwards** only the checkout's own container, volume and network were removed, and the containers, volumes and networks that existed before were unchanged.
- **The 17 deliberate faults were not repeated in the clean checkout,** by the owner's decision, because the committed inputs are identical to the ones Codex ran them on. Fault 10 was shown on the line total's multiplication.
- **The regression baseline for later tasks,** by the owner's decision: 112 backend and 59 frontend tests, 171 in all. Criterion 33 above names the 98 and 59 that this task inherited.
- **Publication.** On 2026-12-28 the owner authorized pushing this branch, with the documentation commit `4f2001e3011d9fadfd628925e8e61a4aba38637f` beneath it, and opening a pull request into `main`.
- **Merged on 2026-12-28.** The owner merged pull request 5 into `main` as merge commit `0cd854debd2734a252952527f6e77d0d5e0a65d5`. Its content is that of the verified head, `feca7a52f341d188a96c7589dc4d4ce8ccf92f16`: the two trees are the same. No workflow ran and no tag was added. With the owner's authorization the local `main` was brought up to it by fast-forward.
- **M1-06 was split on 2026-12-28.** Where this file assigns the cart, the quote, the location's rate, the line limit or the quantity setting to M1-06, that work is now [M1-23](M1-23-cart-management-and-customer-details.md). The text above is left as it was approved.

### Deferred, and when each returns

| Finding | What it is | Returns |
|---|---|---|
| O1 | The overflow check on the taxable subtotal cannot fail by itself. The taxable subtotal is never larger than the subtotal, so the subtotal's own check, in the same pass, catches the same overflow. The check is correct and stays | If a price or an addition can ever be negative, if the order in which the two sums are built changes, or if each check must be shown to fail independently |
| O2 | The ban on written floating-point types is a scan of the one file's bytes, under the lint step only. It refuses those characters anywhere in the file, a comment included, and it covers only the file it names | Before `backend/src/pricing.rs` is split into a folder or gains a second file, and whenever a harmless spelling is refused |

### What later tasks rely on

- **M1-06** calls `pricing::price` with what `menu::whole_menu` returns, the business day that `menu::availability` gives, the location's tax rate and 50. It stores the priced lines as the quote's snapshot, answers a malformed cart with 400 and `validation_failed`, and answers "cannot be priced" as an unexpected failure. It adds no pricing rule of its own.
- **M1-08** prices the cart again at confirmation, compares the total with the automatic acceptance limit, and answers `incomplete` for an empty cart or a problem the customer must change.
- **A second file in the pricing module** needs its own guard against floating point, or a package-wide setting, which is the owner's decision (O2).
- "For later reviews", above, still holds.
