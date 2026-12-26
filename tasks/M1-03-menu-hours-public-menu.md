# M1-03: Menu, hours and the public menu

Status: Completed. Accepted by the owner on 2026-12-24. It was approved by the owner on 2026-12-24 and implemented by Codex within this scope. "Completion", at the end, records the outcome. Rewritten on 2026-12-22, when the owner split the HTTP groundwork out into M1-18. Independently reviewed on 2026-12-24, against M1-18 as merged, and corrected with the owner's decisions of that day before approval.

| | |
|---|---|
| Runs | After M1-18 and before M1-04 |
| Depends on | M1-18, completed and merged into `main` on 2026-12-24. Through it, M1-02 |
| Branch | `task/M1-03-menu-hours-public-menu` |
| Owner's decisions | The size mark, pricing, an item whose sizes are all archived, what C1 and C2 hold, the reasons and notices in C1, the limit on C1 and C2, the answers for each failure, and daylight saving. Decided on 2026-12-22 and 2026-12-24 and listed below |
| Checkpoint | None |
| Estimate | Founder 16 hours. Codex about 8 to 12 hours of working time, which the owner revised from 6 on 2026-12-24. Review about 2 hours, more for a correction round. Planning figures, not limits. Codex's and the review's time are not founder hours and are not added |

## Objective

Hold a real restaurant's menu, with sizes and modifiers, and its weekly hours, and serve them to anyone who has the restaurant's public address. This is the first thing a customer sees and the data every price is calculated from.

These are the first business routes. They use the HTTP foundation that M1-18 built, and this task shows that they do.

## References

- [interface design](../docs/api/interface-design.md): section 2, "C1 and C2 in detail", which is the contract; section 1, "Errors"
- [data design](../docs/database/domain-and-data-design.md): section 4, including "How the prices combine", "Hours, exactly" and "The business day, exactly"; section 2 "Keys and references", "Time" and "Naming"; section 3 "Location scope"
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2; section 9 "Test support" and "Time in tests"; section 11
- [M1-18](M1-18-http-foundation-and-reliability.md): the error table, the failure event, the limiter, the shared reading of a path value
- [M1-02](M1-02-restaurant-isolation.md), "Completion"
- `AGENTS.md`: "Security and tenant isolation", "Financial correctness", "Database migrations", "Testing"

## The owner's decisions of 2026-12-22

| # | Decision |
|---|---|
| 1 | A size group is marked by `is_size` on `modifier_group`. The database keeps the mark on a group and on its link to an item the same, and allows an item one size group |
| 2 | A size is shown as the full price the customer pays. The base price is never counted twice |
| 3 | An item is left out of C2 when any required group has fewer options to show than its least, for a size group and for any other. An optional group with no option to show is left out and its item stays. The rest of the menu still loads. What M1-05 needs to check an order independently is kept |
| 4 | What C1 and C2 hold, as the interface design lists. Dietary labels are the restaurant's own statements and never a guarantee about an allergy |
| 5 | C1's reasons are `outside_hours` and `no_hours`. Its `notices` is an empty list in M1 |
| 6 | C1 and C2 share one counter of the request limit |
| 7 | 404 for an unknown, invalid or undecodable code and for a restaurant that is suspended or offboarded. 503 for confirmed temporary database unavailability. 500 for an unexpected failure |
| 8 | Daylight saving is settled now. Whenever `next_opening_at` is present, it is later than `as_of` |
| 9 | The C1 and C2 field names, naming conventions and structure are approved. Hours are written as minutes and evaluated as actual instants in the restaurant's time zone |
| 10 | The pricing contract: a size's price is a full price, any other option's is an addition, an item's starting price is never added to a size's, and the server is the authority for every final price |
| 11 | `outside_hours` and `no_hours` mean the same in C1 and on a refused confirmation in M1-08. This task builds only C1 |

Decided on 2026-12-24, after the independent pre-implementation review:

| # | Decision |
|---|---|
| 12 | **An occurrence lost to a clock change is passed over.** An occurrence whose ordering stop, once PostgreSQL has resolved it, is not after its ordering start is left out of both answers: it never makes the location able to take an order, and it is never the next ordering start |
| 13 | **What is fixed and what is Codex's to decide,** as in M1-18. Fixed: the architecture and business rules, the C1 and C2 contract, the acceptance criteria, the feasibility checks, the stop conditions, the permitted files, and the required verification and demonstrations. Codex may choose equivalent test mechanics and implementation techniques within the approved design, and reports them. No acceptance criterion and no existing protection is weakened |
| 14 | Estimates: 16 founder hours, and 8 to 12 hours of Codex's working time |
| 15 | Night Owl's seed menu is three representative items, as long as every required case, the tests of separation between restaurants, and the approved interface examples stay intact |
| 16 | **A malformed public code is refused before any database lookup,** on both routes, for `%00` and for an ordinary malformed code. Removing the check must make its regression test fail for that reason |
| 17 | Every protection and test of M1-01, M1-02 and M1-18 is preserved. The one exception is the three lists in the catalogue test that the file table names |
| 18 | **Approval, 2026-12-24.** The owner approved this task, with decisions 12 to 17 and the corrections applied. Codex runs the six feasibility checks, and implements only after they pass. The feasibility checks, the acceptance criteria, the stop conditions and the scope are as written here. M1-18's deferred finding O1 stays pending until this task's runtime verification confirms that a malformed code is refused before the lookup |

## Scope

**Migrations.** Two files: the five menu tables, and `service_period`. Each enables row-level security, creates the standard policy and makes its grants in the same file as its tables, as M1-02 requires.

**Module `menu`.** It owns the six tables and may call `db`.

