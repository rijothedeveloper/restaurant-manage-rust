# M1-03: Menu, hours and the public menu

Status: Draft. Awaiting the owner's approval. Not authorized for implementation.

| | |
|---|---|
| Depends on | M1-02 |
| Owner's decisions | P-8 pending for this task. It is approved for M1-01 only. Recorded in the plan's section 12. This task cannot be approved until P-8 is settled for the parts it uses |
| Checkpoint | None |
| Estimate | Founder 8 hours. Codex about 3 hours of working time. Review about 1 hour, more for a correction round. The founder's hours already include approving the task and reading the review. Codex's and the review's time are not founder hours and are not added |

## Objective

Hold a real restaurant's menu, with sizes and modifiers, and its weekly hours, and serve them to anyone who has the restaurant's public address. This is the first thing a customer sees and the data every price is calculated from.

## References

- [data design](../docs/database/domain-and-data-design.md): section 4, and section 2 "Time" for the business day
- [interface design](../docs/api/interface-design.md): section 1 conventions; section 2, C1 and C2
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2 for hours; section 9 for rules about the time of day
- [security design](../docs/security/security-and-operations.md): section E, public ordering pages
- [delivery plan](../docs/product/mvp-scope-and-delivery-plan.md): release matrix B1, B4, B5

## Scope

- Migrations for `menu_category`, `menu_item`, `modifier_group`, `modifier_option`, `item_modifier_group` and `service_period`, each with its policy and constraints.
- Module `menu`: reading a location's menu; whether the location can take an order at a given moment and why not; the business day for a given moment; an item's sold-out state at a given moment.
- Rules about the time of day are functions that take the moment as a value. The location's time zone is applied by PostgreSQL. A request passes the database's current time.
- C1 `GET /api/v1/o/{code}` and C2 `GET /api/v1/o/{code}/menu`, as the interface design defines them. The only payment option is pay at pickup.
- A limit on requests for an address, counted in memory, at the plan's default. Past it the answer is 429.
- Seed data for the three demonstration restaurants of the plan's section 9. The first two have a real menu with Indian dish names, other spoken names, sizes as a choose-exactly-one group, optional modifier groups, an item that needs staff and an item that is not taxable. The first is always open, the second has ordinary hours with a day closing after midnight, and the third has a menu and no hours.

## Out of scope

- Changing a menu or hours through any request. In M1 they are seed data.
- Dated hours exceptions and category schedules (M3). Channel modes, pauses and rush levels (M2).
- Prices and totals for a cart. That is M1-05.
- Changing sold-out state. That is M1-12. This task only reads it.

## Database changes

- `menu_category`: name, display order, archived.
- `menu_item`: category, name, other spoken names, description, base price in cents (zero or more), taxable, needs staff, dietary attributes, sold-out state (available, sold out for a named business day, or until restored), archived.
- `modifier_group`: name, least and most options, with least not above most. `modifier_option`: group, name, price added in cents (zero or more), display order, archived.
- `item_modifier_group`: item, group, order. A group appears once for an item.
- `service_period`: weekday, opening and closing time, ordering start and stop. A closing time may be after midnight.
- All are location-owned, carry `restaurant_id` and `location_id`, and use composite foreign keys.

## Interface

- C1: the location's name, address, hours, an empty `notices` list, the one payment option, and whether it can take an order now. When it cannot, the reason is `outside_hours`, with the next opening time, or `no_hours`.
- C2: categories in order, items with description and price as cents and as display text, each item's modifier groups with least, most and options. A size is shown as a full price. An archived item or option is absent. A sold-out item is present and marked.
- An unknown code, or a location that is not active: 404 in the error shape, the same in both cases.

## Acceptance criteria

- C1 and C2 return the seeded restaurant exactly, and one restaurant's code never returns anything of another's.
- For a period that closes after midnight, a moment after midnight and before closing is open, and belongs to the previous business day.
- An item sold out for a named business day is marked sold out during that day and available after it ends.
- Every constraint above is enforced by the database: a negative price, a group with least above most, and a repeated group on an item are each refused.
- A menu item that refers to a category of another location, and an item linked to a modifier group of another location, are refused by the keys.
- The request limit answers 429 past its setting, and does not affect another address.
- The catalogue test of M1-02 passes with the six new tables.

## Failure and concurrency scenarios

- A location with no service period: C1 says it cannot take an order, with a reason, and C2 still returns the menu.
- A category with only archived items is absent from C2.
- The same code requested for an inactive location: 404, never a partial answer.

## Required tests

- Unit: none beyond small helpers.
- Integration: C1 and C2 content, using the always-open and the always-closed restaurant so that the result does not depend on the hour; the midnight cases and the business day, by passing the moment as a value; the sold-out day ending; each constraint; the cross-location references; inactive and unknown codes; the request limit; isolation between restaurants.

## Verification

`make migrate && make seed && make check`, then `curl localhost:<port>/api/v1/o/<code>` and `/menu`.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full.
