# M1-05: Pricing and tax

Status: Draft. Awaiting the owner's approval. Not authorized for implementation.

| | |
|---|---|
| Depends on | M1-03 |
| Owner's decisions | P-8 pending for this task. It is approved for M1-01, and on 2026-12-22 for the parts M1-18 and M1-03 use. P-10 approved. P-12 approved provisionally. Recorded in the plan's section 12. This task cannot be approved until P-8 is settled for the parts it uses |
| Checkpoint | None |
| Estimate | Founder 6 hours. Codex about 2 hours of working time. Review about 1 hour, more for a correction round. The founder's hours already include approving the task and reading the review. Codex's and the review's time are not founder hours and are not added |

## Objective

Calculate what a cart costs, in one place, in whole cents, so that the web page, the telephone and the accepted order can never disagree. The backend is the only authority for an amount.

## References

- [data design](../docs/database/domain-and-data-design.md): section 2 "Money, percentages and rounding"; section 4 for modifiers and sizes (D-9)
- [interface design](../docs/api/interface-design.md): section 2, C4 `problems`
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2 for tax and for the most of one item
- `AGENTS.md`: "Financial correctness"
- [delivery plan](../docs/product/mvp-scope-and-delivery-plan.md): release matrix B2, B3

## Scope

- Module `pricing`: one function from a cart, the menu as read by `menu`, and the location's tax rate, to priced lines, a subtotal, a tax amount, a total, and a list of problems.
- A line's total is its base price plus its chosen options, times its quantity. Tax is the rate applied to the taxable subtotal, rounded half up to a cent. An item that is not taxable adds nothing to the taxable subtotal.
- Each priced line carries a snapshot of the item's name, base price, taxable flag and chosen options with their names and prices.
- Problems are of the kinds in the plan's section 2. The customer must change: `sold_out`, for an item that is sold out or archived, with alternatives (P-12: up to three available items of the same category, in the menu's order); `choice_required`, for fewer options than a group's least; `too_many_options`, for more than its most, or an option chosen twice; `quantity`, for a quantity below one or above the setting. Staff must decide: `needs_staff`.
- All arithmetic is on integers. Overflow is an error, never a wrapped value.
- The module reads no database, makes no request and has no knowledge of HTTP.

## Out of scope

- Storing a quote. That is M1-06.
- Discounts, tips, fees, more than one tax rate, tax-inclusive pricing.
- An unknown item, an unknown option, or an option that does not belong to the item's groups. These are malformed requests, answered 400 on the web and `invalid` on the telephone by the tasks that receive them, before pricing. They are not pricing problems.

## Database changes

None.

## Interface

None over HTTP.

## Acceptance criteria

- The data design's example holds: a rate of 9.375% is the integer 9375, and the tax on a taxable subtotal is rounded half up.
- For every test case, total equals subtotal plus tax, and the subtotal equals the sum of the line totals.
- A cart with a non-taxable item taxes only the others. A rate of zero gives a tax of zero.
- Each kind of problem is produced by exactly its condition, a cart with a problem is still priced with every line kept, and a `sold_out` problem lists its alternatives.
- No floating-point type appears in the module. A lint forbids it, so that the build fails if one is added.

## Failure and concurrency scenarios

- A half-cent boundary, on both sides and exactly on it.
- Quantities and prices large enough to overflow: an error, not a wrong total.
- An empty cart: zero totals and no problem. It can be priced. It cannot be confirmed, which M1-08 enforces (P-10).

## Required tests

- Unit, as a table of cases: each rounding boundary; taxable and non-taxable mixes; sizes as a choose-exactly-one group; each problem; several lines and quantities; the overflow case.
- Unit: the two identities above, checked across every case.

## Verification

`make check`. The report lists the table of cases.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full.