- **Reading a location's whole menu,** for the backend's own use, in the menu's order. It returns everything, flagged, and filters nothing:
  - each category, with its archived mark;
  - each item, with its base price, taxable and staff-needed marks, other spoken names, dietary labels, description, sold-out state and date, and archived mark;
  - each of an item's groups, with its least and most, its size mark and its place in the item's order;
  - each option, with its stored addition, its archived mark and, in a size group, the full price of the item at that size.
- **Reading a location's hours,** as occurrences (below).
- **Rules about time,** as functions over values. They read no clock and no database.
- The two reads, the rules about time and the two builders in `http` are public, because tests outside the crate call them.

**Hours, as occurrences.** The exact rules are in the data design, "Hours, exactly" and "The business day, exactly". In short:

- A period is stored as a weekday and four counts of minutes on the location's wall clock.
- An **occurrence** is one period on one local date. PostgreSQL turns its four local times into four instants, using the location's named time zone. One statement returns the occurrences for the local dates from the day before a moment to fourteen days after it.
- The rules then compare instants only: whether the location is open, whether it can take an order, the next ordering start, the business day, and whether an item is sold out. They take the occurrences, the moment and the moment's local date.
- **An occurrence lost to a clock change is passed over** (decision 12). When the ordering stop that PostgreSQL resolved is not after the ordering start it resolved, as for an ordering window wholly inside the hour a spring change skips, the occurrence never makes the location able to take an order and is never the next ordering start. The next one is then that of a later occurrence.
- No time-zone library is added. PostgreSQL does every conversion, in both directions.
- A request passes the database's current time as the moment. A test passes the moment it wants. M1-08 will pass a pickup time.

**The two requests,** in `http`'s ordering part: C1 `GET /api/v1/o/{code}` and C2 `GET /api/v1/o/{code}/menu`, as "C1 and C2 in detail" defines them. One function builds each answer from a location and a moment, so that a test can ask for the answer at a chosen moment. The route passes the database's current time.

1. The route is behind the public pages' limiter from M1-18. C1 and C2 share its counter.
2. The code is read with M1-18's shared reading of a path value. A code that cannot be decoded, or is not in the public code's form, is 404. The form is the one in the plan's section 2: 3 to 40 characters, lowercase ASCII letters, digits and hyphens, with no hyphen first or last. **It is checked before the lookup,** so a value outside the form never reaches the database and writes no failure line (decision 16). M1-18's deferred finding O1 stays pending until this task's runtime verification confirms it.
3. The location is found with the lookup function. None, or one that is not active: 404.
4. The restaurant's transaction is opened, with the location. A restaurant whose status is not `active`: 404.
5. The answer is read and built. Display text for money is made by one function in `http`, which every later response uses.
6. A database failure is returned to M1-18's handling: 503 when the database is temporarily unavailable, 500 otherwise.

HEAD and every other method on either path is a 404 within the limit and a 429 past it, because M1-18's limiter counts every request to a limited path, whatever its method. A response to HEAD has no body. Both routes are registered with M1-18's shared way of registering a GET route, which refuses HEAD.

**The seed.** Two more SQL files under `dev/`, for the menu and the hours, with fixed identifiers, run after the two that exist.

- **Closed Cafe,** the third restaurant, has exactly the menu of the interface design's C2 example, with the rows that example leaves out: an archived size, an archived item, an item whose sizes are all archived, a category with only archived items, and an archived category. It has no hours.
  | Row the example leaves out | Identifier ends | Values |
  |---|---|---|
  | Option Family, in Masala Dosa's size group | `8005-000000000303` | Addition 700, order 3, archived |
  | Item Paper Dosa, in Dosa | `8003-000000000303` | Base price 799, order 3, archived, no group |
  | Item Mini Dosa, in Dosa | `8003-000000000304` | Base price 499, order 4, not archived, with the size group below |
  | Group Mini size, a size group | `8004-000000000305` | Options Single (`8005-000000000312`, addition 0) and Double (`8005-000000000313`, addition 200), both archived |
  | Category Specials | `8002-000000000303` | Order 3, not archived, with one item: Chef's Thali (`8003-000000000307`, base price 1499, archived) |
  | Category Seasonal | `8002-000000000304` | Order 4, archived, with one item: Pumpkin Halwa (`8003-000000000308`, base price 599, not archived) |
  | Item Rava Dosa, in Dosa | `8003-000000000309` | Base price 949, order 5, not archived, with the group below |
  | Group Batter, required and not a size | `8004-000000000307` | Least 1, most 1. Options Rava (`8005-000000000316`, addition 0) and Wheat (`8005-000000000317`, addition 0), both archived |
  | Group Sweetener, optional, on Masala Chai | `8004-000000000308` | Least 0, most 1. One option, Jaggery (`8005-000000000318`, addition 25), archived |

  Every identifier begins `01900000-0000-7000-`. In the example's rows: every item is taxable and needs no staff; Masala Dosa's other spoken name is "masala dosai"; Plain Dosa is sold out until restored.
- **All Hours,** the first, is open and taking orders at every minute of the week: seven periods from 0 to 1440. Its menu has about three categories and a dozen items with Indian dish names, including an item that needs staff, an item that is not taxable, other spoken names, and one modifier group that two items use.
- **Its second location, the Annex, which is not active,** has a small menu of its own and one period that the first location does not have, so that separation by location is tested for the menu and for the hours.
- **Night Owl,** the second, has the eight periods of the interface design's C1 example: none on Monday, dinner on Tuesday, lunch and dinner on Wednesday and Thursday, a period that closes after midnight on Friday and Saturday, and lunch on Sunday. Each stops taking orders before it closes. Its menu is three representative items (decision 15): one with sizes, one with a required group that is not a size, and one with no group.
- The seed stays repeatable. A second `make seed` changes nothing and says so. Seeding again brings a changed row, a sold-out mark included, back to the file's value.

## Files this task may change

Nothing else that M1-01, M1-02 or M1-18 created is changed.

| File | What may change |
|---|---|
| `db/migrations/` | Two new files. No existing migration is edited |
| `db/schema.sql`, `backend/.sqlx/` | Regenerated by `make migrate` and `make prepare` |
| `backend/src/menu.rs` or `backend/src/menu/` | New |
| `backend/src/lib.rs` | Declaring `menu` |
| `backend/src/http.rs` or `backend/src/http/` | The two routes, the two builders and the display text for money. Nothing that M1-18 built is changed, except that the two routes are added to its limited group |
| The start-up function from M1-18 | Not changed. M1-18 creates the limiter where the router is built, so C1 and C2 join the limited group inside `http` |
| `backend/src/restaurants.rs` | The location's fields that C1 returns |
| `backend/Cargo.toml`, `backend/Cargo.lock` | `chrono`, which the plan's list allows. Nothing else |
| `dev/` | Two new seed files. No existing file is changed |
| `backend/examples/seed.rs` | The two new files, in order |
| `backend/tests/foundation.rs`, `backend/tests/support/mod.rs` | New tests and new helpers only, so that the HTTP tests and the built-program tests reuse the helpers that start a program and check its responses and log lines. No existing test, helper or assertion is changed, moved or removed |
| `backend/tests/isolation/catalogue.rs` | Three written lists only: the tables that must exist; the tables the application's role may read; and the list of composite keys, which becomes pairs of a table and a key's definition so that it can hold the keys below. No exemption is added, and the function list does not change. This is the one approved change to an earlier assertion (decision 17) |
| New files under `backend/tests/` | Tests for this task. One new support file holds the helper that loads all four seed files, and the constants for the new fixed identifiers. It is included only by test files that use every item in it. No lint is turned off |

Not changed: `backend/tests/isolation.rs`, `backend/tests/isolation/writes.rs`, `backend/tests/support/seed.rs` and `copy.rs`, `backend/src/db.rs` and `backend/src/db/tests.rs`, `backend/src/config.rs`, `backend/src/main.rs`, the test program from M1-18, `Makefile`, `dev/local.sh`. `seeded()` and its constants stay as they are, because two earlier test files include that file whole and would leave anything new in it unused. The write test keeps using `seeded()`, so its successful delete of a restaurant's locations stays a valid control. `README.md` and `HANDOFF.md` are Claude Code's.

## Out of scope

- Everything M1-18 built. This task uses it and does not build it again.
- Changing a menu or hours through any request. In M1 they are seed data.
- Dated hours exceptions and category schedules (M3). Channel modes, pauses and rush levels (M2).
- What a cart costs, quantities and tax (M1-05). Changing sold-out state (M1-12). This task only reads it.
- A check in the database that a location's periods do not overlap. It arrives when hours can be edited. The rules give a defined answer when they overlap, and that answer is tested.
- A check that a location's time zone names a real zone. It arrives with onboarding. The seed's are real.
- Any page. The page is M1-04.
- Any dependency other than `chrono`, any new infrastructure, any view and any database function.

## Database changes

Every table follows section 2 of the data design. Each has a version 7 UUID key generated by the database, `created_at` and `updated_at`, `restaurant_id` and `location_id`, and a foreign key on (`restaurant_id`, `location_id`) to `location`. Nothing cascades.

| Table | Fields | Check rules |
|---|---|---|
| `menu_category` | `name`, `display_order`, `is_archived` | |
| `menu_item` | `menu_category_id`, `name`, `other_spoken_names`, `description`, `display_order`, `base_price_cents`, `is_taxable`, `is_staff_needed`, `dietary_labels`, `sold_out_state`, `sold_out_business_date`, `is_archived` | The price is zero or more. The state is `available`, `business_day` or `until_restored`. The date is present exactly when the state is `business_day` |
| `modifier_group` | `name`, `min_options`, `max_options`, `is_size` | `min_options` is zero or more. `max_options` is one or more and not below `min_options`. A size group has both at one |
| `modifier_option` | `modifier_group_id`, `name`, `price_added_cents`, `display_order`, `is_archived` | The addition is zero or more |
| `item_modifier_group` | `menu_item_id`, `modifier_group_id`, `is_size`, `display_order` | |
| `service_period` | `weekday`, `opens_minute`, `closes_minute`, `ordering_starts_minute`, `ordering_stops_minute` | `weekday` is 1, Monday, to 7. `opens_minute` is 0 to 1439. `closes_minute` is above `opens_minute` and at most 1440 above it. `opens_minute` ≤ `ordering_starts_minute` < `ordering_stops_minute` ≤ `closes_minute` |

- **Types.** Amounts in cents are `bigint`, as `location`'s is. `weekday`, counts, orders and minutes are `integer`. `other_spoken_names` and `dietary_labels` are `text[]`, not null and possibly empty, never JSON. `description` is text, not null and possibly empty.

**Keys and references, table by table.**

| Table | Unique keys | Foreign keys, besides the one to `location` |
|---|---|---|
| `menu_category` | (`restaurant_id`, `location_id`, `id`) | |
| `menu_item` | (`restaurant_id`, `location_id`, `id`) | (`restaurant_id`, `location_id`, `menu_category_id`) to `menu_category` |
| `modifier_group` | (`restaurant_id`, `location_id`, `id`), and (`restaurant_id`, `location_id`, `id`, `is_size`) | |
| `modifier_option` | None | (`restaurant_id`, `location_id`, `modifier_group_id`) to `modifier_group` |
| `item_modifier_group` | (`restaurant_id`, `location_id`, `menu_item_id`, `modifier_group_id`) | (`restaurant_id`, `location_id`, `menu_item_id`) to `menu_item`. (`restaurant_id`, `location_id`, `modifier_group_id`, `is_size`) to `modifier_group`'s four-column key |
| `service_period` | (`restaurant_id`, `location_id`, `weekday`, `opens_minute`) | |

- **One size group for an item.** A partial unique index on `item_modifier_group` (`restaurant_id`, `location_id`, `menu_item_id`), for the rows where `is_size` is true.
- **The mark cannot disagree.** The link's `is_size` is part of its reference to the group, so a link cannot carry a mark its group does not have, and a group's mark cannot be changed while an item uses it.

**Ownership, privileges and policies.**

| | |
|---|---|
| Owner of all six tables | The migration role |
| The application's role | Reading on each of the six tables. Nothing else: no insert, update, delete, truncation, references or triggers. M1-12 later adds the one update it needs |
| The resolver role | Nothing on these tables |
| Functions | None is added |
| Row-level security | Enabled on all six, with the standard policy for the application's role and no other policy. None is on a list of exemptions |
| Location | The database enforces the restaurant and not the location (D-8). The request opens the restaurant's transaction with the location, and **every query that reads one of these tables directly names both `restaurant_id` and `location_id`** |
| Changing rows | The application cannot change any of them in M1-03. They are written by the seed, as the migration role |

## Interface

C1 and C2, as "C1 and C2 in detail" in the interface design. That section is the one place the contract is written: field names, types, what may be `null`, empty lists, the order of every list, identifiers, money, instants, the time zone, the error answers and the examples. The owner approved it on 2026-12-22.

## What later tasks rely on

| Task | What it uses from here |
|---|---|
| M1-04 | C1 and C2, exactly as the contract. Every price it shows is display text from the backend |
| M1-05 | The whole-menu read: base price, each option's stored addition, the least and most of each group, the size mark, taxable and staff-needed marks, sold-out and archived marks, and the menu's order within a category, for its alternatives. It includes every item, group and option that C2 leaves out, so that an order is checked without trusting what the page showed |
| M1-06 | The whole-menu read, to refuse an unknown item, an unknown option and an option that does not belong to its item |
| M1-08 | Whether a location can take an order at a moment and is open at a pickup time, the business day of a moment, and which of `outside_hours` and `no_hours` applies, so that a refused confirmation gives the reason C1 gives |
| M1-11 | C2, read by the order screen with the location's public code |
| M1-12 | The sold-out state and date, and the business day. It adds the update grant |
| M1-15 | Whether a location can take an order at a moment |
| M1-16 | Other spoken names, and each size's full price, for the telephone |

## Acceptance criteria

Every refusal is stated with its code and is shown beside a value or request that is accepted. Only a relationship the database is meant to refuse is tested as a refusal. A test that only shows failures does not count.

**What is fixed and what is Codex's to decide** (decision 13). Each criterion below states what must be shown. Where this task also describes how a test does it, that is the intended way and not the only one. Codex may use an equivalent way, provided that every acceptance criterion stays intact, no existing protection or assertion is weakened, every stop condition is respected, the equivalent way is described in the report, and no dependency other than `chrono` is introduced. Not Codex's to change: the business rules, the contract, the criteria, the stop rules, the six feasibility checks, the permitted files, and the required verification and demonstrations.

**The tables**

- **Check rules, refused with `23514`** beside an accepted value: a negative price; a negative addition; a sold-out state outside the three; a `business_day` state with no date, and a date with each other state; a negative `min_options`; a `max_options` of zero; `min_options` above `max_options`; a size group that is not one and one; a weekday of 0 and of 8; an `opens_minute` of −1 and of 1440; a `closes_minute` equal to `opens_minute` and one 1441 above it; an ordering start before opening; an ordering stop after closing; an ordering start equal to its stop.
- **Unique keys, refused with `23505`** beside an accepted row: a group repeated on an item; a second size group on an item; a second period with the same weekday and opening.
- **The size mark, refused with `23503`,** both ways: a link marked as a size to a group that is not one, and a link not marked as a size to a group that is one. Changing the mark of a group that an item uses is refused with `23503`. A link with its group's own mark is accepted.
- **References between the tables, refused with `23503`** against the first restaurant's other location and against another restaurant, and accepted for their own parent: an item to a category; an option to a group; a link to an item; a link to a group.
- **Each table's reference to its location, refused with `23503`** when the row names another restaurant's location, and accepted for a location of its own restaurant.
- **The application's role** reads each of the six tables, and can insert into, update and delete from none of them, each refused with `42501`. With restaurant A set, an unfiltered read of each returns A's rows only. With another restaurant set it returns none of A's. With none set it returns nothing.
- **The catalogue test** passes with its three lists extended, and its generic checks of ownership, row-level security and the one standard policy cover the six tables unchanged.

**Time, with every input a value**

These need no database and no clock. Occurrences and moments are written out in the test.

- **Boundaries.** At an occurrence's opening instant the location is open, and one second before it is not. At its closing instant it is closed, and one second before it is open. The same for ordering.
- **Open and not taking orders.** After ordering stops and before closing.
- **Several periods in a day.** Between lunch and dinner the location is closed, the next ordering start is dinner's, and the business day is still that day.
- **Midnight.** A location open from 0 to 1440 every day is open one second before and at midnight. A location with no period changes business day at local midnight.
- **Overnight.** Inside an occurrence that began the day before, the location is open and the business day is the day it began. At its closing instant the business day becomes the new day.
- **The business day after the last period.** After the last occurrence of a day has closed and before midnight, it is the next day.
- **Overlapping periods.** Where two occurrences overlap, the location is open if either is, and the business day inside both is the earlier one's date.
- **No hours.** Not open, cannot take an order, no next ordering start.
- **A lost occurrence.** An occurrence whose ordering stop is not after its ordering start: the location cannot take an order at any moment because of it, and the next ordering start is that of the following occurrence.
- **The same weekday next week.** With one period a week, a moment after that period's ordering start has the following week's as its next.
- **Later than now.** In every case where there is a next ordering start, it is later than the moment.
- **Sold out.** An item sold out for a named business day is sold out at lunch and at dinner of that day and in the hours after midnight that belong to it, and is available once the next business day begins. One sold out until restored stays so. A date in the past, and one not yet reached, leaves it available.

**Time, with PostgreSQL making the occurrences**

In `America/Los_Angeles`, where clocks go forward on 2027-03-14 and back on 2027-11-07. Each period is given to the test's own location, and each expected instant is exact.

| Period | Moment | Expected |
|---|---|---|
| Every day, 09:00 to 17:00 | 2027-03-13T17:00:00Z, and 2027-03-14T16:00:00Z | Ordering has just started at both, which are 09:00 before and after the change |
| The same | 2027-03-14T15:59:00Z | Cannot order. Next start 2027-03-14T16:00:00Z |
| The same | 2027-11-07T01:00:00Z | Cannot order. Next start 2027-11-07T17:00:00Z |
| Sunday, 02:30 to 04:00, which begins in the skipped hour | 2027-03-14T10:15:00Z | Closed. Next start 2027-03-14T10:30:00Z |
| The same | 2027-03-14T10:30:00Z | Open |
| Sunday, 01:30 to 03:00, which begins in the repeated hour | 2027-11-07T08:45:00Z, the first 01:45 | Closed. Next start 2027-11-07T09:30:00Z |
| The same | 2027-11-07T09:15:00Z, the second 01:15 | Closed. Next start 2027-11-07T09:30:00Z |
| The same | 2027-11-07T09:45:00Z, the second 01:45 | Open |
| Saturday, 22:00 to 02:00 | 2027-11-07T09:30:00Z | Open. The business day is 2027-11-06 |
| The same | 2027-11-07T10:00:00Z | Closed. The business day is 2027-11-07 |
| The same | 2027-03-14T09:59:00Z, then 2027-03-14T10:00:00Z | Open, then closed |
| Monday only, 09:00 to 17:00 | 2027-03-16T01:00:00Z, a Monday evening | Next start 2027-03-22T16:00:00Z |
| Sunday only, 02:00 to 03:00, which lies wholly in the skipped hour | 2027-03-14T09:00:00Z | Closed, and cannot order. Next start 2027-03-21T09:00:00Z, the following Sunday's, and not 2027-03-14T10:00:00Z |
| The same | 2027-03-14T10:00:00Z | Closed, and cannot order |

**C1 and C2, at chosen moments**

The builders are given a seeded location and a moment.

- **Each example in the interface design is produced exactly,** every field and every list in its order, from the seed and the example's `as_of`: C1 for `all-hours`; C1 for `night-owl` on the Wednesday afternoon and on the Monday noon; C1 for `closed-cafe`; and C2 for `closed-cafe`, whole.
- **Prices.** For each sized item in the seed, each size shows its base price plus its addition, and the item shows its cheapest size with `has_sizes` true. An item without sizes shows its base price. An option outside a size group shows its addition with a plus sign.
- **No double counting.** From the whole-menu read, the base price plus the stored additions of the chosen options is 1524 for one Masala Dosa, Large, Paneer, Hot, with Extra sambar and Ghee; 899 for a Regular, Potato, Mild; 1049 for a Regular, Paneer, Mild, which has a required option that costs more; 549 for a Large Mango Lassi; and 749 for a Plain Dosa. A size's shown price plus the additions of the other chosen options gives the same totals: 1199 + 150 + 100 + 75 is 1524. Adding the item's starting price to a size's shown price, 899 + 1199, gives none of them.
- **Left out.** An archived category with its items; an archived item; an archived option; a category with no item to show. The rest of that menu is returned. The whole-menu read still returns every one of them, flagged.
- **A required group that cannot be satisfied,** at the function that makes C2 from the whole-menu read, with menus as values, and in the seed:
  - left out: an item whose size group has no option to show (Mini Dosa); an item whose other required group has none (Rava Dosa); an item whose group needs two and has one to show;
  - kept: an item whose required group has exactly its least to show; an item whose optional group has none to show, which loses the group and stays (Masala Chai); an item with no group;
  - the menu around a left-out item is returned whole, and the whole-menu read still returns the item, its groups and its archived options.
- **Sold out.** A sold-out item is present and marked. **Through the menu builder itself,** with the mark given in the test's own database: an item marked sold out for a named business day is marked in C2 at a moment inside that business day, including after midnight in a period that began that day, and is not marked at a moment in the next business day. One sold out until restored is marked at both.
- **What later tasks are promised.** The whole-menu read returns the seeded item that needs staff, the item that is not taxable and the other spoken names as the seed holds them, and a group that two items use appears under both.
- **Separation by location.** C2 for the first restaurant's active location holds none of the Annex's categories, items, groups or options, and its C1 holds exactly seven periods and none of the Annex's. The whole-menu read and the hours read for the Annex hold only the Annex's. These fail when a direct query forgets `location_id`. Rows reached only through a join are held to their location by the composite keys, and those queries are checked by review.

**C1 and C2 over HTTP**

No test here depends on the hour or the day it runs at.

- `all-hours` can take an order. `closed-cafe` answers `no_hours` with an empty `hours`, and its C2 equals the example except `as_of`.
- A location given one period whose local date is three days after the database's current local date answers `outside_hours`, is not open, and gives that period's ordering start as `next_opening_at`.
- A location open from 0 to 1440 every day, with a one-minute ordering window twelve hours from the current local time, is open and answers `outside_hours`.
- In every answer, `as_of` is in the stated form, and a `next_opening_at` that is present is later than it.
- **404, with one body for all,** on both routes, each beside a 200 for an active restaurant: an unknown code; an ordinary malformed code, such as one with a capital letter or a leading hyphen; `%00`, which decodes and is not in the form; `%FF`; the location that is not active; a restaurant that is suspended; a restaurant that is offboarded. None writes a `request_failed` line.
- **A malformed code never reaches the database** (decision 16). With the test's database refusing sessions, an ordinary malformed code and `%00` are still answered 404 on both routes, where a well-formed code is answered 503.
- **Two requests at once.** Two requests for one location made together are both answered 200, with the same body apart from `as_of`. Within the limit, a wrong method and HEAD on both paths are 404 with no `Allow` header, and a response to HEAD has no body.

**The HTTP foundation, on the real routes and the built program**

- **The limit.** With the limit set low, requests to C1 and C2 share one counter, the request past it is 429 with `rate_limited`, and `/health` is still answered. A wrong method and HEAD on either path are counted, and are 429 past the limit.
- **The route in the log.** Each request to C1 and C2 writes exactly one `request` line, with the route `/api/v1/o/{code}` or `/api/v1/o/{code}/menu`. The code's value is in no output, and no statement text is.
- **Failures.** Each is produced separately and must give its own result, with one `request_failed` line and then one `request` line:

| Mechanism | Request | Answer | `kind` | `detail` |
|---|---|---|---|---|
| The database port has nothing listening | C1 | 503 `unavailable` | `unavailable` | `pool_timeout` |
| The test's database refuses sessions, after a successful request | C2 | 503 `unavailable` | `unavailable` | `55000` |
| The database is enabled again | C2 | 200, with no restart | No failure line | |
| Reading on `menu_item` is taken from the application's role, after a successful C2 on a pool of one connection | C2 | 500 `internal` | `database` | `42501` |

Each failure is shown beside the same request answered 200 against a working database.

**The seed, the migrations and the metadata**

- A second `make seed` says that nothing changed, with all four files. A sold-out mark changed by hand is brought back by the next seed.
- The migrations apply from an empty database. The schema snapshot and the query metadata are regenerated in the same change, and `make check` passes without writing either.

**Everything earlier still holds**

- Every test of M1-01, M1-02 and M1-18 is present and passes, with no assertion changed, except the three lists in the catalogue test that the file table names (decision 17). The comparison of each changed earlier file with the last commit is in the report.
- `Makefile` and `dev/local.sh` are unchanged.

## Failure and concurrency scenarios

- A location with no period: `no_hours`, and its menu is still returned.
- A location that is not active, and a restaurant that is not active: 404, never a partial answer.
- An item with a required group that cannot be satisfied: left out, and the menu loads.
- The database is temporarily unavailable: 503, one line, and the routes answer again when it returns.
- A statement fails: 500, one line with the code, and nothing of the statement in the response or the log.
- Many requests from one address: 429 past the limit, across both routes.
- Two requests for one location at once: each opens its own transaction and reads the same answer.
- The night clocks change: the answers follow the table above.

**Codex stops, reports exactly what the tool or PostgreSQL did, and proposes nothing further until Claude Code and the owner have decided, if:**

- a feasibility check below meets its stop condition; or
- a rule needs a dependency other than `chrono`, a database function, or a change to a file that the table above does not list; or
- something M1-18 built has to change for this task to pass, other than adding the two routes to its limited group; or
- the contract in the interface design cannot be produced as written.

## Feasibility checks

Codex verifies each by running it before implementing, in disposable projects and isolated databases outside the repository, removes what it created, and reports what it found. None has been run. The number in brackets is the check's number in the earlier drafts of this task. The plan's section 13 maps every earlier check to its place.

| # | What is verified | Why it matters | Expected | Evidence | Stop if |
|---|---|---|---|---|---|
| F1 (1) | An instant, a date, a list of text and the occurrences statement decode through the checked query macros, with the SQLx features in use and `chrono` | No further crate or feature is allowed | All decode | A small program's output | Any needs another crate or feature |
| F2 (2) | PostgreSQL's instants for 02:30 on 2027-03-14 and 01:30 on 2027-11-07 in `America/Los_Angeles` | The daylight-saving criteria rest on them | 2027-03-14T10:30:00Z and 2027-11-07T09:30:00Z, as PostgreSQL's documentation states its rule | The two query results | Either differs. The criteria are then wrong and come back |
| F3 (3) | Minutes of 1440 and 1500 added to a local date | An overnight period must land on the next day | Midnight and 01:00 of the next local date, on an ordinary day and on both change days | The query results | A value wraps, or lands on the same date |
| F4 (8) | A cut-down draft of the seed across four files, with list columns | The seed must report truthfully | The first run's count is the sum over the files. The second run says nothing changed | Both runs' output | A second run reports a change |
| F5 (9) | The standard policy on a new table, read back from the catalogue | The catalogue test compares its text | The same text as on `location` | The catalogue row | The text differs |
| F6 (12) | The size mark's foreign key, the partial unique index and a cut-down draft of the seed | The size rule rests on them | A disagreeing link is refused with `23503`, changing the mark of a group that an item uses is refused with `23503`, a second size group is refused with `23505`, and the draft seed runs twice | The statements and their codes | Any is accepted, or the draft seed fails on its second run |

Verified by reading PostgreSQL 18's documentation on 2026-12-22, and to be confirmed by F2: a local time in a skipped hour is given the offset in force before the change, and a repeated local time is read as standard time, the later instant.

## Required tests

- Unit, with no database: the rules about time; the display text for money, including zero, one cent and an amount above a thousand dollars; the filtering that makes C2 from the whole-menu read.
- Integration, in each test's own copied database: the tables, the occurrences made by PostgreSQL, the builders at chosen moments, the seed, and the requests over HTTP.
- **On the built program,** started against a migrated and seeded copy and read from its standard output: the limit, the route in the log, and each failure mechanism. A logger installed for one test thread does not prove what the built program logs, which M1-02 found.
- Through `make check`: the migrations from empty, the snapshot comparison, the query metadata check and every test.

## Verification

`make db-up && make migrate && make prepare && make seed && make check`, then `make seed` a second time. Then `make run`, and by hand for each seeded code, an unknown code and the location that is not active: `curl -i localhost:<port>/api/v1/o/<code>` and `/menu`, with the program's own log lines for those requests.

**The report must hold all of this. A missing item means the verification is incomplete, not that it passed.**

- The exact commands and their real output, with every secret replaced by `[redacted]`.
- Every test by name with its result, and the totals.
- What each of the six feasibility checks found, with its evidence.
- Each equivalent technique Codex chose, described (decision 13).
- For each failure mechanism: the response, and the two log lines.
- The responses and the log lines seen by hand: one `request` line for each request, the route's pattern, and no code value.
- The demonstrations of "Definition of done".
- The comparison of every changed earlier file with the last commit.
- What was left behind: no test database, no running program, and `git status` after `make check` showing that it wrote nothing.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition, each of these is shown once, described in the report, and not committed:

- **The location tests fail** when the menu query, and when the hours query, is made to forget `location_id`.
- **The catalogue test fails** when one of the six tables is given no policy, and when the application's role is granted updating on one.
- **The size tests fail** when the link's reference to its group leaves out the mark, when a size's shown price is made the stored addition, and when the base price is added twice.
- **The left-out tests fail** when an item with a required group that cannot be satisfied is shown, and when an item is hidden for an optional group with no option.
- **The public-code tests fail** when the check of the code's form is removed: `%00` is then answered 500, and a malformed code is no longer answered 404 while the database refuses sessions.
- **The sold-out test at the builder fails** when every state other than `available` is shown as sold out.
- **A time test fails** for each of: a closing instant treated as open; an overnight occurrence ignored; an occurrence lost to a clock change offered as the next ordering start; the business day taken as the calendar day; a fixed offset used in place of the time zone; a search for the next start that stops before the same weekday of the next week.
- **The built program's tests fail** when C1 and C2 are given separate counters, and when a statement's text is made to appear in the log.

`make check` refusing an out-of-date snapshot or query metadata was demonstrated in M1-02 and is not repeated: this task changes neither `Makefile` nor `dev/local.sh`, and the report shows that.

## How this task moves

As the plan's section 11 sets out, and with the owner's existing review, verification and closing procedures. The owner approved this task by itself on 2026-12-24. M1-18 was merged the same day. Codex checks feasibility, implements on the branch above and reports. Claude Code reviews the changes and the evidence. The owner accepts. With the owner's authorization the branch is pushed, a pull request is opened and merged into `main`, and the task is closed.

## Completion

**Completed, and accepted by the owner, on 2026-12-24.** This section records the outcome. When the task was closed, nothing above it was changed except the status line.

- **Approval commit:** `4409cf7bf9c82589fa82674b93826e95deb7008a`, "docs: approve M1-03 menu, hours and public menu specification". Six documentation files. It was committed on `main` locally and is published with this task's branch.
- **Implementation commit:** `ebbdaa3ff94f869cf74e0be33b69f13b315587c3`, "feat(backend): add menu, hours and the public menu (M1-03)", on the branch `task/M1-03-menu-hours-public-menu`. Thirty-one paths: 21 new files, 9 changed files, and one query metadata file removed because its query changed. This is the commit that was verified.
- **Closure commit and merge,** recorded on 2026-12-24 after the merge: `ec29a27137b570d5ff64c352ba7e6d73623bf27d`, "docs: close M1-03, record owner acceptance and verification". With the owner's authorization the branch was pushed and pull request 2 was opened into `main`. The owner merged it on 2026-12-24 as merge commit `f84c30d71e5e62e62e263e167e8a855793b12c42`, which keeps the three commits. The merge commit's content is identical to the closure commit's. No workflow ran and no tag was added.
- **What was built.** The module `menu`, in `backend/src/menu/`, holds the whole-menu read and the hours rules. `backend/src/http/ordering.rs` holds the two routes, the two builders and the display text for money. Two migrations create the six tables. `dev/menu.sql` and `dev/hours.sql` seed 9 categories, 25 items, 12 modifier groups, 23 options, 13 links and 16 service periods, which with the earlier 3 restaurants and 4 locations is 105 rows.
- **Independent review:** Claude Code's static review with the `architecture-reviewer`, on 2026-12-24. It found one required finding, R1, of Low severity: no test compared the business day, or the local date that PostgreSQL derives, with a stated date. Codex added the assertions and a test of the sold-out mark at local midnight, in one test file, and a recheck closed it. One optional finding, O1, is deferred and is listed below. The committed files are byte for byte the ones reviewed. The review report is not kept in the repository.
- **Runtime verification by Codex, 2026-12-24:** on a copy of the reviewed files, with its own database, `make db-up`, `make migrate`, `make prepare`, `make seed` and `make check` passed, the gate twice, each time with 86 tests and none failed, ignored or filtered: 26 in the library, 35 in the foundation tests, 13 in the isolation tests and 12 in the menu tests. All 63 tests inherited from M1-01, M1-02 and M1-18 passed by name. All 58 rows of the acceptance matrix and the eight scenarios passed. A second `make seed` changed nothing. The report is kept outside the repository.
- **Clean checkout by Claude Code, 2026-12-24:** in an export of the implementation commit, with its own database, volume and ports and a build from nothing. Every file under `backend/`, `db/` and `dev/`, and the `Makefile`, was first compared with what Codex verified: all 56 were identical. `make db-up`, `make migrate`, `make prepare`, `make seed` and `make check` then passed, with the same 86 tests by name. The seed wrote 105 rows, and a second run answered "Seed unchanged." The schema snapshot and the twelve query metadata files were byte for byte the same after `make migrate`, after `make prepare` and after `make check`. Through `make run`, both routes answered 200 for `all-hours`, `night-owl` and `closed-cafe`, and 404 with `not_found` and no `Allow` header for an unknown code and for `annex`, the location that is not active. Each of the ten responses carried its own version 7 identifier and had exactly one `request` line with that identifier, with the route written as `/api/v1/o/{code}` or `/api/v1/o/{code}/menu`, between `started` and `stopped`. No public code, statement text or connection text appeared in the output, and there was no failure line. No test database or application session was left. The temporary database and the export were removed.
- **No checkpoint** is assigned to this task.

### M1-18's deferred finding O1 is confirmed

M1-18 left one observation to this task: a path value of `%00` decodes, reaches the lookup, and would be answered 500 where 404 is meant. Decision 16 required the code's form to be checked before any lookup. The built-program test `malformed_before_lookup_during_outage` passed in both of Codex's gates and in the clean checkout: `%00` and an ordinary malformed code are answered 404 on both routes, also while the database refuses sessions and a well-formed code is answered 503. With the check removed, `%00` was answered 500, and a malformed code was answered 503 during the refusal. The finding is closed. The M1-18 task file is left as it was closed.

### What the six feasibility checks found

As Codex reported them. They were run before implementation, in disposable programs and databases that were then removed. Their transcripts come from Codex's earlier report and were not run again in the final verification. The passing tests corroborate each one.

| # | Found |
|---|---|
| F1 | Checked queries decoded sixteen dates, their UTC instants and a text array with the SQLx features in use and `chrono`. No other crate was needed |
| F2 | In `America/Los_Angeles` in 2027, 02:30 on 14 March resolved to 10:30Z and 01:30 on 7 November to 09:30Z |
| F3 | Adding 1440 and 1500 minutes to a date gave 00:00 and 01:00 of the next day, on an ordinary date and on both dates the clocks change |
| F4 | Four draft seed files with arrays wrote ten rows, and nothing on a second run |
| F5 | The draft policy's text was the same as `location`'s |
| F6 | A link whose mark differs from its group's, and a change to a group's mark, were refused with `23503`. A second size group on one item was refused with `23505`. The seed ran twice |

### The definition-of-done demonstrations

Each was shown in a disposable copy with one change, and was not committed. Codex's report holds the 27 failing runs: 23 for the eight groups below, two for R1 and two for the size list. They were not repeated in the clean checkout, by the owner's decision, because the committed files are identical to the ones they were run on.

- **The location tests failed** when each of the four menu reads, and the hours read, forgot `location_id`.
- **The catalogue test failed** when `menu_item` had no policy, and when the application's role was granted updating on it.
- **The size tests failed** when the link's reference left out the mark, when a size's shown price was the stored addition (100 where 1099 is meant), and when the base price was added twice (2098).
- **The left-out tests failed** when an item with a required group that cannot be satisfied was shown, and when an item was hidden for an optional group with no option.
- **The public-code tests failed** when the check of the code's form was removed, as described above.
- **The sold-out test at the builder failed** when every state other than `available` was shown as sold out.
- **A time test failed** for each of: a closing instant treated as open; an overnight occurrence ignored; an occurrence lost to a clock change offered as the next ordering start; the business day taken as the calendar day; a fixed offset in place of the time zone; and a search for the next start that stopped after six days.
- **The built program's tests failed** when the two routes had separate counters, and when a statement's text appeared in the output.
- **R1's two tests failed** when the business day, and the day a sold-out mark ends, were taken from the UTC date.

### Equivalent techniques, under decision 13

Codex described each in its report. The whole menu is assembled by parent identifier from four ordered checked reads. Fixtures in a location that is not active show a read that takes too much, before the grouping could hide it. PostgreSQL computes the local date and resolves the occurrences. Fixed moments are passed to the time rules and to the builders. The five examples of the interface design are compared as exact JSON. Tests arrange their data as the migration role and exercise the application as its own role. The HTTP tests run the built program. The unreachable-database control holds a bound port that does not listen.

### Two steps that were run again

Neither changes a result. Both are in Codex's report.

- Codex's verification program could not open a loopback port in its restricted environment, before anything had started, and was run again with loopback access.
- After `make prepare`, the program's own comparison stopped because four existing query metadata files had gone from mode 0644 to 0600 under its stricter file-creation setting. Their bytes were identical. A second regeneration made exactly the same four changes. Git records only whether a file is executable, so nothing reaches a commit.

### Observations carried forward

None of these changes this task's scope or its acceptance. The owner deferred O1 on 2026-12-24.

| Item | Observation | What happens with it |
|---|---|---|
| O1 | The filter that decides what the public menu shows, and the read of the current moment, sit in `backend/src/http/ordering.rs`, where this task's file table places the builders. A second caller would have to reach into the HTTP module for them | When M1-08 or M1-16 first needs the shared logic, whichever comes first |
| A filtered test run | A test run that selects targets does not rebuild the examples, as M1-18's O2 records. `make check` is not affected | Any filtered run in a verification report builds the examples first |
| `outside_hours` in M1-15 | M1-15's draft gives the reason `outside_hours` whenever a location cannot take an order. Here a location with no hours at all has the reason `no_hours` | When M1-15 is reviewed for approval |
| Verified locally only | Everything here ran on the founder's computer | When a cloud environment exists |
