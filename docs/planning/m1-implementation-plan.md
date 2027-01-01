# M1 implementation plan

Status: Phase 2E in progress, authorized by the owner on 2026-12-21 for planning and task specification only. The owner approved this plan on 2026-12-21, with the decisions section 12 records. **M1-01 is Completed,** accepted by the owner on 2026-12-21. **M1-02 is Completed,** accepted by the owner on 2026-12-22. **M1-18 is Completed,** accepted by the owner on 2026-12-24. **M1-03 is Completed,** accepted by the owner on 2026-12-24, and merged into `main` that day. **M1-04 is Completed,** accepted by the owner on 2026-12-26. **M1-19, added on 2026-12-27, is Completed,** accepted by the owner on 2026-12-28. **M1-05 is Completed,** accepted by the owner on 2026-12-28 and merged into `main` that day. **M1-06 is Approved,** by the owner on 2026-12-28. **It was paused:** its first feasibility check stopped the work that day, and the owner added **M1-25,** trusted local HTTPS and development domains, which runs before it and which the owner **approved** that day. **M1-25 is Completed,** accepted by the owner on 2026-12-29 and merged into `main` that day by pull request 6. **The owner then lifted M1-06's pause,** and its implementation has not begun. **M1-26,** local database destination safety, was added on 2026-12-29, **approved by the owner that day,** and ran immediately before M1-06. **M1-26 is Completed,** accepted by the owner on 2026-12-29 and merged into `main` that day by pull request 7. M1-06's prerequisites were met. **M1-06 is Completed,** accepted by the owner on 2026-12-29 and merged into `main` that day by pull request 8. **M1-07 is Completed,** accepted by the owner on 2026-12-31. **M1-08 to M1-17 are Draft,** and each needs the owner's approval before it is implemented. On 2026-12-28 the owner split M1-06 in two, which added **M1-23,** which the owner **approved on 2026-12-29** after its pre-implementation review. **M1-23 is Completed,** accepted by the owner on 2026-12-30. Later that day the owner added **M1-24,** customer data retention and deletion, Draft, which must be complete before any real customer's data is processed. P-8 is approved for M1-01, and on 2026-12-22 for the parts M1-18 and M1-03 use, and P-9 is deferred. On 2026-12-22 the owner split M1-03 in two, which added M1-18. M1-18 was independently reviewed three times on 2026-12-23, corrected with the owner's decisions and then approved, which section 13 records. The owner revised P-14 on 2026-12-21. M1-01, M1-02, M1-18, M1-03, M1-04, M1-19 and M1-05 have been built and run. **M1-08 was reviewed and rewritten on 2026-12-31,** with the owner's decisions of that day, and **approved by the owner that day:** section 13 records it. **M1-08 is Completed,** accepted by the owner on 2026-12-31. **M1-09 is Approved,** by the owner on 2026-12-31, after its review, its rewrite and two independent rechecks. **M1-09 is Completed,** accepted by the owner on 2027-01-01. **M1-10 was reviewed on 2027-01-01, and the owner split it:** M1-27 is new and comes first, M1-10 is the page, and both were rewritten. **M1-27 is Completed,** accepted by the owner on 2027-01-01. M1-10 is Draft, awaiting the owner's approval of its visual mockups. Section 13 records it.

## How to read this document

- It turns the approved designs into a build order for M1, the internal demonstration. It follows the [delivery plan](../product/mvp-scope-and-delivery-plan.md), the [system architecture](../architecture/system-architecture.md), the [data design](../database/domain-and-data-design.md), the [interface design](../api/interface-design.md) and the [security and operations design](../security/security-and-operations.md). It does not repeat them and does not change them.
- Each task is one file in `tasks/`. This document holds what is common to all of them.
- "P-1" to "P-14" are decisions this plan needs from the owner. Section 12 lists each with its status.

## 1. What M1 is, in this plan

M1 demonstrates one restaurant, set up by hand, taking a complete order by web and by telephone through the same ordering behaviour, with the order appearing on the restaurant's order screen and being taken through to collection. Texts are shown and not sent. There are no payments. Two restaurants are kept apart from the first piece of work.

**M1 is built and demonstrated on the founder's computer.** No cloud project, provider account or paid service is needed to complete any task in this plan.

| Left out of this plan | Why | When |
|---|---|---|
| A deployed development environment | The delivery plan put it in its first step. Cloud provisioning is not authorized, and M1 runs locally (P-1, approved) | When the owner authorizes provisioning |
| Testing with a real voice candidate | It needs provider accounts and paid calls, which are not authorized. The telephone exit criteria of the delivery plan (I1) cannot be met on a simulator, and stay open (P-6, P-9) | A separate, authorized step |
| The device test on a real tablet | It needs a hardware purchase | A separate, authorized step |
| Owner and administrator sign-in, `console_session`, real texts, payments, channel modes, pauses, flags, callbacks, reports | Approved for M2 or M3 | Their own milestones |

**Two things stay open throughout M1 because nothing is deployed:** the condition on decision D-7 that the isolation design is proved on Cloud SQL itself, and the check of Google's signed token on the scheduled call.

**The order of work differs from the delivery plan's in one way.** The delivery plan put a bare order on the order screen first, and added modifiers, the cart and the allergy question afterwards. This plan builds the customer's side in full first, because the owner asked for the menu, pricing, sessions, the cart and confirmation before the screen. The delivery plan's "first web order", an order on the order screen with the right total, is checkpoint D here.

## 2. Rulings for M1

The approved documents leave some M1 details open, or state them in two places with different wording. A task must not leave Codex to choose. Each row is how the tasks treat it.

**Read from the approved documents.** These follow from what is already approved and need no new decision.

| Question | Ruling | Basis |
|---|---|---|
| Which wording governs where two approved documents differ | The data design, for the database, locking and acceptance. The security design, for credentials. So the lock order is session, then quote, then location; a job is claimed by a conditional update; and a device credential is a cookie | Data design sections 5 and 6; security design section B |
| Number verification for an unpaid web order | No verification step in M1 (P-11, approved for the simulated M1 demonstration only). The requirement itself is unchanged, and verification is built in M2, before any real order | Requirement E6; release matrix, "Verification codes" |
| Channel modes and pauses | The checks exist and find nothing to stop | The same |
| Weekly hours | Enforced twice, as acceptance does: the ordering window must be open now, and the location must be open at the pickup time. The profile says whether an order can be placed now | Release matrix B4; data design section 5, steps 5 and 8 |
| The automatic acceptance limit, and items that need staff | Enforced. Either gives the outcome `needs_staff`. The limit is compared with the food subtotal before tax, on every channel, and a subtotal equal to it is accepted (owner, 2026-12-31, as requirement C3 has it: "the food subtotal, as in J1") | Data design section 5 lists neither as an M2 addition |
| The unpaid-order safeguard, catering, callbacks, the review route | Not in M1 | Data design section 5 |
| Tax | One rate for the location, on the taxable subtotal, rounded half up. An item marked not taxable adds nothing | Data design section 2; release matrix B3 |
| The fifth lookup function, owner account by sign-in identity | Not built in M1. Its identity field arrives in M2. M1 builds and tests the other four | Data design section 1 |
| The second-location guard (D-8) | The database allows at most one active location for a restaurant. The test data has one restaurant with a second location that is not active, which still holds rows, so that separation by location is tested | Data design section 3, "Location scope" |
| A sold-out change from the order screen | Writes an audit event | Data design section 4 |
| An expired confirmation in M1 | A notice that staff would call, shown and not created | Data design D-28; interface design section 2 |
| The job that completes a call record when the end of a call is lost | Not in M1. A per-call value already stops working after two hours | Data design section 9: "M2 in full" |

**The owner's decisions** are in section 12. Those that change what M1 does: P-2 readiness, P-3 pairing by hand, P-4 what M1 leaves out of staff follow-up and what it keeps, P-5 allergy words in a kitchen note.

**An allergy disclosed after acceptance** (P-4, as the owner modified it). The interface design says that an allergy answer of yes or uncertain arriving after the order was accepted is still answered `locked`, and raises a warning on the order. M1 keeps that, without the M2 table `order_flag`.

- The order stays locked. Nothing in it or in the session changes.
- In the same transaction, under the session's lock, the backend then takes the order and the location's state, in that order, as an order action does. It appends one `order_event` with the action `allergy_disclosed`, recording the answer given. The event's from and to are the order's current status. The order's version rises by one, and the location's change counter rises.
- It happens once for an order. A repeat is `locked` again and writes nothing more.
- The `locked` answer carries `allergy_alert`, true whenever the request held an allergy answer of yes or uncertain for an accepted order that has not been collected. It is true on a repeat too, so a caller who lost the first answer is still told.
- After collection there is nothing left for staff to act on. The answer is `locked` with `allergy_alert` false, and nothing is written.
- The order screen's poll shows it in the order's `flags` list, which the interface design's poll already has, as one entry of the kind `allergy`. In M1 the list is worked out from the event. The screen shows a warning on that order that cannot be dismissed.
- The customer is told, through the notice `allergy_alert`, that the restaurant has been shown the answer and has not confirmed that it can accommodate it.
- **What M1 does not have:** resolving the warning, refusing Ready or collection while it stands, a sound for it, and the owner's escalation. Those need `order_flag` and arrive in M2. M1 has no real customers.
- It is a field-level use of `order_event`, which the data design already allows to record what happens to an order beside its status. No table is added.

**Words in a kitchen note** (P-5, approved provisionally). Matching a word stem only ever adds an escalation to staff. It never replaces the allergy question, never changes its answer, and a note in which no stem is found is never read as a sign that food is safe. No outcome depends on a stem being absent.

**Interface details fixed for M1** (P-8). The interface design names the behaviour and leaves these open. The owner approved the ones M1-01 uses on 2026-12-21: the health path, the error codes, the unknown path and the request identifier. **On 2026-12-22 the owner approved the ones M1-18 and M1-03 use:** the answers for each kind of failure, `rate_limited` with 429, the failure log event, no `Allow` header on a 404, the request limit, C1's two reasons and C1's empty `notices`. **On 2026-12-23 the owner revised two of them and added one:** every request to a limited path is counted whatever its method, so a method the path does not take is 429 past the limit; every 5xx answer has exactly one failure line; and a limited route reached without a connection address is answered 500. All of these are recorded in the interface design. The owner also approved, that day, the field names, naming conventions and structure of C1 and C2. **On 2026-12-24 the owner approved the ones M1-04 uses:** the page path `/o/{code}` and the files path `/assets/{*path}`, what each answers, the two response headers with their exact values, the setting `FRONTEND_DIR`, and the page's provisional wording, which is in the task. **On 2026-12-26 the owner approved the ones M1-05 uses:** the kinds of cart problem, with two added and a quantity below one and a repeated option made malformed; what a malformed cart is and how it is answered; and 50 as the most of one item on a cart line. The rest are pending and provisional, and are added to the interface design when approved.

| Detail | Value |
|---|---|
| Voice operation paths | `POST /api/v1/voice/operations/find-items`, `/price-cart`, `/set-order-details`, and the stated `/confirm-order` |
| Headers | `X-LS-Request: 1` on every changing request from a browser, first sent by the page in M1-10 (owner, 2026-12-24). `X-LS-Poll` and `X-LS-Applied` on the poll. `X-LS-Link` for a private link's secret. `X-LS-Provider-Secret` on a voice operation. `X-LS-Tick-Secret` on the scheduled call. `X-Request-Id` on every response |
| The per-call value on a voice operation | The body field `call_value`. How a real provider carries it is unverified (P-9) |
| Health path | `GET /health`, the one health path in every environment (approved by the owner on 2026-12-21). The uptime check and the release check of the security design read it. The name does not end in z, because Google's documentation says some such paths are reserved on Cloud Run and recommends avoiding all of them. There is no `/healthz` and no alias for it. 200 with `{"status":"ok"}`, or 503 with the code `unavailable` and no detail. It fails when the database cannot be reached, or when a migration this build knows is not recorded as applied. A build knows the migrations whose files it was built with. With none, only reaching the database is checked. A migration the build does not know is ignored, because migrations go out before the code that needs them. From M1-07 it also fails when the job runner's loop has not woken for five minutes. The loop wakes whether or not it holds a scheduler call. **From 2026-12-30,** with M1-07's rewrite: the loop records a wake only when no pass is stuck, so a run that cannot be cancelled also fails the health path, and the database's reasons come before the runner's |
| Error codes, in the one error shape | `validation_failed` (400, the interface design's own example), `unauthorized` (401), `forbidden` (403), `not_found` (404), `invalid_transition` (409), `rate_limited` (429), `unavailable` (503), and `internal` (500) for an unexpected failure, with no detail |
| An unknown path, or a method a path does not take | 404 with `not_found`. The response carries no `Allow` header, which the web framework would otherwise add (approved on 2026-12-22, built in M1-18). A value in a path that cannot be decoded is also 404. HEAD is such a method on every route in M1, and its response has no body. Behind a request limit a method the path does not take is counted, and is 429 past the limit (2026-12-23) |
| The request identifier | Generated by the backend for every request, as a version 7 UUID, as the interface design's example shows. One sent by the caller is ignored, so nothing a caller chooses reaches a log line |
| An order action that is not a permitted step from the order's current status, at the current version | 409 with `invalid_transition`. The screen never offers one. `blocked` is not used in M1, because flags and pauses are M2 |
| Order number | The day's counter for the location, shown with at least three digits, for example `042` |
| A location's public code | 3 to 40 characters: lowercase ASCII letters, digits and hyphens, with no hyphen first or last. Unique across the platform, and never changed once issued. Decided by the owner on 2026-12-21, for M1-02 |
| A credential that begins with a public code | The public code, a period, and then the rest of the credential. A period cannot occur in a public code, so the first period ends the code. This is the form of the ordering session credential (M1-06, where the rest is 43 characters of URL-safe base64), the device credential (M1-11) and the per-call value (M1-15). Decided by the owner on 2026-12-21 |
| A pairing code | The location's public code, a hyphen, and eight random digits. A public code may itself contain hyphens, so the eight digits are read from the end. A wrong, used or expired code is answered 401 with `unauthorized` |
| The private link | `/o/{code}/order#` followed by the session's identifier, a dot, and a keyed hash of it. One key in M1 |
| Kinds of cart problem | `unavailable`, `sold_out`, `option_unavailable`, `choice_required`, `too_many_options`, `quantity`, which the customer must change. `needs_staff`, which staff must decide. Approved on 2026-12-26, for M1-05, which added `unavailable` for an item that can no longer be ordered and `option_unavailable` for a chosen option that is archived. The conditions, the precedence and what each carries are in the interface design, "Fixed for pricing" |
| A malformed cart | A quantity below one, an item or an option that is not on the location's menu or is not that item's, and an option named twice in a line. 400 with `validation_failed` on the web, and `invalid` by telephone. Nothing is priced. An empty cart is not malformed: it is priced as zero and cannot be confirmed (P-10). Approved on 2026-12-26, for M1-05 |
| What `reconfirm` says changed | One or more of `revision`, `details`, `price`, `contents`, `preparation_time` |
| Reasons on `not_accepted` | `outside_hours`, `no_hours`, `closed_at_pickup`. The first two are C1's own codes and mean the same there: the owner asked on 2026-12-22 for one set of codes. A location with no hours gives `no_hours`. M1-08 builds this and is still a Draft |
| Reasons on `needs_staff` | `allergy`, `kitchen_note`, `item_needs_staff`, `large_order`. From 2026-12-31 `kitchen_note` arrives with M1-16, which builds the note, and M1-08 has the other three |
| What `incomplete` says is missing | One or more of `cart`, `allergy_answer`, `pickup_name`, `contact_number`, `cart_problem`, in that order. Approved by the owner on 2026-12-31, with task M1-08 |
| Reasons a location cannot take an order now, in C1 | `outside_hours`, with the next ordering start. `no_hours`. Approved on 2026-12-22 |
| C1's own `notices` | An empty list in M1 (approved on 2026-12-22). It is the location's notices, and is a different thing from the session's `notices` below |
| The session's `notices` list | The field exists, empty, from M1-06. Each entry has a `kind` and display `text`. Kinds: `call_restaurant` after `needs_staff`, from M1-08; `allergy_alert` after an allergy disclosed after acceptance, from M1-08; `staff_callback` after `expired`, from M1-09; `acceptance_text`, from M1-14. C8 carries `call_restaurant` and `staff_callback` from M1-27, and nothing that depends on an allergy: a notice present only when an allergy was disclosed would disclose it, so the tracking view shows the same general guidance on every order (owner, 2027-01-01). The poll carries, from M1-11, the notices of its location's active orders, and of confirmations refused or expired in the last 30 minutes, and the order screen shows them. `allergy_alert` is worded for the customer and is left out of the poll: staff see the flag on the order instead |
| An order's `flags` in the poll | Empty, or one entry of the kind `allergy` with the time it was raised, when an allergy was disclosed after acceptance. It has no identifier and cannot be resolved in M1 |
| Extra fields in the poll | At the top, `location`, with its public `code` and `name`, so that the screen can read the menu after a reload. On an order: `contact_number`, `kitchen_note`, `pickup_at`, and `alert_step`: 0 while the alert is `new`, then 1, 2 and so on, one for each minute it stays unacknowledged. The screen sounds once for each step |
| The poll's `ordering` in M1 | `state` is `automatic`. `rush` is `normal`. `banner` is null, or `screen_not_ready` when `ready` is false |
| The `say` field of a voice answer | The outcome's own name, except `still_placing_order` for `processing`, as the interface design shows, and `allergy_alert` when `set-order-details` is `locked` with `allergy_alert` true. A key, not wording |
| A call's outcome, of the nine in requirement X2 | `order_accepted` when the call's session has an accepted order. Otherwise `customer_abandoned`. In M1 it is worked out when read, so an order accepted after the caller hung up is counted. The stored field and the other outcomes are M2 |
| The scheduled call, locally | `make run`, `make dev-backend` and `make dev` call the scheduled path when the application has started and then once a minute. The path accepts the secret only in the `local` environment, which is the only one M1 supports. Any environment added later refuses every call until the check of Google's signed token is built with it. Section 5, "Background jobs on the founder's computer", explains it |

**Settings fixed for M1-01** (P-8, approved for M1-01 on 2026-12-21, with the owner's rule for `APP_ENV`). The names and defaults the first task needs.

| Setting | Default | Meaning |
|---|---|---|
| `APP_ENV` | Required, no default | One of an explicit list of supported values. In M1 the list holds `local` alone. A missing, empty or unknown value stops the start. Another value is added only with the first deployed environment, by its own decision |
| `DATABASE_URL` | Required, no default | The application role's connection. Never logged |
| `PORT` | `8080` | The application listens on the local machine's loopback address only. Listening anywhere else is deployment configuration, and is not built in M1 |
| `DB_POOL_MAX` | `10` | Most connections in the pool. None is opened until needed |
| `DB_ACQUIRE_TIMEOUT_MS` | `3000` | Longest wait for a connection |
| `HEALTH_TIMEOUT_MS` | `2000` | The limit on the whole health operation, including the wait for a connection. When it passes, the answer is 503 |
| `LOG_LEVEL` | `info` | Governs only additional diagnostic application events, of which M1 has none yet. The five operational events, `started`, `stopped`, `request`, `request_failed` and `health_failed`, are always written at their own levels, whatever this is set to (owner, 2026-12-23, M1-18's decision 22) |

M1-01 has no request limit, no body limit and no repeating interval. Those arrive with the first task that needs each.

**Settings added by M1-18** (approved by the owner on 2026-12-22). A missing one takes its default, and a value outside its range stops the start.

| Setting | Default | Meaning |
|---|---|---|
| `PUBLIC_RATE_LIMIT_REQUESTS` | `120` | Most requests to the routes behind the public pages' limiter, together, for one address in one window. Every method is counted. 1 to 100000. From M1-03 those routes are the public profile and menu |
| `PUBLIC_RATE_LIMIT_WINDOW_MS` | `60000` | The window's length. It begins with an address's first counted request. 1 to 3600000 |
| `RATE_LIMIT_MAX_ADDRESSES` | `10000` | Most addresses any one limiter holds in memory. When the table is full, ended entries are removed in one pass, and a new address is refused if none has ended. 1 to 1000000 |

**Setting added by M1-04** (approved by the owner on 2026-12-24).

| Setting | Default | Meaning |
|---|---|---|
| `FRONTEND_DIR` | `../frontend/dist` | The directory that holds the built page and its files. The default is where the build writes when the program runs from `backend/`. The application starts whether or not it exists, and then answers the page and its files 404. Its value is never logged or printed |

The address is the connection's own. No forwarded header is read in M1. How the caller's address is found behind a load balancer, and how a limit held in memory behaves on two instances, are decided with the first deployed environment (security design, section E). No Redis and no shared store is introduced for it. **Decided in principle on 2026-12-27** (ADR-0006): the caller's address is the entry the load balancer appends, and a limit across instances is layered. Both are built in M1-21.

| Used by the commands and the tests, never read by the application | Value |
|---|---|
| `MIGRATION_DATABASE_URL` | The migration role's connection. dbmate is pointed at this name, so it never shares `DATABASE_URL` |
| `SETUP_DATABASE_URL` | The local server's administrative account. It creates roles and databases, applies the database-level privileges, and copies and removes test databases |
| Database-level privileges | On every database the application uses: the application's role may connect, and neither it nor the public may create a temporary table or a schema. Applied to the working database, the template and every copied test database, each time one is created |
| Role names | `ls_migrate`, `ls_app`, `ls_resolver`. The same in every environment, because migrations name them in grants |
| Database names | `logicshades_dev` for working. `logicshades_template` for the migrated template. `ls_test_` and a random suffix for each test |
| PostgreSQL's port on the founder's computer | `5432`, on the local machine only. A setting, in case it is taken |
| Local passwords | Generated on the first `make db-up` into an untracked file, from the system's random source with standard shell tools. Not committed and not printed |

| Log line | Fields |
|---|---|
| Every line | `time`, in UTC. `level`. `event`. The five operational events below are written at every `LOG_LEVEL`, and so are `job_failed`, the sixth, from M1-07, and `sweep_failed`, the seventh, from M1-09 |
| A request, `event` is `request` | `request_id`, `method`, `route` (the route's pattern, or `unmatched`), `status`, `duration_ms` |
| A failed health check, `event` is `health_failed` | `request_id`, and `reason`: `database_unreachable`, or `migration_missing`, which also covers dbmate's table being absent or unreadable when the build knows a migration. From M1-07, `runner_stalled` |
| A request that failed inside the backend, `event` is `request_failed`. Approved on 2026-12-22, built in M1-18. It is written before the request's own line | `request_id`, `kind` and `detail`. `panic`, at `error`: the source file and line when the path is inside the package, otherwise `none`. `database`, at `error`, for an unexpected database failure: PostgreSQL's five-character code, or `none`. `unavailable`, at `warn`, for a database that is temporarily unavailable: PostgreSQL's code, `pool_timeout` or `io`, and from M1-09 `timeout_setting`, for a connection on which a transaction limit was already in force. `status`, at `error`, when no cause was recorded, which is a status the backend has no code for or a 500 or 503 returned bare: the original three digits. Every answer with a 5xx status has exactly one failure line, and `/health` keeps its own (2026-12-23). **Never logged:** a panic's message, an error's message, statement text, a credential or connection string, a request body, customer information, a public code or any other value from the request, and an absolute or machine-specific path |
| A failed run of a job, `event` is `job_failed`. Approved by the owner on 2026-12-30, with task M1-07, which holds its exact fields. It is the sixth operational event | `job_id`, `job_kind`, `attempt`, `kind`, `detail` and `final`. The kinds are `error`, `database`, `unavailable`, `panic`, `timeout` and `abandoned`. Nothing on the never-logged list of the row above, and not the job's subject or the scheduled call's secret |
| A confirmation whose transaction failed in an expiry sweep, `event` is `sweep_failed`. Approved by the owner on 2026-12-31, with task M1-09, which holds its exact fields. It is the seventh operational event | `quote_id`, `kind` and `detail`. The kinds are `error`, whose detail is the fixed code `cannot_decide`, `database` and `unavailable`, at `warn` for `unavailable` and `error` for the others. Nothing on the never-logged list above, and never the confirmed number |
| Start and stop, `event` is `started` or `stopped` | `port` |

**Behaviour outside `local`.** The application starts only as `local` in M1. Where a later task describes what happens when it is not local, such as the secure-transport header or the scheduled call's refusal, that behaviour is built and tested when the first other environment is added. Nothing in M1 may treat an unknown environment as local, and it cannot, because an unknown value stops the start.

**Values fixed for M1.** No approved document gives these. Each is a setting with this default, and is provisional.

| Setting | Default |
|---|---|
| Requests for an address | 120 a minute on the public profile and menu, on one shared counter, approved on 2026-12-22. Every request to those paths is counted, whatever its method (2026-12-23). The limiter and its settings are built in M1-18, and M1-03 puts the two routes behind it. 60 a minute on session requests, on a counter of its own. **Approved provisionally by the owner on 2026-12-28.** M1-10 measures the requests a realistic order makes and assesses addresses that many customers share, before any production deployment |
| Confirmations | 10 in ten minutes for an address. 5 in ten minutes for a contact number. **Kept by the owner on 2026-12-31, provisionally,** as counts of distinct confirmations: a repeat of the same confirmation never uses another allowance. What is counted, where each count is kept, its scope and the exact 429 are in task M1-08, "The confirmation limits", which the owner approved on 2026-12-31 |
| Most of one item on a cart line | 50, approved on 2026-12-26 for M1-05. It applies to each line: two lines of 30 satisfy it, and the order-wide safeguard is the automatic acceptance limit, in M1-08. Pricing takes the value as an argument, and M1-23 adds the named setting |
| Text lengths | Pickup name 60 characters. Kitchen note 140. The words given to `find-items` 100 |
| A contact number | A ten-digit United States number, with or without `+1`, whose area code and exchange do not begin with 0 or 1. Stored as `+1` and ten digits |
| The job runner | Wakes every second. A claim lasts five minutes. Five attempts. After a failure the job is due again 30 seconds later for each attempt made. **From the owner's decision of 2026-12-30** these are configuration fields and not environment names, and `TICK_SECRET` is M1-07's only new environment name. **Approved by the owner on 2026-12-30, with M1-07:** a claim lasts 60 seconds, in place of five minutes; and one run may last 30 seconds and a pass starts no new job after 30 seconds, both provisional. The scheduler window and the stalled time stay at five minutes |
| A confirmation answered `processing` | After 3 seconds without an outcome. `retry_after_seconds` is 2. **Decided by the owner on 2026-12-31, for M1-09:** the 3 seconds are a response budget from the request's arrival, with the wait for a connection and every lock wait inside it; `processing` is answered only when the confirmation is durably recorded and the decision is still pending; before that a deadline is a retryable 503. The budget is the environment setting `CONFIRMATION_RESPONSE_BUDGET_MS`, and the 120 seconds and the 2 are configuration fields. Task M1-09, which the owner approved that day, has the rules |
| Pickup minutes on acknowledge | 5 to 180. Counted from the moment of acknowledgement. Without it, the pickup time is the one the quote promised |
| The screen's choices of minutes | 10, 15, 20, 30, 45 |
| The confirmation page reading its order again | Every 30 seconds, ending after 2 hours, with backing off after a failure and a pause while the page is hidden. **Accepted by the owner on 2027-01-01 as a design direction,** with task M1-10, which holds the rule and is Draft. It was "every 10 seconds" |
| A device's stored contact times | Each written at most once in ten seconds (data design D-18) |

**Wording fixed for M1.** Provisional copy, for the owner to change (P-10, approved as provisional).

| Where | Words |
|---|---|
| `call_restaurant` | "No order was placed. Please call the restaurant to place this order." |
| `staff_callback` | "Simulated: staff would be asked to call the customer. Nothing was created." |
| `acceptance_text` | "Simulated text, not sent: Your order {number} is confirmed. Pickup about {time}." |
| `allergy_alert` | "Your order was already placed and has not been changed. The restaurant has been shown your allergy answer. It has not confirmed that it can accommodate it. Please call the restaurant before you collect." |
| The warning on the order screen | "Allergy reported after this order was placed. Speak to the customer before handing it over." |

## 3. Repository layout

```
AGENTS.md  CLAUDE.md  HANDOFF.md  README.md
docs/                 design documents, as today. docs/infrastructure/ holds how the two applications are run and released (2026-12-27)
tasks/                one file for each task
reviews/              implementation review reports, generated and not committed; other reviews only when one needs a durable record
backend/              one Cargo package: the application
  Cargo.toml
  src/                a library, and a thin main that starts it
  tests/              integration tests, against real PostgreSQL
  examples/           development tools: seed data, a pairing code, a simulated call
  .sqlx/              stored query metadata, committed
frontend/             one Vite project, with one entry point for each screen
db/
  migrations/         dbmate SQL files
  schema.sql          the generated schema snapshot, committed
dev/                  local development only: the PostgreSQL container, role setup, seed data files, call scripts
Makefile              the handful of commands below
```

Nothing is created until a task needs it. `frontend/` appears with the first page, and `dev/` grows as tasks add to it.

**Planned on 2026-12-28, and withdrawn on 2026-12-30.** Task M1-22 was to add `xtask/`, a separate Cargo package that holds the development commands, and `.cargo/config.toml` with one alias, and to remove `dev/local.sh`. The owner kept the script: the `Makefile` runs `dev/local.sh`, and M1-22, approved on 2026-12-30 in its narrowed form, adds no package. Section 13, "M1-22 narrowed, reviewed and rewritten on 2026-12-30", records it.

## 4. The Cargo package and its modules

**One package: a library and a thin binary. No workspace.**

- There is one deployed service and nothing else to share code with. A workspace solves slow builds and shared libraries, and neither problem exists yet.
- The application is a library with a small `main` that starts it. Integration tests in `backend/tests/` can only use a library, so this is needed, and it is still one package.
- Module boundaries are kept by Rust's own visibility rules and by review.
- **Development tools are not in the released binary.** Loading seed data, issuing a pairing code and playing a simulated call are Cargo examples in `backend/examples/`. They use the library, may use test-only dependencies, and are not part of the container image. From M1-18 there is one more example, a test program with test-only routes that the tests start as a real process.
- A workspace is reconsidered only if build times become a measured problem.

| Module | Owns | May call |
|---|---|---|
| `config` | Settings read from the environment at start. Local secrets come from an untracked file. Every duration the application waits for is a setting, so that a test can shorten it | Nothing |
| `db` | The connection pool and the only way to open a transaction: for a restaurant, for a location, or for one of the lookup functions | Nothing |
| `http` | Routing, the one error shape, reading credentials, the cross-site checks, response headers, request limits, request logging. One submodule for each caller group: ordering, screen, voice, hooks, internal. Everything specific to a provider's message format lives here | Every business module |
| `restaurants` | `restaurant`, `location`, `device` | `db`, `audit` |
| `audit` | `owner_account`, `admin_account`, `audit_event`. In M2 it gains sign-in | `db` |
| `menu` | The menu tables, `service_period`, hours, the business day, sold-out state | `db`, `audit` |
| `pricing` | The calculation of lines, subtotal, taxable subtotal, tax and total, and the cart's problems. It owns no table and reads no database | `menu`'s types and its pure rules only. No read, and never `db` (owner, 2026-12-26) |
| `ordering` | `ordering_session`, `quote`, `quote_line`, `customer_order`, `order_line`, `order_event`, `location_ordering_state`. Cart, details, confirmation, acceptance, the order's lifecycle | `menu`, `pricing`, `restaurants`, `jobs`, `messaging` |
| `calls` | `call_record`, the per-call value, the voice operations as thin callers of `ordering` | `ordering`, `menu`, `restaurants`, `jobs` |
| `messaging` | `text_message`, and one sender with a simulated implementation in M1 | `db`, `jobs` |
| `jobs` | `job`, `provider_event`, the runner, the scheduled call | `db` |

This is the ownership in the data design, section 1. A module that owns work for the runner registers it when the application starts, in `main`'s wiring. `jobs` therefore calls no business module by name, and no two modules depend on each other.

Rules, from the architecture: a business module contains no HTTP and no provider code; an adapter contains no business rule; only the owning module changes its tables; no module reaches the pool except through `db`.

**Not introduced:** a generic repository layer, a dependency-injection framework, an event bus, a plugin mechanism, or a trait for anything that has one implementation. The simulated text sender is the one exception, because the real sender replaces it in M2 behind the boundary the architecture already requires.

## 5. Tools and commands

| Need | Tool |
|---|---|
| Rust | The stable toolchain, pinned in `rust-toolchain.toml`. `cargo fmt`, `cargo clippy` with warnings as errors, `cargo test` |
| Database | PostgreSQL 18, in a container started by Docker Compose from `dev/` |
| Migrations | dbmate, in strict mode, with the schema snapshot regenerated and committed with every migration |
| Queries | SQLx's checked macros only, in the application. The one exception is the health path's read of dbmate's own table. `cargo sqlx prepare` writes the query metadata, and `cargo sqlx prepare --check` fails a build whose queries and schema disagree. Test code may use unchecked statements for fixtures and for inspecting the catalogue |
| Frontend | Node's current long-term release, npm, Vite, React, TypeScript, ESLint, Vitest |
| Checks on every change | `make check` on the founder's computer. This is the acceptance gate (P-14). One GitHub Actions workflow file is written in M1-01 to run the same command. It holds no credential and deploys nothing, as decision S-12 requires. Codex leaves it uncommitted, and it is not pushed or run until the owner decides |

| Command | Does |
|---|---|
| `make doctor` | From M1-22. Reports what the development commands need, one line for each check, with the next step, and changes nothing |
| `make db-up` / `make db-down` | Starts or stops local PostgreSQL, and creates the three database roles. From M1-22 each refuses a database that belongs to another checkout |
| `make migrate` | Applies migrations to the working database as the migration role, and regenerates `db/schema.sql`. While there is no migration file it succeeds and changes nothing |
| `make prepare` | From M1-02. Regenerates the query metadata in `backend/.sqlx/`, for the application and the tests, with `cargo sqlx prepare` against the migrated working database. It is the only command that writes the metadata. Added by the owner's decision of 2026-12-21 |
| `make seed` | Loads the three demonstration restaurants |
| `make run` | Starts the backend, serving the built frontend. From M1-04 it first installs the frontend's packages when they are not installed, and builds the frontend. From M1-07 it also calls the scheduled path at the start and then once a minute |
| `make dev`, `make dev-frontend`, `make dev-backend` | **Built by M1-19, which was completed on 2026-12-28.** `make dev-frontend` starts Vite's development server, `make dev-backend` starts the backend as an API only that serves no page, and `make dev` starts both and supervises them. The page calls the backend directly, under the backend's own cross-origin allowlist. From M1-25 the page is at `https://order.logicshades.test:5173` and the API at `https://api.logicshades.test:8080`, on the loopback address. From M1-07 the backend that `make dev` and `make dev-backend` start also makes the scheduled call. `make run` and `make check` are kept. **Earlier:** the owner deferred `make dev` on 2026-12-24, and decided the three commands on 2026-12-27 ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)), first with a proxy for `/api/` and then, later that day, without one |
| `make check` | Formatting, linting, the query check, and every backend and frontend test. This is what a task must pass, and it is run on the founder's computer. It only verifies: it never writes `db/schema.sql` or the query metadata |

**What runs the commands.** Today the `Makefile` runs `dev/local.sh`, a POSIX shell script. **Decided by the owner on 2026-12-28:** task M1-22 replaces the script with a small Rust program run by Cargo, by the Cargo xtask convention. Every command above is kept, with its behaviour and its guarantees, and `make dev-frontend` stays free of Rust. M1-22 is Draft, and nothing of it is built. Section 13, "M1-22 added on 2026-12-28", records it. **Withdrawn by the owner on 2026-12-30:** the script is kept, and M1-22 is narrowed to reliability and onboarding on macOS. Section 13, "M1-22 narrowed, reviewed and rewritten on 2026-12-30", records that.

**How `make check` works.** It needs PostgreSQL running, and stops with a plain message when it is not. It never touches the working database or its seed data.

1. It builds a fresh template database with the setup credential, owned by the migration role, and runs dbmate on it as the migration role. With no migration file, the template is an empty database.
2. Formatting, then linting with warnings as errors.
3. The query check, against the template. **Before the first checked query exists,** which is the state M1-01 leaves, it has nothing to compare and must succeed, with or without a warning from the tool, and there is no `backend/.sqlx/` directory. **From the first checked query,** in M1-02, the metadata is committed, and the step fails when any is missing or differs from the schema.
4. The tests. Each integration test copies the template into its own database, applies the database-level privileges to the copy, and removes it afterwards.
5. From M1-02, a comparison of the committed `db/schema.sql` with the template's schema. It leaves out the two lines of the snapshot's header that record the PostgreSQL server and client versions, so that a minor upgrade of either does not fail the gate, and compares every other line. From M1-04, in `frontend/`: `npm ci`, linting, the type check, the tests and the production build (owner, 2026-12-24). What these write is ignored by Git. `make check` first says so, in a plain message, when Node is missing or is another major version.

Linting and the test build compile from the committed metadata, without asking a database, once metadata exists. That proves the committed files are enough for a build that has no database, which is how the release image will be built.

**The checks workflow.** One file, written by Codex in M1-01 and left uncommitted. It is not committed, pushed or run until the owner decides (P-14).

- It starts on a push and on a pull request, with read-only access to the repository's contents. It names no secret, signs in to no cloud and deploys nothing. Any action it uses is GitHub's own and is pinned to a commit.
- **It holds no credential of any kind.** It prepares PostgreSQL the way a developer does: `make db-up` starts PostgreSQL 18 with Docker Compose and generates disposable passwords while the workflow runs. They exist only inside that run and are never printed.
- It installs the pinned Rust toolchain, dbmate, `sqlx-cli` and PostgreSQL 18's client programs, each at a fixed version. It installs no Node 26, which `make check` needs: the Linux CI checkpoint in section 8 lists it.
- It then runs `make check`, which builds and migrates the template itself, so the workflow has no migration step of its own.
- Until its first run it is unproven. A correction it then needs is raised as its own small change.

**Background jobs on the founder's computer.** The approved rule is that an instance runs due background work only while it holds a call from the scheduler made in the last five minutes (security design, section I). M1 keeps the rule and supplies the call locally.

- From M1-07, `make run`, `make dev-backend` and `make dev` call the scheduled path, `POST /internal/tick`, as soon as the application answers and then once a minute. By the owner's sequence of 2026-12-28, M1-07 builds this in the tooling that M1-22 leaves. From the owner's decision of 2026-12-30 that tooling is the `Makefile` and `dev/local.sh`, which are kept. That call is the local stand-in for Cloud Scheduler. Without it the runner wakes, does no work and still reports healthy, exactly as a version deployed without traffic would. **Decided by the owner on 2026-12-30:** the call is made by the development-only program that all three commands start, in the process and through the application's own router, so the script starts no further process and supervision is unchanged.
- The call carries a local secret, generated into the untracked settings file. There is no built-in value. With no secret configured, the path refuses every call.
- **The production rule is unchanged.** The path accepts the secret only in the `local` environment, and the application starts in no other environment in M1. When the first deployed environment is added, the path refuses every call there, so the runner does nothing, until the check of Google's signed token is built. The secret is compared in constant time and is never logged.
- An order does not wait for the runner. A confirmation attempts acceptance in the request itself. The job is what finishes it if the application stops in between.
- In tests, the application runs in the test's own process, as `local`, with a secret made for that run. A test calls the scheduled path itself, or shortens the five-minute setting to show that work stops without a recent call.

**For the feasibility check of M1-01.** These are assumptions about the tools until Codex has run them. The first two and the last two were read in the tools' current public source on 2026-12-21, and none has been run. Codex may verify them in disposable temporary projects and isolated databases outside the repository, and removes those afterwards. No production data, real credential or paid service is used.

1. dbmate's schema snapshot leaves out grants and ownership, so a database is never built from `schema.sql`.
2. dbmate runs PostgreSQL's own dump program from the computer, so PostgreSQL 18's client programs must be installed.
3. The query metadata must be prepared for the tests as well as the application.
4. dbmate stops with an error when there is no migration file, and creates no table. `make migrate` and `make check` must allow for that.
5. The query check succeeds when the code holds no checked query. It may or may not print a warning, and no warning text is a criterion. Once checked queries exist, it must fail on missing or incorrect metadata, which M1-02 shows.

Which database role the query check must connect as, once tables have policies, is settled in M1-02's feasibility check.

## 6. Dependencies proposed for approval

A new dependency needs the owner's approval (AGENTS.md). **The owner approved this list on 2026-12-21 (P-7).**

- Only what is named here may be added. Nothing further is added without the owner's approval.
- A dependency is introduced only when its assigned task needs it, and not before.
- "Version today" is the current stable release, read from the public registries on 2026-12-21. The exact stable versions, and that they work together, are verified during implementation. `Cargo.lock` is committed and kept, so that builds are reproducible, and so is the frontend's lock file from M1-04.
- "Ships" means it is compiled into the application that would be released, or sent to a browser. Everything else is used only to develop, test or check.

**Rust, in the application.**

| Dependency | Version today | First task | For |
|---|---|---|---|
| `axum` | 0.8 | 01 | HTTP routing and request handling. Approved in the technology direction |
| `tokio` | 1 | 01 | The asynchronous runtime, timers and signals. Approved in the technology direction |
| `sqlx` | 0.9 | 01 | PostgreSQL access with queries checked at build time. Its PostgreSQL, Tokio, macro, `uuid` and `chrono` features only. Its own migration feature is not used. Approved in the technology direction |
| `serde` | 1 | 01 | Reading and writing data structures. Approved in the technology direction |
| `serde_json` | 1 | 01 | JSON bodies and log lines. Approved in the technology direction |
| `tracing` | 0.1 | 01 | Structured log events |
| `tracing-subscriber` | 0.3 | 01 | Writing those events as JSON lines |
| `uuid` | 1 | 01 | The request identifier, and identifiers as a Rust type |
| `thiserror` | 2 | 01 | Declaring error types |
| `tower-http` | 0.7 | 04 | Response headers and serving the built frontend. Its file-serving and header features only. Not used in M1-01 |
| `chrono` | 0.4 | 03 | First needed by M1-03. M1-02 did not need it and did not add it. Times as a Rust type. A location's time zone is applied by PostgreSQL, so no time-zone library is needed |
| `sha2` | 0.11 | 06 | Hashing credentials before they are stored |
| `hmac` | 0.13 | 06 | The private link's keyed hash |
| `rand` | 0.10 | 06 | Making secrets and codes |
| `subtle` | 2 | The first task that compares a secret in the application | Comparing secrets in constant time. **Moved on 2026-12-28 from M1-06,** where nothing compares one: the session is found by its hash in the database, and the link's keyed hash is only made. The approval stands, and the crate is added when a task needs it |
| `base64` | 0.23 | 06 | Writing a secret or a hash as text for a cookie or a link, and reading a provider's signature. **Added in this revision.** The earlier list had no way to do either |
| `ed25519-dalek` | 3 | 15 | Checking a provider's signature on a notification |

**Rust, for tests and development tools only. Not in the released application.**

| Dependency | Version today | First task | For |
|---|---|---|---|
| `reqwest` | 0.13 | 01 | Calling the running application from tests and from the development tools. Without its encryption features, because it only calls the local machine |

**Frontend, sent to the browser.**

| Dependency | Version today | First task | For |
|---|---|---|---|
| `react`, `react-dom` | 19 | 04 | The two screens |

**Frontend, for building and testing only.**

| Dependency | Version today | First task | For |
|---|---|---|---|
| `typescript` | 6.0.3 | 04 | Type checking. **Amended by the owner on 2026-12-25, from major version 7,** after M1-04's feasibility check V1 met its stop condition. TypeScript 7 can be reconsidered when `typescript-eslint` officially supports it |
| `vite`, `@vitejs/plugin-react` | 8, 6 | 04 | Building the pages, and the development server |
| `vitest`, `jsdom` | 5, 31 | 04 | Tests, with a browser-like environment |
| `@testing-library/react`, `@testing-library/dom` | 16, 10 | 04 | Testing components as a person uses them. The second is required by the first |
| `@types/react`, `@types/react-dom` | 19 | 04 | Types for React |
| `eslint`, `@eslint/js`, `typescript-eslint` | 10.17.0, 10, 8.77.0 | 04 | Linting. The owner kept `eslint` 10.17.0 and `typescript-eslint` 8.77.0 on 2026-12-25 |

**Tools on the founder's computer, and in the checks workflow. None ships.**

| Tool | Version today | First task | For |
|---|---|---|---|
| The Rust stable toolchain, with `rustfmt` and `clippy` | 1.100 | 01 | Building, formatting and linting. Pinned in `rust-toolchain.toml` |
| Docker, with Compose, and the official `postgres:18` image | | 01 | Local PostgreSQL 18 |
| dbmate | 2.39 | 01 | Migrations. Approved in the technology direction |
| `sqlx-cli` | 0.9, matching `sqlx` | 01 | Preparing and checking query metadata |
| PostgreSQL 18's client programs | 18 | 01 | `pg_dump`, which dbmate runs for the schema snapshot, and `psql`, which the role script and the template step use |
| `make`, `curl`, and the standard shell tools of the computer | | 01 | The commands of section 5, calling the application by hand, and generating local passwords |
| Node, the current long-term release, with npm | 26 | 04 | Building and testing the frontend |
| GitHub Actions, with GitHub's own checkout action pinned to a commit | | 01, written and not run | The checks workflow |

**Approved by the owner on 2026-12-28 for M1-25,** as its decision D1, **and amended later that day to AWS-LC,** as section 13 records. The table shows the set that stands. Exact resolved versions, licences, maintenance and feature compatibility are confirmed by the task's feasibility checks. The task holds the comparison and the reasons.

| Dependency | Version today | For | Ships |
|---|---|---|---|
| mkcert | 1.4.4 | A local certificate authority and two certificates, on a developer's computer | No |
| `axum-server`, with `tls-rustls`. Amended on 2026-12-28, from `tls-rustls-ring` | 0.9.2 | Local TLS, in a development-only program beside `seed` and `probe`. It brings `rustls` 0.23 with aws-lc-rs, `tokio-rustls` 0.26 and `rustls-pki-types` | No. A development dependency |
| `rustls`, with no default features and `aws_lc_rs`, `std` and `tls12`. Amended on 2026-12-28, from `ring` | 0.23, at 0.23.49 or later | Naming the one cryptography provider | No. A development dependency |
| `rcgen`, with no default features and `aws_lc_rs` and `pem`. Amended on 2026-12-28 | 0.14 | A throwaway authority and certificate inside a test | No. Tests only |
| `reqwest`, its `rustls` feature. Amended on 2026-12-28, from `rustls-no-provider` | 0.13, already used by the tests | The tests' client over TLS | No. Tests only |
| aws-lc-rs and aws-lc-sys, through the four above | 1.20 and 0.48 | The cryptography. They need a C compiler to build, and nothing else | No. Development dependencies |

A fallback for `axum-server` is named in the task: `tokio-rustls` with `rustls` and `hyper-util`, in a hand-written accept loop. It is not approved. If `axum-server` fails its check, the work stops and the owner is asked. `rustls-pemfile` is not used: it is unmaintained (RUSTSEC-2025-0134).

Not proposed: a state library, a component library, a styling framework, a browser test runner, an object-relational mapper, a migration library other than dbmate, a test-container library, a time-zone library, a configuration or settings-file library, an error-handling framework.

## 7. Build sequence

Eighteen tasks of the local milestone, three added on 2026-12-27, and two added on 2026-12-28: M1-19, which the owner approved on 2026-12-27; M1-20 and M1-21, which are Draft and outside the local milestone; M1-22, which the owner approved on 2026-12-30 in a narrowed form; and M1-23, which was approved on 2026-12-29 and is the second half of M1-06 as it was first written. **M1-25, trusted local HTTPS and development domains, was added on 2026-12-28 and approved by the owner that day. It runs immediately before M1-06,** which was paused for it until the owner lifted the pause on 2026-12-29. **M1-26, local database destination safety, was added on 2026-12-29, approved by the owner that day, and runs immediately before M1-06.** **M1-24, customer data retention and deletion, was added as Draft later on 2026-12-28.** The owner approved its place, after M1-16 and before M1-17, and its estimate, on 2026-12-28. **The sequence was revised a third time by the owner on 2026-12-28, when M1-06 was split:** the order is M1-05, completed and merged; M1-06, ordering sessions and request security; M1-23, cart management and customer details; M1-22; M1-07; M1-08. Earlier that day the owner had placed M1-22 after M1-06 and before M1-07. **The sequence was revised by the owner on 2026-12-27:** after M1-04 comes M1-19, then M1-05, then M1-06 onward by the dependencies below. Identifiers are unchanged. A number names a task and does not give its place: M1-18 runs third, after M1-02 and before M1-03. The order gets a working web order as early as the dependencies allow, and introduces each table with the first task that needs it.

| # | Task | Depends on | Tables introduced | Requests |
|---|---|---|---|---|
| M1-01 | Backend foundation and local development | | None | Health path |
| M1-02 | Restaurant isolation | 01 | `restaurant`, `location`, `owner_account`, `admin_account` | |
| M1-18 | HTTP foundation and reliability. It runs here, before M1-03 | 02 | None | None. Test-only routes in a test program |
| M1-03 | Menu, hours and the public menu | 18 | `menu_category`, `menu_item`, `modifier_group`, `modifier_option`, `item_modifier_group`, `service_period` | C1, C2 |
| M1-04 | Frontend shell and the menu page | 03 | None | |
| M1-05 | Pricing and tax | 03 | None | |
| M1-06 | Ordering sessions and request security. Split on 2026-12-28. Paused that day, for M1-25. The pause was lifted on 2026-12-29. M1-26 was merged that day, so its prerequisites were met. Completed on 2026-12-29 | 05, 25, 26 | `ordering_session` | C3, and C7 for the session alone |
| M1-23 | Cart management and customer details. Added on 2026-12-28, from the split of M1-06. It runs here, after M1-06. Approved on 2026-12-29, and Completed on 2026-12-30 | 06 | `quote`, `quote_line` | C4, C5, and C7's quote and details |
| M1-07 | Durable jobs. By the owner's sequence of 2026-12-28 it follows M1-22, and uses its tooling. Approved by the owner on 2026-12-30, and Completed, accepted by the owner on 2026-12-31 | 02 | `job` | H6 |
| M1-08 | Confirmation and acceptance. Rewritten on 2026-12-31 as synchronous acceptance, Approved by the owner that day, and Completed, accepted by the owner on 2026-12-31 | 23, 07 | `customer_order`, `order_line`, `order_event`, `location_ordering_state`, and the recorded outcome on `quote` | C6 |
| M1-09 | Completing a confirmation: the record, the job and the 120-second limit. Rewritten on 2026-12-31, Approved by the owner that day, and Completed, accepted by the owner on 2027-01-01 | 08 | No table. Three columns and a status on `quote`, and one lookup function for the expiry sweep | C6 `processing`, `expired` |
| M1-27 | Order tracking, the private link and what the ordering page needs. Added on 2027-01-01, from the split of M1-10. It runs here, before M1-10. Completed on 2027-01-01 | 09 | None | C8 |
| M1-10 | Web ordering flow and the confirmation page. Rewritten on 2027-01-01 as the page alone. Draft | 04, 09, 27 | None | None of its own: the page uses C1 to C8 |
| M1-11 | Device pairing and the order screen's state | 09 | `device`, `audit_event` | S1, S2 |
| M1-12 | Order lifecycle and sold-out | 11 | None | S3, S4, S5, S10 |
| M1-13 | Order screen | 10, 12 | None | |
| M1-14 | Simulated texts | 10, 11 | `text_message` | |
| M1-15 | Call sessions | 23, 07 | `call_record`, `provider_event` | H1, H2 |
| M1-16 | Voice operations and the simulated caller | 09, 13, 15 | None | V1, V2, V3, V4 |
| M1-17 | Recovery tests, scenario suite and demonstration | 14, 16 | None | |
| M1-19 | Independent local development. Added on 2026-12-27. By the owner's sequence of that day it runs next, before M1-05 | 04 | None | None |
| M1-20 | Production architecture prototype. Added on 2026-12-27. Outside the local milestone. It needs the owner's authorization to provision | Nothing in the repository | None | None |
| M1-21 | First deployed environment. Added on 2026-12-27. Outside the local milestone. It needs the owner's authorization to provision | 20. And 07, for the scheduled call's token | None | None new. Cross-origin answers and `no-store` on every answer |
| M1-22 | Development tooling reliability and onboarding. Added on 2026-12-28 as development tooling modernization, and narrowed, renamed and approved by the owner on 2026-12-30, and Completed, accepted by the owner that day. It ran after M1-23 and before M1-07 | 23 | None | None |
| M1-25 | Trusted local HTTPS and development domains. Added and approved on 2026-12-28. By the owner's decision of that day it ran next, immediately before M1-06. Completed on 2026-12-29 | 19 | None | None |
| M1-26 | Local database destination safety. Added on 2026-12-29 and approved that day. By the owner's decision it ran immediately before M1-06. Completed on 2026-12-29 | 25 | None | None |
| M1-24 | Customer data retention and deletion. Added on 2026-12-28. It must be complete before any real customer's data is processed. By the owner's decision of 2026-12-28 it runs after M1-16 and before M1-17 | 07, 23, 08, 14, 15, 16 | None new, or one of its own for the record of a run | None |

**Status.** M1-01 is Completed, accepted by the owner on 2026-12-21. M1-02 is Completed, accepted by the owner on 2026-12-22. M1-18 is Completed, accepted by the owner on 2026-12-24. M1-03 is Completed, accepted by the owner on 2026-12-24. M1-04 is Completed, accepted by the owner on 2026-12-26, and merged into `main` that day. M1-05 is Completed, accepted by the owner on 2026-12-28, and merged into `main` that day by pull request 5. M1-06 is Approved, by the owner on 2026-12-28. It was paused that day, and the owner lifted the pause on 2026-12-29. It is Completed, accepted by the owner on 2026-12-29, and merged into `main` that day by pull request 8. M1-25, added and approved on 2026-12-28, is Completed, accepted by the owner on 2026-12-29, and merged into `main` that day by pull request 6. M1-07 was approved by the owner on 2026-12-30, and is Completed, accepted by the owner on 2026-12-31. M1-08 to M1-17 are Draft, and so is M1-24, added on 2026-12-28. M1-23, added that day, was approved by the owner on 2026-12-29. It is Completed, accepted by the owner on 2026-12-30. M1-19, M1-20 and M1-21 were added as Draft on 2026-12-27, with the architecture change recorded in section 13. M1-19 is Completed, accepted by the owner on 2026-12-28. It was approved on 2026-12-27, revised that day for direct calls, and built before M1-05. M1-22 was added as Draft on 2026-12-28. It was narrowed, rewritten and approved by the owner on 2026-12-30. It is Completed, accepted by the owner on 2026-12-30. M1-26 was added on 2026-12-29, and the owner approved it that day. It is Completed, accepted by the owner on 2026-12-29, and merged into `main` that day by pull request 7.

**Critical path:** 01, 02, 18, and then every task from 03 to 13, in order, with 07 needed before 08. From 2026-12-28, M1-25 comes before 06, M1-23 follows 06, and M1-22 runs between 23 and 07, so all three are on this path. From 2026-12-29, M1-26 comes immediately before 06. The telephone tasks, 15 and 16, need 23, 07 and 09 to be built, and 13 for the owner to see the order arrive. Task 14 needs the confirmation page and the poll, so it follows 11.

**No task is reviewed in two parts under one approval any more.** M1-10 was to be: the tracking request first, then the page. On 2027-01-01 the owner made its two parts two independent tasks, M1-27 and M1-10, each with its own approval, review, acceptance and pull request. M1-06 was the other. On 2026-12-28 the owner made its two parts two independent tasks, M1-06 and M1-23, each with its own approval, review, acceptance and pull request.

**Checkpoints.** Each is the earliest point at which the owner can do the thing on the owner's own computer.

| | The owner can | After |
|---|---|---|
| A | Start the application locally and see it report healthy | M1-01 |
| B | View a restaurant's menu in a browser | M1-04 |
| C | Place a web order and see it accepted, on its confirmation page | M1-10 |
| D | See that order on the restaurant's order screen. This is the delivery plan's "first web order" | M1-13 |
| E | Take an order through acknowledge, ready and collected | M1-13 |
| F | Place the same order through the voice operations, with a simulated caller | M1-16 |

## 8. Coverage

### Tables

All 23 M1 tables, each with the task that introduces it.

| Table | Task | Table | Task |
|---|---|---|---|
| `restaurant` | 02 | `ordering_session` | 06 |
| `location` | 02 | `quote` | 23 |
| `owner_account` | 02 | `quote_line` | 23 |
| `admin_account` | 02 | `job` | 07 |
| `menu_category` | 03 | `customer_order` | 08 |
| `menu_item` | 03 | `order_line` | 08 |
| `modifier_group` | 03 | `order_event` | 08 |
| `modifier_option` | 03 | `location_ordering_state` | 08 |
| `item_modifier_group` | 03 | `device` | 11 |
| `service_period` | 03 | `audit_event` | 11 |
| `text_message` | 14 | `call_record` | 15 |
| `provider_event` | 15 | | |

- M1 creates only the fields M1 uses. A field that the data design marks as arriving in M2 or M3 is added by a migration in that milestone.
- `owner_account` and `admin_account` have no M1 request. They are created in M1-02 because the data design allocates them to M1. No account is seeded in M1-02: its seed holds the three restaurants and their locations, and the first task that reads or writes an account adds its seed data. The application's role is given no access to either until an approved task needs it, and the resolver's policy on `owner_account` waits for M2, with its lookup function. Both were decided by the owner on 2026-12-21.
- The migration that creates `location_ordering_state` also creates its row for every existing location.
- **Eighteen of the 23 exist when a web order can first be placed,** at checkpoint C: four from M1-02, six from M1-03, one from M1-06, two from M1-23, one from M1-07 and four from M1-08. The other five arrive with the order screen, the simulated texts and calls.

### Requests

All 21 M1 requests.

| Request | Task | Request | Task |
|---|---|---|---|
| C1 profile | 03 | S1 pairing | 11 |
| C2 menu | 03 | S2 state, with the alert | 11 |
| C3 start a session | 06 | S3 acknowledge | 12 |
| C4 replace the cart | 23 | S4 ready | 12 |
| C5 details | 23 | S5 collect | 12 |
| C6 confirmation | 08, completed in 09 | S10 item availability | 12 |
| C7 read the session | 06, and 23 for the quote and details | V1 `find_items` | 16 |
| C8 tracking | 27 | V2 `price_cart` | 16 |
| H1 call start | 15 | V3 `set_order_details` | 16 |
| H2 call events | 15 | V4 `confirm_order` | 16 |
| H6 scheduled call | 07 | | |

The lookup functions: location by public code in 02; list active locations in 02; find due jobs in 07; location by number called in 15.

### Security controls

Every control the security design lists for M1, with its task. Its section E and section B hold the rules.

| Control | Task |
|---|---|
| The one error shape, the request identifier, and logs built from a fixed list of fields with no names, numbers or bodies | 01 |
| The content policy and no framing by other sites, on served pages | 04 |
| The secure-transport header | With the first deployed environment. The application starts only as `local` in M1 |
| The header every changing request must carry, and the check of where a request came from | 06 for customer requests, 11 and 12 for screen requests |
| A session must exist before a cart is priced | 06 for the session, 23 for the cart |
| A limit on requests for an address, counted in memory | 18 builds it and 03 applies it to the public pages. 06 for sessions, on a counter that 23's cart and details requests share |
| A limit on confirmations, for an address and for a contact number | 08 |
| Lengths and types of every input checked on the server, and free text stored and shown as text, never interpreted | Each task that takes input |
| The customer session's lifetime: 2 hours without use, 24 hours at most | 06 |
| The private link's lifetime: never over 60 days after the order's business date, and 168 hours for a session with no order, in 27. Until the order is resolved and 14 days more, in 12 | 27, 12 |
| A pairing code: one use, ten minutes, five attempts | 11 |
| A device credential: ends after 30 days without contact, and at once when revoked | 11 |
| A provider's notification: its signature, a five-minute limit, and its identifier seen once | 15 |
| A voice operation: the provider's secret and the per-call value, and a finished call's value refused | 15, 16 |
| Another restaurant's data answered as not found | 02, then every task |

### Requirements

| Task | Requirements it covers |
|---|---|
| 02 | I1 to I7 isolation, A1 by hand |
| 03 | B1, B4, B5 as data, E1 |
| 05 | B2, B3 |
| 06 | E2, the session |
| 23 | E3, E4, B7 the allergy question |
| 08, 09 | C1 to C4 for pay at pickup, ER2 and ER3 eligibility, C12 technical retries, decision D-28 |
| 10 | E7 the confirmation page, E9 |
| 11 | A2 one device, C7 the alert |
| 12 | F4 collection, B5 sold-out |
| 14 | C8, C9 simulated |
| 15, 16 | D1 with a simulated caller, X2 basic, B7 the kitchen note. D2 and D3, transfer and fallback, are not built: in M1 "simulated" means absent |
| 17 | The exit criteria of the delivery plan (I1) that can be met locally |

### Deferred verification

Each deferred check, with the task that performs it or the reason it stays deferred.

| Check | Where |
|---|---|
| Row-level security: a fresh connection, reuse after commit and rollback, two restaurants alternating, an invalid value, reads and writes across restaurants, references across restaurants and locations | M1-02. Done locally on 2026-12-22, except references between locations, which M1-03 tested on its own tables on 2026-12-24 |
| The resolver role: reading only, the listed columns only, its policies applying inside the functions | M1-02, locally. Done on 2026-12-22. Repeated on Cloud SQL when a cloud database exists |
| A table without a policy, or owned by the application's role, fails the build | M1-02, as a test that covers every later table. Done on 2026-12-22 |
| Job claiming: two workers, an expired claim, a lost claim, a claim under the wrong restaurant | M1-07. Done locally on 2026-12-31. A real stop of the process is evaluated in M1-09 |
| Acceptance: concurrent confirmations, a superseded quote, a change racing acceptance, the lock order, deadlines read after the locks | M1-08 |
| The 120-second limit, with a simulated callback | M1-09 |
| A device reaches nothing at another location; a credential with another location's code finds nothing | M1-11 |
| The 2-second poll and the 5-second display objective | M1-13 in a browser. On a real tablet: deferred, hardware. **From 2026-12-27** the screen's primary is a WebSocket, so the objective is measured from acceptance to display over it, and again on the fallback |
| Locked, hidden, muted, offline and reconnected devices; sound without a touch after a reload | Deferred, hardware |
| Voice: operation times, what the provider passes to the model, the per-call value's transport, privacy settings, interruption and replay | Deferred, needs authorized provider testing |
| The exit criteria's interruptions and ambiguous requests, which only a real conversation can show | Deferred, needs authorized provider testing |
| The ten-second write interval against the sixty-second rule, on a real device | The rule is tested in M1-11. On a real tablet: deferred, hardware |
| **Technical debt, recorded by the owner on 2026-12-24: the hidden SQLx transaction constructor.** `begin` opens its transaction with `sqlx::Transaction::begin`, which the driver marks as hidden (M1-18's decision 16) | To be removed before the first production deployment. A replacement that uses only documented SQLx interfaces is evaluated then. It must preserve restaurant isolation, the classification of a failure to obtain a connection, the transaction's ownership and clean-up, cancellation safety, the behaviour of commit and rollback, and the existing regression tests. Until then decision 16 stands, with its rule that M1-18's test of an abandoned `begin` and M1-02's five clean-up tests pass before an SQLx upgrade is accepted. No application code changes for this now, M1-18 is not reopened, and no dependency is added |
| The tax calculation and its rounding, compared with the restaurant's actual POS receipts to the cent (B2, B3) | Before the first restaurant pilot, with onboarding. M1-05 builds the one approved method: half up, once, on the order's taxable subtotal. Whether the first planned POS rounds half to even is unverified, and is checked against its official documentation then |
| The tax requirements that apply to a pilot restaurant | Before the first restaurant pilot, verified separately, by the restaurant owner with professional advice. LogicShades makes no claim of compliance |
| What the providers' documentation leaves unstated about the approved production architecture: cross-origin requests and cookies between the web host and the API host, the caller's address behind the load balancer, rate rules across instances, checking a revision before it takes traffic, and the hosting platform's headers, logs and releases | Task M1-20, the prototype, in a disposable project, before the first deployed environment is built. The list is in that task and in the [development and deployment architecture](../infrastructure/development-and-deployment.md), section 10 |
| **The Linux CI checkpoint** (owner, 2026-12-30). What the checks workflow needs of the development tooling is the gate's path only: `make db-up`, `make check`, the four actions on a test database, and the tooling tests. Known from Codex's experiment of 2026-12-30 on Ubuntu 24.04, on ARM64, which is supplied evidence and was not reproduced: 226 of the 229 tests passed after one step by hand. `make db-up` stops at the link key's path, on GNU `stat` and `ls` (M1-06's O2). Two tooling tests fail under `dash`: one because `dash` drops an environment name that is not a valid shell name (M1-26's O1), and one because it reaches the same key path. The test of the access-control refusal is compiled for macOS only. One test assumes it is not run as root (M1-25's O3). The tests start the script with `/bin/sh`. The workflow installs no Node 26. Added at M1-22's closure: one of its tests also assumes it is not run as root, and O1 and O4 of its last review, gaps in what the tooling tests hold, return here | Pending, and mandatory before the checks workflow is adopted. Required then: the build and test commands on a native Linux x86-64 runner, which has never been exercised; each incompatibility in this row resolved; dependency installation and reproducible builds; PostgreSQL's initialization, the migrations, the query metadata and every applicable inherited test; and security coverage for each platform-specific test that is equivalent to what macOS has. [M1-21](../../tasks/M1-21-first-deployed-environment.md) carries it. Linux developer onboarding is not part of it, and is not a prerequisite for deployment |
| The development and serving commands under Linux's `dash`, with Linux forms of the certificate, hosts and permission checks | Deferred by the owner on 2026-12-30, and not to CI: reassessed only if a developer needs Linux. M1-19 is verified on macOS only. Codex's experiment measured `make dev` under `dash` stopping cleanly in 45 of 138 cases, where macOS gave 135 of 138. No Linux compatibility is claimed |
| The shipped program's graceful stop on a termination signal. It stops gracefully on an interrupt only (`backend/src/lib.rs`), and a hosting platform is understood to stop an instance with a termination signal, which is confirmed from the provider's documentation then. The production image is built for Linux x86-64 | Before the first deployed environment (owner, 2026-12-30): M1-21 |
| A recovery runbook for a location whose ordering-state row is missing where history exists: how the fault is recognised, how the order counter, its business day and the change counter are worked out again from the stored orders and outcomes, who may put the row back, and how the result is checked. M1-08 answers such a location with a failure and accepts nothing there until the row is put right by hand | **Required before the first production deployment** (owner, 2026-12-31, with M1-08's approval). Nothing is built for it in M1-08 |
| M1-09's check V1, of the transaction's limit in the database, repeated on Cloud SQL: that the application's role may set it for one transaction, that a session ended at the limit keeps nothing and releases its locks, and that the pool recovers. **With its prerequisite** (owner, 2026-12-31): the `transaction_timeout` in force for the application's role, in the application's database, is zero, read from a session opened as the application opens one, and no flag of the instance, default of the database or default of the role sets another. The refusal of an incompatible connection is seen there once, in a disposable database | **Before the first production deployment.** M1-09 makes the check locally, as Codex's first step. The backend refuses protected work on a connection where the value is not zero, so a wrong setting stops confirmations on every connection opened under it, loudly, and accepts nothing there. After it is put right, connections opened while it was wrong are still refused, once each, unless the service is started again |
| The checks workflow running on GitHub | Deferred. GitHub Actions is not run until the owner separately authorizes it (P-14, as revised on 2026-12-21). `make check` on the founder's computer is the gate. The workflow file is written, left uncommitted, and unproven until its first run |
| The real size of a request log entry; the scheduled call's signed token; decision D-7's condition on Cloud SQL | Deferred, needs a cloud environment |

## 9. Testing strategy

| Level | What it is | Runs |
|---|---|---|
| Unit | Pure Rust functions and React components, with no database and no network | `make check`, in seconds |
| Integration | The application's library and the real local PostgreSQL, called over HTTP, as the application's real role | `make check` |
| Concurrency | Integration tests that start competing requests or workers together and assert on the one permitted result | `make check`. Each is run repeatedly, to catch a pass that depends on order |
| End to end | Scripted scenarios through the public requests only, from a menu to a collected order, by web and by the voice operations | `make check` |
| Manual | A short checklist the owner follows in a browser. The real-tablet checks are listed and deferred | At checkpoints B to F |

Every external provider is simulated. No test needs a paid service, a provider account or a network beyond the local machine.

**Test support, built in M1-01 and M1-02 and used by every later task.**

- **Each integration test has its own database.** It is copied from a template that dbmate migrated once at the start of the run. Copying and removing a test database is done with the local setup credential, never by the application's role, which cannot create a database. The database-level privileges are applied to each copy, so the application's role cannot create a temporary table there either. Finding due jobs and the scheduled call work across restaurants, so tests that share a database would disturb each other. A database is never built from the schema snapshot.
- **Tests act as the application's real role.** Everything a test asserts about the application is done as that role. The migration role is used only to create fixtures and to arrange data that the application itself could not write.
- **Standard test data, and the seed.** Three restaurants. The first is open at every hour of every day, and has a second location that is not active. The second has ordinary weekly hours, including a day that closes after midnight. The third has no hours and is always closed. A test or a demonstration that needs an open or a closed restaurant uses the first or the third, so that nothing depends on the hour at which it is run.

**Time in tests.**

- **A deadline stored on a record** is read against the database clock, which is the only clock for deadlines. A test that needs time to have passed moves the stored time on the record. It does not replace the clock.
- **A wait held in memory,** such as how recent a scheduler call must be, how often the runner wakes, or how long a confirmation may be answered `processing`, is a setting. A test shortens it. A request limit's window is a setting too, and its limiter takes the time as a value, so a test of the limiter passes the moments it wants (M1-18).
- **A rule about the time of day,** such as opening hours, the business day and a sold-out item coming back, is a function that takes the moment as a value. A test passes the moment it wants. The request passes the database's current time.

| Subject | Level | Task |
|---|---|---|
| Restaurant isolation on real PostgreSQL | Integration | 02, then every task that adds a table |
| A reference from one restaurant's row to another restaurant's row is refused | Integration | 02, on a fixture table, because its own tables hold no such reference. Then every task that adds one, on the real tables |
| A reference from one location's row to another location's row is refused | Integration | 03, the first task with such references |
| A missing, wrong or reused restaurant context | Integration | 02 |
| Connection reuse after a commit and after a rollback | Integration | 02 |
| Migrations: each applies from empty, in order, and the committed snapshot matches the result | Integration | 02, then every task that adds one |
| Database constraints | Integration | Each task that adds a table |
| Authorization: another session, a link used to change something, another location's device, another call's value, a missing or wrong credential | Integration | 06, 10, 11, 16 |
| Money and tax | Unit, and over the seeded menu | 05 |
| Modifier validation | Unit, integration | 05, 23 |
| Stale requests and quote revisions | Integration | 23 |
| Concurrent confirmations | Concurrency | 08 |
| Lost responses and duplicate submissions | Integration | 23, 08, 12, 16 |
| The D-28 confirmation limit | Integration | 09 |
| Menu and availability changes during checkout | Integration | 08, 12 |
| The allergy question and the kitchen note | Unit, integration | 23, 08, 16 |
| Order-state transitions | Unit, integration | 12 |
| Concurrent staff actions | Concurrency | 12 |
| Job claims and restart recovery | Concurrency, integration | 07, 09, 17 |
| Simulated provider failures | Integration | 14, 15 |
| Voice operation retries | Integration | 16 |
| Device refresh and readiness | Integration, manual | 11, 13 |
| An order from menu to collection | End to end | 17 |

## 10. Estimates

The delivery plan estimated M1 at 180, 280 and 420 founder hours, before any architecture existed, and included 22 hours of deployment and all of the design work. The design is now done, and deployment is outside this plan.

**Founder hours for each task** cover reading and approving the task, steering Codex, running the checks, reading the review, the correction rounds, manual verification and the commit. They assume the first attempt does not pass review. Approving a task and reading its review are counted here, and nowhere else.

| Task | Founder hours | Codex working time |
|---|---|---|
| M1-01 Backend foundation and local development | 8 | 3 |
| M1-02 Restaurant isolation | 12 | 4 |
| M1-18 HTTP foundation and reliability, which runs before M1-03 | 12 | 6 to 8 |
| M1-03 Menu, hours and the public menu | 16 | 8 to 12 |
| M1-04 Frontend shell and the menu page | 8 | 6 to 8 |
| M1-05 Pricing and tax | 6 | 4 to 6 |
| M1-06 Ordering sessions and request security | 13 | 12 to 16 |
| M1-23 Cart management and customer details, added on 2026-12-28 from the split of M1-06, which runs after it | 11 | 9 to 12 |
| M1-07 Durable jobs | 8 | 10 to 14 |
| M1-08 Confirmation and acceptance | 15 | 14 to 20 |
| M1-09 Completing a confirmation | 16 to 20 | 18 to 26 |
| M1-27 Order tracking, added on 2027-01-01 from the split of M1-10, which runs before it. **Accepted as provisional on 2027-01-01** | 10 to 12 | 12 to 16 |
| M1-10 Web ordering flow and the confirmation page. **Accepted as provisional on 2027-01-01:** 20 to 26, and 24 to 36. The totals still use the figures here | 16 | 5 |
| M1-11 Device pairing and the order screen's state | 12 | 3 |
| M1-12 Order lifecycle and sold-out | 10 | 3 |
| M1-13 Order screen | 13 | 4 |
| M1-14 Simulated texts | 7 | 2 |
| M1-15 Call sessions | 9 | 3 |
| M1-16 Voice operations and the simulated caller | 14 | 5 |
| M1-17 Recovery tests, scenario suite and demonstration | 16 | 4 |
| M1-19 Independent local development, added on 2026-12-27 | 5 | 10 to 14 |
| M1-22 Development tooling reliability and onboarding, added on 2026-12-28 and narrowed on 2026-12-30, which runs after M1-23 | 7 | 10 to 15 |
| M1-24 Customer data retention and deletion, added on 2026-12-28, which runs after M1-16 and before M1-17 | 12 | 10 to 14 |
| M1-25 Trusted local HTTPS and development domains, added on 2026-12-28, which runs before M1-06 | 8 | 11 to 16 |
| M1-26 Local database destination safety, added on 2026-12-29, which runs before M1-06 | 5 | 8 to 12 |
| **Tasks** | **259 to 263** | **172 to 229** |

| Founder hours | Optimistic | Realistic | Conservative |
|---|---|---|---|
| The eighteen tasks | 150 | 205 | 291 |
| M1-19, M1-22, M1-23, M1-24, M1-25 and M1-26, the six tasks added to the local milestone | 39 | 48 | 69 |
| Problems that appear only when tasks meet | 8 | 15 | 30 |
| Updating the handoff at the six checkpoints, and recording at the end which exit criteria are met and which stay open. The demonstration itself is in M1-17's hours | 4 | 6 | 9 |
| **Total** | **201** | **274** | **399** |

- **Corrected on 2026-12-21: task approvals had been counted twice.** They were in each task's hours and again in the last row, which was 8, 12 and 18. That row now holds only the handoff updates and the closing record. The warning for an allergy disclosed after acceptance (P-4) added one hour each to M1-08 and M1-13. Together the realistic total moved from 211 to 207.
- **Revised on 2026-12-22: M1-03 was 8 founder hours and 3 Codex hours, and is now two tasks of 12 and 4, and 16 and 6.** The owner split the HTTP groundwork into M1-18. Before the split the owner accepted 22 and 8 for the combined task. The two together are 28 and 10. The difference is the cost of a second approval, review, verification report and closure, about four founder hours, and scope added after the 22 was set: two classes of database failure, each outage mechanism tested by itself, and the hours rules rewritten for the nights the clocks change. The realistic total moved from 207 to 227. The optimistic and conservative figures were moved in the same proportion. The owner accepted 12 and 4, and 16 and 6, on 2026-12-22, as planning figures and not limits. **Reconciled with the earlier baseline.** The 207 was 186 for the seventeen tasks, 15 for problems that appear when tasks meet, and 6 for the handoff updates. Only the task hours changed: 186, less the 8 that M1-03 had, plus 12 and 16, is 206. 206 + 15 + 6 is 227. The optimistic and conservative task hours keep their earlier ratio to the realistic figure, 135 and 265 against 186, which gives 150 and 293. With their own unchanged other rows, 8 and 4, and 30 and 9, the totals are 162 and 332. Each checkpoint moved by the same 20 hours, because both tasks come before every checkpoint after A. No other task's estimate was revisited, although M1-02 showed that the early tasks take more than one correction round.
- **Revised on 2026-12-23: Codex's working time for M1-18 is 6 to 8 hours, from 4.** The independent review of M1-18 judged 4 optimistic, and the owner revised it. The founder's 12 hours for M1-18 stay. Codex's time is not added to the founder's, so no founder figure moves: 206 for the tasks, and 162, 227 and 332 in all. The checkpoints and the calendar figures do not move either. Codex's total for the eighteen tasks goes from 66 to between 68 and 70.
- **Revised on 2026-12-24: Codex's working time for M1-03 is 8 to 12 hours, from 6.** The independent review of M1-03 judged 6 low against M1-18, which was planned at 6 to 8 with no migration, seed or new module, and the owner revised it. The founder's 16 hours for M1-03 stay, and no founder figure moves. Codex's total for the eighteen tasks goes from between 68 and 70 to between 70 and 76.
- **Revised on 2026-12-24: Codex's working time for M1-04 is 6 to 8 hours, from 3.** The independent review of M1-04 judged 3 low: the task adds a second toolchain, a crate, changes to two commands, tests on the built program and the first page. The founder's 8 hours for M1-04 stay, and no founder figure moves. Codex's total for the eighteen tasks goes from between 70 and 76 to between 73 and 81.
- **Revised on 2026-12-26: Codex's working time for M1-05 is 4 to 6 hours, from 2.** The independent review of M1-05 judged 2 low once the contract was written out: the worked amounts, seventeen deliberate faults, the lint check, the rule moved into `menu` and the tests over the seeded menu. The review itself is about 2 hours. The founder's 6 hours for M1-05 stay, and no founder figure moves. Codex's total for the eighteen tasks goes from between 73 and 81 to between 75 and 85. The table's total row had still read 70 to 76 after the M1-04 revision, and is corrected here.
- **Added on 2026-12-27.** M1-19 was approved by the owner that day, and its figures entered the totals in the reconciliation of 2026-12-28, below. M1-20 and M1-21 are Draft, and stay outside the totals. M1-19, independent local development: 5 founder hours, 10 to 14 Codex hours in all, of which about 4 are done and kept, and about 3 of review. These were 3, 4 to 6 and 2 before the owner replaced the proxy with direct calls on 2026-12-27, which brought backend code and its tests into the task. M1-20, the production architecture prototype: 8 to 10 and 5 to 7, with the WebSocket checks. M1-21, the first deployed environment: 30 to 45 and 12 to 20, a planning figure until the prototype reports. The totals above stay those of the eighteen tasks of the local milestone. M1-20 and M1-21 are outside it (P-1), and none of the three is counted until the owner approves it.
- **Reconciled on 2026-12-28, when the owner accepted M1-22's planning figures.** Two tasks have been added to the local milestone since the totals were set, and both now stand in the tables above.
  - M1-19, completed: 5 founder hours and 10 to 14 Codex hours.
  - M1-22, Draft: 10 founder hours, between 8 and 16, 16 to 24 Codex hours, and about 5 of review. The 8 assumes each stage passes at the first attempt, and the 16 a second correction round for supervision or for the comparison with the script. Codex's hours include about 5 of runtime verification and about 3 for a Linux container. A native Linux run is not in them. **Replaced on 2026-12-30, for the narrowed task, and accepted by the owner that day:** 7 founder hours, between 5 and 10, 10 to 15 Codex hours, and about 4 of review. "Revised on 2026-12-30", below, has the totals.
  - The tasks' founder hours go from 206 to 221, and the totals from 162, 227 and 332 to 175, 242 and 353. Codex's total goes from between 75 and 85 to between 101 and 123.
  - Both tasks come before checkpoint C, so every checkpoint moves by their 15 hours: C from 125 to 140, D and E from 160 to 175, and F from 190 to 205.
  - **Nothing is counted twice.** M1-19's 5 hours are counted once, at the approved figure, in all three columns. Review and Codex time are not founder hours. M1-20 and M1-21 are outside the local milestone and stay outside these totals.

- **Revised on 2026-12-28, when the owner split M1-06.** The owner accepted these planning figures, and the totals they give, later that day. M1-24 was outside these figures until the owner approved its own, in the next entry.
  - M1-06 was 14 founder hours and 4 Codex hours for the session, the cart and the details together. Its pre-implementation review judged that low once the contracts were written out: 16 to 20 founder hours, 14 to 20 Codex hours and 4 to 5 of review, before any split.
  - It is now two tasks. M1-06, ordering sessions and request security: 13 founder hours, between 10 and 18, 12 to 16 Codex hours and about 4 of review. M1-23, cart management and customer details: 11 founder hours, between 9 and 16, 9 to 12 Codex hours and about 3 of review. Together they are 24 founder hours, 21 to 28 Codex hours and about 7 of review.
  - The 24 is the top of the review's range, 20, and about 4 for a second approval, review, acceptance, closure and pull request, as when M1-03 was split. Codex's hours include its runtime verification, and for M1-06 the browser checks in Chrome and Safari.
  - **M1-06 was first proposed at 11 and 9 to 12, and raised after the independent recheck of the two specifications.** It judged that low against M1-19, which took 10 to 14 Codex hours for a smaller contract in the same layer: M1-06 adds a migration, six settings, a second counter, shell work, browser checks in two browsers and its deliberate faults, twenty-five then and thirty-one after the owner's refinements. If its cookie check stops the work, the hours rise again.
  - The tasks' founder hours go from 221 to 231: 221, less the 14 that M1-06 had, plus 13 and 11. The totals go from 175, 242 and 353 to 184, 252 and 367. The optimistic and conservative figures replace M1-06's old share, 10 and 20, with 10 and 18 for M1-06 and 9 and 16 for M1-23. Codex's total goes from between 101 and 123 to between 118 and 147.
  - Both tasks come before checkpoint C, so every checkpoint moves by 10 hours: C from 140 to 150, D and E from 175 to 185, and F from 205 to 215.
  - **Nothing is counted twice.** M1-06's 14 hours are removed before the two tasks' hours are added. M1-06 stays in the row of the eighteen tasks at 13, and M1-23 joins the row of added tasks at 11. Review and Codex time are not founder hours.

- **Revised on 2026-12-28, when the owner approved M1-24's place and estimate.** M1-24, customer data retention and deletion: 12 founder hours, between 9 and 18, 10 to 14 Codex hours and about 4 of review.
  - The tasks' founder hours go from 231 to 243. The totals go from 184, 252 and 367 to 193, 264 and 385, by the task's 9, 12 and 18. Codex's total goes from between 118 and 147 to between 128 and 161.
  - **The checkpoints were recalculated, and none moves.** Each is the realistic task hours up to it, in the order of section 7. C, after M1-10: 8, 12, 12, 16, 8, 5, 6, 13, 11, 10, 8, 15, 10 and 16, which is 150. D and E, after M1-13: 12, 10 and 13 more, which is 185. F, after M1-16: 7, 9 and 14 more, which is 215. M1-24 follows F, at 227, and M1-17 ends the tasks at 243. With 15 for problems that appear when tasks meet and 6 for the handoff updates, the total is 264.
  - **Nothing is counted twice.** M1-24 is counted once, in the row of added tasks.

- **Revised on 2026-12-28, when the owner approved M1-25 and its estimate.** M1-25, trusted local HTTPS and development domains: 8 founder hours, between 7 and 12, 11 to 16 Codex hours and about 4 of review. The independent review judged the first figures, 10 to 14 and about 3, low against M1-19: two browsers, new crates with a licence review, and hands-on setup. The founder's hours include the one-time setup of the owner's computer.
  - The tasks' founder hours go from 243 to 251. The totals go from 193, 264 and 385 to 200, 272 and 397, by the task's 7, 8 and 12. Codex's total goes from between 128 and 161 to between 139 and 177.
  - **It comes before M1-06, so every checkpoint moves by its 8 hours,** recalculated in the order of section 7: C from 150 to 158, D and E from 185 to 193, and F from 215 to 223. M1-24 then follows at 235, and M1-17 ends the tasks at 251. With 15 for problems that appear when tasks meet and 6 for the handoff updates, the total is 272.
  - **M1-06's own figures stand.** Its first feasibility check ran once and is run once more, which its range allows for. The disposable cookie probe over HTTPS is counted in M1-25 and nowhere else.

- **Revised on 2026-12-29, when the owner approved M1-26 and its estimate.** M1-26, local database destination safety: 5 founder hours, between 4 and 8, 8 to 12 Codex hours and about 3 of review. The independent review judged the first figures, 3 hours and 4 to 7, low against M1-05 and M1-19: a separate task's approval, review, closure and pull request are about four founder hours by themselves.
  - The tasks' founder hours go from 251 to 256. The totals go from 200, 272 and 397 to 204, 277 and 405, by the task's 4, 5 and 8. Codex's total goes from between 139 and 177 to between 147 and 189.
  - **It comes before M1-06, so every checkpoint moves by its 5 hours,** recalculated in the order of section 7: C from 158 to 163, D and E from 193 to 198, and F from 223 to 228. M1-24 then follows at 240, and M1-17 ends the tasks at 256. With 15 for problems that appear when tasks meet and 6 for the handoff updates, the total is 277.
  - **Nothing is counted twice.** M1-26 is counted once, in the row of added tasks. M1-06's and M1-22's figures stand: the six names M1-06 adds are a few lines, and M1-22 inherits what M1-26 builds.

  **For M1-07 and later tasks.** M1-07 waits for M1-22, which by the calendar formula adds about five days at 15 founder hours a week before it starts, and saves writing the scheduler's local stand-in twice: once in the shell script and again in its replacement. Every later task runs its gate through the new tool, so a fault in the tool would stop all of them. That is why M1-22's verification is as heavy as it is. **This paragraph is of 2026-12-28.** From the owner's decision of 2026-12-30 the script is kept, there is no replacement and no new tool, and the stand-in is written once, in the tooling as M1-22 leaves it.
- **Revised on 2026-12-30, when the owner approved the narrowed M1-22 and its estimate.** M1-22, development tooling reliability and onboarding: 7 founder hours, between 5 and 10, 10 to 15 Codex hours and about 4 of review, where the task as first written had 10, between 8 and 16, 16 to 24 and about 5. The rewrite, its crates, its launcher and its Linux container are gone, and what remains is a read-only doctor, a guard, four messages and tests.
  - The tasks' founder hours go from 256 to 253. The totals go from 204, 277 and 405 to 201, 274 and 399, by the task's 3, 3 and 6. Codex's total goes from between 147 and 189 to between 141 and 180.
  - **It comes before M1-07, so every checkpoint moves by its 3 hours,** in the order of section 7: C from 163 to 160, D and E from 198 to 195, and F from 228 to 225. M1-24 then follows at 237, and M1-17 ends the tasks at 253. With 15 for problems that appear when tasks meet and 6 for the handoff updates, the total is 274.
  - **Not in these figures:** the Linux CI checkpoint, which M1-21 carries and which is outside M1's totals.
- **Revised on 2026-12-30: Codex's working time for M1-07 is 10 to 14 hours, from 3.** The pre-implementation review judged 3 low once the task was written out: a migration with a function, a module, a route, the health path, a generated secret in the settings file, the development program's stand-in, the doctor's case, tests on a real process and 18 deliberate faults. The review itself is about 4 hours. The founder's 8 hours for M1-07 stay, and no founder figure or checkpoint moves. Codex's total goes from between 141 and 180 to between 148 and 191.
- **Revised on 2026-12-31: Codex's working time for M1-08 is 14 to 20 hours, from 5, and its review about 4 hours, from 1.** The owner accepted both that day, after the pre-implementation review. The task was a sketch from before the tasks were written out in full: it now has a migration of four tables, the nine steps, two limits, the changed cart and session answers, and 59 criteria. The founder's 15 hours stand, so no total of founder hours and no checkpoint moves. Codex's total goes from between 148 and 191 to between 157 and 206. M1-09 gained scope the same day, and its figures are revised at its own review.
- **Revised on 2026-12-31, when the owner approved M1-09: founder 16 to 20 hours, from 10; Codex 18 to 26, from 3; review 5 to 6, from 1.** They are the independent reviewer's figures, and the owner set them as estimates and not as limits. The task was a sketch: it now has two transactions for a confirmation, a response budget with a limit the database enforces, the completion job, the expiry sweep with its lookup function, three tests of a real process, six carried findings, and 62 criteria. The tasks' founder hours go from 253 to between 259 and 263, and Codex's total from between 157 and 206 to between 172 and 229. The table of totals below and the checkpoints after M1-09 are not recalculated here: each realistic figure is 6 to 10 founder hours higher, so the realistic total is between 280 and 284.
- **Codex's working time is not added to the founder's.** It is elapsed time in which code is being written and tests run, much of it unattended. The founder hours already assume that Codex writes the code.
- **Independent review** by Claude Code is included in the founder hours as the time the owner spends starting a review, reading its findings and deciding. The review itself takes about an hour of elapsed time for a task, and that hour is not a founder hour and is not added. Review time is counted once.
- **Not included:** real voice testing, the real-tablet test, a cloud environment, and anything in M2.
- **Against the delivery plan.** Its realistic 280 hours included about 62 hours of specification and design, now done, and 22 hours of deployment, now outside the plan. What remained was about 196 hours. This plan's 274 is above it. Of those hours, 12 are the two tasks added in December 2026, 10 are the split and re-estimate of M1-06, 12 are M1-24, 8 are M1-25, and 5 are M1-26.

**Calendar,** by the delivery plan's own formula: months = hours ÷ (weekly hours × 4.33 − 5).

| Hours a week | C: web order accepted (160 h) | D and E: on the order screen, to collection (195 h) | F: telephone order (225 h) | M1 complete (274 h) | Conservative (399 h) |
|---|---|---|---|---|---|
| 15 | 2.7 months | 3.3 | 3.8 | 4.6 | 6.7 |
| 25 | 1.5 | 1.9 | 2.2 | 2.7 | 3.9 |
| 40 | 1.0 | 1.2 | 1.3 | 1.6 | 2.4 |

The hours at each checkpoint are the realistic task hours up to it, in the order of section 7.

**Largest schedule risks.**

1. **Isolation in M1-02.** Row-level security with a connection pool, and the lookup functions running under their owner's policies, are the least certain part of the design and are still pending a runtime test. If a lookup function cannot work as designed, the task stops and the design is challenged before anything else is built.
2. **Acceptance in M1-08 and M1-09.** They hold the most concurrency in M1, and are the most likely to need several review rounds. They were one task and are split so that each review stays readable.
3. **SQLx's checked queries with row-level security and a separate migration role.** The build-time check needs a migrated database and the right role. M1-01 sets up the check and has no checked query, so friction here is found in M1-02, the first task with tables.
4. **The order screen's sound and polling on a real tablet.** It cannot be settled without hardware.
5. **The telephone half.** The four voice operations are our own interface and can be built and tested locally. The two call notifications in M1-15 follow Telnyx's documented format while Telnyx is still provisional, and the way the per-call value travels is unverified. That code is kept in the HTTP adapter so that a change of provider rewrites only it (P-9).
6. **Rework.** Each task assumes one correction round. Two is not unusual for the first tasks, while conventions settle, and is likely for M1-08, M1-11, M1-12, M1-13 and M1-15, which carry the most rules.

## 11. How a task moves

The workflow is the one in `AGENTS.md`. Nothing is added to it.

Amended on 2026-12-29, by the owner's decision, so that each task is fully verified at run time once. The rules of identity and reuse are in `AGENTS.md`, under "Development workflow", and the steps below add only what is this plan's own.

1. **Prepare and approve.** Claude Code writes the task and reviews it before approval. The owner reads the task file and moves it from Draft to Approved. Nothing starts before that.
2. **Feasibility.** Codex reads the task and the documents it cites, and says whether anything blocks it, including each dependency it would add. It may try the tools in disposable temporary projects and isolated databases outside the repository, and removes them afterwards. A concrete problem with the design stops the task and comes back to Claude Code and the owner.
3. **Implement.** Codex creates one local branch for the task, implements it, and writes the tests the task names. It runs focused checks while it builds, and `make check` once before it hands off. It does not push, and it leaves the work uncommitted. The task file stays Approved until closure.
4. **Self-review.** Codex inspects its own work statically, and runs nothing.
5. **Review.** Claude Code reads the actual files and what changed in them, statically, with its independent reviewer, and reports findings with a severity, or says there are none. It runs no build and no test. The review is saved to `reviews/`, as a generated file that is not committed, and it names the files that are the task's candidate.
6. **Correct and recheck.** Codex fixes confirmed findings with focused regression tests, or disagrees with evidence. Claude Code verifies each fix against its finding, and has a correction to a sensitive boundary inspected again independently.
7. **Verify, once.** Codex runs the final runtime verification on an exact export of the reviewed candidate, in a cleared environment with disposable resources: the task's setup, `make check`, and every required demonstration that no unchanged earlier record already shows. Its report gives the candidate's Git tree, the exact commands and their real output, with any password, connection string, token or other secret replaced by `[redacted]`, and says what was run and what was reused.
8. **Accept.** Claude Code checks that the review and the runtime report are about the current candidate and support every criterion, and runs nothing. The owner does the manual check where the task has one, accepts the task, and in the same message authorizes its closure and publication.
9. **Close.** Claude Code commits the candidate, requires the commit's tree to equal the verified tree, commits the documentation separately, pushes the task branch and opens one pull request (P-14). The task moves to Completed. At a task whose `Checkpoint` row names a checkpoint, Claude Code first runs one independent gate on the candidate, before it commits.
10. **Merge and sync.** The owner merges the pull request by hand in GitHub, with a merge commit. Claude Code then verifies the merge and brings local `main` up to date, and commits nothing.
11. **Record.** The task file holds the detailed record of completion. `HANDOFF.md` holds the current state and the next actions, in a few lines at each closure, and the owner runs `/handoff update` at a checkpoint. `README.md` changes only when what a developer must know changes. `README.md` and `HANDOFF.md` are written by Claude Code: where a task needs words in them, Codex gives the commands and facts in its report.
12. **Next.** The owner approves the next task. Tasks are approved one at a time, or a few at a time where they do not depend on each other's review.

No further agent or process is introduced.

**Definition of done, for every task.**

- Every acceptance criterion in the task is met, and every test it names exists and passes.
- `make check` passes in Codex's final runtime verification, on an export of the reviewed candidate, and its report gives the exact commands run and their real output.
- The implementation commit's tree equals the verified candidate's tree.
- A test fails when the behaviour it protects is broken. A test that cannot fail does not count.
- A migration comes with the regenerated schema snapshot and query metadata, in the same change.
- Nothing outside the task's scope is changed, and no dependency is added beyond those approved.
- No secret, credential or real customer detail is in the repository, a test, a log line or the report. Command output is redacted before it is reported.
- Claude Code's review has no open required finding, of any severity, and each fix has been verified. An optional finding is fixed or deferred by the owner's decision.
- The owner has done the manual check, where the task has one, and has accepted the task and authorized its closure.

## 12. The owner's decisions

Decided by the owner on 2026-12-21, except where the status says otherwise.

| # | Decision | Status |
|---|---|---|
| P-1 | M1 is built and demonstrated locally. The deployed development environment of the delivery plan's first step waits for a separate authorization | **Approved** |
| P-2 | Readiness in M1. The order screen's poll works out and shows whether the location's screen is ready, from the primary device's last confirmed refresh. Acceptance does not refuse an order for it in M1 | **Approved, for the isolated, simulated M1 demonstration only.** The production requirement is unchanged: an order is not accepted when no order screen is ready (ER3). It is built in M2, with the readiness check and the owner's alert, before any real order |
| P-3 | Pairing by hand in M1: a development tool issues a one-use code, valid ten minutes, for one location. It is held as a hash on a `device` row with the status `pending`, which also counts the failed attempts. The first device paired at a location is its primary. This adds one status value and three fields to `device` | **Approved.** Recorded in the data design |
| P-4 | What M1 leaves out of staff follow-up, because callback requests, the review route and order flags are M2. (a) `needs_staff` says that no order was placed and that the customer should telephone the restaurant, and creates nothing. The quote is recorded as not accepted, with its reason. (b) The web checkout has no special-instructions field. (c) As first proposed, a changed allergy answer after acceptance gave `locked` and nothing more. (d) The telephone grace of decision D-14 at the end of ordering hours is not applied. (e) The simulated acceptance text is recorded only when the customer chose to receive texts | **Approved as modified.** (c) is replaced: the order stays locked, and an allergy answer of yes or uncertain after acceptance raises a visible warning for staff, recorded as an `order_event`, as section 2 describes. The M2 table `order_flag` is not introduced. Real callbacks stay deferred. The simulated notices for an order that was not accepted or whose confirmation expired, and the telephone kitchen note, are kept as planned. (a), (b), (d) and (e) stand as proposed |
| P-5 | A kitchen note sends the order to staff when it contains one of a short, fixed list of word stems, compared without regard to case: `allerg`, `anaphyl`, `epipen`, `intoleran`, `celiac`, `coeliac` | **Approved provisionally.** It is an added escalation only. It never replaces the explicit allergy question, and it is never used to infer that food is safe |
| P-6 | This plan ends at "built and demonstrated locally". That is not the delivery plan's M1 exit. Its telephone criteria with a real voice candidate, and the tablet test, stay open and need their own authorization | **Approved** |
| P-7 | The dependencies in section 6, including Docker Compose for local PostgreSQL, a Makefile, and a GitHub Actions workflow that only runs checks | **Approved.** The list in section 6 is approved. Each dependency is introduced only when its assigned task needs it. Exact stable versions and compatibility are verified during implementation, `Cargo.lock` is preserved, and nothing further is added without approval |
| P-8 | The interface details and the values in section 2, to be added to the interface design when approved | **Approved for M1-01, with one modification.** `APP_ENV` accepts explicitly supported values only, and a missing, empty or unknown value is rejected. For M1-01 the application binds to loopback, and no deployment configuration is introduced. The health path is `GET /health` in every environment, which the owner chose on 2026-12-21 over `/healthz` because of Cloud Run's reserved paths, with no alias. **On 2026-12-22 the owner approved the parts M1-18 and M1-03 use:** 404 for an unknown, invalid or undecodable public code and for a restaurant that is suspended or offboarded; 429 with `rate_limited`; 503 with `unavailable` for confirmed temporary database unavailability; 500 with `internal` for an unexpected failure and for a panic; the `request_failed` log event with its four kinds; no `Allow` header on a 404; 120 requests a minute for a client address on one counter shared by the public profile and menu, counted on the connection's own address with no forwarded header trusted, in bounded memory; C1's reasons `outside_hours` and `no_hours`; and an empty `notices` in C1. **On 2026-12-23 the owner revised the limit and the failure event for M1-18:** every request to a limited path is counted whatever its method, with 404 within the limit and 429 past it for a method the path does not take, and HEAD refused explicitly and answered with no body; every 5xx answer has exactly one failure event, with the kind `status` where no cause was recorded; and a limited route reached without a connection address is answered 500. The owner also approved, that day, the field names, naming conventions and structure of C1 and C2, with the clarifications recorded in section 13. **On 2026-12-26 the owner approved the parts M1-05 uses,** with the decisions recorded in section 13: the seven kinds of cart problem; a quantity below one, an unknown item or option and a repeated option as a malformed cart; an empty cart priced as zero; and 50 as the most of one item on a line. **On 2026-12-27 the owner approved the cross-origin contract M1-19 uses.** **On 2026-12-28 the parts M1-06 and M1-23 use were written out in full,** by the owner's decision D1 of that day, and are in each task under "Exact values". **The owner accepted those values later on 2026-12-28,** with the refinements section 13 records, and both tasks stay Draft. Three values were added by the refinements, and the owner approved them at a third review that day: the challenge sent with a 401, and the supported largest unit price and tax rate. **On 2026-12-30 the owner approved the parts M1-07 uses:** the scheduled path's header, its answers 204, 401 and 503, a challenge of its own on the 401, the health reason `runner_stalled`, and the `job_failed` log event. They are written out in that task under "Exact values". **On 2026-12-31 the parts M1-08 uses were written out in full,** in that task under "Exact values", and the owner approved them that day, with the task. **Later on 2026-12-31 the parts M1-09 uses were written out in full,** in that task under "Exact values", and the owner approved them that day, with the task. **The rest of P-8 is pending,** and each part is needed before the task that first uses it |
| P-9 | The telephone tasks and voice testing. Either authorize testing of a voice candidate before M1-15, so that the call notifications are built against a provider that has been tried; or build M1-15 against Telnyx's documented format and accept that its adapter may be rewritten | **Deferred.** To be decided before M1-15. No paid provider testing is authorized |
| P-10 | A cart with no lines cannot be confirmed: the outcome is `incomplete`. And the provisional wording in section 2 | **Approved.** The wording stays provisional |
| P-11 | Verification codes in M1: no verification step at all | **Approved, for the isolated, simulated M1 demonstration only.** The production requirement is unchanged: an unpaid web order needs a verified number (E6, ER2). It is built in M2, before any real order |
| P-12 | Alternatives for a sold-out item: up to three available items from the same category, in the menu's order | **Approved provisionally.** Extended on 2026-12-26, for M1-05: an item that can no longer be ordered carries alternatives too; an available item is one that can be ordered and is not sold out that day; the item itself and an item marked as needing staff are never offered; and each alternative is an identifier and a name |
| P-13 | An item that sells out, or a price that changes, between pricing and confirmation: the quote is priced again, a new revision is issued that shows the problem or the new price, and the outcome is `reconfirm`. Nothing is accepted | **Approved** |
| P-14 | Whether task branches may be pushed, so that the checks workflow runs on GitHub | **Revised by the owner on 2026-12-21, when M1-01 was closed.** The existing GitHub repository may remain public. Approved project documentation and application code may be published. Task branches may be pushed with the owner's authorization. Completed and accepted tasks may be merged into `main` with the owner's authorization. Local `make check` remains the mandatory acceptance gate. GitHub Actions execution remains deferred until the owner separately authorizes it. The existing workflow file remains uncommitted. No automatic deployment is authorized. Secrets, credentials, private prospect information and sensitive personal data must never be published. **As first decided, earlier on 2026-12-21:** no pushes; `make check` on the founder's computer is the acceptance gate; the checks workflow is written by Codex and left uncommitted, and is not run or pushed. M1-01 was implemented and reviewed under that first decision |

## 13. Independent review

### Before the tasks were written

The `architecture-reviewer` read the first version of this plan on 2026-12-21. It found the sequence sound, the single package right, nothing overengineered, and all 23 tables and 21 requests assigned once. It found seven Medium defects, all in what the plan left unstated. Each was checked and applied.

| Finding | Resolution |
|---|---|
| The M1 security controls and the second-location guard belonged to no task | A coverage table for them, and a ruling on the guard |
| The health path was under-specified, and would have failed a version with no traffic | Defined by the runner's heartbeat and the schema, in section 2 |
| The test structure would not work: a binary cannot be imported by tests, a shared database makes job tests unreliable, and some waits cannot be moved in a record | A library with a thin main, a database for each test, and three rules for time |
| Development tools and a local secret sat in the production binary | Tools are Cargo examples. The scheduled path refuses every call unless configured as local |
| The plan called M1 complete on a simulator | Reworded. The delivery plan's exit stays open (P-6), and voice testing is a decision (P-9) |
| Refusing orders for readiness in M1 pulled an M2 rule forward | Readiness is shown in M1 and enforced in M2 (P-2) |
| Some rulings were new rules, and some were missing | Moved to the owner as P-4, or added |
| Smaller points: module ownership, the alert's task, the critical path, arithmetic, three light estimates, missing dependencies | Applied. Acceptance was split into two tasks, and the total rose from 193 to 205 hours |

### After the tasks were written

The `requirements-analyst` read the plan and all seventeen task specifications on 2026-12-21. It confirmed the counts, 23 tables and 21 requests, and that the plan and the tasks agree on them. It found the sequence, the coverage and the discipline about scope sound, nothing overengineered, and every task correctly marked Draft. It found nine High defects. Each was a place where a task said what must happen and left a value, an outcome or a boundary unstated, so that Codex would have had to invent it.

| Finding | Severity | Resolution |
|---|---|---|
| An empty cart could have become an order | High | `incomplete` (P-10) |
| Tests and demonstrations depended on the hour they were run | High | An always-open and an always-closed restaurant in the test data and the seed |
| Three tasks needed things their stated predecessors did not provide | High | Dependencies corrected for M1-11, M1-13, M1-14 and M1-16 |
| The order actions cited an outcome that does not exist, and left bounds unstated | High | 409 `invalid_transition`, and the bounds, in section 2 |
| The order screen listed items no screen request returns, and reloaded itself against the interface design | High | The list comes from the public menu. The page asks staff to reload |
| Confirmation listed four outcomes the interface design does not give it, and left the result of a late sold-out item open | High | Only the seven outcomes. P-13. Reasons and what-changed values in section 2 |
| Two races and a dropped call after confirmation were not covered | High | Added to M1-08 and M1-16 |
| Call sessions left a repeated call-start, an unknown number and the call's outcome undefined | High | Defined in M1-15 and section 2 |
| Pairing did not say how a code finds its location, and the poll left several fields open | High | The code begins with the public code. Fields in section 2 |
| The plan ruled out verification codes as if it were settled | Medium | Now the owner's decision, P-11 |
| Values that no document supplies: limits, intervals, lengths, codes, wording | Medium | Three tables in section 2 |
| Criteria that could not be observed; M1-01's health rule against migrate-before-code; a workflow that needs a push | Medium | Reworded. P-14 |
| Unassigned requirements: alternatives, the location lock on a sold-out change, the cross-location test, the screen's cross-site check, the confirmation limit for a number | Medium | Assigned. P-12 |
| Smaller points: fields ahead of M1, plan and task disagreements, estimates for three tasks | Low | Applied. The total rose from 205 to 211 hours |

The reviewer judged that M1-01 was ready once its three edits were made and P-1, P-7 and P-8 were decided, and advised against approving beyond M1-05 until the High findings were corrected. They are corrected here and in the tasks. The third review, below, checked those corrections.


### After the owner's decisions of 2026-12-21

The owner decided P-1 to P-14 as section 12 records, and required eight corrections before M1-01 is approved. They were made, and the `architecture-reviewer` then read M1-01, those corrections and the nine High findings above, on 2026-12-21. It found no Critical or High defect, nothing overengineered and nothing in M1-01 that contradicts an approved design. It did not run anything, and did not check the dependency versions or the tools' behaviour.

| Finding | Severity | Resolution |
|---|---|---|
| A repeated late allergy answer had no defined answer, so a caller who lost the first answer might never be told | Medium | The `locked` answer carries `allergy_alert`, true on a repeat too |
| The order screen never showed the poll's `notices`, so staff would not see the simulated staff callback | Medium | M1-13 shows them. The customer's `allergy_alert` is left out of the poll |
| A call's outcome could not become `order_accepted` after the caller hung up, because it was already stored | Medium | Worked out when read, in M1. The stored field arrives in M2 |
| A repeated call-start was described two ways | Medium | A seen identifier changes nothing. A new identifier for the same call replaces the per-call value |
| M1-01: how the database is reached, a missing dbmate table, and two test methods that could not work as written | Low | Stated in M1-01 |
| The workflow's service password cannot be generated by the job | Low | Superseded by the owner's clarification below: the workflow starts PostgreSQL with `make db-up`, which generates its credentials while it runs, and holds no credential at all |
| The dependency list was not exact in three places | Low | `tower-http` starts in M1-04, the client programs are named, and passwords use standard shell tools |
| Smaller points: the pairing tool's role, S1's failure answer, `uncertain` on the web request, a late answer on a collected order, where the screen finds its location's code, M1-07's setting names, the wording of the last estimate row | Low | Applied |
| Of the nine earlier High findings | | Six fixed. Three partly fixed, which are the second, third and fourth rows above |

The poll's own `flags` list, which the interface design already has, now carries the late allergy warning in place of a new field. **These last corrections have not themselves been reviewed.** The advice above still holds: each task from M1-06 onwards should be read once more against the interface design when it comes up for approval.

### The owner's approval of 2026-12-21

The owner approved the plan, P-7, and P-8 for M1-01, and approved M1-01, with five clarifications. All are applied to M1-01 and to this plan: the outage test accounts for pooled connections, and one limit covers the whole health operation; the application's role cannot create a temporary table, and the database-level privileges reach every copied test database, with the refusal's cause asserted; the query check's success with no checked query does not depend on a warning; the workflow file is left uncommitted and generates its credentials while it runs; and Codex may verify tool behaviour in disposable projects outside the repository.

A consistency check against the architecture, the security design and the interface design found one conflict, and the owner resolved it: `/healthz` became `/health`, because Google's documentation reserves some paths ending in z on Cloud Run, where the security design's uptime check and release check read the health path. These last changes were checked by Claude Code and have not been independently reviewed.

### M1-01 closed, and P-14 revised, on 2026-12-21

The owner did checkpoint A and accepted M1-01 as completed on 2026-12-21. Its implementation commit, the verification behind it and the observations carried forward are recorded under "Completion" in [M1-01](../../tasks/M1-01-backend-foundation.md).

On the same day the owner revised P-14, as section 12 records. The first decision, no pushes, held while M1-01 was implemented and reviewed. The owner then authorized pushing the task branch, and afterwards merging it into `main`. What did not change: `make check` on the founder's computer is the acceptance gate, the checks workflow file stays uncommitted, and GitHub Actions is not run until the owner authorizes it. Sections 8 and 11 were reworded where they still described a blanket prohibition on pushes. No other decision was changed.

### M1-02 corrected before approval, on 2026-12-21

A focused review of M1-02 by Claude Code and the `architecture-reviewer`, made before any implementation, found no reason to reopen the isolation design, and found that the task left rules for Codex to invent. Four would have stopped the first run or let the isolation tests pass for the wrong reason: the application's role's table privileges were not stated; the check for a table without a policy looked only at tables with a `restaurant_id` column, which leaves out `restaurant` itself; the resolver could not be made the owner of a function with the roles as M1-01 built them; and the first real migration would break two of M1-01's health tests. Seven further corrections concerned what a refusal must look like, the volatility of the function that reads the restaurant, how a test reaches the pooled connection, references between restaurants, schema details, the resolver's access to `owner_account`, and smaller points. All are applied to [M1-02](../../tasks/M1-02-restaurant-isolation.md). Nothing was run.

The owner decided seven points on 2026-12-21. They are applied in M1-02, and in the data design where they change it.

| # | Decision |
|---|---|
| 1 | In M1-02 the application's role may read `restaurant` and `location` under their policies, read dbmate's table, and execute the function that reads the restaurant and the two lookup functions. It has no access to `owner_account` or `admin_account` until an approved task needs it. Its effective privileges are defined and tested |
| 2 | The migration role is a member of the resolver role, able to act as it, without inheriting from it and without administering it. A migration gives the resolver the right to create in the schema only for the change of ownership, and takes it away in the same transaction. The application's role is never a member |
| 3 | A location's public code is 3 to 40 lowercase ASCII letters, digits and inner hyphens, unique across the platform, and never changed once issued |
| 4 | A location's status is `active` or `inactive` in M1. A partial unique index allows at most one active location for a restaurant |
| 5 | An owner's email is stored in lowercase and is unique in the database. The account model is unchanged. An owner of several restaurants needs a different email for each |
| 6 | The resolver's access to `owner_account` waits for M2. In M1-02 it reads only the columns of `restaurant` and `location` that the two lookup functions need |
| 7 | The protection against a reference between restaurants is proved in M1-02 on a fixture table with a composite foreign key, and again on the real tables by every task that adds such a reference |

The owner then accepted the corrections and settled seven final points, also on 2026-12-21.

| # | Final clarification |
|---|---|
| 1 | An administrator's email is stored in lowercase and is unique in the database. An administrator account's status is `active` or `disabled`. Administrator and owner accounts stay separate tables |
| 2 | The `audit` module is created by the first task that gives it something to do. No empty module is created |
| 3 | The database refuses an ordinary update that changes a public code, including one made by the migration role. No protection is claimed against a deliberate change of the schema by the table's owner |
| 4 | Nothing that reaches the pool without a restaurant is compiled into a normal build. Tests that need the private pool live inside `db`, compiled only for tests, and still use the real opener and real pooled connections |
| 5 | `make prepare` is the one command that writes the query metadata. `make check` only verifies, and never writes the snapshot or the metadata. A removed and an out-of-date metadata file are each shown to fail `make check` |
| 6 | A credential that begins with a public code separates the code from what follows with a period. Section 2 records it, and M1-06, M1-11 and M1-15 each carry a sentence. The pairing code keeps its approved form, with a hyphen |
| 7 | The catalogue test requires exactly the standard policy on each protected table, and the resolver's policies only where they are listed. Any other policy fails it. The resolver may use the schema and may not create in it |

**The owner approved M1-02 on 2026-12-21,** once these were applied. The corrections and clarifications were checked by Claude Code against the architecture, the data design, the M1-01 implementation and this plan, and have not been independently reviewed.

### M1-02 closed on 2026-12-22

The owner accepted M1-02 as completed on 2026-12-22. Its two commits, the verification behind them, what the eight feasibility checks found and the observations carried forward are recorded under "Completion" in [M1-02](../../tasks/M1-02-restaurant-isolation.md).

What the closure changed in this plan, and what it fixes for later tasks:

- **The snapshot comparison** in `make check` leaves out the two header lines that record the PostgreSQL versions. Section 5 says so.
- **No account is seeded** in M1-02. Section 8 says so.
- **A fault was found by the clean-checkout verification, after the first acceptance.** With migrations present, the built program dropped log lines that every test showed as written, because the tests read a logger installed for one test thread. It was corrected in a second commit, with a test that starts the built program. The owner approved the change to `backend/src/http.rs`, which the task had not listed.
- **Recommended for later tasks, and not yet decided by the owner:** a criterion about what the running program logs is tested on the built program; and a task's verification includes the gate and the task's observable results from a clean checkout of its commit, before it is published.
- **Deferred by the owner:** the mislabelled reason when PostgreSQL ends a session during the health read, until before the first deployed environment; and a guard against views in the catalogue test, until the first task that introduces a view or a materialized view.

The estimate for M1-02 was not revised, and the hours actually spent were not measured.

### M1-03 split, and M1-18 added, on 2026-12-22

**What happened.** A focused review of M1-03 before implementation found five blocking problems and twelve required corrections. The owner accepted them and M1-03 was rewritten as one task in two parts. A second review, by the `architecture-reviewer` with Claude Code's own reading, found that the first part could not be reviewed before the second, and twelve more corrections. The owner then split the task. Both tasks were Draft then.

| Task | Holds |
|---|---|
| [M1-18](../../tasks/M1-18-http-foundation-and-reliability.md), HTTP foundation and reliability | The error table, the `Allow` header, the failure event, panic handling, an unexpected status, the request limiter, the connection's address, an undecodable path value, the settings, and a test program that proves them on a real process |
| [M1-03](../../tasks/M1-03-menu-hours-public-menu.md), menu, hours and the public menu | The six tables, the seed, the rules for hours and the business day, C1 and C2, and proof that the two routes use what M1-18 built |

**The number.** M1-18 was the next free number on `main`. The proposal to move to Go, set aside on the branch `migration/go`, uses M1-18 and M1-19 as working names for its own tasks. If that proposal is ever reopened, its tasks take new numbers. No existing task was renumbered.

**The owner's decisions of 2026-12-22.** Each task lists its own. Together:

| Subject | Decision |
|---|---|
| The split | Two tasks, each with its own approval, branch, review, verification report, pull request and closure. M1-03 depends on M1-18 being completed and merged |
| Public errors | 404 for an unknown, invalid or undecodable code and for a restaurant that is suspended or offboarded. 429 past the limit. 503 for confirmed temporary database unavailability. 500 for an unexpected failure and a panic. `/health` unchanged |
| The failure event | One sanitized event with four kinds: `panic`, `database`, `unavailable` and `status`. A panic's `detail` is `none` when no safe location can be established. This settles M1-01's observation O6 |
| The limit | 120 a minute for a client address, one counter for C1 and C2, the connection's own address, no forwarded header, bounded memory with explicit removal. Proxy-aware addresses and a limit shared between instances are deployment considerations |
| The size mark | `is_size` on `modifier_group`, with the link's mark held equal by the database, and one size group for an item |
| Pricing | A size is shown as its full price, and the base price is never counted twice |
| Archived sizes | An item with sizes and none left to show is left out of C2 |
| C1 and C2 | Approved: what they hold, the field names, the naming conventions and the structure, with the reasons `outside_hours` and `no_hours` and an empty `notices`. Hours are written as minutes and evaluated as actual instants in the restaurant's time zone |
| A required group that cannot be satisfied | An item is left out of the public menu when any required group, a size group or any other, has fewer options to show than its least. An optional group with no option is left out and its item stays. The backend keeps everything it needs to check an order independently |
| The pricing contract | A size's price is a full price. Any other option's price is an addition. An item's starting price is never added to a size's. The server is the authority for every final price |
| Reason codes | `outside_hours` and `no_hours` mean the same in C1 and on a refused confirmation. M1-08's wording was aligned. Its scope and its status did not change |
| Logging and the limiter | `unavailable` is logged at `warn`. A panic's location is logged only as a path inside the package. A method a path does not take was left uncounted by the limiter in M1. **The owner replaced that on 2026-12-23,** in the next subsection |
| Daylight saving | Settled now. A next ordering start is always later than the moment it is given at |
| Estimates | 12 founder hours and 4 Codex hours for M1-18, and 16 and 6 for M1-03, accepted as planning figures and not limits. Section 10 reconciles the total. Codex's time for M1-18 became 6 to 8 hours on 2026-12-23 |

**Where each earlier feasibility check went.** None was removed.

| Earlier check, by its number in the M1-03 drafts | Now |
|---|---|
| 1 Zone conversion types | M1-03, F1 |
| 2 Local time to an instant on the change dates | M1-03, F2 |
| 3 Minutes past midnight | M1-03, F3 |
| 4 The route's pattern in the log | M1-18, H1. M1-03 repeats it as a criterion on the real routes |
| 5 The connection's address | M1-18, H2 |
| 6 A second loopback address | M1-18, H3 |
| 7 The logger with a query on every request | M1-18, H4. M1-03 repeats it as a criterion on the built program |
| 8 The seed | M1-03, F4 |
| 9 The policy's text | M1-03, F5 |
| 10 The panic's location with the request's identifier | M1-18, H5 |
| 11 The `Allow` header | M1-18, H8 |
| 12 The size mark's foreign key | M1-03, F6 |
| Proposed by the second review: each outage mechanism's logged result | M1-18, H9. M1-03 repeats the mechanisms as criteria on C1 and C2 |
| Proposed: an undecodable path value through the real router | M1-18, H11. M1-03 repeats it as a criterion on C1 and C2 |
| Proposed: the three pieces of middleware on one router | M1-18, H8 |
| Proposed: a privilege taken away on a pooled connection | M1-18, H10. M1-03 repeats it as a criterion on `menu_item` |
| Proposed: a test starts the built example | M1-18, H6 |
| Proposed: the path of a panic inside a dependency | M1-18, H7 |

**What changed in other documents.**

- **The interface design** gained "Fixed by the HTTP foundation", an added example in its 503 row, and the proposed contract for C1 and C2 with five complete examples.
- **The data design** gained the size mark and its keys, how prices combine with worked examples, and exact rules for hours, the next ordering start, the business day and the nights the clocks change.
- **The security design** records the limit on the public pages and the two deployment considerations.
- **This plan** gained three settings, the `request_failed` log line, the eighteenth task, `chrono` moved to M1-03, and revised estimates.
- **M1-12** adds the one update grant that sold-out needs, on three columns.
- **M1-04 to M1-16** had the sentence about P-8 in their headers corrected. **M1-08** had one sentence aligned with C1's reason codes. None changed status or scope.

**For these two tasks the owner required** that a refusal is tested beside a success, that nothing depends on the hour a test runs at, that logs and side effects are verified on a real process, and that missing mandatory evidence counts as incomplete verification. Both tasks carry each. Whether they become rules for every later task is still the recommendation recorded under "M1-02 closed", and is not yet decided.

**Technical facts checked on 2026-12-22,** by reading the downloaded source of the web framework and the database driver and PostgreSQL's and Cargo's official documentation and source: the framework answers an undecodable path value with 400; it adds `Allow` outside the application's layer; the pool retries a refused connection until its wait runs out (corrected on 2026-12-23: it also keeps trying after the codes `53300` and `57P03`, and returns any other failure to connect at once); PostgreSQL refuses a session to a database that does not allow connections with `55000`; a skipped local time takes the offset before the change and a repeated one is read as standard time; Cargo builds examples during `cargo test` and sets a path variable only for the package's binary. Also confirmed from PostgreSQL 18's source and its table of codes: a session ended by the administrator is told `57P01`. **Not known until run:** whether the database driver passes that code on or reports a lost connection first. Each of these is confirmed or refuted by a feasibility check before implementation.

The two specifications were checked by Claude Code against the M1-01 and M1-02 implementation and against each other. The split and the corrections after the second review have not been independently reviewed.

### M1-18 reviewed and corrected on 2026-12-23

**What happened.** The `architecture-reviewer`, with Claude Code's own reading, reviewed M1-18 before implementation. The verdict was that changes were required before approval. Nothing needed redesign, and the task was found independent of M1-03. Two contradictions would have stopped Codex, and ten corrections and three optional improvements were listed. The owner decided the three open questions and authorized the corrections. M1-18 was still Draft then.

**The owner's decisions of 2026-12-23.** The task lists them as decisions 10 to 15. Decisions 16 to 21 followed the two later reviews of that day and the approval, below.

| Subject | Decision |
|---|---|
| The limiter and methods | Replaces the decision of 2026-12-22. Every request to a limited path is counted, whatever its method. Within the limit a method the path does not take is 404. Past it, 429. HEAD is refused explicitly and its response has no body. The shared counter, bounded memory and `/health` are unchanged |
| A 5xx answer with no recorded cause | Every 5xx answer has exactly one failure event. Where no cause was recorded it has the kind `status` and the original status. A recorded cause is never logged twice. `/health` keeps its own logging |
| A limited route reached without a connection address | 500 with `internal` and a failure event. No deliberate panic, no bypass of the limiter, the handler not run, no shared count |
| Database failures | Classed by the step that failed. `begin`, `location_by_code` and `active_locations` may change so that the steps are separate, with unchanged results and protections. `55000` is tested in both steps |
| Logging | The event's fields include `time`. A failure line and its `request` line are tied by the request's identifier, and tests show it |
| Estimates | 12 founder hours stay. Codex's working time is 6 to 8 hours. Section 10 reconciles it |

**How each finding was resolved.** All in the task file unless another document is named.

| Finding | Resolution |
|---|---|
| B1 The classes needed the step that failed, and the task forbade the change | The three functions obtain their connection as a separate step and return the classified failure. One table gives the class for each step, and anything it does not name is unexpected |
| B2 The limiter's method rule and HEAD | Settled by the owner's decision: one layer on the group counts every method. One shared way of registering a GET route refuses HEAD. GET, POST and HEAD are tested within and past the limit |
| C1 No test separated the steps for one code | `55000` in both steps, in one test at the classifier, and a demonstration that the test fails when the step is ignored |
| C2 The response helper could be weakened | It keeps every line and gains only the 429 row. A second helper serves every other body and HEAD |
| C3 A 5xx with no recorded cause left no line | The fallback kind `status`, with four fixed test routes, in the tests' server and on a real process |
| C4 The contract for test routes | Two groups. The existing one stays outside every limiter. A new, limited one is given the application's database handle and is behind the public pages' limiter. The limiter is created where the router is built |
| C5 Cases missing from the real-process list | The four status routes and `GET /probe/%FF` are on it |
| C6 A limited route without a connection address | Settled by the owner's decision, with a regression test |
| C7 The process helpers | The real-process tests live in `foundation.rs` and reuse them. `start_backend` keeps its name, arguments and behaviour |
| C8 The field `time` | In the event's table |
| C9 Two inaccurate sentences | H9's evidence is the driver's error. The retry sentence names `53300` and `57P03` |
| C10 Two loose ends | M1-07 had no word about a panic and now owns it, as a proposal in its scope. The security design now lists two deployment considerations, which is what this section already said |
| O1 Timeouts and the port | A short wait for mechanisms 1 and 2 only. Mechanism 1 holds its port with a socket that is bound and does not listen |
| O2 Test gaps | A seventh mechanism gives `io`. An unexpected 4xx and 5xx are both tested. The two concurrency scenarios have criteria |
| O3 Simpler removal | A pass runs only when the table is full and a new address arrives, and not again before the earliest end among the held entries. No pass while the table has room, and no repeated pass over a table full of live entries |

**The feasibility checks.** The eleven stay. H8 now also covers POST and HEAD through one layer on a group. H9's evidence is the driver's error, and it covers the seventh mechanism. Three were added: H12, `lastval()` gives `55000` on an open session; H13, the panic handler reaches the right request from a spawned task; H14, a refused session is returned at once. Every check now states that it needs nothing the task builds.

**Technical facts checked on 2026-12-23,** by reading the downloaded source of the web framework and the database driver, and PostgreSQL 18's source:

- A layer placed on a group of routes is applied to each route's whole method table, including its answer for a method it does not take. A path that matches no route does not pass through it when the layer is on the routes only, or when the router sets its own fallback, as it does today.
- The framework runs a route's GET handler for HEAD unless the route names HEAD.
- The pool keeps trying until its wait runs out after a refused connection and after the codes `53300` and `57P03`. It returns any other failure to connect at once. An idle connection that fails its check is discarded and a new one is opened in the same call.
- The pool's own way of opening a transaction is obtaining a connection and then a statement.
- `lastval()` with no earlier `nextval()` in the session raises `55000`. The schema has no sequence.

**Not known until run:** whether the driver passes `57P01` on or reports a lost connection first; whether a connection closed by the other end surfaces as an input or output error at once; whether a port that is bound and not listened on refuses connections on the founder's computer.

**What changed in other documents.** The interface design and the security design carry the revised limiter rule and the one failure line for every 5xx answer. [M1-03](../../tasks/M1-03-menu-hours-public-menu.md) had four sentences aligned with the limiter rule and with where the limiter is created. [M1-07](../../tasks/M1-07-durable-jobs.md) gained one proposed bullet. Neither changed status.

**A second review, the same day.** After those corrections the owner asked for the review again. The `architecture-reviewer`, with Claude Code's own reading, found no Critical or High finding and nothing to redesign. One contradiction and seven corrections remained. The owner approved them, with one decision.

| Finding | Resolution |
|---|---|
| B1 Mechanism 6 could not give its result. The test routes were in a file the test program could reach only through `..`, which the safe-location rule logs as `none` | The test program is a directory under `backend/examples/` that holds its main file and the routes file. The tests include the routes from there |
| C1 A location kept in one place for the whole process passed every test | A pair of panic routes at different lines, held so that neither request ends until both have panicked. The test fails with a shared location, and that is demonstrated. The third review, below, made the demonstration twenty consecutive runs |
| C2 Taking `begin`'s two steps separately rested on an untested assumption about the driver | The owner's decision below, and a new check, H15 |
| C3 Two traps in the limiter's group layer | H8 names both: a group with no route, which the application has until M1-03, and a path that matches no route |
| C4 The public pieces for the test program | The shared GET registration, the shared path reader and the start-up function are named |
| C5 The probe route left three things open | 200 with `{"ok":true}` for an active location, 404 for a missing or inactive one, and tests seed with the existing `fixture` and the two existing `dev/` files |
| C6 The concurrency tests could pass on one thread | Several operating-system threads at the limiter, and a runtime of several worker threads on the tests' server |
| C7 Four disagreements between documents | The handoff's date, the sentence about a limit's window in section 9, one clause in the interface design, and the list of `detail` forms |
| O1, O2 | A response to HEAD has no body by the framework's own doing, so it is asserted and not demonstrated. `commit` and `rollback` keep their signatures |

**The owner's decision on the driver** (decision 16 in the task). `begin` may open its transaction with SQLx's hidden `Transaction::begin` on a connection already obtained. It is used in one place in the database layer, with the reason and the upgrade risk written beside it. The transaction's ownership, restaurant isolation, clean-up, and the signatures of `commit` and `rollback` are preserved. No transaction handling is written by hand. **When SQLx is upgraded, the permanent test of an abandoned `begin`, added after the third review, and M1-02's five clean-up tests must pass before the upgrade is accepted.**

**The feasibility checks are now fifteen.** H1 to H14 stay. H8 and H13 were extended. H15 is new: it calls the constructor directly and checks clean-up after a drop and after a cancellation. If it fails, Codex stops and reports.

**Checked in source for this round:** the driver's transaction constructor is public and marked as hidden, and the pool's own call uses it; a layer on a group's routes only leaves the fallback alone and panics on a group with no route, and a layer on the whole group also wraps its fallback; the framework empties the body of a response to HEAD. **Not known until run:** what path the compiler reports for a panic in a file inside an example's directory.

**Not adopted,** because the owner required every check and the limiter's rule kept: folding H5 into H13 and H10 into H9, dropping H3, and dropping the rule that no pass is made before the earliest end. **Estimates are unchanged** until the feasibility checks have run. **For M1-03's own review:** its new seed helper, added to the shared seed file, may be unused in the test files that include that file.

**A third review, the same day.** The `architecture-reviewer`, with Claude Code's own reading, again found no Critical or High finding and nothing to redesign in what the application does. Every finding was in the tests. The owner approved the corrections with four decisions, 17 to 20 in the task.

| Finding | Resolution |
|---|---|
| B1 The pair of panics could stall, and then passed without forcing the order. A thread blocked in a clean-up can leave the second request unread until the wait runs out | The wait is made with the runtime's own call for blocking in place. The overlap is verified. At first this was by the time each answer took. With the approval the owner required recorded evidence, so the two clean-ups leave a record the test reads. The clean-up cannot panic. The pair is requested only on the real process |
| C1 "No `Allow` header on every route" was proved only for routes registered the shared way | A route registered directly with the framework is tested too |
| C2 The upgrade rule named a disposable check | A permanent test of an abandoned `begin`, in `db`'s own tests. The upgrade rule names it with M1-02's five clean-up tests. H15 accepts a replaced session |
| C3 Half of the classification table had no test | The table's rows are tested with values |
| C4 "No header is read" had no test | Requests with different forwarded headers share one counter |
| C5 A panic outside a request had no criterion | The owner's decision 18: a test route, and a test that the process keeps serving |
| C6 The concurrency criteria gave no numbers | Thread counts, request counts and repetitions are stated. The test on several worker threads asserts statuses only |
| C7 Four small rules | A marker in the routes file gives a panic's expected line. `detail` is always text. The level of each failure line is asserted. The process helper's settings may replace the number of worker threads |
| C8 Three disagreements | This section's list of facts, the count of decisions here and in the handoff, and one sentence and one stop rule in M1-03 |
| O1, O2 | H3 says what its added test asserts. The review checks by reading that a panic's location travels with the request's task |

**The owner's decisions.** 17: the demonstration is twenty consecutive runs failing for the right reason with the wrong design, and twenty passing with the right one. A run in which a wait ran out, or anything else failed, does not count. `make check` runs the test once. 18: the test route for a panic outside a request. 19: no fourth full review, and no further full review unless a genuine architectural blocker is found; a focused consistency check, and then Codex's feasibility checks. 20: how a test is built is Codex's decision within the approved architecture and scope, and the remaining findings are requirements and acceptance criteria for Codex to meet during development.

**Checked in the runtime's source for this round:** giving a worker thread its next task wakes no other thread when that thread had none waiting; only one thread watches for network input; the call for blocking in place hands the thread's work to another thread and refuses to run on a runtime of one thread. **Not known until run:** that blocking in place works inside a clean-up while a panic unwinds. H13 tests it and stops if it does not.

The fifteen feasibility checks, the production design, the scope and the estimates are unchanged. This round was checked for consistency by Claude Code across the documents. By the owner's decision it is not independently reviewed again.

**Approved on 2026-12-23.** The owner approved M1-18, accepted the corrections with decisions 19 and 20, and accepted the estimate of 12 founder hours and 6 to 8 hours of Codex's working time. The task records the approval as decision 21:

- Codex runs all fifteen feasibility checks and implements only after the required checks pass. A check that reveals a genuine design conflict stops the work and is reported for review.
- Codex may use an equivalent test technique, provided that every acceptance criterion stays intact, no existing protection or assertion is weakened, every stop condition is respected, the technique is described in the report, and no unauthorized dependency is introduced.
- For H13, the overlap of the two panics is shown by observable synchronization evidence. Timing alone is not proof. The task was changed to say so: the two clean-ups leave a record the test reads.
- No further pre-implementation review unless a genuine architectural blocker is found.

M1-03 stays Draft. It has not been independently reviewed since the split.

**Amended after runtime verification, on 2026-12-23.** Runtime verification of the implementation found one defect, recorded as **RT-R2** to keep it apart from the static review's findings. The runtime verification report `M1-18-final-runtime.md`, kept outside the repository, calls it R2 and sets it against its rows C07 and C16. With a refused database session both programs answered 503. At `LOG_LEVEL` `warn` the `request` line was missing, and at `error` the failure line was missing as well. The cause was a gap in the specification as much as in the code: this plan gave `LOG_LEVEL` no meaning, M1-01 was accepted with the level filtering every event, and M1-18's decisions 7 and 11 could not both hold at `error`. The owner decided it, as decision 22 of the task: the five operational events, `started`, `stopped`, `request`, `request_failed` and `health_failed`, are always written at their approved levels, and `LOG_LEVEL` governs only additional diagnostic application events. Fields, confidentiality protections, the exclusion of SQL and the levels are unchanged. This changes what M1-01 was accepted with, by the owner's decision. M1-18 stays Approved, no settled decision is reopened, and there is no further pre-implementation review. Section 2 carries the rule.

**Closed on 2026-12-24.** Codex corrected RT-R2, a full static review found no required finding, and Codex's runtime verification passed all 54 rows with 63 tests in each of two gates. The owner accepted M1-18 on 2026-12-24, with four optional findings deferred, and added one of them to the security design as a third deployment consideration: a limiter table full of live addresses refuses every new address. Claude Code then verified the implementation commit in a clean checkout. The record is under "Completion" in the task file. M1-03 stays Draft, and starts only when M1-18 is merged into `main`. The owner merged it on 2026-12-24, by pull request 1, as merge commit `f861b5c2eb18259dd7219c2cebef03be60044550`.

### M1-03 reviewed on 2026-12-24

**What happened.** The `architecture-reviewer`, with Claude Code's own reading, reviewed M1-03 before implementation, for the first time since the split and against M1-18 as merged. No table, rule or contract needed to change. Two contradictions were in the task's file rules, visible only now that M1-18's code exists, and five corrections were listed. The owner approved them, with the decisions recorded as 12 to 17 in the task. M1-03 was still Draft then.

| Finding | Resolution |
|---|---|
| B1 The new seed helper was put in the shared seed file, which two earlier test files include whole and may not change. Its new items would be unused there and fail the lint gate | The shared file is not changed. The helper and its constants go in a new support file, included only where every item is used |
| B2 The HTTP and built-program tests could not reach the helpers that start a program and check its responses and log lines | `backend/tests/foundation.rs` and `backend/tests/support/mod.rs` are permitted, for new tests and new helpers only |
| C1 The check of a public code's form could not fail a test, and `%00` had no criterion | `%00` and an ordinary malformed code are 404 on both routes, also while the database refuses sessions, with a demonstration. M1-18's deferred finding O1 stays pending until M1-03's runtime verification confirms it |
| C2 A sold-out mark for a named business day was never proved through the menu | One criterion at the builder: marked inside the business day, also after midnight, and not on the next |
| C3 Fields promised to later tasks had no criterion | One criterion for the staff-needed and taxable marks, the other spoken names and a group that two items use |
| C4 The row for M1-15 named what M1-16 needs | M1-15 has its own row: whether a location can take an order at a moment |
| C5 Small gaps | The reads, rules and builders are public. A negative opening minute is refused. Each failure is shown beside a success. Two requests at once have a criterion. The catalogue lists are named as the one approved change to an earlier assertion. F1, F4 and F6 are reworded, and F6 gained the refusal of a changed mark |

**The owner's decisions of 2026-12-24.**

| Subject | Decision |
|---|---|
| A lost occurrence | An occurrence whose resolved ordering stop is not after its resolved ordering start is left out of both the current answer and the next ordering start. The data design and the interface design say so, and the daylight-saving table has a case for it |
| Codex's latitude | As in M1-18. The rules, the contract, the criteria, the feasibility checks, the stop conditions, the permitted files and the required verification are fixed. Test mechanics and implementation techniques are Codex's, and are reported |
| Estimates | 16 founder hours stay. Codex's working time is 8 to 12 hours, from 6. Section 10 carries it. No founder total moves |
| Night Owl's menu | Three representative items |
| Malformed public codes | Refused before any lookup, on both routes, with a demonstration that the test fails when the check is removed |
| Earlier protections | Preserved, except the three lists in the catalogue test |

**M1-18's merge.** The owner merged M1-18 into `main` on 2026-12-24, by pull request 1, as merge commit `f861b5c2eb18259dd7219c2cebef03be60044550`. M1-03's dependency is met.

The corrections were checked by Claude Code against the merged implementation and the related documents. By the owner's decision they are not independently reviewed again unless a genuine architectural or business-rule blocker is found.

**Approved on 2026-12-24.** The owner approved M1-03, with decisions 12 to 17 and the corrections applied. The task records it as decision 18. Codex runs the six feasibility checks and implements only after they pass. The feasibility checks, the acceptance criteria, the stop conditions and the scope stay as the task states them. M1-18's deferred finding O1 stays pending until M1-03's runtime verification confirms that a malformed public code is refused before the lookup. No later task is approved.

**Closed on 2026-12-24.** Codex implemented M1-03. A static review found one required finding of Low severity, about asserting the business day against a stated date, which Codex corrected and a recheck closed. Codex's runtime verification passed all 58 rows and the eight scenarios, with 86 tests in each of two gates, and a clean checkout of the implementation commit passed the same 86. The owner accepted M1-03 on 2026-12-24, with one optional finding deferred until M1-08 or M1-16 first needs the shared logic. M1-18's deferred finding O1 is confirmed and closed: a malformed public code, `%00` included, is refused before any lookup. The task's "Completion" holds the record.

### M1-04 reviewed on 2026-12-24

**What happened.** A focused review of M1-04 before implementation, by the `architecture-reviewer` with Claude Code's own reading, found three blocking problems and eight required corrections. None changed the design. The task was an outline, written before M1-18 and M1-03 made the HTTP foundation exact, and it left Codex to decide how served files meet the error table, where the built files are found, which accepted files may change, and what the page shows. The owner decided ten points that day, and the task was rewritten with them. It stayed Draft until the owner approved it the next day.

**The owner's decisions of 2026-12-24.**

| Subject | Decision |
|---|---|
| The page route | `GET /o/{code}` checks the code's form, as C1 does, and answers 404 for a malformed or undecodable one. For a well-formed code it serves the page with no lookup and no database use |
| The request limit | The page and its files are outside every limit in M1. The 120 a minute stays the limit on the public profile and menu |
| No built frontend | The application starts anyway, and the page and its files are 404. A deployment that lacks its files would report healthy, so the release check fetches a page when deployment is designed (security design, section E) |
| `make dev` | Deferred. It is not built in M1-04, and is built when a task shows the need. Sections 2 and 5 say so |
| The calling function | It makes reading requests only. The header `X-LS-Request` and the handling of `outcome` are built in M1-10, with their first use |
| `make check` | It runs `npm ci`, lint, the type check, the tests and the production build of the frontend, after the existing steps |
| The headers | `Content-Security-Policy: default-src 'self'; frame-ancestors 'none'` and `X-Frame-Options: DENY`, on every 200 answer of the page and its files |
| Estimates | 8 founder hours stay. Codex's working time is 6 to 8 hours, from 3. Section 10 carries it |
| Verification | The rules the owner set for M1-18 and M1-03 apply to the backend half: a refusal beside a success, log evidence from the built program, and a missing item counted as incomplete |
| Wording | The page's words are provisional, for the owner to change |
| Codex's latitude | As in M1-18 and M1-03 |
| Quality | Eleven frontend quality requirements are part of the task, and the owner approves a visual direction with it |
| Install scripts | Turned off for the frontend's packages, if the first feasibility check passes that way |

**Applied elsewhere.** The interface design names the two served paths. The security design gives the content policy and a fourth deployment consideration. M1-07 says `make dev` is deferred. M1-10 takes the header, `outcome` and its own page route. M1-13 takes its own page route and header test, where it said "No new backend test". None of the three changed status.

**Seven feasibility checks,** V1 to V7, are in the task with their stop conditions. None had been run when this was written. Codex ran all seven before implementing, and the task's "Completion" records what each found.

**Technical debt recorded the same day.** The owner asked for the hidden SQLx transaction constructor to be removed before the first production deployment. It is in section 8, "Deferred verification".

**Approved on 2026-12-25.** The owner approved M1-04, with decisions 1 to 13 and the details Claude Code proposed when applying the review. The task records the approval as decision 18. With it the owner adopted two mockups as the visual direction, which the task describes in words, and decided:

| Subject | Decision |
|---|---|
| Hours | Today's hours are always visible and the week's hours open from them. Business hours and ordering hours are told apart. The next ordering time is visible on a phone and on a desktop |
| Categories | A sideways row of links on a phone, and a list that stays in view on a desktop |
| A failed menu | The restaurant's identity, availability and hours stay when only the menu request fails |
| What is not added | No field in C1 or C2, no font service, no unapproved dependency, no cart, checkout or ordering. No restaurant name, menu content, price or availability is written into the frontend. The mockups' picture in the identity band is not built, because no field supplies one before M3 |
| Earlier work | All 86 earlier tests are preserved. The seven feasibility checks and their stop conditions stand |
| The SQLx technical debt | Stays deferred, as recorded in section 8 |

**`FRONTEND_DIR`, checked by reading.** `make run` changes to `backend/` before it starts the program, and the tests start it from the same folder, so the default `../frontend/dist` names the folder the build writes in both. A program started by hand from another folder needs the setting. Feasibility check V4 confirms it by running.

Codex runs the seven feasibility checks and implements only after they pass. No later task is approved.

**Dependency amendment, 2026-12-25.** M1-04's feasibility check V1 met its stop condition: the listed major version of TypeScript, 7, could not be used, and another major version was needed. The work stopped and came to the owner, as the check requires. The owner approved TypeScript 6.0.3, kept `typescript-eslint` 8.77.0 and ESLint 10.17.0, and recorded that TypeScript 7 can be reconsidered when `typescript-eslint` officially supports it. Section 6 carries the versions, and the task records it as decision 19. No package is added or removed. M1-04 stays Approved, with every acceptance criterion, feasibility check and stop condition as it was, and no further pre-implementation review is required. The check's result was reported to the owner by Codex. Claude Code has not seen the run.

**Amendment to M1-04's console criterion, 2026-12-26.** Runtime verification found that the manual criterion "the browser's console shows no failed request" cannot hold while the page's failure states are exercised: a browser writes its own diagnostic for every answer with an error status, and the not-found and outage scenarios produce such answers on purpose. The owner approved a narrow amendment, which the task records as decision 20. The console stays free of unexpected errors and warnings. The only permitted messages are the browser's own HTTP diagnostics for an API error scenario exercised on purpose, the expected 404 and 503 answers included, each matched to its endpoint, method, status and scenario. Unexpected HTTP failures, JavaScript exceptions, errors written by the application, React warnings, unhandled promise rejections, content-policy and cross-origin violations, missing frontend files and requests to another site stay prohibited. The page must show the correct state and recover where required. No message is suppressed, no diagnostic hidden, no status changed and no test weakened. M1-04 stays Approved, and no application code or test changes for this. The finding was reported to the owner, and Claude Code has not seen the verification report.

**Decision 21 for M1-04, 2026-12-26.** The independent review found that the task's wording table left "Try again" off the not-found state, while its acceptance criterion and the implementation give that state the control. The owner settled it. The not-found state has "Try again" where the address held a well-formed code. Each permitted console diagnostic, for the two 404 scenarios as for the outage, is counted once for each attempt. An attempt is the page's first load or one retry that a person starts with "Try again". A whole-page attempt sends both requests, each once, and "Try again" on the menu panel, where only the menu had failed, sends the menu request alone. A request the page sends again by itself is not an attempt and stays prohibited, and every other restriction on the console stands. The task records it as decision 21. No application code or test changes for it, and M1-04 stays Approved.

**Closed on 2026-12-26.** Codex implemented M1-04. A static review found one required finding of Low severity, a missing test of the linter's markup rule, which Codex corrected and a recheck closed. Codex's runtime verification passed 40 of the 41 criteria and left the clean checkout to closure, with 92 backend and 30 frontend tests in each of two gates and all 15 deliberate faults detected. A clean checkout of the implementation commit then passed the same tests and the browser checks. The owner did checkpoint B and accepted M1-04 on 2026-12-26, with four optional findings deferred. The task's "Completion" holds the record. With the owner's authorization the branch was pushed and pull request 3 was opened into `main`. The owner merged it on 2026-12-26 as merge commit `5d6e83b79e363aa25c61f127330d75d0c0053760`, which keeps the five commits.

### M1-05 reviewed on 2026-12-26

**What happened.** A focused review of M1-05 before implementation, by the `architecture-reviewer` with Claude Code's own reading and its own calculation of every amount, found four blocking problems and eight required corrections. None changed the design: one pure calculation, whole cents, tax rounded once for the order. The task was a 72-line outline. It left the function's inputs and failures to be guessed, a withdrawn item could be priced with no problem, "sold out" could not be decided from the inputs it listed, and every acceptance criterion could pass while a size was charged twice. The owner decided seven points that day and the task was rewritten. **The owner then approved M1-05, on 2026-12-26,** with the corrections, the feasibility checks, the estimate, the permitted files and the deferrals, and confirmed two further points: P-10 stands, so an empty cart is valid and priced as zero; and the provisional pricing rules are approved as written. No further review is needed before implementation unless a genuine blocker is found.

**The owner's decisions of 2026-12-26.**

| # | Subject | Decision |
|---|---|---|
| D1 | P-8 for M1-05 | Approved: the kinds of cart problem as amended by D2, D3 and D5, and 50 as the most of one item on a cart line |
| D2 | A quantity below one | Malformed: 400 on the web, `invalid` by telephone, as the interface design's own example shows. A quantity above the most is the problem `quantity`, and the line is priced as sent |
| D3 | An item or an option that is no longer offered | Two new kinds: `unavailable` for an item that cannot be ordered, with alternatives, and `option_unavailable` for a chosen option that is archived. `sold_out` keeps its plain meaning. `choice_required` is never given where no valid choice exists. This settles the concern M1-03 left open |
| D4 | Where the rule lives | Whether an item can be ordered is one pure rule in `menu`, called by the public menu and by pricing. `backend/src/http/ordering.rs` and `backend/src/menu/mod.rs` change for it, with no assertion changed. This takes up the filter half of M1-03's deferred finding O1 |
| D5 | An option named twice in one line | Malformed |
| D6 | Alternatives | An item marked as needing staff is never offered. P-12 is extended to `unavailable` |
| D7 | Estimate | Codex 4 to 6 hours and about 2 hours of review. The founder's 6 hours stay |

**The optional improvements.** A lint against unchecked arithmetic is included if its feasibility check proves it practical with no allowance and no unrelated change. The taxable subtotal is part of the result. An upper bound on the tax rate is deferred to M2, and M1-05 rejects a negative value and checks every step.

**The tax policy is unchanged:** whole cents; tax added to the selling price; one rate for a location; an option taxed as its item; half up, once, on the order's taxable subtotal; every step checked; no floating point.

**What the review corrected.**

| Finding | Correction |
|---|---|
| B1 A withdrawn item or an archived option priced clean | One rule for whether an item can be ordered, two new kinds, and a stated precedence in which an item-level problem is its line's only problem |
| B2 "Sold out" could not be decided | The business day is an input, and a mark for one day is shown not to hold on the next |
| B3 No failure types, and no owner for malformed input | Three results: priced, malformed with a field path and a reason, and cannot be priced. Pricing finds a malformed line; M1-06 and M1-16 only answer it |
| B4 P-8 unsettled, and a quantity below one against the interface design | D1 and D2 |
| C1 Criteria that could not fail | Literal expected amounts for every worked case, and seventeen deliberate faults |
| C2 The rule lived in the HTTP adapter | D4 |
| C3 The result's contents | A line's identifier, name, quantity, base price, taxable mark, unit price and total, with its options in the menu's order. Pricing reads the stored addition and never the full display price of a size |
| C4 Problems under-defined | Each kind's exact condition and contents, the order of the list, and alternatives defined |
| C5 The float lint unproven | A feasibility check with four probes, and the criterion worded to what it proves |
| C6 No permitted files or feasibility checks | A file table, and V1 to V5 with stop conditions |
| C7 The arithmetic contract | The formula with its divisor, six checked steps, and an error for a negative input |
| C8 Three small inconsistencies | The module table above; the tax method read and refused by the caller; the most of one item as an argument |

**Clarifications the owner asked for.**

- **Provisional pricing.** A cart with a problem is priced with every line kept exactly as sent, and every line counts in the subtotal, the tax and the total. Nothing is substituted, assumed or dropped. A quote with a problem the customer must change cannot be confirmed.
- **Quantity.** The most of one item applies to a line. Two lines of 30 satisfy it. The order-wide safeguard stays in M1-08.
- **An empty cart** is priced as zero, with no problem, and is not malformed. P-10 already makes it impossible to confirm, and a customer who removes the last line must be able to send it. A malformed answer names a field path. Every defect pricing finds is inside a line, and a defect of the cart as a whole is written `lines`.
- **Availability precedence.** An impossible required group is `unavailable`. An archived chosen option on an item that can be ordered is `option_unavailable` for its group. A temporarily sold-out item is `sold_out`. An unknown or foreign identifier is malformed. Each has a test over the seeded menu.

**Recorded for later reviews.** None is built in M1-05, and none changes a later task's status or scope now.

| For | What its own review must settle |
|---|---|
| M1-06 | The prices come only from the backend, with no amount accepted from a request, and the rate is the location's own. The menu, the hours, the rate and the method are read in one transaction, for a location that is active. The number of lines in a cart is limited, and the most of one item is a named setting. The quote keeps the tax rate and the method used, which its table does not yet list and the data design requires. A malformed cart is mapped to 400 with the field path, and a result that cannot be priced to an unexpected failure |
| M1-08 | A cart with no line is refused with `incomplete` by M1-08's own check, independently of pricing, which gives an empty cart no problem (P-10). The cart is priced again under the location lock, and the whole result is compared, problems included, with `reconfirm` for any difference. The large-order safeguard is the automatic acceptance limit, against the total. **Corrected on 2026-12-31, by the owner:** against the food subtotal before tax, as the requirement has it, and not the total. The accepted prices and tax are kept on the order and never recalculated |
| M1-10 | How the page shows the amounts of a cart that has a problem, which are provisional |
| M1-16 | Telephone orders are priced by the same function, with the same problems and alternatives, and a malformed cart is the outcome `invalid`. No rule of its own |
| Before the first restaurant pilot | The tax calculation and rounding are compared with the restaurant's actual POS, and the applicable tax requirements are verified separately. Both are in section 8, "Deferred verification" |

**Read consistency.** Pricing is pure, so the guarantee belongs to its callers. A quote priced while the menu changes may be read in a mixed state, and at worst that causes a reconfirmation, because nothing is accepted without the reprice under the location lock.

### Architecture changed on 2026-12-27: the frontend and the backend are released independently

**What the owner decided.** An engineering principle, recorded in the system architecture, and under it a new target: the frontend and the backend are built, tested, released and rolled back independently, in this one repository. The record is [ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md), and the one description is the [development and deployment architecture](../infrastructure/development-and-deployment.md). This is documentation only: no code, test, dependency, workflow, configuration or cloud resource changed. Three task specifications were added as Draft. No existing task's status changed.

**How it was checked.** The providers' behaviour and prices were read in their current official documentation on 2026-12-27. The `architecture-reviewer` inspected three times: the proposed target, the first set of changed documents, and the owner's decisions below. The first review found that Firebase Hosting's own rewrites need the backend open to the internet, which the security design forbids. The owner kept the security rule and chose the route Google documents for a closed backend.

**The owner's decisions of 2026-12-27.**

| # | Subject | Decision |
|---|---|---|
| D1 | How the API is reached | Firebase Hosting and its CDN serve the React application. The API has a host name of its own on a global external Application Load Balancer, with a serverless NEG to Cloud Run, whose ingress is restricted, and with Cloud Armor attachable. Firebase Hosting's own rewrites are not used for API traffic. The page uses relative addresses locally, through Vite's proxy, and a configured API origin in production. The paths and contracts are the same. The host names in the documents are illustrations, and no DNS change is authorized |
| D2 | Cookies | Not one shared name. A cookie for each purpose, host-only, secure, unreadable by the page and same-site, with explicit credentialed requests, an exact allowlist of origins, the forged-request checks, and authorization always on the server. A cookie's path is never an authorization boundary |
| D3 | An unknown address on the web host | The hosting platform's 404 page is accepted, with the security headers and the approved wording. API errors stay the backend's |
| D4 | The load balancer | It is the public entry for the API. Cloud Run cannot be reached directly. The scheduler is authenticated and does not pass through it. Internal-only addresses are refused there and still checked by the backend |
| D5 | `AGENTS.md` | Its technology direction was amended, and nothing else in it |
| D6 | Tasks | M1-19, M1-20 and M1-21 were created as Draft. M1-19 was approved by the owner later that day, after its own review. M1-20 and M1-21 are not approved |
| D7 | Cost | Recalculated from current prices, for development, initial production, and 10, 100 and 1,000 restaurants. It is in the deployment document, section 12 |
| D8 | Releases | Decision S-12 covers both applications: separate pipelines, one immutable artifact each, promotion without rebuilding, the commit and digest recorded, the founder's authorization, an audit history, a smoke test and separate rollback |
| | Local development | `make dev-frontend`, `make dev-backend` and `make dev`, with `make run` and `make check` kept. It replaces the deferral of `make dev` of 2026-12-24 |
| | Real-time updates | A WebSocket carrying JSON is the primary means of live updates for the kitchen order screen, from its first implementation in M1-13. No screen is built on polling first. REST carries what is asked for or done, the first load and recovery. Polling stays only as a temporary fallback. PostgreSQL is the authority: an order is committed before its notice, a disconnection never loses a committed order, and no message decides whether an order is accepted or acknowledged. Subject to the feasibility checks of M1-20, with any genuine blocker returned to the owner. It replaces ADR-0003's short polling as the primary |
| | Sequence | M1-19 runs before M1-05, which follows it immediately. M1-05 stays Approved and unchanged. M1-20 and M1-21 stay Draft |
| | Infrastructure | Terraform is the standard: every supported resource in version-controlled configuration, a separate state for each environment, a remote state that locks, modules where justified, drift detection, reviewed plans, the owner's approval for production, and no secret value in configuration or Git |

**The cost.** The planning baseline would move from about $196 a month to about $215, when the owner accepts it: production at about $180, unchanged, and development at about $35, which gains a load balancer so that it is built as production is. With a Cloud Armor policy in both it is about $235. With the order screen polling, at 100 restaurants the estimate is about $360 a month, and at 1,000 about $1,580, before Cloud Armor's charge for each request, which polling makes the largest single item at that size. With WebSocket updates it is about $350 and about $1,370, on assumptions that are not yet measured. Every traffic and sizing figure is an assumption.

**Completed tasks.** No acceptance criterion of M1-01, M1-02, M1-18, M1-03 or M1-04 is invalidated, and no defect was found. Their criteria are about the local program, and all stand. M1-04's serving of the built page stays, for local use and for checking the built files. One rule M1-18 built will change when the backend is first deployed: a browser's permitted preliminary OPTIONS request must then be answered, where every OPTIONS request is 404 today. That change needs the owner's decision in M1-21, and is not made now.

**M1-05** is unchanged: its scope, its approval and its branch. Pricing has no knowledge of hosting.

**Upcoming tasks.** Nothing is changed in them now. Each settles these at its own review.

| Task | What its review must take from the new architecture |
|---|---|
| M1-06 | The session cookie has a name of its own, and the attributes of D2. Whether a browser accepts a secure cookie, or a name bound to its host, over plain HTTP on `127.0.0.1` is settled here: it is not established. The origin check compares against a configured list of the site's own origins, and never against the request's host. In local development that list is the backend's allowlist, which holds `http://127.0.0.1:5173`. Under `make run` the page and the API share an origin and the allowlist is empty, so this task decides which origins a changing request may name then, and what a changing request with no `Origin` gets. An empty list never means the check is skipped. A changing request from an origin that is not allowed is refused, where M1-19 only leaves a read unreadable. By the owner's decision of 2026-12-27: this task states separately what the cross-origin policy lets an origin read, how the server refuses a forged request, and how it authorizes, and never offers the first as either of the others; and whether a browser accepts a secure cookie from `http://127.0.0.1` is a required feasibility check here, run before any credentialed browser communication is built. Two ports on one host do not separate cookies, so a session cookie is also sent to the development server, and local development is not evidence of cookie isolation |
| M1-07 | The local stand-in for the scheduler also runs under `make dev-backend` and `make dev`. M1-19 is built first, so M1-07 adds it |
| M1-08 | Acceptance raises the notice of a new order in the same transaction that accepts it, so that it is delivered only on commit. The notice names the location's new counter and, at most, the kind of change. Acceptance never waits for a screen, and never depends on a notice being delivered |
| M1-10 | Each new page address is a declared change in two places: the backend's file routes, for local use, and the hosting configuration, later. The page asks for credentials explicitly, and only where a call needs them |
| M1-11 | The device credential's cookie has a name of its own, distinct from the customer's, with the same attributes. It is never told apart from the customer's by a path. The state read it builds stays as the interface design has it, and becomes the screen's first load, its recovery, its heartbeat and its fallback. Readiness is still read from it |
| M1-12 | Every change of an order's status, and a cancellation, raises the same notice in its own transaction |
| M1-13 | The order screen is built on a WebSocket from the start: it opens one, reads the state, reads again on each notice, reconnects with a delay that grows and a random part, shows when it is disconnected or reconnecting, and falls back to the timed read when no WebSocket can be held. Its task file still describes polling as the primary, and is rewritten at its review. The backend's WebSocket endpoint, its limits, its origin check and the distribution of a change to every instance are settled there. The owner decided on 2026-12-27 that M1-13's local implementation does not wait for M1-20, and that releasing the WebSocket-based order screen to production does need the prototype's checks to have succeeded. The framework's WebSocket feature, what it brings in beneath it and the revised estimate are evaluated at M1-13's pre-implementation review, and nothing of it is authorized before then. The web framework's WebSocket feature adds a library and needs the owner's approval. Its estimate, 13 founder hours and 4 for Codex, was made for polling and is revised then. The screen is also a second page, and so one more explicit rule in each place that serves pages |
| M1-16 | Unchanged |
| M1-17 | Its recovery scenarios gain the WebSocket's: a lost connection, a restarted backend, a missed notice, a duplicate notice, an order accepted while a screen connects, and two screens at one location |
| M1-19 | Changed later on 2026-12-27: there is no proxy. The page calls the backend directly, the backend's cross-origin policy is built here for local development, and a later WebSocket connects directly to the backend. Vite's own socket for hot module replacement stays separate |
| M1-20 | The WebSocket design is proved on Cloud Run behind the load balancer, with the points the deployment document's section 13 lists as not stated |
| M1-21 | The operational side: a secure WebSocket, the connection ceilings and the concurrency setting, closing connections when an instance is told to stop, one listening database connection for each instance, and a measure of connected devices |

**The three Draft tasks.**

| Task | What | Needs first | Estimate |
|---|---|---|---|
| [M1-19](../../tasks/M1-19-independent-local-development.md) | The three development commands, direct calls from the page to the backend, the backend's cross-origin policy for local development and the frontend's one API origin. Revised later on 2026-12-27 | M1-04 | Founder 5 hours, Codex 10 to 14 in all, review about 3 |
| [M1-20](../../tasks/M1-20-production-architecture-prototype.md) | A prototype of the approved architecture, in a disposable project, to prove what the documentation leaves unstated | The owner's authorization to provision | Founder 8 to 10 hours, Codex 5 to 7 |
| [M1-21](../../tasks/M1-21-first-deployed-environment.md) | The development environment in the cloud, by Terraform, with both release pipelines | M1-20, and the owner's authorization to provision | Founder 30 to 45 hours, Codex 12 to 20 |

M1-20 and M1-21 are outside the local milestone (P-1), and M1's exit criteria do not depend on them. M1-21 also takes the points already queued for the first deployed environment: the limiter's behaviour on two instances, the secure-transport header, the scheduled call's signed token, the proof of isolation on Cloud SQL, and the removal of the hidden SQLx constructor before production.

**Still open.** Fourteen points, each with the task or the person that settles it, in the deployment document, section 10. Five are the owner's: accepting the recalculated cost as the baseline; whether drift detection is run automatically, which decision S-11 does not allow today; approving the web framework's WebSocket feature, at M1-13's review; and two that are needed first: whether "staging" in the Terraform instruction is the development environment under another name or a third environment, and the host names for each cloud environment, which the cookies need.

### M1-19 reviewed on 2026-12-27

**What happened.** A focused review of M1-19 before implementation, by the `architecture-reviewer` with Claude Code's own reading of the merged commands, found two blocking problems and five required corrections. None changed the design. One failure scenario asked for a message naming a taken port, which the backend's existing message does not do and the task may not change. The behaviour of `make dev` when a process fails was three sentences. And the frontend's independence could not fail a test, because the script behind the commands requires the local settings file before everything, so the development server could have been made to wait for the database and to inherit its addresses.

**The owner's decisions of 2026-12-27.** The authoritative text is in the task, decisions 1 to 11.

| Subject | Decision |
|---|---|
| `make dev-backend` | An API only, through the existing setting `FRONTEND_DIR`. A page or a file is 404, and an older built page is never served. A change to Rust code comes back to the owner first |
| `make dev-frontend` | Needs no backend, Docker, database or settings file, and inherits no credential. Tested with made-up values |
| Errors | The servers' own messages are kept, and the command says which process ended. No check of a port beforehand. No output erased. The Node message names the command |
| `make dev` | Either process failing or ending stops the other and fails the command. Only its own processes and their descendants are signalled. Three cycles, and stopping within 5 seconds |
| Tooling and platform | POSIX `sh`. Verified on macOS. Linux's `dash` is pending, and nothing is claimed for it |
| WebSockets | The proxy is proved to carry one, with a disposable listener. No endpoint, package or dependency |
| Tests | The 92 and 30 are a minimum. Further tests are allowed |
| Estimate | Founder 3 hours, Codex 4 to 6, review about 2 |

**What the review added.** Twenty-eight acceptance criteria, eight feasibility checks with stop conditions, and eight deliberate faults. Two checks were the owner's: that the backend refuses pages with and without an older build present, and whether `make check`, which reinstalls the frontend's packages, can run while `make dev` is active. If the second cannot be met without widening the task, it comes back to the owner.

**M1-05** is unchanged. The two tasks touch no file in common.

**Approved on 2026-12-27.** The owner approved M1-19, with its 11 decisions, 28 acceptance criteria, 9 failure scenarios, 8 feasibility checks and 8 demonstrations, and settled the two figures the rewrite had proposed: stopping within 5 seconds, covering every process `make dev` started and their descendants, with unrelated processes untouched; and port 8080 fixed for the development commands only. If dependable supervision or running `make check` beside `make dev` needs a design change, Codex reports the evidence and the alternatives before going further. macOS is the required verification platform, and Linux stays pending before the checks workflow is adopted. M1-19 is built next, and M1-05 immediately after it. No further review is needed before implementation unless a genuine blocker emerges.

**Amended on 2026-12-27, after Codex's feasibility checks.** All eight checks succeeded. One conflict was found with the specification itself: Vite 8.4.6 adds a cross-origin response header of its own for a loopback origin by default, which criterion 20 forbids, and the task had forbidden every cross-origin setting. The owner added a twelfth decision: the development server is set with `cors: false`, explicitly, and adds no cross-origin response header. Criterion 20 is kept and not weakened, and a ninth demonstration shows that removing the setting makes it fail with the approved Vite version. No header is stripped by code of ours, no WebSocket origin is rewritten, no Rust code or dependency changes, and the cross-origin rules for production are untouched. M1-19 stays Approved, and no further review is needed.

### M1-19 revised on 2026-12-27: direct calls, and the backend's cross-origin policy

**What the owner decided.** The Vite API proxy is superseded. The page calls the Rust backend directly in local development, as it will when deployed: the page on `http://127.0.0.1:5173`, the API on `http://127.0.0.1:8080`, both on the loopback address only. The backend owns the cross-origin policy, with an exact allowlist. Codex had begun implementing the first specification and was paused. Its work is kept, uncommitted, on the task branch.

**What it changes in the task.** Three things move into M1-19 that the first specification did not have. Backend code: an allowlist setting and a cross-origin layer, with tests. Frontend code: one function that resolves the API's origin from a configuration read at start. And a narrow amendment to a rule M1-18 built: a permitted preliminary OPTIONS request is answered, where every OPTIONS request was 404. With no allowlist set, the backend answers exactly as before, which is what `make run` and every existing test use, so no existing assertion changes.

**The contract, in short.** An origin on the allowlist may read every answer under `/api/`, errors included. Any other origin, `null`, or none, gets no permission, and the request is still processed as before. A preliminary request is permitted only for an allowed origin, a real route, an approved method and approved headers. Everything else that is OPTIONS stays 404. No wildcard, no origin sent back unchecked, no credentials yet, no `Allow` header. The limiter still counts every request, and the request log still has one line for each. The authoritative text is in the task.

**Codex's earlier feasibility checks,** all eight of which succeeded:

| Check | Now |
|---|---|
| V1, the proxy's match | Replaced by direct calls in a real browser |
| V2, the backend stopped | Run again, with recovery |
| V3, the listener and strict port | Kept |
| V4, the build | Run again, as the same output for the same source, since the frontend's source now changes on purpose |
| V5, supervision | Kept. Twelve cycles, the slowest stop 1.703 seconds. Three more after the changes |
| V6, a WebSocket through the proxy | Replaced by a direct connection to a disposable listener |
| V7, the backend as an API only | Kept |
| V8, `make check` beside `make dev` | Run again |
| V9 to V11 | New: whether the approved HTTP library's `cors` feature can meet the contract; the frontend's configuration without changing an existing test; and enforcement shown in a real browser |

**Codex's existing work.** The `Makefile` is kept whole. `dev/local.sh` is kept, with one line added for the allowlist. `frontend/vite.config.js` keeps its host, port, strict port and `cors: false`, and loses its proxy. Its test is kept and revised.

**For later tasks,** in addition to the rows above:

| Task | What changes |
|---|---|
| M1-06 | It adds credentials to the contract for the session's addresses, and approves the methods and headers it needs. Two ports on one host do not separate cookies, so local development is not evidence of cookie isolation |
| M1-13 | The order screen's WebSocket connects directly to the backend, locally and when deployed, with the backend's own check of the origin. No proxy carries it |
| M1-21 | It extends the allowlist to deployed origins over HTTPS, and verifies in a deployed environment what local HTTP cannot show |

**The independent security review** found nothing of Critical or High severity. It confirmed that no document presents the cross-origin policy as access control, that processing a read from an origin that is not allowed is acceptable for two public routes, and that tenant isolation, authorization on the server and the production design are untouched. Its corrections are applied: one rule for a refused OPTIONS request, where two tables had differed; where the two parts of the layer sit among M1-18's; the exact form of an allowlist entry; two error paths that had no test; and the points M1-06 must settle. The approved HTTP library's `cors` feature was evaluated from its source and is not used: it answers every OPTIONS request itself with 200 and never calls the application, which the contract forbids.

**Approved on 2026-12-27.** The owner approved the revised specification, with its 36 acceptance criteria, 11 feasibility checks and 15 demonstrations, and the estimate of 5 founder hours, 10 to 14 Codex hours in all and about 3 of review. Six decisions were approved as recommended: A, the allowlist as a setting, empty by default, turned on by the development commands; B, one runtime configuration for the frontend, so that one build is promoted unchanged; C, no further request header and no credentials across origins in this task; D, 204 and 600 seconds for a permitted preliminary request; E, a small layer of our own, with the library's `cors` feature not enabled and no dependency added; and F, local allowlist entries limited to `http://127.0.0.1` with an explicit port, the development commands listing exactly `http://127.0.0.1:5173`. Five safeguards were added: `Vary: Origin` wherever an answer depends on the origin, never replacing an existing value; the frontend's configuration as data that is parsed, never script, with the content policy preserved; a permitted preliminary request shown with an HTTP client, and an allowed GET, a refused origin and a refused preliminary request shown in a real browser, with no header added only to make a browser send one; the secure-cookie check on `http://127.0.0.1` as a required feasibility check of M1-06; and M1-06 keeping the cross-origin policy apart from its forged-request and authorization rules. Codex resumed afterwards and completed the task, as "M1-19 closed on 2026-12-28" records. M1-05 is Approved and unchanged, and follows M1-19.

### M1-19 closed on 2026-12-28

**Closed on 2026-12-28.** Codex implemented M1-19. A static review found no required finding and three optional ones. Codex corrected the first, a test of OPTIONS on a file that asked for a missing file, and a recheck closed it. Codex's runtime verification passed all 36 criteria, the 7 failure scenarios, the 11 feasibility checks and the 15 deliberate faults, with 98 backend and 59 frontend tests in each of two gates. A clean checkout of the implementation commit, `47c46455b97214b5ff5a69b1ca0bf3a71b8a323a`, then passed the same 157 tests by name, and the browser, cross-origin, `make dev`, `make run` and clean-up checks. The owner accepted M1-19 on 2026-12-28, and accepted Codex's sandbox method for criterion 18 as equivalent to stopping Docker. The task's "Completion" holds the record. With the owner's authorization the branch was pushed, with the five documentation commits beneath it, and pull request 4 was opened into `main`. The owner merged it on 2026-12-28 as merge commit `a3df0485cfa4eed2e4008f8bbec39d14ad4b92ef`, which keeps the seven commits and whose content is identical to the closure record's, `35a17ab6d87baab40797a120ef95f87102405339`. No workflow ran and no tag was added.

**The regression baseline is now 98 backend and 59 frontend tests, 157 in all,** by the owner's decision. A later task inherits these by name, with no assertion changed. M1-05's specification names them in its criterion 33 and its checks V2 and V4. M1-05's own closure then raised the baseline, as "M1-05 closed on 2026-12-28" records.

**Deferred by the owner, with when each returns.**

| Item | What it is | Returns |
|---|---|---|
| O2 | A `CORS_ALLOWED_ORIGINS` set by hand, in the caller's environment or the local settings file, reaches `make run`. Nothing generated sets it, the value is validated, and `make check` is not affected | M1-06, with its decision on what an empty allowlist means for a changing request |
| O3 | The preliminary-request layer approves GET for every route of the ordering router, without asking which methods the route takes | M1-06, before it approves a method or a header, and M1-08, before the first route that does not take GET. A preliminary request for GET to a route that takes only POST must be 404 |
| Linux and `dash` | The development commands are verified on macOS only | Before the checks workflow is adopted, or anyone uses the commands on Linux |

**What M1-19 fixes for later tasks.** The page builds every API address from the origin that `apiOrigin` accepted, and no component names a backend address. The frontend's configuration is the one JSON value at `/assets/config.json`, and it never holds a secret. An API route that a browser must reach with a preliminary request is registered in the ordering router, inside the limiter. A method other than GET, a request header and credentials across origins each need a task that approves them. The cross-origin headers decide only what a page may read: they are never offered as a check of a forged request or as authorization.

### M1-22 added on 2026-12-28

**What the owner decided.** `dev/local.sh` is replaced by Cargo xtask: a small Rust program, run by Cargo, that holds the development commands. Every `make` command is kept. `make dev-frontend` stays usable with the frontend's toolchain alone, and `make dev-backend` with no Node. Every guarantee of M1-19 still holds. The task is M1-22, it is Draft, and it runs after M1-06 and before M1-07. This is a decision about development tooling. It changes no decision of ADR-0006, no runtime architecture, no contract and no deployment, so it is recorded here and in the task, and no ADR is written.

**What the script does that nobody had written down.** The task's matrix holds the whole inventory. Four things matter most.

- The integration tests call the script themselves, once or more for every test database, so removing it changes one function of the tests' support code.
- The script executes the settings file as shell. The replacement reads it as data.
- A child gets the caller's environment with the file's values laid over it, less a few named removals. The isolated databases that every runtime verification has used depend on that.
- Database administration always connects to the loopback address and the file's port. That, and not the check of the setup address alone, is what keeps a destructive statement on the local server.

**The design, accepted by the owner on 2026-12-28.** An independent Cargo package, `xtask/`, with its own lock file and build directory, and one alias in `.cargo/config.toml`. Two crates, `signal-hook` and `libc`, and otherwise the standard library. A small launcher in `frontend/`, written with what Node ships, for `make dev-frontend`. The `Makefile` stays as the entry point. The work is one task in two internal stages, each ending at a passing stage check that Codex records: everything but the development commands first, then supervision, the launcher and the script's removal. There is one implementation review, one runtime acceptance and one closing pull request.

**Checked in current documentation on 2026-12-28.**

| Fact | Source |
|---|---|
| The convention recommends a workspace. For a package outside one it gives the alias with a manifest path, calls it not recommended, and says `cargo xtask` then works only from the project's root | The cargo-xtask README |
| An alias is defined in `.cargo/config.toml`, which Cargo looks for in the current directory and every parent | The Cargo reference, "Configuration" |
| The members of a workspace share one lock file and one output directory | The Cargo reference, "Workspaces" |
| A child can be started in its own process group, from Rust 1.64. Ending a child sends a kill to that child alone. Sending another signal, or signalling a group, is not yet stable, and the standard library cannot receive a signal | The standard library's documentation for `CommandExt` and `Child` |
| `signal-hook` 0.4.7 covers POSIX systems. `ctrlc` 3.5.4 handles only an interrupt unless its termination feature is on. `nix` 0.32.0 and `libc` 0.2.192 are current | docs.rs |

**Not established from documentation, and left to the task's feasibility checks:** that Cargo replaces itself with the program it runs, so that a signal reaches the tool; how Cargo's lock behaves while the tool is running; and the licences and transitive crates of the two recommended crates. On this computer, during M1-19's verification, the backend's parent was the shell with no Cargo process between them, and `make check` passed beside `make dev`.

**The independent review** found no blocker and nothing of Critical or High severity, and judged the design close to the minimum for the owner's decisions. Its corrections are applied to the task:

- The script's habit of becoming the backend process is kept as an outcome, a signal stops the backend, and not as a means, because M1-07 needs a process beside the backend.
- The environment rule is stated, and the criterion compares the names each child receives with a reference recorded from the script.
- The differences permitted from the script are listed, seven then and nine after the owner's decisions, and messages are compared with their streams.
- The setup address's check is stated exactly, the constant host and port are required, and three deliberate faults were added.
- Two cases of supervision were added: a signal during the package install, and a second signal while stopping.
- The settings file's accepted form is written out.
- The launcher must pass the existing lint unchanged, and installs before anything starts under `make dev`.
- The estimate was raised from 8 founder hours to 10, and the review from 4 to 5.

**Decided by the owner on 2026-12-28, after the Draft.** The architecture, the place in the sequence and the planning estimates are accepted. That is not approval for implementation, and M1-22 stays Draft. Its formal pre-implementation review runs after M1-06 is merged. **From the split of M1-06 later that day, M1-22 follows M1-23,** and its review runs after M1-23 is merged.

| # | Decision |
|---|---|
| D1 | An independent package, with its own manifest, lock file and build directory |
| D2 | `signal-hook` and `libc`, as development-only dependencies, on condition that the task's check V13 confirms versions, licences, maintenance, compatibility and the crates they bring |
| D3 | The settings file is read as data and never executed. Every file the repository generated still reads. A form that is not supported is reported without showing a value |
| D4 | A launcher written with Node's standard library, for `make dev-frontend` |
| D5 | Rust is a prerequisite for the database commands |
| D6 | One task with two internal stages, each with a passing verification checkpoint, which the task calls a stage check so that it is not taken for one of this plan's checkpoints A to F. One branch, one implementation review, one runtime acceptance, one closing pull request, and no change to the review, verification or closing procedures |
| D7 | Verification in a Linux container. A native Linux run is still required before the checks workflow is adopted |
| D8 | Strict isolation of the frontend's processes: the package install, the launcher and Vite |
| D9 | **Decided against the Draft's recommendation:** all three database addresses are validated, each for its role, and administration stays local |

The owner added five requirements, which the task carries as R1 to R5: database safety against inherited PostgreSQL client variables; the tool under Cargo and under the tests' concurrency; safe Rust, with unsafe code small, in one place and justified block by block; maintainability; and regression protection.

**What R1 found, in PostgreSQL's documentation, on 2026-12-28.** When a host and a host address are both set, the client connects to the address. A parameter a program does not give is taken from the environment. A service file's setting overrides the environment and is itself overridden only by what the program gives. So the script's administrative connections, which name a host and a port and nothing more, can be sent to another server by an inherited `PGHOSTADDR` or by a service that `PGSERVICE` names. The backend's database library documents that it reads `PGHOSTADDR`, `PGHOST`, `PGPORT`, `PGUSER`, `PGDATABASE` and others for whatever its address leaves out. M1-22 closes this for every development command: a database client is started with none of those variables, and an administrative connection names its host, address, port, user and database itself. Whether the backend should refuse them itself, however it is started, is recorded for M1-21. It changes nothing in an accepted task.

**A focused recheck of these amendments** found no blocker and nothing of Critical or High severity, and confirmed the planning figures and the three address forms against the script. Its corrections are applied: the tests of the client variables use a stand-in that each variable can actually express; an administrative connection is given its address as a connection parameter, never through the environment; dbmate is kept from reading the settings file itself; the frontend's isolation is stated for all four commands; and a process group is signalled only before its leader is collected.

**For later tasks.**

| Task | What changes |
|---|---|
| M1-07 | It follows M1-22. It adds the scheduler's local stand-in to the three commands that start the backend, in the tool, and the generated secret to the settings the tool writes. How an existing settings file gains a generated secret was decided by the owner on 2026-12-28, for M1-06's link key: `make db-up` adds a missing one as a new last line, and never changes an existing line. M1-22 carries that rule into the tool, and M1-07's secret follows it. Its own text still says "`make dev` if it is later built", which its review corrects |
| M1-21 and the checks workflow | The gate is one command, so a workflow calls what a developer calls. A native Linux run is required before the workflow is adopted, and it and the workflow's first run need the owner's authorization. M1-21 also decides whether the backend refuses PostgreSQL's client variables itself |
| Every task after M1-22 | Its regression baseline includes the tool's own tests, beside the backend's and the frontend's |

M1-05 ran before M1-22, so its two references to `dev/local.sh` stay correct.

### M1-05 closed on 2026-12-28

**Closed on 2026-12-28.** Codex implemented M1-05. A static review found no required finding and two advisory ones, which need no change. Codex's runtime verification passed all 35 criteria, the 9 failure scenarios, the 5 feasibility checks and the 17 deliberate faults, with 112 backend and 59 frontend tests in each of two gates. A clean checkout of the implementation commit, `a9ebdc6ffa2b5fe00d4a2c0d65a0fba149921ee6`, then passed the same 171 tests by name. Beside the commit beneath it, on one database, it gave the same public menu byte for byte, and left the schema snapshot and the query metadata unchanged. The owner accepted M1-05 on 2026-12-28. The task's "Completion" holds the record. The owner authorized pushing the branch, with the documentation commit `4f2001e3011d9fadfd628925e8e61a4aba38637f` beneath it, and opening a pull request into `main`.

**Merged on 2026-12-28.** The owner merged pull request 5 into `main` as merge commit `0cd854debd2734a252952527f6e77d0d5e0a65d5`. Its content is that of the verified head, `feca7a52f341d188a96c7589dc4d4ce8ccf92f16`: the two trees are the same. No workflow ran and no tag was added. With the owner's authorization the local `main` was brought up to it by fast-forward.

**The regression baseline is now 112 backend and 59 frontend tests, 171 in all,** by the owner's decision. A later task inherits these by name, with no assertion changed. M1-22 still takes whatever `main` holds when it starts.

**Deferred by the owner, with when each returns.**

| Finding | What it is | Returns |
|---|---|---|
| O1 | The overflow check on the taxable subtotal cannot fail by itself. The taxable subtotal is never larger than the subtotal, so the subtotal's own check, in the same pass, catches the same overflow. The check is correct and stays | If a price or an addition can ever be negative, if the order in which the two sums are built changes, or if each check must be shown to fail independently |
| O2 | The ban on written floating-point types is a scan of the one file's bytes, under the lint step only. It refuses those characters anywhere in the file, a comment included, and it covers only the file it names | Before `backend/src/pricing.rs` is split into a folder or gains a second file, and whenever a harmless spelling is refused |

**What M1-05 fixes for later tasks.** An amount is calculated by `pricing::price` and nowhere else. It is pure: the caller reads the menu, the business day and the rate, and passes them. Whether an item can be ordered is `menu::orderable`, which the public menu and pricing both call. The names of the kinds of problem, the reasons and the field paths are what M1-23 and M1-16 send. M1-03's deferred finding about the menu filter is taken up in its filter half, and the read of the current moment stays where it is.

### M1-06 reviewed and split on 2026-12-28

**The pre-implementation review** of M1-06, as it was first written, returned "changes required before approval". The outline named what to build and left the contracts for Codex to invent: nine blockers, five corrections and one optional finding. The owner accepted every finding on 2026-12-28, decided the nine questions the review put, and split the task in two.

**The two tasks.** M1-06 is now ordering sessions and request security: C3, the session's own read in C7, the credential, the cookie, the forged-request check, credentials across origins, the three new error rows, the limits and the link key. M1-23 is cart management and customer details: C4, C5, and the quote and details in C7. Each has its own approval, implementation, review, acceptance, closure and pull request. Both are Draft. The file of M1-06 keeps its first name, so that references to it still resolve.

**The owner's decisions.**

| # | Decision | Where |
|---|---|---|
| D1 | The contracts, messages, limits, lifetimes and lengths are written out in full and presented for the owner's final approval | Both tasks, "Exact values" |
| D2 | One session cookie for each location: secure, unreadable by the page, `SameSite=Strict`, host-only, with an explicit expiry and cleanup, safe against fixation, correct with sessions at several restaurants, bounded in number, and never in a log | M1-06 |
| D3 | A changing browser request must name an origin on the exact allowlist, or the backend's own configured origin where the backend serves the page. A missing, `null`, malformed or unlisted origin is refused. The cross-origin policy and the server's own check stay separate protections. M1-19's O2 and O3 are resolved | M1-06, and M1-23 for the two PUT routes |
| D4 | Every cart sent is priced again. A revision is reused only when the whole normalized cart and the whole priced snapshot, problems included, are equivalent. Equal totals are not enough | M1-23 |
| D5 | A database column that only a later task needs is left to that task | Both |
| D6 | Each inherited assertion that must change is named, and every other protection is kept | Both: four named changes each, in the catalogue test alone |
| D7 | `make db-up` adds a missing generated link key. Every existing line is preserved, and an existing key is never replaced, rotated or regenerated | M1-06, and carried into M1-22 |
| D8 | Two independent tasks | This section |
| D9 | Chrome and Safari on macOS for the cookie check. If a secure cookie fails over local HTTP, the work stops and the alternatives are presented, local HTTPS among them. Production's cookie protections are never weakened silently | M1-06, check V1 |

**Where each finding went.**

| Finding | Resolved in |
|---|---|
| B1 No contract for C3, C5 or C7, and an error layer that cannot send 400, 401, 403 or `fields` | M1-06: the three rows, `fields`, C3 and C7. M1-23: C4, C5 and what each 400 says |
| B2 The cookie, credentials across origins and the forged-request check were unspecified, and "localhost" was named where the project uses `127.0.0.1` | M1-06 |
| B3 "The same cart" was undefined | M1-23, "The cart's revisions", under D4 |
| B4 The database section: the first writes and grants, the catalogue assertion, the rate, method and taxable subtotal, types and indexes, and structured columns without SQLx's JSON feature | M1-06 for the session. M1-23 for the quote and its lines |
| B5 What binds a credential to a restaurant and a location | M1-06, "The credential" |
| B6 Concurrency: the session's lock, the unique rules, the clock and the number of runs | M1-06 for the lock and the clock. M1-23 for the unique rules and 50 runs |
| B7 Limits: lines, body size, setting names, the limiter's counter and its routes | M1-06 for the body and the counter. M1-23 for lines and quantity |
| B8 The link's algorithm, its encoding and the key's setting | M1-06 |
| B9 P-8 unsettled | Both, as proposed values |
| C1 Structure. C2 Estimate. C3 Stale text. C4 The baseline of 112 and 59 | Both tasks, and section 10 |
| C5 Three conflicts between documents | Corrected in the interface and data designs: nothing about the link is stored; the QR channel is M2; and `last_outcome` is `null`, never absent |
| O1 `subtle` is not needed yet | Section 6. The crate waits for the first task that compares a secret in the application |

**The review's seven feasibility checks, by owner.** The cookie in two browsers, a page on `localhost`, the crates, and a body over the limit are M1-06's V1, V2, V5 and V4. The preliminary request for PUT, an unreadable or mistyped body, and structured columns without the JSON feature are M1-23's V1, V2 and V3. The session's lock under the application's role is checked in both: M1-06's V6 for the lock and the one-column grant, and M1-23's V4 for 50 pairs of carts.

**M1-19's deferred findings.** O2 is closed in M1-06: `make run` removes a hand-set allowlist, and with the allowlist empty the only trusted origin is the backend's own. O3 is closed in M1-06 for the routes it adds and for the two public ones: a preliminary request is permitted only for the method its route takes. M1-23 adds its two PUT routes under the same rule, and M1-08 its POST.

**One point of interpretation, settled by the owner later that day.** The owner's list named the cart as C5 and the details as C7. The interface design numbers the cart C4, the details C5 and the session's state C7, both tasks keep that numbering, and the owner confirmed it. C7 is shared: M1-06 builds it for the session alone, so that a credential can be verified without any cart request, and M1-23 adds the quote and the details to it.

**For later tasks.**

| Task | What changes |
|---|---|
| M1-08 | It depends on M1-23. The quote's statuses beyond `current` and `superseded`, the first-confirmation time, the confirmed details version and the recorded outcome arrive with it, by D5, and so do `locked` and the three rows of the interface design's table that follow a refusal, an expiry or a pause. It prices the cart again and compares by M1-23's equivalence. Its POST route joins the session group, with a row for its preliminary request |
| M1-09 | The quote status "confirmation expired" does not exist from M1-06. M1-08 adds the statuses, and M1-09 uses it |
| M1-10 | The page first starts a session, sends `X-LS-Request`, and calls with credentials. It decides how a provisional total is shown, and reads `problem` as a code and chooses its own words |
| M1-11 | It reuses the forged-request check that M1-06 puts in `http`, and decides the device cookie's name by the same rules |
| M1-15 | It depends on M1-23. It makes the session's credential hash optional for a telephone session, and adds the channel and the call's reference |
| M1-21 | Deployed origins, the cookie verified over HTTPS between two host names, and whether any origin but the web host's is ever trusted |
| M1-22 | It follows M1-23. It carries the settings file's rules of D7 into the tool, and its baseline is what `main` holds then |
| M1-24 | Ended sessions, with a customer's name and number, are removed by this task, added later that day. Neither M1-06 nor M1-23 gives the application's role a delete |

**A focused independent recheck of the two rewritten specifications,** by the `architecture-reviewer` on 2026-12-28, found nothing of Critical severity, one High finding and six of Medium. Each was verified against the code before it was applied. It recalculated every literal amount from the seed, worked every step of the two revision tables against the stated rules, and found them correct. It found neither task overengineered.

| Finding | Correction |
|---|---|
| High. The forged-request check was scoped to every changing request under the customer's addresses, which would have answered 403 where an inherited test expects 404 for a POST to the public menu | It applies to the session group's routes only. The public profile and menu are outside it, with a criterion and a fault |
| The catalogue test needs four changes, not three, and "one exception" could have hidden other privileges | Four named changes in each task. The test asserts the exact privileges on each new table, and never skips one |
| The stated order of checks would have held a database connection while a body arrived, and the pool has ten | The order is the order a refusal is reported. No connection is held while a body is read, with a criterion and a fault |
| `Cache-Control: no-store` had no criterion in either task | Added to the criteria and the faults, for errors too. M1-18's layer keeps it, and the cookie a 401 clears, when it rebuilds an error |
| Two isolation criteria could pass on the code comparison alone, and one could not be built, because a restaurant has one active location | Each now names the exact credential presented, and the fixture |
| M1-23's permitted files left out what a new route and a new test module need | Added. M1-06 builds `fields` for any entry, and registers the group's routes in its own file |
| Smaller points: an outcome for a repeat, normalization before comparison, when a use is recorded, the bound of a version, how a name's length is counted, the key's bytes, and the criteria that do not fit a harness that listens on port 0 and one address | Each stated |

**Two questions from the recheck are the owner's,** and each task carries the recommendation as a proposed value. A quantity is bounded at 9999 in the cart's contract, so that a customer's own number cannot overflow the calculation and be answered 500. And the first defect of a body is chosen by the contract's order, not by the order in which the sender wrote the fields, which the approved JSON library does not keep.

**Not verified by reading, and left to the tasks' checks:** what Chrome and Safari do with a secure, host-bound cookie from `http://127.0.0.1`, which is M1-06's first feasibility check and may stop the work; and that the four crates' planned versions are published.

### The owner's second review of M1-06 and M1-23, on 2026-12-28

The owner accepted the split, the direction, the exact values both tasks proposed, their planning estimates and the revised totals, with five decisions and six refinements. Both tasks stay Draft, and M1-06 is the next implementation task.

**The decisions.**

| # | Decision | Where |
|---|---|---|
| 1 | The contract numbering is preserved: C3 session creation and resumption, C4 cart management, C5 customer details, C7 the session's state | Both tasks, and the interface design |
| 2 | 9999 is the largest quantity a request may carry. The limit of 50 on a line stays, with provisional pricing above it. The largest supported cart must not be able to cause an unexpected 500, input that cannot be represented has one stated answer, and M1-16 carries the same bound | M1-23, "A quantity, exactly" and "The calculation cannot overflow for supported values". M1-16 |
| 3 | The first defect of a body is chosen by the contract's field order | M1-23 |
| 4 | 60 session requests a minute, provisionally. M1-10 measures the requests of a realistic order and assesses shared addresses before any production deployment | M1-06, M1-10, section 2 |
| 5 | A new task, M1-24, for customer data retention and deletion. Draft. Complete before any real customer's data is processed. No legal retention period is invented | `tasks/M1-24-customer-data-retention-and-deletion.md` |

**The refinements, and what each added.**

| | Refinement | Added |
|---|---|---|
| A | Cookie security | The cookie's exposure across ports 5173 and 8080, checked in both directions in both browsers. Its three ways of leaving a browser, and its bound: one for each location visited in 24 hours, with a check that 50 are accepted. The safe alternatives if a secure cookie fails locally, each for the owner's approval |
| B | Session expiry | A table of exactly what refreshes the idle time. `expires_at` as the earlier of two moments. The making time written once, with no privilege to change it, and the cookie's lifetime sent once, so that activity cannot extend 24 hours. A table for an ended session and for coming back |
| C | Private links | The link's authority set beside the cookie's: read-only, one order's status, bound to a restaurant and a location, outliving the session, ended in M1 only by a change of key, and kept out of paths, queries, logs, errors and `Referer`. It is in the browser's history by design |
| D | HTTP standards | RFC 9110, section 15.5.2, requires `WWW-Authenticate` on a 401. It defines no scheme for a cookie, and the registry holds none. The 401 therefore carries a scheme of our own with a realm. This value was new, and the owner approved it at the third review that day |
| E | Cart concurrency | Seven cases, each traced to the rule that decides it and the criterion that shows it, and a statement of what is never reset |
| F | Contract consistency | Every answer of C3 and C7, before and after M1-23, for a new, a resumed and an ended session, with each `null` and each empty list. The body limit measured against the largest cart |

**What the arithmetic showed.** With 50 lines, 9999 on a line, a unit price up to 100,000,000 cents, counted as an item's base price with every option attached to it, and a rate up to 100%, the largest number the tax calculation forms is 4,999,500,000,000,050,000, a little over half of what a signed 64-bit number holds. No customer's input can overflow it. A stored price or rate outside those values still can: the columns have no upper limit, the owner decided on 2026-12-26 that the rate has none in M1, and nothing in M1 writes either but the seed and a migration. That case is answered 500 deliberately, as M1-05 approved, and M2's menu and tax editors enforce the two values when they first become editable. The two supported values were new, and the owner approved them at the third review that day.

**What the body limit showed.** In JSON with no spaces, 16384 bytes holds 50 lines with 6 options on each, and not 7. The most any seeded item allows is 5. The setting for the number of lines was first proposed with a range up to 200, which the body limit could never have carried, and is now 1 to 50.

**For later tasks.**

| Task | What changes |
|---|---|
| M1-10 | It measures the session limit against a realistic order, builds the link's limits within the authority M1-06 fixes, sends carts with no spaces, and replaces an ended session without an error |
| M1-16 | The same bound of 9999 on a quantity, and the same answer for a value that cannot be represented |
| M1-24 | New. Its own pre-implementation review writes its contracts and settles nine open points, among them how the cleanup writes when the application's role may not delete |
| M2, the menu and tax editors | They enforce 100,000,000 cents for a unit's price and 100,000 for the rate |
| M1-21 | Two link keys honoured while one is replaced, before a deployed environment depends on links |

**A focused consistency check** of these decisions, by the `architecture-reviewer` on 2026-12-28, covered only the new text. It found nothing of Critical or High severity and no architectural blocker. It reworked the arithmetic, the four body sizes, the quantity table against the JSON library, and every concurrency row by hand, and confirmed them. Its corrections are applied, each verified first:

| Finding | Correction |
|---|---|
| The contract's field order contradicted the order of the steps: a defect only pricing can find could come first in the body and be reported second | A defect of the form is reported before any that only pricing can find, and the field order applies within a step, with a literal case in the criterion |
| The bound on a unit's price read as a valid choice's price, but a customer may choose every option attached to an item | The bound is the base price with every attached option. The seeded figure is corrected from 1025 to 1325 |
| Leftovers: an error keeping "two headers", a `stale` answer said to change nothing, an `expires_at` said to be later where it can be equal, two citations, and old totals in the handoff | Each corrected |
| M1-24: it uses M1-16's kitchen note without depending on it; a call with no order has nothing to count 90 days from; and the session's record of consent to texts was on no list | The dependency is added, and the two questions are open points 8 and 9 |
| `-0` is read as a fraction by the JSON library, and the table had no row for it | A row, and the literal in the criterion and the feasibility check |
| The two supported values were new and not marked | Marked as awaiting the owner, in the task, here and in the handoff |

It also judged the weight of the specification a planning risk: M1-06 now has 53 criteria, 31 deliberate faults and 9 feasibility checks. The owner accepted its estimate before the last ten criteria were written. They fall within the accepted range, towards its upper half.

### The owner's third review, on 2026-12-28: conditions for approving M1-06

The owner accepted the proposals of the second review, and authorized the approval of M1-06 on conditions.

| # | Decision | Where |
|---|---|---|
| 1 | The challenge `WWW-Authenticate: LS-Session realm="ordering"` is approved, as a custom application authentication scheme. Chrome and Safari are verified to raise no sign-in prompt | M1-06, "Errors" and criterion 54 |
| 2 | The supported bounds are approved: a complete unit price of at most $1,000,000, with every applicable option, and a tax rate of at most 100%. Checked arithmetic and M1-05's overflow behaviour are kept. The future menu and tax editors enforce the bounds, and M1-23 adds no database constraint for them | M1-23 |
| 3 | `CART_MAX_LINES` has a range of 1 to 50 and a default of 50. The 16 KB body limit stays independent, and both apply | M1-23 |
| 4 | M1-24 runs after M1-16 and before M1-17, with its proposed estimate. Its open points stay open for its own review, and it stays mandatory before any real customer's information is processed | M1-24, sections 7 and 10 |
| 5 | Before M1-06 is approved, confirm that a private link has a finite expiry enforced by the server, independent of the cookie's; what stays readable after the session ends; and that a link can authorize no change. If a link's validity is indefinite, stop | Below |
| 6 | If every condition is met, M1-06 is marked Approved, with every feasibility check and stop rule kept, the cookie check first, production's cookie security unweakened, and the baseline of 112 and 59 tests | Done at the fourth review, below |

**Of M1-24's nine open points, the owner answered one in the same decision:** its place in the sequence. It stays in the task's table with its answer, and the other eight are open.

**Condition 5: what the approved design says.**

| The session led to | The link ends | Enforced by |
|---|---|---|
| An accepted order | When the order is resolved and 14 days more, and never more than 60 days after the order's business date | The server, on every read: C8 answers a link past its limit as it answers a wrong one (M1-10) |
| No order | When the session's row is deleted, at 7 days by the retention design | The deletion alone. Nothing checks the time on a read, and the deletion is M1-24's, built after M1-10 |

- **After the session has ended, a link shows** one order's number, status, lines, totals, pickup time and notices, or for a checkout with no order its last outcome and its notices. It never shows the name, the number, the allergy answer, the details or an unaccepted cart. One notice can say that an allergy was disclosed after acceptance.
- **A link authorizes no change.** No request that edits a cart, changes a detail or submits an order reads it, and M1-23 and M1-10 each carry a criterion.
- **The second row does not meet the condition.** A link for a session with no order has a finite life in the design and nothing that enforces it at the moment of reading. Until the cleanup exists and has run, it does not end. By the owner's stop rule, M1-06 was not marked Approved and nothing was committed.

**Recommended, for the owner's decision.** C8 refuses a link whose session has no order once 7 days have passed since the session was made, checked on every read, whether or not the row has been deleted. Seven days is the period the retention design already gives such a session, so no new period is introduced. The minimum changes are one rule and its criteria in M1-10, where C8 is built, and one sentence each in the security and data designs. M1-06's scope does not change: it makes links and accepts none, and it already stores when a session was made.

### The owner's fourth review, on 2026-12-28: M1-06 approved

The owner decided the one open condition, and M1-06 was marked Approved.

| # | Decision | Where |
|---|---|---|
| 1 | A private link whose session never led to an accepted order ends exactly 168 hours after the session was made. The server enforces it on every read. Reading or resuming the session never extends it. It works independently of M1-24's deletion. It is tested immediately before, exactly at and after the limit, with the database row still present | M1-10. The security design, section B. The data design, section 5. M1-06, "Two authorities" |
| 2 | The expiry of a link for an accepted order, and every read-only restriction, are unchanged | The same |
| 3 | What a link can show of an allergy disclosed after acceptance is recorded for a privacy review during M1-10 | M1-10 |
| 4 | **M1-06 is Approved.** M1-23, M1-22 and M1-24 stay Draft | Section 7, and the tasks |
| 5 | One local documentation commit on `main` of exactly eighteen files, not pushed | The handoff |

**Why 168 hours is safe to check from the making time.** A session lives at most 24 hours, so whether it led to an accepted order is settled long before 168 hours. The making time is written once by M1-06, and the application's role has no privilege to change it, so no use of the session or of the link can move the limit.

**The conditions of M1-06's approval, as met.** The 401's challenge approved and verified in two browsers by criterion 54. The arithmetic bounds approved, with no new constraint. The line setting's range approved. M1-24 placed and estimated, with eight points open for its own review. The private link's expiry finite and enforced by the server in every case. Every feasibility check and stop rule kept, with the cookie check in Chrome and Safari first. Production's cookie security unchanged. The regression baseline at 112 backend and 59 frontend tests.

**Codex starts** from `main` at the commit that holds this text, on a new branch `task/M1-06-ordering-sessions-and-request-security`, with feasibility check V1 before anything is built.

### M1-06 stopped at its cookie check, and M1-25 added, on 2026-12-28

**The documentation commit** that approved M1-06, split the cart into M1-23 and planned M1-24 is `4e556d6dee1463b40f2e9163c49aaa049a3c4628`, on `main`, local and not pushed.

**What happened.** Codex ran M1-06's first feasibility check on 2026-12-29 at 01:43 UTC, with two disposable listeners on `127.0.0.1` and no change to the repository. The record is `M1-06-V1-cookie-probe-20261229T0143Z.md`, in the owner's verification folder.

| Browser | The approved cookie, set over `http://127.0.0.1:8080` | An ordinary cookie beside it |
|---|---|---|
| Chrome 157 | Stored, returned to the API, and also sent to port 5173 | Returned to both ports |
| Safari 27.3 | Not returned to either port | Returned to both ports |

The stop rule applied. No branch was made and no implementation file was changed.

**The owner's decision.** Trusted local HTTPS, with separate host names for the frontend and the backend: `https://order.logicshades.test:5173` and `https://api.logicshades.test:8080`, both resolving to the loopback address only. Every production cookie protection stays. A prerequisite task, M1-25, runs immediately before M1-06, which is paused.

**What the reading established,** on 2026-12-28, from the sources the task lists.

- A name under `.test` is reserved and is never resolved by a public resolver, so each needs an entry on the developer's own computer.
- A name that merely resolves to the loopback address is not a secure context without HTTPS. So both servers need a certificate a browser trusts.
- Two HTTPS hosts under one registrable domain are one site, and two host names have separate cookies. That is what production has, and what two ports on `127.0.0.1` could not give. Whether the browsers count two names under `.test` as one site was not established by reading, and is the task's second feasibility check.
- Vite 8 serves HTTPS from a key and a certificate, skips its host check under HTTPS, and keeps hot module replacement on the same server. That reading was incomplete: the WebSocket checks the host whatever the scheme. "M1-25 amended on 2026-12-28", below, corrects it.
- `axum::serve` has no TLS. axum's own example uses `axum-server`. The default cryptography of `rustls` needs cmake to build, and `ring` does not. That sentence was wrong for macOS, and is corrected in "M1-25 approved on 2026-12-28", below.
- Cloud Run ends TLS itself, and its contract says a container should not. So the backend's TLS must not be in the build that ships.
- mkcert's authority key "gives complete power to intercept secure requests from your machine".

**The approach the Draft recommends.** TLS ended directly by Vite and by the backend, with no program between them. On the backend's side it is a development-only program, an example target beside `seed` and `probe`, that calls the same library as the shipped program and accepts connections through TLS. Its crates are development dependencies, so the shipped program has no TLS code by construction. Automated tests keep plain HTTP on `127.0.0.1`, with a throwaway authority made inside the few tests that need TLS, so the gate needs no trusted authority. One certificate for each host name, made with mkcert, kept in the developer's own folder. No command touches the trust store or the hosts file.

**For other tasks.**

| Task | What changes |
|---|---|
| M1-06 | Paused. "Amendment: trusted local HTTPS", which the owner approved later that day: the local addresses, its browser criteria and its first two feasibility checks. Its business decisions and production requirements do not change. It runs V1 again on M1-25 as built |
| M1-19 | Completed, and unchanged. Its completion record notes what its deferred question turned out to be |
| M1-22 | A sixth requirement: the tool keeps every behaviour of M1-25 |
| M1-23 | Its one browser criterion and its first feasibility check use the new addresses |
| M1-13 | The order screen's secure WebSocket connects to the API's name |
| M1-21 | Still verifies what a local authority cannot: real host names, a public certificate and the load balancer |

**An independent review of the Draft,** by the `architecture-reviewer` on 2026-12-28, found nothing of Critical severity, one High finding and six of Medium, and judged the core design close to the smallest reliable one. Each finding was verified against the code before it was applied.

| Finding | Correction |
|---|---|
| High. The Draft claimed that no assertion changes. `frontend/tests/dev-server.test.js` compares the whole of the development server's settings, and serving HTTPS adds one | The assertion is named as the one that changes, the file is permitted, and a build and a test run are required to read no certificate |
| The first Draft put TLS behind a Cargo feature. That meant two builds in the gate, an undefined second test run, and one program path written by both builds, so that `make dev` during `make check` could replace the program under test | The recommendation is now a development-only program. The gate's commands do not change, and the alternatives are set out for the owner |
| The dependency list was incomplete: the provider was not named, the tests' TLS feature was not named, and development dependencies cannot be optional | Listed, with a check that exactly one provider is built and that no unmaintained crate arrives |
| The Draft gave the backend an "own origin" that nothing uses before M1-06 | Removed. M1-06 builds it, and its amendment says so |
| Several criteria could not be shown without editing the hosts file, deleting the real authority or tracing a process | Each now says how it is shown: a disposable copy of the script, an empty authority folder, a stand-in for mkcert, a sandbox, and inspection |
| The local authority's key was not stated as a standing risk | Stated, with three options for the owner |
| Smaller points: the order of messages on a fresh computer, Vite's cleared environment, the allowlist's exact form, HTTP/1.1 locally, the trust stores `mkcert -install` writes to, and the scheduler's stand-in in M1-07 | Each stated |

**Not established by reading, and left to the task's checks:** that the two browsers trust the certificates and count the two names as one site; how mkcert's authority is removed; what Vitest passes to the configuration; and what `axum-server` offers a browser.

### M1-25 approved on 2026-12-28

The owner approved M1-25's architecture, with six decisions and five refinements. M1-06 stays Approved and paused until M1-25 is implemented, verified and merged. **D1's crate features, and what follows from `ring` in the tables below, were amended later that day. The next section has what stands.**

| # | Decision |
|---|---|
| D1 | The development-only dependencies: mkcert 1.4.4; `axum-server` 0.9.2 with `tls-rustls-ring`; `rustls` 0.23 with `ring`; `rcgen` 0.14; and `reqwest` 0.13 with `rustls-no-provider`, on condition that its compatibility is verified |
| D2 | The development-only example program for local backend HTTPS. Cloud Run's ending of TLS in production is unchanged |
| D3 | mkcert, with an authority that belongs to each developer; a separate certificate and key for each host name; the folder `~/.config/logicshades/dev-tls/`; the authority's signing key outside the repository and apart from the servers' certificates; optional offline storage of that key, with the renewal procedure; and no automatic deletion or replacement of an authority |
| D4 | The estimate of 8 founder hours, 11 to 16 Codex hours and about 4 of review, and the totals of 200, 272 and 397 founder hours |
| D5 | M1-06's amendment |
| D6 | The setup of the owner's own computer is authorized separately |

**What the owner's refinements had verified, on 2026-12-28.**

| Question | Source | Finding | Consequence in the task |
|---|---|---|---|
| Does mkcert create an authority by itself? | mkcert's source, `cert.go` and `main.go` | Yes. Asked for a certificate when its folder holds no authority certificate, it makes a new authority silently. With the certificate present and the key missing, it stops and creates nothing. Making a certificate never touches a trust store. `mkcert -CAROOT` only prints. `mkcert -uninstall` leaves the files | `make certs` looks for both of the authority's files before it calls mkcert, and stops if either is missing. Shown with a disposable authority folder |
| What does `rustls-no-provider` do in reqwest? | reqwest 0.13.5's source | Building any client panics unless a provider was installed in the process first, even a client that only calls plain HTTP | One support function installs `ring`, and each of the six places that build a client calls it first. Each existing test is also run alone in a fresh process. If that is not enough the work stops, and the alternative goes to the owner |
| Does aws-lc-rs need CMake on macOS? | AWS-LC's build requirements | No. "CMake: Never required" for an ordinary build. Only a C compiler | The first Draft's reason for choosing `ring` was wrong, and is withdrawn. `ring` stays, as the owner's decision. aws-lc-rs through `reqwest`'s `rustls` feature needs no installation at all, and is the named alternative |
| What can macOS's own `openssl` check? | The tool on the founder's computer, read and not used to make anything | LibreSSL 3.3.6. It has `-checkend`, `-enddate`, `-text` and `-pubkey`, and no `-checkhost` | A certificate's names are read from its text form |
| What stands in for Vite's host check, which is off under HTTPS? | Vite 8.4.6's documentation | The check is skipped when HTTPS is on. **This was true of ordinary requests only, and is amended below** | The certificate names one host, the browser checks it before any request, and the server listens on loopback only |

**The totals and the checkpoints** are in section 10, recalculated in the order of section 7.

**A focused consistency check** of the refinements, by the `architecture-reviewer` on 2026-12-28, found no blocker and nothing of Critical or High severity. It confirmed every figure of section 10 by hand: the task hours of 251, Codex's 139 to 177, the totals of 200, 272 and 397, the checkpoints of 158, 193 and 223, and all fifteen cells of the calendar. Its corrections are applied, each verified first:

| Finding | Correction |
|---|---|
| Three deliberate faults, shown literally, would have changed the real trust store and hosts file | They are shown with a stand-in for mkcert and a temporary hosts path. The real ones are never written to show a fault |
| The fallback for `axum-server` was neither approved nor refused | It is not approved. If the check fails the work stops and the owner is asked |
| The permitted files did not cover the six places that must install the provider | The three test files are named |
| "Exactly one name" was required of `make certs` and not of the check before starting | Both now require it |
| What Codex may run before the owner's setup was stated three ways | One statement, by check. And every call to mkcert sets a disposable authority folder until the owner has made an authority, because mkcert would otherwise create the real one silently |
| Status sentences that still called M1-25 a Draft or its values proposed | Corrected in the handoff, the README and section 7 |

### M1-25 amended on 2026-12-28: Vite's allowed host, and AWS-LC

**The approval commit** is `68793e79618bb4a267b0a3e91163a45ea0dc0e97`, on `main`, local and not pushed.

**What happened.** Codex began M1-25's feasibility checks and stopped at V3, on its stop condition: hot reload failed over HTTPS. Separately, the approved `ring` provider turned out to be deprecated in the rustls that resolves today. Codex is paused, and no branch exists. Codex left no report in the owner's verification folder for this stop, so what follows rests on the owner's account and on the sources read that day.

**The owner's decisions.**

| # | Decision |
|---|---|
| 1 | Vite gains a sixth setting of its development server, `allowedHosts: ['order.logicshades.test']`, and the inherited frontend assertion follows. The loopback address, the strict port, Vite's cross-origin setting off, certificate checking, no proxy and the separation of the two host names all stay. Hot reload is proved by a source change that arrives, not by a handshake. Codex repeats check V3 |
| 2 | AWS-LC replaces `ring` for development and test TLS: `axum-server` 0.9.2 with `tls-rustls`; `rustls` 0.23 with `aws_lc_rs`; `rcgen` 0.14 with its defaults off and `aws_lc_rs` and `pem`; `reqwest` 0.13 with `rustls`. No warning is suppressed, rustls is not downgraded, and warnings stay errors. A provider requirement is dropped only after it is verified to be unnecessary. Codex repeats checks V4 and V8 |

M1-25 stays Approved, and M1-06 Approved and paused.

**What was verified, on 2026-12-28.**

| Question | Source | Finding |
|---|---|---|
| Why did hot reload fail when the page loaded? | Vite's source, `server/index.ts` and `server/ws.ts` | The host check for ordinary requests is installed only when HTTPS is off. The WebSocket for hot module replacement calls the same check itself, with nothing conditional on HTTPS. Only `localhost`, names under `.localhost` and addresses pass by default. So the documentation's sentence, "when using HTTPS, this check is skipped", holds for pages and not for hot reload. The first reading of 2026-12-28 took it for both |
| Is one name enough, and exact? | Vite's documentation | A name without a leading dot allows that name alone. A leading dot would allow every name beneath it, and `true` any name |
| What did rustls deprecate? | rustls's release notes and reference | 0.23.48: "`rustls::crypto::ring::default_provider()` is now deprecated, because ring does not support post-quantum algorithms". 0.23.49 also deprecates the constructors that leave the provider unnamed. Nothing of aws-lc-rs is deprecated |
| Do the four crates fit together on AWS-LC alone? | Each crate's feature list | Yes, on paper. `axum-server`'s `tls-rustls` turns on aws-lc-rs and no `ring`, and does not use `rustls-pemfile`. `rcgen`'s defaults include `ring`, so they are turned off, and `aws_lc_rs` with `pem` is the smallest set that signs and writes PEM. `reqwest`'s `rustls` brings aws-lc-rs itself. `tokio-rustls` is given no default features by `axum-server` |
| Does the tests' client still need a provider installed? | reqwest 0.13.5's source | No, by the source: with `rustls` it falls back to aws-lc-rs when the process has none. The panic belonged to `rustls-no-provider`. Check V8 confirms it before the requirement is dropped |
| What does AWS-LC need to build? | AWS-LC's requirements, for macOS and for Linux | A C compiler. "CMake: Never required", and no Go and no bindgen, for an ordinary build, on glibc and musl alike |
| Licence and upkeep | docs.rs, and the project's own pages | aws-lc-rs 1.20.0 and aws-lc-sys 0.48.0, both released on 2026-12-12, kept by AWS's cryptography team. aws-lc-rs is Apache-2.0 or ISC. aws-lc-sys points to AWS-LC's own licence, which was not read, and which check V4 confirms |

**Still to be shown by Codex, and not by reading:** that the four crates resolve to one provider with no deprecation printed; that every existing test builds its client with no provider installed, alone in a fresh process; that a source change arrives over the secure WebSocket with the one name allowed; and AWS-LC's own licence text.

**Estimates do not change.** The amendment removes work as likely as it adds it: the provider function and its six calls may go, and one setting and one assertion are added. The three repeated checks are within the task's range.

**A focused consistency check** of the two amendments, by the `architecture-reviewer` on 2026-12-28, found no blocker and nothing of Critical or High severity. It confirmed that the task still has its 42 criteria, 12 failure scenarios and 10 feasibility checks, that nothing written turns `ring` on, and that the six client builders are where the task says. Its corrections are applied, each verified first:

| Finding | Correction |
|---|---|
| "No warning suppressed" was a rule that the acceptance criterion could not detect, because a silenced deprecation prints nothing | The criterion now requires a search for a suppression in any form, and that the gate's lint command is unchanged |
| The task stated the cause of the stop as observed. No report of it exists | The task says what the owner reported and what the source explains, and V3 gains a stop for its control: if hot reload works without the allowed host, the cause was something else |
| "Repeat V3 first" did not say which part, and its browser part needs a setup that is not authorized | Before the setup, V3 is repeated without a browser. The browser part and its criterion wait |
| The allowed host was unconditional and `https` conditional, and the criterion did not say how many settings each case has | Six when Vite serves, five otherwise, and the test compares both |
| Leftovers that still read as current in the handoff and in this section | Marked as amended |

**Known, and accepted with the task's Linux deferral:** AWS-LC's requirements for Linux are read from its documentation and not shown by a build. The checks workflow is written and has never run.

### M1-25 reviewed, accepted and closed on 2026-12-29

**Reviewed.** Codex implemented M1-25 on its task branch. Claude Code's static review, with the `architecture-reviewer`, returned FAIL with nothing Critical or High: R1, Medium, `make certs` forced a dedicated authority folder that the task did not describe; R2 and R3, Low, two checks that depended on the caller's path, and a test that started servers with no port retry and no time limit. **The owner decided R1 by keeping the code:** each developer's authority lives in `$HOME/.config/logicshades/mkcert`, and the task, the handoff and the README were amended to it. Codex corrected R2 and R3, and the recheck found no required finding.

**Closed on 2026-12-29.** Codex's runtime verification passed all 42 criteria, the 12 failure scenarios, the 10 feasibility checks and the 25 deliberate faults, with 118 backend and 60 frontend tests in each of three gates, and Chrome and Safari checked by the owner. A clean checkout of the implementation commit, `a20e71c1ba7c53673489b43cf21806e051a72034`, then passed the same 178 tests by name, served the page and the API over HTTPS through `make dev` and `make run` with the wrong names refused and only the page's origin granted, and left the schema snapshot and the query metadata unchanged. The shipped program's dependency tree and the built page are identical to `main`'s. The owner accepted M1-25 on 2026-12-29. The task's "Completion" holds the record. The owner authorized pushing the branch, with the three documentation commits beneath it, and opening a pull request into `main`. The merge was the owner's separate decision, and the next section records it.

**The regression baseline is now 118 backend and 60 frontend tests, 178 in all,** by the owner's decision, with all 171 inherited tests kept by name and one named frontend assertion changed. M1-06's criterion 42 and the notes in M1-23 and M1-22 carry the new count. No approved scope changed.

**The owner's decisions at acceptance.**

| # | Decision |
|---|---|
| 1 | The equivalent demonstrations for deliberate faults 10 and 13 are accepted. Recorded limits: fault 10's detector is not a retained test, and for fault 13 turning certificate verification off was not itself demonstrated |
| 2 | Fault 24 is accepted on its `ring` mutation and the completed search for a suppression. A suppression inserted to show the search failing was not demonstrated. No further demonstration is required |
| 3 | The stricter validation is accepted as built, and is the task's "Amendment: validation as built": a key's mode is exactly 600; certificates and keys are regular files and not links; the key is matched to its certificate before starting; the certificates' folder is a real folder holding only its four files; and `make run` uses port 8080 and checks for Node first. The README documents the `.DS_Store` case and its recovery |
| 4 | O2, O3 and O4 of the review stay deferred, each with when it returns, and O5's four leftovers in the documents are corrected |
| 5 | Four unmatched 404 answers in one `make run` log are recorded as an observation, with no cause claimed |

**Recorded for M1-22, and not approved.** Subjects for an architecture reassessment at its pre-implementation review: Docker Compose, Caddy and Cargo xtask as alternatives; portability to a fresh computer; and developer onboarding. Smaller points for the same review: a key at mode 400, `.DS_Store`, a read-only `make doctor`, and Linux compatibility with readiness for the checks workflow. M1-22's file lists them. The implementation sequence does not change, and M1-22 stays Draft.

**Limitations.** Everything was verified on macOS, on the founder's computer. No fresh computer was tried, Linux stays deferred, and the browser results are the owner's own observations.

**M1-06 stayed Approved and paused** until `main` held M1-25. The next section records the merge and the lifting of the pause.

### M1-25 merged, and M1-22 reassessed early, on 2026-12-29

**Merged on 2026-12-29.** The owner merged pull request 6 into `main` as merge commit `8268fbc1523ca4f58fed42999d0cd7f1edeedd66`, whose parents are `0cd854debd2734a252952527f6e77d0d5e0a65d5` and the verified head, `532816c36d2bd14309e5bc5d8faa96c27768df8c`. Its content is that of the verified head: the two trees are the same. No workflow ran and no tag was added. With the owner's authorization the local `main` was brought up to it by fast-forward. The regression baseline on `main` is 118 backend and 60 frontend tests, 178 in all.

**M1-06's pause is lifted,** by the owner that day. It stays Approved, and its implementation has not begun.

**M1-22 reassessed early.** By a one-time exception to the review sequence, the owner had the architecture of local development reassessed before M1-06 and M1-23: read-only, by Claude Code with the `architecture-reviewer`, against the code as merged and the current documentation of Docker, Compose, Caddy, Vite, Cargo and PostgreSQL. Six options were compared: the script as it is; Cargo xtask as M1-22 drafts it; Docker Compose for the frontend, the backend and PostgreSQL; Compose with Caddy; Compose with Caddy and a small tool; and keeping the architecture with narrower tooling. Both assessments recommended the last.

**The owner's decisions.**

| # | Decision |
|---|---|
| D1 | The local architecture stays as M1-25 built it. Caddy is not introduced, and the frontend and the backend are not put in containers. Docker Compose for the applications and Caddy are recorded as evaluated alternatives. The proxy question is looked at again in M1-21's review, if the forwarded-address design justifies it |
| D2 | Three disposable experiments are approved for Codex before M1-22's formal pre-implementation review, and are not run until the owner says so. A fourth, on a proxy, is deferred |
| D3 | M1-22 stays Draft. Its scope is reassessed at its formal review with the experiments' results. Cargo xtask, `signal-hook`, `libc`, unsafe Rust and a Node launcher are not assumed. The smallest maintainable solution that keeps the existing guarantees is preferred, and nine requirements are kept for the review, which M1-22's file lists |
| D4 | The sequence is unchanged: M1-06, M1-23, M1-22, M1-07, M1-08. M1-06's pause is lifted, and it does not begin yet |
| D5 | The database's destination gets earlier attention. Before M1-06 is implemented, a focused read-only assessment recommends the smallest safe correction to today's tooling. Nothing is corrected, and M1-06 is not widened, without the owner's decision |
| D6 | The existing development program is permitted as an option for the scheduler's local stand-in. M1-07's formal review evaluates and settles it |
| D7 | The documents are brought up to date with the merge and these decisions |

**The three experiments.** Each uses disposable resources, and none touches the existing development database.

| # | Experiment | What it decides |
|---|---|---|
| 1 | The existing supervision of `make dev`, under Linux with `dash`, in a container | Whether supervision needs to be rewritten at all |
| 2 | `make db-up` and `make check` on Linux, with Node 26, the AWS-LC build and the test case that assumes it is not run as root | Readiness for the checks workflow, whatever the tooling |
| 3 | PostgreSQL administration, dbmate and `pg_dump` run through a container: the time for each test database against M1-22's criterion 20, and whether the version 18 tools are available | Whether `psql` and dbmate on the developer's computer can go, which would also close the inherited-variable gap by construction |

**Why the alternatives were not adopted,** in short. With Caddy the steps on a developer's computer do not get fewer: a container cannot install trust, and the names still need the hosts entry. Caddy keeps its authority's signing key and renews a seven-day intermediate with it, so the key could not be kept offline, against M1-25's decision D3. Compose binds a published port to every address unless each entry names the loopback address. The limiter would see a proxy's address. More than half of M1-25's code and all of its browser verification would be redone, and M1-06 builds on M1-25's test helper. Containers for the applications would move the loopback rule from tested code to configuration, and slow the build and the file watching on macOS by an unmeasured estimate. M1-22's file has the table.

**Found in today's tooling, and recorded for M1-22's review:** the serving commands and `make certs` work on macOS only; the checks workflow installs no Node 26; and M1-22's Draft describes the script as it was before M1-25.

**The database destination assessment,** made on 2026-12-29 and reported to the owner. Administration names a host and a port and leaves the caller's other PostgreSQL client variables in place, so `PGHOSTADDR` or a service can redirect it. Only the setup address is checked. The settings file is executed. The exposure is narrow, because another server must accept the generated local password and the statements are limited to the project's own roles and databases. The recommended correction is small, in `dev/local.sh` with automated tests. The owner then made it a separate task, M1-26, which the next section records. Estimates do not change until the owner accepts them.

### M1-26 added as Draft on 2026-12-29

**The owner's decision.** The correction to the database's destination is a separate, narrow task, M1-26, local database destination safety, immediately before M1-06. M1-06 stays Approved and unpaused, and begins after M1-26 is merged. Its business and security requirements do not change. The task was Draft when this section was written, and the owner approved it later that day, as the next section records.

**Its scope, as the owner set it:** inherited PostgreSQL variables removed from every program that uses a database, with the checked `PGPORT` kept for a new settings file and `COMPOSE_PROJECT_NAME` kept for isolated verification; all three addresses checked for their exact form; a settings file that cannot execute anything; dbmate, sqlx-cli, `psql` and `pg_dump` verified at their installed versions, and kept from loading a file that could put a destination back; and automated tests with stand-ins, synthetic credentials and local fixtures. Changes are limited to `dev/local.sh`, one new backend test file and the README. The tooling's rewrite, Linux, `make setup`, `make doctor`, the shared Compose project and the three experiments stay with M1-22, and the experiments run after M1-23 is merged.

**Verified while drafting, on the founder's computer:** dbmate 2.39.0 has an `--env-file` option and none that loads nothing; sqlx-cli 0.9.1 has `--no-dotenv`; `psql` and `pg_dump` are 18.7. PostgreSQL 18's documentation: with a host and a host address both set, the address is where the client connects; a service file's setting overrides the environment and is overridden by a value given directly. dbmate's documentation: it loads `.env` from its working directory and never overwrites a variable that is already set.

**An independent review of the Draft,** by the `architecture-reviewer` on 2026-12-29, once. Its verdict was "needs changes first", with nothing Critical. Every finding was checked against the code and applied.

| Finding | Correction |
|---|---|
| High. The settings file's own `PGPORT` was never checked, so a second host written after the port passed every check | The port is checked wherever it comes from, on every read: one to five digits, no leading zero, 1 to 65535. A criterion and a fault were added |
| High. The script puts a fixed folder of PostgreSQL's programs ahead of the path, so a stand-in for `psql` would never be chosen on the founder's computer, and the real one could reach the working server | The test's copy of the script replaces that one folder's name, and asserts exactly one difference. Hermetic tests never use the working port. The script gains no switch for tests |
| Medium. The demonstration for dbmate could not fail, because the only file dbmate finds is the settings file, which the new reader has already checked | The criterion is automated on the stand-in's arguments at dbmate's three starts. The proof with the real dbmate is in check V3, in a scratch folder |
| Medium. The demonstration for sqlx-cli did not discriminate, because the query macros load `.env` themselves when the code is compiled | The criterion is automated on the stand-in's arguments in both places. Check V4 establishes what the macros and the library read |
| Medium. The examples for "nothing in the file runs" each held a refused character, so checking and then sourcing would have passed them | A line with no space and no refused character, which runs if sourced, was added, and the fault is "sourced with every check kept" |
| Medium. The objective claimed more than the task defends | It names what is defended, and a paragraph lists what is trusted: the caller's other environment and path, tracked files, a developer's own Cargo and Docker configuration, and what listens on the loopback port |
| Medium. The estimate was low against M1-05 and M1-19 | Raised from 3 founder hours and 4 to 7 of Codex to 5, between 4 and 8, and 8 to 12, with about 3 of review |
| Low. M1-06 adds settings, and would be refused by a list of names it does not extend | Recorded under "Pending after this task", and one sentence for M1-06's status line is proposed to the owner and not applied |
| Low. Statements about today's code: secrets in arguments are the script's own; the test database's name passes two different checks; the tests use the gate's own `ls_test_` databases | Corrected |
| Cut, as out of proportion: byte-for-byte tests of lines this task does not touch | Replaced by a comparison with `main` |

`PGPORT` is given to Docker Compose alone, which is the only reader, and to no other program. That matches M1-22's own rule.

**The estimate was proposed with the Draft, and the owner accepted it with the approval:** founder 5 hours, between 4 and 8, Codex 8 to 12 hours, and about 3 of review. The tasks come to 256 founder hours and 147 to 189 of Codex; the totals to 204, 277 and 405; and, because the task comes before M1-06, every checkpoint moves by 5: C from 158 to 163, D and E from 193 to 198, and F from 223 to 228. Section 10 holds them.

### M1-26 approved on 2026-12-29

The owner approved M1-26, with five decisions and three refinements. M1-06 stays Approved, and begins after M1-26 is merged. M1-22 stays Draft, and its three experiments stay after M1-23.

| # | Decision |
|---|---|
| P1 | The settings file is read as inert data, and never sourced or executed |
| P2 | An explicit list of accepted names. Unknown names, duplicates and malformed lines are refused, and a later task extends the list explicitly |
| P3 | A database password is exactly 48 hexadecimal characters |
| P4 | The estimate: founder 5 hours, between 4 and 8, Codex 8 to 12 hours, and about 3 of review. Section 10 holds the new totals |
| P5 | M1-06 is amended to record that it follows M1-26 and adds its six setting names to the list. None of its business or session-security requirements changes |

| Refinement | Applied as |
|---|---|
| Docker Compose's own loading of a `.env` file is verified, and stopped if it can undermine the settings or the destination, with `PGPORT` and `COMPOSE_PROJECT_NAME` kept, and with no redesign of Compose | Verified on Compose 5.5.1, below. Compose is started so that it loads no file of its own. One criterion, one fault, and check V7 |
| Invalid settings are refused before any database modification, with errors that can be acted on and print no secret; an existing settings file is never rewritten; the recovery is documented; generated settings stay compatible; the frontend stays independent | A section of the scope, "Refusals, and files that exist already", four criteria and one fault. M1-06's approved addition of one line for a missing link key is named as that task's own |
| dbmate's automatic loading is prevented explicitly; sqlx-cli's `--no-dotenv` is used; the real behaviour is verified during feasibility, on disposable resources with synthetic credentials | As the Draft had it, in checks V3 and V4 and two criteria |

**Verified on 2026-12-29, for the first refinement,** on Docker Compose 5.5.1, by rendering its configuration in a scratch folder with nothing started. With `-f dev/compose.yaml`, Compose reads a `.env` beside the Compose file and not the one at the repository's root, so it never reads the settings file. A `COMPOSE_PROJECT_NAME` in that file replaces the Compose file's own name when the caller sets none. A `PGPORT` in it is used only when the environment has none, which the script never allows. `COMPOSE_DISABLE_ENV_FILE=1`, and `--env-file` given an empty file, each stop the loading, with the caller's project name and the port still in effect. Docker's documentation names the project directory as the folder of the first Compose file, puts a variable of the shell above one from the file, and gives `COMPOSE_DISABLE_ENV_FILE` as the supported setting.

**The task as approved** has 31 acceptance criteria, 8 failure scenarios, 7 feasibility checks and 15 deliberate faults, and may change three files: `dev/local.sh`, `backend/tests/tooling.rs` and `README.md`.

**A focused recheck** of the decisions and refinements, by the `architecture-reviewer` on 2026-12-29, followed. It found no blocker and nothing of Critical or High severity. It confirmed by hand every figure of section 10 and of the calendar, the six setting names against M1-06's exact values, the task's 31 criteria, 8 failure scenarios, 7 checks and 15 faults, that each fault names a criterion that would detect it, and that the required tests cover every criterion once. Its findings were checked against the files and corrected:

| Finding | Correction |
|---|---|
| Medium. M1-26 said no command changes an existing settings file, and M1-06 adds one line to a file that lacks its link key. A test of the first would have failed once M1-06 was built | M1-26 forbids changing or removing any existing byte, and any change to a refused file. M1-06's one line is added only after the reader has accepted the file. The test's accepted file is one the script itself wrote, so that it holds every line the command would add. M1-06 may change a fixture's setup in M1-26's test, and no assertion |
| Low. The test was to assert exactly one replacement of the folder of PostgreSQL's programs, which the script names twice | The test asserts the number of replacements |
| Low. "Nothing is started" on a refusal was stricter than the script, which checks Node's version first, and the gate also reaches `node` and `npm` | The Node check may come first, and stand-ins cover `node` and `npm` |
| Low. Status sentences: one in section 7, the handoff's baseline for M1-06, and a pointer in M1-06's criterion 42 | Corrected |
| Advisory. An empty `PGPORT` from the caller means 5432 today, and the Draft refused it | Kept as today |
| Advisory. Check V7 did not name the password that Compose passes to the container | Added |

**One point is recorded for the owner.** The owner required that an existing settings file is never rewritten automatically. M1-06's approved behaviour adds one line to a file that lacks the link key and changes no other byte. Both stand as written above. If the owner means that M1-06 must not add that line either, M1-06's decision is the one to change, and M1-06 does not begin before the owner has said so. **The owner confirmed the reading on 2026-12-29:** M1-26 never changes an existing settings file; M1-06 may add its one line only after the file has passed validation, keeping every existing byte; and it never replaces a key or changes a refused file.

### M1-26 closed on 2026-12-29

**Reviewed.** Codex ran the seven feasibility checks and implemented M1-26 on its task branch. Claude Code's static review, with the `architecture-reviewer`, found no defect in the script and returned FAIL on one Low finding in the tests: for the setup address two refusals were tested together and not apart. Codex corrected it in the test alone, and the recheck found no required finding. Five optional findings are deferred below.

**Closed on 2026-12-29.** Codex's runtime verification passed all 31 criteria, the 8 failure scenarios, the 15 deliberate faults and the two regression checks for the review's finding, with 127 backend and 60 frontend tests in each of two gates, one of them with hostile PostgreSQL variables. A clean checkout of the implementation commit, `d0dfa3039591f1da47c8e0770f890fd682b68751`, then passed the same 187 tests by name, twice: clean, and with hostile variables and planted `.env` files beside Compose and the backend. It left the schema snapshot and the query metadata unchanged, and touched nothing but its own database project. The committed reader was then run on the founder's existing settings file, read-only and with no real tool reachable, after three synthetic controls, and accepted it. The owner accepted M1-26 on 2026-12-29. The task's "Completion" holds the record. The owner authorized pushing the branch, with the two documentation commits beneath it, and opening a pull request into `main`. The merge was the owner's separate decision, and the next section records it.

**The regression baseline is now 127 backend and 60 frontend tests, 187 in all,** by the owner's decision, with all 178 inherited tests kept by name and no assertion changed. M1-06's criterion 42 and the notes in M1-23 and M1-22 carry the new count. No approved scope changed.

**The owner's decisions at acceptance.**

| # | Decision |
|---|---|
| 1 | M1-26 and its verified implementation are accepted |
| 2 | The equivalent technique for deliberate fault 15 is accepted: a stand-in `psql` placed before the checks, in place of a real statement |
| 3 | Check V6 is required on the committed implementation before publication. It passed |
| 4 | O1 to O5 are deferred to M1-22, each with when it returns |
| 5 | The rule that refuses a comment holding a space is kept for now, and reconsidered at M1-22's formal review |
| 6 | The baseline: 127 backend, 60 frontend, 187 in all, with all 178 inherited tests kept |
| 7 | The deliberate faults and the two regression checks are not repeated in the clean checkout when the committed files match the verified ones, which they did |

**Deferred by the owner to M1-22, with when each returns.**

| Finding | What it is | Returns |
|---|---|---|
| O1 | One assertion of the new tests needs the shell to pass an environment entry named `PG-invalid` through to `awk`. macOS's `sh` does. `dash` is believed to drop it, which would fail that assertion on Linux with the script safe either way. Unverified | M1-22, when the gate first runs on Linux, in its second experiment |
| O2 | A comment that holds a space is refused, by the rule "a space or a tab anywhere on the line" | The owner keeps the rule for now, and reconsiders it at M1-22's formal review |
| O3 | Criterion 16 is asserted in part by the automated stand-ins. The runtime verification compared every program's names and values | M1-22, when the tooling's tests are next reworked |
| O4 | `COMPOSE_DISABLE_ENV_FILE` depends on the Compose version, and no minimum is named. Verified on 5.5.1 | M1-22, with its work on tool versions |
| O5 | The tests' sandbox: a failure while it is being made leaves a folder of stand-ins, its removal can abort a failing test, and the default-port case writes 5432 into its sandbox | M1-22, with O3 |

**What M1-26 fixes for later tasks.** A setting is read only if its name is on the list, and a task that adds one adds it in three places in the same change: the script, the test and the README. M1-06 adds six, and M1-07 its secret. The settings file is data: a value is literal, and no line may hold a space. A program that uses the database starts after the settings are read, receives no name beginning with `PG` but the two the script gives, and is kept from loading a `.env` file of its own.

**Limitations.** Verified on macOS, on the founder's computer. Linux stays deferred. The protections hold within the trust the task states: the caller's other environment and path, tracked files, a developer's own Cargo and Docker configuration, and what listens on the loopback port.

**M1-06 is next.** It is Approved and not started, and begins from `main` once it holds M1-26, which the next section records.

### M1-26 merged on 2026-12-29

**Merged on 2026-12-29.** The owner merged pull request 7 into `main` as merge commit `cb9ff030e9e3af845b8f09eff4d749203728967c`, whose parents are `8268fbc1523ca4f58fed42999d0cd7f1edeedd66` and the verified head, `775110c0efae048ba09188960ff4df68a678e8d5`. Its content is that of the verified head: the two trees are the same. No workflow ran and no tag was added. With the owner's authorization the local `main` was brought up to it by fast-forward.

**M1-06's prerequisites are met.** `main` holds M1-25 and M1-26. M1-06 stays Approved, with its acceptance criteria, its security requirements and its decisions as they were, and its implementation has not begun. It starts from `main`, runs its feasibility checks with the cookie in Chrome and Safari first, and adds its six setting names to M1-26's list in the script, the test and the README.

**The regression baseline on `main` is 127 backend and 60 frontend tests, 187 in all.**

**M1-22 stays Draft.** Its three experiments stay after M1-23 is merged and before its formal review, and the five findings deferred from M1-26, with the rule on comments, wait for that review.

### M1-06 reviewed, accepted and closed on 2026-12-29

**Reviewed.** Codex ran the feasibility checks on M1-25 and M1-26 as merged, with the cookie in Chrome and Safari first, and implemented M1-06 on its task branch. Claude Code's static review, with the `architecture-reviewer`, found no security or isolation defect and returned FAIL on two Low findings. R1: the error type could not carry a field path or a reason code that a handler supplies, which the task requires so that M1-23 adds entries without changing it. R2: the rule that the idle time is no more than the longest life had no test. Codex corrected both in three files, each with a test that fails when the defect returns, and the recheck found no required finding. Three optional findings stand, O1 to O3.

**Closed on 2026-12-29.** Codex's runtime verification supported all 55 criteria, the 10 failure scenarios, the 9 feasibility checks and the 31 deliberate faults, with 147 backend and 60 frontend tests in each of two gates. A clean checkout of the implementation commit, `11fcfbb48c87c5b900850b9576a906cb40b1b422`, then passed the same 207 tests by name, with its own database, and the request sequence by hand against the shipped program. The task's "Completion" holds the record. The owner authorized pushing the branch, with the documentation commit beneath it, and opening a pull request into `main`. The merge was the owner's separate decision, and the next section records it.

**The regression baseline is now 147 backend and 60 frontend tests, 207 in all,** by the owner's decision, with all 187 inherited tests kept by name and no assertion changed but the four named in the catalogue test. M1-23's criterion 31 and M1-22's criterion on inherited tests carry the new count. No approved scope changed.

**The owner's decisions at acceptance.**

| # | Decision |
|---|---|
| 1 | M1-06 and its verified implementation are accepted, with four recorded limits: the browser observations and the deliberate faults were not repeated on the final files; Codex's gates ran on a copy of the uncommitted files; and Linux is unverified |
| 2 | Criterion 54 is confirmed by the owner: no sign-in prompt in Chrome or in Safari |
| 3 | O1 and O2 are deferred to M1-22, and O3 to M1-23, each with when it returns |
| 4 | The baseline: 147 backend, 60 frontend, 207 in all |
| 5 | The clean checkout of the committed implementation stayed mandatory. It passed |

**Deferred by the owner, with when each returns.**

| Finding | What it is | Returns |
|---|---|---|
| O1 | Most of the settings-file rules of `make db-up` have no committed test: a new file's key and mode, the refusal by mode bits, an invalid key, the line break added before the key, and a second run that changes nothing. One test, on macOS only, covers the access-control refusal and one append. The task classes these checks as by hand, and they were made by hand on the final script | M1-22, at its formal review, with the tooling's tests |
| O2 | The key path of `make db-up` uses macOS's forms of `stat` and `ls`, and every first `make db-up` reaches it. Elsewhere it stops with "Cannot check .env permissions": it fails closed. The access-control check is kept | M1-22, in its second experiment, when the gate first runs on Linux |
| O3 | Two behaviours are correct and not asserted by a committed test: a body over the limit is answered 400 before the credential is looked at on the session's read, and one request may carry 50 session cookies. Both were shown live on the final files | M1-23, which adds routes to the same handler |

**What M1-06 fixes for later tasks.** A route that needs the session is registered in the session group. A 400 names its fields, and a handler supplies them: a path and a short code, never a sentence or a customer's value. The cookie is set in one place, after the commit. Six settings joined the accepted names, and the program does not start without `PRIVATE_LINK_KEY`. Ended sessions are not removed until M1-24.

**Limitations.** Verified on macOS, on the founder's computer. Nothing here is evidence of deployed origins, other browsers or data retention. No page starts a session until M1-10.

**M1-23 is next.** It is Draft, and needs its pre-implementation review and the owner's approval. It begins from `main` once it holds M1-06, which the next section records.

### M1-06 merged on 2026-12-29

**Merged on 2026-12-29.** The owner merged pull request 8 into `main` as merge commit `5a42fa1a3ffce02afd3cb0dedb7d2d336ddc3579`, whose parents are `cb9ff030e9e3af845b8f09eff4d749203728967c` and the verified head, `181af5ed083d856a668ab2c33d3f87cc636d92f3`. Its content is that of the verified head: the two trees are the same. No workflow ran and no tag was added. With the owner's authorization the local `main` was brought up to it by fast-forward.

**M1-23 is next, and stays Draft.** `main` holds M1-05 and M1-06, which are what M1-23 depends on. Its pre-implementation review comes first, and Codex may not implement it before the owner approves it. Its scope, its acceptance criteria and its decisions are as they were.

**The regression baseline on `main` is 147 backend and 60 frontend tests, 207 in all.**

**Deferred, unchanged.** O1 and O2 of M1-06's review wait for M1-22, and O3 for M1-23, as "M1-06 reviewed, accepted and closed" has them. **M1-22 stays Draft.** Its three experiments stay after M1-23 is merged and before its formal review.

### M1-23 reviewed, corrected and approved on 2026-12-29

**Reviewed.** The pre-implementation review, with the `architecture-reviewer`, found the design sound and two contradictions with what M1-06 and M1-26 left on `main`: adding `details` to the session answers changes an exact assertion in M1-06's tests, and the two new settings could not be put in the settings file while the task forbade changing `dev/local.sh`. It also found eight corrections. An independent recheck of the corrected specification confirmed them.

**Decided by the owner,** as R1 to R9 in the task:

| # | Decision |
|---|---|
| R1 | A fifth named change to an inherited assertion, in `backend/tests/foundation/sessions.rs`. The four in the catalogue test stay |
| R2 | The two settings stay settings, and their names join the script's list, the test's list and the README |
| R3 | A field the contract does not name is reported at its parent's path, and is never returned or logged |
| R4 | The two tests deferred from M1-06's review are added here |
| R5 | An identifier is accepted in its canonical form only |
| R6 | One browser observation by the owner, on the final candidate. The cross-origin answers are tested automatically |
| R7 | A cart that cannot be priced keeps today's failure line |
| R8 | A test of two requests at once that does not depend on timing; no floating point on an amount; stale text corrected; the growth of superseded quotes recorded in M1-24, whose scope is unchanged |
| R9 | Amending N2 of the second review: a number the JSON library cannot read at all is 400 at `body` with `unreadable` |

**Approved on 2026-12-29,** with 47 acceptance criteria, 13 failure scenarios, 8 feasibility checks and 29 deliberate faults. The entries above that say "four named" changes and "50 runs" are records of their dates: the task holds the current text. The accepted estimates are not changed.

**The regression baseline stays 147 backend and 60 frontend tests, 207 in all.**

**M1-23 is the first task under the workflow of section 11 as amended on 2026-12-29.** Codex implements it from `main` on `task/M1-23-cart-management-and-customer-details`. M1-22 and M1-24 stay Draft.

### M1-23 reviewed, verified, accepted and closed on 2026-12-30

The task's "Completion" holds the record. What changes the plan is here.

**Reviewed.** Codex ran the eight feasibility checks and implemented M1-23 on its task branch. Claude Code's static review, with the `architecture-reviewer`, passed with minor issues: no required finding, nothing to correct, and one optional finding.

**Verified once, and closed by its tree.** Codex's one final runtime verification, on an exact export of the reviewed candidate, supported all 47 criteria, the 13 failure scenarios, the 8 feasibility checks and the 29 deliberate faults, every one run and none reused. The owner observed criterion 25 in Chrome and in Safari. The acceptance review validated that evidence and ran nothing, and closure ran no gate: the implementation commit, `f2f2cdb111ec8316af2ef91e6087e9f6812c0696`, holds the verified tree, `c843ef8505b17fd6748887d6da4977f6c8518287`. This is the first task closed by section 11 as amended on 2026-12-29.

**The regression baseline is now 169 backend and 60 frontend tests, 229 in all,** by the owner's decision, with all 207 inherited tests kept by name and no assertion changed but the five the task names. M1-22's criterion 22 takes the count that `main` holds when it starts.

**Decided by the owner at acceptance:**

| # | Decision |
|---|---|
| 1 | M1-23 is accepted at its candidate tree, and its closure and publication are authorized in one message |
| 2 | Criterion 25 is confirmed by the owner's own observation, in both browsers |
| 3 | The four recorded limits of the verification are accepted |
| 4 | O1, the order of a cart's defects tested for one pair only, is deferred to M1-08 |
| 5 | A reminder that the allergy answer's values need the voice operation's own check goes to M1-16 |
| 6 | The baseline: 169 backend, 60 frontend, 229 in all |

**The settings a development command accepts are now twenty-three,** with `CART_MAX_LINES` and `CART_LINE_MAX_QUANTITY`. The interface design holds the rule for a field the contract does not name, the canonical form of an identifier and the answer for a number that cannot be read.

**M1-22 is next, and stays Draft.** Its three experiments stay after M1-23 is merged and before its formal review, and only when the owner says so. M1-24 and M1-07 to M1-17 stay Draft.

### M1-22 narrowed, reviewed and rewritten on 2026-12-30

**The experiments.** With the owner's authorization, and after M1-23 was merged by pull request 10 as `7b27addf6c80fc5751aa7667757cd9d70e96a889`, Codex ran the three disposable experiments of "M1-22 reassessed early" against that commit, inside the existing architecture, with the default that today's implementation stays. Its report is supplied evidence, kept outside the repository with the verification records, and was not reproduced.

| Experiment | Result |
|---|---|
| The database commands and the gate on Linux | Ubuntu 24.04 on ARM64 passed 226 of 229 tests after one step by hand. `make db-up` stops on GNU `stat`, two tooling tests fail under `dash`, and one test is compiled for macOS only. No passing Linux gate was shown |
| The existing supervision | macOS stopped cleanly in 135 of 138 cases, the 60 repeated cycles among them, and a program that held a port was left running in all 48 trials on both systems. The three cases that were not clean were a closed pseudo-terminal. Linux under `dash` stopped cleanly in 45 of 138 cases |
| Administration through the container | `psql` on the computer was faster in all eight comparisons. The container route failed four tooling tests in every run and added no protection of the database's destination |

**Narrowed by the owner.** The owner is the only developer, on an Apple Silicon Mac, and the priority is the ordering product, an end-to-end demonstration and the first restaurant pilot. So:

| # | Decision |
|---|---|
| 1 | The architecture stays: a native Rust backend, native React and Vite, PostgreSQL through Docker Compose, the `Makefile` and `dev/local.sh`, mkcert and the existing local HTTPS, and `psql`, `pg_dump`, dbmate and SQLx CLI on the developer's computer. No Cargo xtask, Caddy, container for an application, Node launcher, added dependency or replacement of the supervisor, unless a genuine technical requirement is demonstrated and separately approved. This withdraws the decision of 2026-12-28 to replace the script, and decisions D1, D2 and D4 to D8 of that day |
| 2 | Full Linux development support is deferred until CI/CD preparation and GCP deployment readiness. The application, its production build and its migrations stay portable throughout. Linux developer onboarding is reassessed if another developer needs it. Linux drift is accepted until CI preparation |
| 3 | M1-22 is "Development tooling reliability and onboarding". Its file keeps its name |
| 4 | Its scope: a read-only `make doctor` with the next step; plain messages for a missing tool; validation of tool versions; a guard on `make db-up` and `make db-down` against another checkout's Compose project, whose recovery never deletes a volume; committed tests of the settings file's protections and of the shell's certificate checks; reliable starting and stopping, with safe diagnosis of a left-behind server; onboarding on a fresh Mac; and readiness for M1-07. No `make setup` |
| 5 | Evidence is reused where the workflow's rule permits, and the rule is not narrowed. The experiments are design evidence. The final verification shows supervision again on the candidate, with a reduced set |
| 6 | The settings file's comment rule stays (M1-26's O2) |
| 7 | The Linux CI checkpoint and the GCP checkpoint are mandatory and are recorded: in section 8 above, and in M1-21. The second includes a graceful stop of the shipped program on a termination signal. They are obligations before a later step, and are not the plan's checkpoints A to F |
| 8 | Supervision is corrected only on demonstrated behaviour. A hang-up is checked directly, in an interactive pseudo-terminal, and by the owner closing a real Terminal window. A substantial redesign stops the work for the owner |
| 9 | M1-22 is completed before M1-07, with no time limit set on it |

**Reviewed.** The pre-implementation review, with the `architecture-reviewer`, returned "changes required before approval": the Draft still specified the withdrawn rewrite, and the Linux findings deferred from M1-06, M1-25 and M1-26 all returned to an M1-22 that would no longer take them. It found the narrowed direction sound, with no material deployment or security problem. It also read the record of the three closed-terminal cases: `make` and the script were both still alive, so the script's handler never ran, which points at how the harness started `make` and not at the script. That is an inference, and M1-22's check F1 settles it.

**Rewritten.** The task was rewritten that day, with the owner's authorization: 24 acceptance criteria, 10 failure scenarios, 6 feasibility checks and 13 deliberate faults, where the earlier text had 48, 13, 15 and 25. An independent recheck of the rewritten text found it ready with minor clarifications, and they are applied: the order of the guard, what the tests' stand-in may change, the reduced supervision set by name, and criteria that could not fail. It changes `dev/local.sh`, the `Makefile` and the tooling tests, and nothing else. Each deferred finding is classified in the task, under "Deferred, with its checkpoints". The completed tasks' records are left as written.

**The estimate, accepted by the owner with the approval.** Founder 7 hours, between 5 and 10. Codex 10 to 15 hours, with its feasibility checks and the final verification. Review about 4. The task's row goes from 10 to 7, the tasks from 256 to 253 founder hours, the totals from 204, 277 and 405 to 201, 274 and 399, each checkpoint by 3, to 160, 195 and 225, and Codex's range from 147 to 189 to 141 to 180. Section 9 holds the figures.

**Approved on 2026-12-30.** The owner approved M1-22 as rewritten and rechecked: its scope, its 24 criteria, 10 failure scenarios, 6 feasibility checks and 13 deliberate faults, the resolution of evidence reuse with `AGENTS.md` unchanged, the reduced supervision set on the final candidate, both of the owner's observations of a closed Terminal window, the deferrals, and the architecture as it is. For check F2 the owner authorized reading the existing development container's label, strictly read-only: if it belongs to another checkout, the work stops and is reported, and that container, its database and its volume are not stopped, removed, recreated or changed without a separate authorization.

**M1-22 is next.** Codex implements it from `main` on `task/M1-22-development-tooling-modernization`. M1-07 follows it and stays Draft. The entries above that describe M1-22 as a rewrite, or as Draft, are records of their dates.

### M1-22 reviewed, verified, accepted and closed on 2026-12-30

The task's "Completion" holds the record. What changes the plan is here.

**Reviewed, in four rounds.** The first full review failed on one Medium finding, a test that depended on the form of the temporary folder's path, and its recheck passed. Codex's runtime verification of that candidate then failed on one High finding: the doctor's lookups could let rustup begin an installation. The full review that the correction required failed on one Medium finding, the same weakness through rustup's proxies when rustup itself is not found. The last recheck, with independent reinspection, passed with minor issues: no required finding, and five optional ones.

**Verified once on the final candidate, and closed by its tree.** Codex's one final runtime verification supported all 24 criteria, the 10 failure scenarios, the 6 feasibility checks and the 13 deliberate faults, every one run and none reused. The owner observed criterion 21, a closed Terminal window, on the final candidate. The acceptance review validated that evidence and ran nothing, and closure ran no gate: the implementation commit, `39f2365c5a01063e4a4d79c360d80440cbde9690`, holds the verified tree, `0b1f01439444109e145b78f5c1a98b958c8e65c5`. This task completes no plan checkpoint.

**The regression baseline is now 188 backend and 60 frontend tests, 248 in all,** by the owner's decision, with all 229 inherited tests kept by name. The nineteen new tests are tooling tests.

**Decided by the owner at acceptance:**

| # | Decision |
|---|---|
| 1 | M1-22 is accepted at its candidate tree, and its closure and publication are authorized in one message |
| 2 | Criterion 21 is confirmed by the owner's own observation |
| 3 | The five recorded limits of the verification are accepted |
| 4 | O1 and O4, gaps in what the tooling tests hold, are deferred to the Linux CI checkpoint, and recorded in M1-21 |
| 5 | O2, O3 and O5 are deferred, and recorded in M1-22's "Completion" with when each returns |
| 6 | The baseline: 188 backend, 60 frontend, 248 in all |

**The development commands now include `make doctor`,** and section 5 has its row. The README asks for rustup 1.28.1 or later, from rustup's own documentation, because the doctor's promise not to install a toolchain rests on a setting that rustup has from that version.

**M1-07 is next in the owner's sequence, and stays Draft.** Its pre-implementation review comes first. M1-24 and M1-08 to M1-17 stay Draft.

### M1-07 reviewed and rewritten on 2026-12-30

**Reviewed.** After M1-22 was merged by pull request 11 as `6a7f37fa602f6b86f8f00c3f4c5a181ad95aae9d`, the pre-implementation review of M1-07, with the `architecture-reviewer`, returned "changes required before approval". The design of ADR-0003, the data design and the security design was found sound and is not reopened. The task was a draft of 2026-12-21 with notes appended: where the scheduler's local stand-in runs, P-8 for its parts and the rule for a panic in a job were open; the claiming rules had gaps that allowed a job to be retried without end and a stale worker to overwrite a newer one's result; and the table had no exact values, where the catalogue test fixes them.

**Decided by the owner on 2026-12-30.**

| # | Decision |
|---|---|
| 1 | The scheduled path's contract is accepted in principle: the header, 204, 401 and 503, a challenge of its own on the 401, and the health reason `runner_stalled`. Its exact text is in the task, for final approval |
| 2 | The scheduler's local stand-in runs inside the existing development-only program, through the real router and the real check, under `make run`, `make dev-backend` and `make dev`. M1-22's supervision is preserved. `tower` is approved as a development-only direct dependency if the task's check F5 shows the need, at the locked version |
| 3 | A panic in a job is a failed attempt, the runner continues, and a sixth operational event, `job_failed`, records a failed run with safe values only |
| 4 | Each claim has its own identifier, and the attempt is counted when the claim is taken. Every result checks the claim. A failure releases it and schedules the next attempt, after 30, 60, 90 and 120 seconds. An expired fifth claim ends as failed with no sixth run. An unknown kind cannot starve the others |
| 5 | One job at a time on an instance, with a bound on a run and on a pass. The loop and the scheduled call never run two passes at once. A stuck run cannot block the others without limit or continue unnoticed. No approved timing value changes without the owner |
| 6 | `TICK_SECRET` is the only new environment name. The runner's other values are configuration fields with this plan's defaults, which a test sets directly |
| 7 | With no secret the application starts and every scheduled call is refused; `make doctor` warns. A malformed secret stops the start |
| 8 | Codex 10 to 14 hours, and about 4 of review. The founder's 8 hours stand |
| 9 | By hand on the final candidate: the three serving commands and a few rows of supervision, with no observation of a Terminal window by the owner unless supervision changes |
| 10 | A job's function reaches the database only through its own restaurant |

**Rewritten.** The task now holds the exact values, the files it may change, the inherited assertions that change, nine feasibility checks, 46 acceptance criteria, 12 failure scenarios and 18 deliberate faults. A targeted independent recheck of the rewritten text found it ready with minor clarifications, which were applied: the outcome of a database failure in the runner's own statements, three criteria that could pass while the behaviour was broken, four rows of the contract with no criterion, and what happens on an instance when a run cannot be cancelled. The interface design, the data design and this plan's sections 2, 5, 10 and 12 were brought in line.

**Five points were then open:** the exact contract; whether a claim lasts five minutes, the value of section 2, or 60 seconds, which the review recommended because five minutes is longer than M1-09's 120-second limit; a run limit and a pass limit of 30 seconds each, which no approved document gave; a find function that takes the kinds a build knows and returns at most 100 jobs; and that a job always has a location.

**Approved on 2026-12-30.** The owner approved M1-07 as rewritten and rechecked, with these final decisions:

| # | Decision |
|---|---|
| A1 | The exact contract is approved: the scheduled path, which is P-8 for this task, the `job_failed` event, the form of `TICK_SECRET`, and the table with its function and privileges |
| A2 | A claim lasts 60 seconds, in place of five minutes. The scheduler window and the stalled time stay at five minutes, and M1-09's 120-second limit is preserved. The shorter claim improves the chance of recovery and does not guarantee it before a confirmation expires |
| A3 | One run may last 30 seconds, and a pass starts no new job after 30 seconds. Both are provisional, and the two limits are separate |
| A4 | The find is limited to the registered kinds before it takes at most 100 jobs |
| A5 | Every job belongs to a restaurant and a location |

The owner accepted the estimate, and the task's 46 acceptance criteria, 12 failure scenarios, 9 feasibility checks and 18 deliberate faults. A run that never yields stops job work on its instance until a restart, and is a documented limitation. ADR-0003 is unchanged.

**M1-07 is next.** Codex implements it from `main` on `task/M1-07-durable-jobs`. M1-08 follows it and stays Draft. The row of section 5 that still described `make dev` as deferred was corrected with this entry.

### M1-07 reviewed, verified, accepted and closed on 2026-12-31

The task's "Completion" holds the record. What changes the plan is here.

**Reviewed.** Codex ran the nine feasibility checks and implemented M1-07 on its task branch. Claude Code's full static review, with the `architecture-reviewer`, failed on three Low findings and nothing higher: a claim whose commit crossed the pass limit was left unrun, and two defects in the new tests. Codex corrected them, and the recheck, with independent reinspection, passed with minor issues: no required finding, and four optional ones.

**Verified once, and closed by its tree.** Codex's one final runtime verification, on an exact export of the reviewed candidate, supported all 46 criteria, the 12 failure scenarios, the 9 feasibility checks and the 18 deliberate faults, every one run and none reused. No observation by the owner was required. The acceptance review validated that evidence and ran nothing, and closure ran no gate: the implementation commit, `285df1d9494e1dac4ec1f7e0c3bbcb868a2ab8da`, holds the verified tree, `c527e2450390a262dbefe8bdeaddc7e80781e979`. This task completes no plan checkpoint.

**The regression baseline is now 218 backend and 60 frontend tests, 278 in all,** by the owner's decision, with all 248 inherited tests kept by name. Thirty are new.

**Decided by the owner at acceptance:**

| # | Decision |
|---|---|
| 1 | M1-07 is accepted at its candidate tree, and its closure and publication are authorized in one message |
| 2 | The five recorded limits of the verification are accepted. One is that a stop of the application while a job runs was shown by a claim left unrecorded and an expiry moved back, and not by stopping a real process |
| 3 | O1, a narrow timing margin in one test, is recorded in the task. O2, O3 and O4 are deferred to M1-09 and recorded there |
| 4 | M1-09's pre-implementation review evaluates recovery from a real stop of the process, with the first real kind of job |
| 5 | The baseline: 218 backend, 60 frontend, 278 in all |

**The settings a development command accepts are now twenty-four,** with `TICK_SECRET`, and the operational log events are six, with `job_failed`. `tower` is a development-only dependency of the backend.

**M1-08 is next in the owner's sequence, and stays Draft.** Its pre-implementation review comes first. M1-09 to M1-17 and M1-24 stay Draft.

### M1-08 reviewed and rewritten on 2026-12-31

**Reviewed.** The pre-implementation review, with the `architecture-reviewer`, returned "changes required before approval": seven blockers and seven required corrections, none Critical. The task was a sketch from before 2026-12-28. It left its contract, its schema, the order of its checks and its limits to be invented, and it contradicted the designs and the merged code in several places.

| Finding | Where it went |
|---|---|
| B1 Exact values not written, with P-8 unsettled | The task's "Exact values", drafted for the owner's approval |
| B2 The merged cart code breaks once a quote is refused | "After a refusal, and after an order": the session's latest revision, whatever its status |
| B3 The order of the checks contradicted the designs | "The nine steps", first match wins |
| B4 "Valid" undefined, so an `incomplete` confirmation could start the 120 seconds | A valid confirmation passes steps 1 to 5. The recording itself moves to M1-09 |
| B5 A kitchen-note rule with no note, and columns only later tasks need | "Left to the task that first needs it", with an owner for each |
| B6 The limits conflicted with the task's own tests and with M1-09's polling | "The confirmation limits": only a recorded final outcome is counted |
| B7 The large-order check used the total | The food subtotal before tax |
| C1 The migration, C2 the first POST-only session route, C3 criteria that could not be observed, C4 the job, C5 the notice, C6 smaller rules, C7 stale mechanics | The task's database section, criteria 29 to 37, "Time in tests", M1-09, M1-13, the nine steps, and the task's form |
| O1 M1-23's four deferred cases, O2 one allergy event for an order held by the data | Both taken: criteria 51 and 22 |

**Decided by the owner that day.**

| # | Decision |
|---|---|
| 1 | The nine-step sequence, with the first step that applies deciding. An accepted order first, then the named revision's recorded final outcome. An older revision without one is `reconfirm` |
| 2 | A valid confirmation passes steps 1 to 5. An empty cart, a problem the customer must change, a missing detail, a stale revision and an allergy answer that is not "no" never start a recovery window |
| 3 | **M1-08 builds synchronous, atomic, idempotent acceptance. M1-09 adds the durable confirmation:** the first-confirmation time, the confirmed details version, the job, `processing` and `expired`, on M1-07's jobs. The 120 seconds, the original time across retries and every guarantee of D-28 are preserved |
| 4 | A column, a value or a behaviour arrives with the task that first needs it, each with a named owner. The order statuses the late allergy rule needs are kept |
| 5 | Both confirmation limits are kept, provisionally, as counts of distinct confirmations: 10 for an address and 5 for a normalized contact number, in ten minutes. A repeat, a future `processing` poll included, uses no further allowance. The general limit on session requests stays |
| 6 | A large order is judged by the food subtotal before tax, on every channel |
| 7 | Acceptance raises the location's change counter in its own transaction. M1-13 adds the WebSocket notice with its first listener. Acceptance never depends on a notice being delivered |
| 8 | The estimate: 15 founder hours, 14 to 20 for Codex, about 4 of review |
| 9 | Every exact value is drafted for the owner's approval |

**What this supersedes.** Three earlier records in this section said that M1-08 would add the first-confirmation time, the confirmed details version and every further status of the quote: "M1-06 reviewed and split on 2026-12-28", in its rows for M1-08 and M1-09, and "Architecture changed on 2026-12-27", in its row for M1-08, which had acceptance raise the notice. They stand as they were written. From 2026-12-31 M1-08 adds the statuses `accepted` and `not_accepted` with the recorded outcome, M1-09 adds the rest, and M1-13 adds the notice. M1-07's completed task says that M1-08 writes the first real job: M1-09 does. The same record's row for M1-12 has each step of an order raise the notice: from 2026-12-31 a step raises the change counter, and the notice is M1-13's. M1-14's task says the simulated staff callback notice exists from M1-08 and M1-09: it is M1-09's alone, and that sentence is corrected.

**Proposed in the rewrite,** and agreed by the owner later that day, as below: what a distinct confirmation is; where each count is kept; the ordering-state row created when it is first needed, with no trigger and no seed row; `reconfirm` for a stale request issuing no revision; the order keeping the name, the number and the pickup time; one accepted quote for a session held by the data; no browser observation in this task; and M1-09's estimate revised at its own review. They are Q1 to Q8 in the task.

**Documents corrected with it:** the tasks M1-09, M1-11, M1-12, M1-13, M1-15 and M1-16, each with what it now owns or inherits; this plan's section 2, section 7 and section 10; the interface design and the data design, each with a dated note; and `HANDOFF.md`.

**The rewritten task** has 59 acceptance criteria, 19 failure scenarios, 9 feasibility checks and 36 deliberate faults, five named changes to inherited assertions, and no observation by the owner. Its baseline is 218 backend and 60 frontend tests, 278 in all.

**Rechecked independently.** The `architecture-reviewer` read the rewrite and the edited documents and found one High and three Medium defects in wording, and nothing Critical. The High one was real: a trigger that made the ordering-state row would have broken M1-02's isolation test, which inserts and deletes a location as the application's role. The row is now created when it is first needed. The others were the limits a test sets, a positive test of the change counter, and what the acceptance function is given: all are corrected, with its smaller points. The corrections have not themselves been reviewed again.

**The owner's final clarifications, later on 2026-12-31.** The owner agreed the architecture, the nine steps, the exact values, the estimate and Q1 to Q8, subject to six clarifications, which are applied to the task.

| # | Clarification |
|---|---|
| 1 | **The limits.** The contact number's count stays in PostgreSQL and the address's in memory. A known rollback returns the address's allowance. Requests at once for different quotes cannot exceed what is left. A 429 and a repeat use nothing. A recorded outcome stays counted under the normalized number it was recorded with, which the quote now stores. The general limit on session requests is untouched. A commit whose result is not known keeps the allowance, and the task says why. M1-09 carries the rule that a confirmation refused with 429 can never become an order through a job |
| 2 | **The ordering-state row** is created on genuine first use only: when the location has no recorded outcome. A missing row where history exists stops acceptance, on any business day, and is never created again with its counters at zero. An order refers to its location's state row, so the database refuses to remove it once the location has an order |
| 3 | `reconfirm` for a request already stale on arrival issues no revision. M1-09 keeps its own rule: details changed after a durable confirmation need a new revision and the customer's explicit confirmation |
| 4 | One reading of the clock, after the location's lock, decides eligibility and is the stored acceptance and pickup commitment. A pickup time exactly at closing is tested |
| 5 | Every recorded final outcome, a refusal included, and a late allergy event raise the location's change counter by one. A replay never does. M1-09's expiry does the same |
| 6 | The scope and the architecture are kept, with the baseline of 278 tests and the agreed verification |

M1-24 gains a note that a quote's recorded outcome and an order now hold a contact number.

**Rechecked once more, as the owner authorized.** The `architecture-reviewer` checked the six clarifications and the four earlier corrections, and found them met, with nothing Critical or High and no change of design. It found three Medium points of wording and four Low: no test would have failed if the time were read before the location's lock; one feasibility check contradicted the four named catalogue changes; and "a known rollback" counted a commit that the database ends with a connection-ending code, where a rollback is not proven. All are corrected in the task. These last corrections have not been reviewed again.

**M1-08 approved on 2026-12-31.** The owner gave final approval of the task as rewritten and corrected.

| # | Approved or accepted |
|---|---|
| 1 | Q1 to Q8, the nine steps, the six clarifications and the corrections that followed them |
| 2 | The exact values of P-8 for this task, and its database values |
| 3 | The confirmation limits, and what happens when a commit's result is not known |
| 4 | The ordering-state row's creation on genuine first use, and its protection where history exists |
| 5 | The contact number stored with a recorded outcome, subject to M1-24's requirements for keeping and removing it |
| 6 | The estimate: founder 15 hours, Codex 14 to 20, review about 4 |
| 7 | Accepted: the documented limits of verification, and the decisions left to M1-09 and M1-12 |
| 8 | **Required before the first production deployment:** a recovery runbook for a missing ordering-state row. It is in section 8, "Deferred verification" |
| 9 | The baseline stays 218 backend and 60 frontend tests, 278 in all |

**A final consistency check, and no further independent review.** The owner asked for one check of the wording corrections, the cross-references, the task's boundaries, its criteria and the inherited tests. Claude Code made it: the criteria, the failure scenarios, the feasibility checks and the faults are numbered without a gap, every criterion a fault or a scenario cites exists, and no text of a superseded rule remains. It found three slips of wording, none material, and corrected them: the count of the columns added to `quote`, the contact number among what an accepted quote records, and one sentence that still said a state row is created whenever it is needed.

**M1-08 is next.** Codex runs its nine feasibility checks and implements it from `main` on `task/M1-08-confirmation-and-acceptance`. M1-09 to M1-17 and M1-24 stay Draft, and M1-09 is not started.

### M1-08 closed on 2026-12-31

The task's "Completion" holds the record. What changes the plan is here.

**Reviewed.** Codex ran the nine feasibility checks and implemented M1-08 on its task branch. Claude Code's full static review, with the `architecture-reviewer`, passed with minor issues: no required finding, and four optional ones. The owner asked for no correction and no recheck.

**Verified once, and closed by its tree.** Codex's one final runtime verification, on an exact export of the reviewed candidate, supported all 59 criteria, the 19 failure scenarios, the 9 feasibility checks and the 36 deliberate faults, every one run and none reused. No observation by the owner was required. The acceptance review validated that evidence and ran nothing, and closure ran no gate: the implementation commit, `2aec694d2543429cc483fe184cf636a2a77f7007`, holds the verified tree, `1e2adf2ed6f291245a2cfe234e490797cf03964a`. This task completes no plan checkpoint.

**The regression baseline is now 247 backend and 60 frontend tests, 307 in all,** by the owner's decision, with all 278 inherited tests kept by name. Twenty-nine are new.

**Decided by the owner at acceptance:**

| # | Decision |
|---|---|
| 1 | M1-08 is accepted at its candidate tree, and its closure and publication are authorized in one message |
| 2 | The five recorded limits of the verification are accepted. One is that a commit whose result is not known was not shown at run time |
| 3 | O3 is accepted as built: a `locked` C4 or C5 records no use of the session. M1-06's table of what refreshes the idle time states the exception, and the late allergy answer is unchanged |
| 4 | O1, O2 and O4 are deferred to M1-09, and recorded there |
| 5 | The recovery runbook for a missing ordering-state row stays required before the first production deployment, in section 8 |
| 6 | The baseline: 247 backend, 60 frontend, 307 in all |

**The settings a development command accepts are now twenty-seven,** with the three confirmation limits. No dependency, crate feature or lock file changed.

**M1-09 is next in the owner's sequence, and stays Draft.** Its pre-implementation review comes first. M1-10 to M1-17 and M1-24 stay Draft.

### M1-09 reviewed and rewritten on 2026-12-31

**Reviewed.** The pre-implementation review, with the `architecture-reviewer`, returned "changes required before approval": five blockers and seven required corrections, none Critical. The file was the early sketch with three carried sections on top. It deferred its schema, its settings and its limits to its own review, it contradicted four rules of M1-08 that it said it left untouched, and one inherited test could not survive it.

| Finding | Where it went |
|---|---|
| B1 Exact values not written, with P-8 unsettled | The task's "Exact values" and "Database changes", drafted for the owner's approval |
| B2 The limits unsettled, and an order possible after a 429 | "The record" and "The limits": both limits in the first transaction, under the three locks |
| B3 M1-08's rules changed without being named, and one inherited assertion | "M1-08's rules, as amended here", and five named changes to inherited assertions |
| B4 The order of the new checks undefined | "The decision, in order" |
| B5 `processing` without a mechanism | "The response budget, and `processing`" |
| C1 The job's contract and registration | "The completion job" |
| C2 Weak or impossible criteria | The numbered criteria, 62 in the approved task, with the boundary as a pure function |
| C3 The carried findings | Criteria 43 to 48 |
| C4 One function for M1-16 | "For the tasks that follow" |
| C5 The estimate, C6 the task's mechanics, C7 what stays after a failure | The header, the file list, the feasibility checks and faults, and "The limits" |

**Decided by the owner that day.**

| # | Decision |
|---|---|
| 1 | Both confirmation limits are applied before the durable confirmation and its job are committed, under the required locks. A confirmation refused with 429 never creates a job or an order |
| 2 | Each durable confirmation is counted once, even if it later expires, needs reconfirmation or is superseded. A repeat, a `processing` poll and the job use nothing, and a refused repeat revokes nothing |
| 3 | The normalized contact number is recorded with the confirmation, and M1-24 carries its retention |
| 4 | The window is anchored on the first-confirmation time for a recorded confirmation, and on the decision time otherwise |
| 5 | M1-08's amended rules and the inherited assertions that change are named. `rollback_restores_everything` keeps its order rollback guarantee, and the fixture of `simultaneous_limits_and_sliding_window` is updated without weakening its assertion |
| 6 | An accepted order and a recorded final outcome keep their precedence. Expiry is at exactly 120 seconds or later, by the database's clock after the location's lock, and comes before a details change on a pending confirmation. A details change after a durable confirmation needs a new revision and explicit confirmation. A mismatched retry never replaces the confirmed details version, and no old job accepts a newer revision |
| 7 | The response budget is three seconds from the request's arrival, with the wait for a connection and every lock wait inside it. `processing` only when the durable record is confirmed and the decision is pending. A retryable failure when the record cannot be established. Never an acceptance or a refusal when a result is unknown, and no attempt left running |
| 8 | The completion job is registered through the shared start-up. A confirmation is never left undecided for ever after its job has used its attempts, with the five-attempt limit kept. The mechanism is proposed for the owner's approval |
| 9 | The carried findings of M1-07 and M1-08 are resolved in M1-09 |
| 10 | A real stop of the process is shown, with the claim's expiry moved back by a fixture |
| 11 | The 120 seconds and the two-second retry interval are configuration fields, and the budget is an environment setting, provisionally |
| 12 | The estimate, provisionally: founder 13 to 15 hours, Codex 12 to 18, review about 4, to be reassessed once the recovery mechanism is specified |

**Proposed in the rewrite, and awaiting the owner.** The recovery mechanism is an expiry sweep on the scheduled call: after its pass over the jobs, each call finds up to 100 confirmations that are recorded, undecided and at least 120 seconds old, through one read-only function owned by the resolver's role, and records each expiry in a transaction of its own restaurant and location. It depends on no job's attempts, and its decision is told to do nothing but expire. With it: the database ends an attempt at the deadline, through a limit set for the one transaction; a failure of the second transaction is answered as the failure, and `processing` for the deadline alone; the revision issued for a details change is a copy; a confirmation at a location that stops being active is expired when its time passes; and the estimate becomes founder 16 to 18 hours, Codex 16 to 24, review about 5. They are S1 to S6 in the task.

**What this supersedes, once the task is approved.** M1-08's "one transaction" for a valid confirmation, its rule of what uses an allowance, and seven smaller rules, each named in M1-09 under "M1-08's rules, as amended here". M1-08's completed task file is left as it was closed. The data design's list of justified exemptions would gain a sixth, the find of overdue confirmations.

**Documents corrected with it:** the tasks M1-10, M1-11, M1-16 and M1-24, each with what it now inherits; this plan's section 2, section 7 and section 10; the interface design and the data design, each with a dated note; and `HANDOFF.md`.

**Rechecked independently that day,** by the `architecture-reviewer`, for transaction boundaries, concurrency, expiry, the limits and the recovery. It found no interleaving that gives two orders, an order after an expiry or a 429, or a doubled expiry, and it found the sweep the simplest mechanism that meets the owner's decision. It found two contradictions with inherited tests, both corrected: a rule that a decision time is not before the first-confirmation time, which a fixture of `recorded_number_and_location_scope` breaks and no decision needs, was removed; and the sweep now runs only on a runner that holds the kind, so that M1-07's `outage_reports_once_then_loop_recovers` still sees a runner with no kind ask the database nothing. Corrected with them: a worked example that contradicted the order of the decision; a deadline that falls on a commit, which is an unknown result; which failure ends a sweep; three more amended rules of M1-08, named; a criterion that races a request, the job and the sweep; the sweep's decision made expire-only; the resolver's grant cut to five columns; and M1-10's note on a 503. The reviewer's estimate was higher than the one proposed: founder 16 to 20 hours, Codex 18 to 26, review 5 to 6.

**The rewritten task,** as it stood after that first recheck, had 57 acceptance criteria, 16 failure scenarios, 8 feasibility checks and 35 deliberate faults, five named changes to inherited assertions and two to a test's setup, and no observation by the owner. Its baseline is 247 backend and 60 frontend tests, 307 in all.

**M1-09 approved on 2026-12-31.** The owner approved S1 to S6 and the exact values conditionally, with seven conditions, and made the approval final on a focused independent recheck that left no mandatory finding and needed no new decision.

| # | Condition | Where it went |
|---|---|---|
| K1 | The sweep: 100 a call, five attempts, independent of a job, one restaurant's transaction for each confirmation, expire-only, exactly once. Nothing that fails every time holds the rest up. It has a time limit, job activity never keeps it from running, a failure is seen without a customer's data, and the lookup gives the least. The latency is written down | The sweep takes turns by a mark kept in memory; a limit of 30 seconds; it runs outside the pass's lock; a `sweep_failed` line and a 500; "When an expiry is recorded" |
| K2 | `transaction_timeout` preferred, subject to V1. One deadline, a deadline in the application beside the database's, the clock read after the location's lock | V1's ten points; "Two protections, one deadline"; a cut connection is never used again |
| K3 | Five states told apart. A 500 or a 503 is never proof that nothing exists. The identity a confirmation already has | The table "What each answer of C6 means"; M1-10's carried note |
| K4 | The new revision's confirmation uses the current details and does not loop. An inactive location's confirmation expires | Criteria 23 and 9 |
| K5 | The estimate: founder 16 to 20 hours, Codex 18 to 26, review 5 to 6, as estimates | Section 10 |
| K6 | The values: 120 seconds, 2 seconds, 3000 milliseconds between 100 and 60000, 100 a sweep, five attempts | "Exact values" |
| K7 | V1 is Codex's first step | The task's check V1 |

**The focused recheck, and a narrow verification.** The `architecture-reviewer` confirmed both earlier High findings corrected, against the code, and found one mandatory finding, of low severity: two deliberate faults could not fail the criteria they named. It was corrected, with the optional points that were wording alone. A narrow independent verification of those corrections, sixteen points, found all to hold and no mandatory finding left. Neither needed a decision from the owner. Not verified by either, and left to check V1: what PostgreSQL 18's `transaction_timeout` does for an ordinary role, during a commit, and in the driver.

**The approved task** has 62 acceptance criteria, 20 failure scenarios, 8 feasibility checks and 41 deliberate faults, five named changes to inherited assertions and two to a test's setup, and no observation by the owner. Its baseline is 247 backend and 60 frontend tests, 307 in all. Check V1 on Cloud SQL is in section 8, "Deferred verification".

**M1-09 is next.** Codex runs check V1 first, then the other feasibility checks, and implements it from `main` on `task/M1-09-completing-a-confirmation`. M1-10 to M1-17 and M1-24 stay Draft, and M1-10 is not started.

### M1-09 amended on 2026-12-31, after check V1

**What happened.** Codex began M1-09 with feasibility check V1, as the owner required, on PostgreSQL 18.7 with SQLx 0.9.1. The check met its stop condition. Codex stopped, changed no tracked file and made no branch. Its record is `~/Documents/LogicShades-Verification/M1-09-implementation.md`.

| Found | Consequence |
|---|---|
| With no limit in force as a transaction begins, a `transaction_timeout` set for that transaction ends it at the limit: a lock wait, a slow statement, an idle transaction and a commit slowed by a deferred trigger. Nothing is kept, the locks are released, the pool recovers, and the driver tells the ending from a lost connection | The approved design holds in that case |
| With a positive limit already in force, from the database's default or the role's, the transaction is ended at that limit and not at the one asked for, shorter or longer, while the setting reads back as the one asked for | The deadline is not enforced, or the transaction is ended early. S2 and K2 cannot be met by setting the limit alone |
| `statement_timeout`, set again before each statement, cannot bound an idle transaction | The fallback is not an equivalent |

**Decided by the owner that day,** from the two options Codex's record gave. The other was to reset a positive limit to zero in the transaction before setting the deadline, which the owner did not take.

| # | Decision |
|---|---|
| 1 | A protected transaction requires that the `transaction_timeout` in force is zero before it is given its own limit |
| 2 | The check is made on the physical connection the transaction uses, every time, a connection taken again from the pool included |
| 3 | An incompatible connection is refused before any protected work and before anything is written |
| 4 | A positive limit is never reset, and no setting of the server, the database or the role is changed to make the check pass |
| 5 | The limit is set once, to what remains of the original deadline |
| 6 | The application's deadline and its 250 milliseconds, the disposal of a cut connection, isolation and the rule for an unknown commit stay |
| 7 | `statement_timeout` alone is not accepted as an equivalent, and the fallback is withdrawn |
| 8 | Every guarantee of a confirmation stays |

**In the task,** as T1 to T8: the check as the first thing a protected transaction does; the refusal, which is 503 `unavailable` with a failure line of the kind `unavailable` and the one new detail `timeout_setting`, for a request, a job's run and a sweep, with a job's note kept as `unavailable:none` because the job table's rule for a note is not changed; the connection closed and replaced; check V1 revised, with no fallback; two criteria, one failure scenario and three deliberate faults added. One rule of M1-18 is amended and named there: a failure line may give `timeout_setting`. Section 8's row for Cloud SQL carries the prerequisite.

**The amended task** has 64 acceptance criteria, 21 failure scenarios, 8 feasibility checks and 44 deliberate faults. Its five named changes to inherited assertions, its two changes to a test's setup and its baseline of 307 tests are as approved. **M1-09 stays Approved.** Codex resumes with the revised check V1.

### M1-09 closed on 2027-01-01

The task's "Completion" holds the record. What changes the plan is here.

**Reviewed, in three rounds.** Codex ran check V1 as revised and the other feasibility checks, and implemented M1-09 on its task branch. Claude Code's full static review, with the `architecture-reviewer`, failed on four required findings, one Medium and three Low, and nothing Critical or High: the sweep's mark after an unavailable database, the answer to a failed find, two clauses no test executed, and two deliberate faults that could not fail their tests. Codex corrected them, with one optional finding. The first recheck found them resolved and raised one optional finding about a test's reliability, which Codex corrected. The second recheck passed with minor issues. Every correction was inspected again independently.

**Verified once, and closed by its tree.** Codex's one final runtime verification, on an exact export of the reviewed candidate, supported all 64 criteria, the 21 failure scenarios, the 8 feasibility checks and the 44 deliberate faults, every one run and none reused. No observation by the owner was required. The acceptance review validated that evidence and ran nothing, and closure ran no gate: the implementation commit, `59868c15c3ab8c7df86a2eed5b2176ed9d72a8a4`, holds the verified tree, `252ee976d71ff44bbad296fa8899cc88be26b674`. This task completes no plan checkpoint.

**The regression baseline is now 285 backend and 60 frontend tests, 345 in all,** by the owner's decision, with all 307 inherited tests kept by name. Thirty-eight are new.

**Decided by the owner at acceptance:**

| # | Decision |
|---|---|
| 1 | M1-09 is accepted at its candidate tree, and its closure and publication are authorized in one message, with the two specification commits published on the task's branch |
| 2 | The baseline: 285 backend, 60 frontend, 345 in all |
| 3 | Two limits of the verification are accepted: everything was observed locally, on one computer; and the runtime report lists the verification's equivalent techniques and not the implementation's, which the task's "Completion" records |
| 4 | O2 and O4, both advisory, are deferred, with their return points in the task's "Completion". No other task's file gains a note |
| 5 | The task's sentence on the sweep's mark is aligned with criterion 63: an attempt that an unavailable database ended does not move the mark |
| 6 | Check V1 repeated on Cloud SQL stays required before the first production deployment, with its prerequisite and the recovery runbook, in section 8 |

**The settings a development command accepts are now twenty-eight,** with `CONFIRMATION_RESPONSE_BUDGET_MS`. **The operational log events are seven,** with `sweep_failed`, and a failure line may give the detail `timeout_setting`: section 2's table has both. No dependency, crate feature or lock file changed.

**M1-10 is next in the owner's sequence, and stays Draft.** Its pre-implementation review comes first. M1-11 to M1-17 and M1-24 stay Draft.

### M1-10 reviewed and split on 2027-01-01

**Reviewed.** The pre-implementation review, with the `architecture-reviewer`, returned "changes required before approval": five blockers and seven required corrections, none Critical, and no fault in the design. The file was still the early outline, and predated the decisions made with M1-06, M1-08 and M1-09.

| Finding | Resolved by |
|---|---|
| B1 The tracking request had no contract, and the cross-origin layer would refuse its header | M1-27, "Exact values" and "Cross-origin, caching and the limit" |
| B2 "Resolved, and 14 days more" cannot be built before an order has a time of collection | M1-27 builds the 168 hours and the 60 days. M1-12 carries the other rule, by name |
| B3 Automatic repeats contradicted M1-04's rule and had no bound | M1-10, "Confirmation" and "Automatic requests: the amendment to M1-04's rule" |
| B4 A page could not send again the cart it was given | `option_ids` on every returned quote line, in M1-27 |
| B5 "Two parts under one approval" no longer fits one verification of one tree | The split |
| C1 to C7 Isolation and privacy tests, the limiter, routing, the screens, verification, the measurement, stale text | The two rewritten files, each with its criteria, failure scenarios, feasibility checks, faults, permitted files and what each demonstration depends on |

**Decided by the owner on 2027-01-01:**

| # | Decision |
|---|---|
| 1 | **M1-10 is split.** M1-27 is new: the tracking request, the private link's authorization, the page's address, the cart's restoration fields and the backend's contract changes. M1-10 keeps the customer's ordering experience and checkpoint C. Each follows the whole workflow, with its own approval, verification, acceptance and pull request |
| 2 | **Privacy.** Through a private link a notice that concerns an allergy is in neutral wording, and the complete warning stays in the customer's own session. A link never shows an allergy reason, a contact detail or other personal information it does not need |
| 3 | **Confirmation and recovery.** Automatic repeats stop 120 seconds after the customer's own press. `processing` is told apart from a result that is not known. No automatic request may start an order that was not already recorded. Reload, navigation, reopening, several tabs, recovery from being offline and the end of the retries are defined. M1-09's guarantees are preserved, and any amendment is identified separately |
| 4 | **Rate limits.** The tracking request uses the public counter, provisionally. M1-10 measures ordering and tracking traffic for 1, 5, 10, 20 and 50 customers behind one address, bounds and backs off its reading, pauses it while the page is hidden, and recommends final limits before any production deployment |
| 5 | **The link's limits** are configuration fields, with no new environment name. The 168 hours are kept exactly. The 60 days have a precise boundary in the location's time zone. "Resolved, and 14 days more" is carried into M1-12 |
| 6 | **Cart restoration.** Returned quote lines carry their option identifiers, the backend stays the authority, and nothing sensitive is kept in the browser's storage |
| 7 | **A second order.** A customer is not assumed to wait for a session to end. Starting another order is evaluated, with its security, its cost and its placement, before any scope is added |
| 8 | **The page's design.** The owner approves visual mockups before any frontend implementation: mobile-first, modern, accessible, restaurant-branded and made for a quick checkout |
| 9 | **Testing.** The first task keeps the baseline of 345 tests, and the second inherits the first's. Each file defines its permitted files, inherited changes, feasibility checks, criteria, failure scenarios, faults and evidence dependencies. The independent gate of checkpoint C is kept |
| 10 | The two Draft specifications are rewritten and the documents aligned, with an independent recheck. Neither task is approved, and nothing is implemented, staged or committed |

**Identified for the owner's approval, and not decided:** four amendments to what completed tasks fixed, in M1-27, each additive: a `pending_confirmation` field on C3 and C7; `option_ids` on quote lines, which decision 6 already asks for; one more permitted preliminary request; and verifying a link's hash before anything is read from the database. **Evaluated, and not in scope:** starting another order. **Open:** what "restaurant-branded" means while no logo or colour is stored; the two estimates; and the mockups themselves.

**Estimates, proposed and not accepted.** M1-27: founder 10 to 12 hours, Codex 12 to 16, review 3 to 4. M1-10: founder 20 to 26, Codex 24 to 36, review 6 to 8, with the mockups' review inside the founder's hours. Section 10's totals are unchanged until the owner accepts them.

**Documents aligned with it:** the task M1-12, which carries the second limit on an order's link; this plan's section 2, section 7, section 8's coverage and section 10; the interface design and the security design, each with a dated note; `README.md`; and `HANDOFF.md`.

**Rechecked independently that day, twice,** by the `architecture-reviewer`. The first recheck found M1-27 ready with minor clarifications and M1-10 in need of changes, on fourteen findings, two of them High and both in M1-10: what the page said when a session ended, and a refused order with no way to try again. All fourteen were corrected, and the page was made simpler where the reviewer showed how: one interval for reading an order again, no history entries for the steps, and fewer fault demonstrations. A narrow verification then found the fourteen resolved, and five further points of a sentence each, two of them to be made before approval. Those were corrected in the reviewer's own wording, and have not themselves been reviewed again. Its verdict on each task was "ready with minor clarifications", with M1-10 not approvable for implementation until the mockups are approved.

**Decided later on 2027-01-01,** as design directions that are final when the owner approves each task. The two task files hold the text, as T10 to T13 and W11 to W19.

| # | The owner's decision |
|---|---|
| 1 | The four amendments of M1-27 are accepted: `pending_confirmation`, `option_ids`, one more permitted preliminary request, and a link's hash verified before anything is read |
| 2 | Starting another order is deferred to M2, with the unpaid-order safeguard (requirement C12) |
| 3 | A restaurant's identity is what M1 holds. Logos, colours and further customisation are deferred |
| 4 | An order is read again every 30 seconds, with a control to refresh by hand, bounded reading, recovery from being offline and a pause while the page is hidden |
| 5 | The revised estimates are accepted as provisional. The shared examples and the traffic measurement for 1, 5, 10, 20 and 50 customers are kept |
| 6 | **One menu.** The menu a customer browses is the menu a customer orders from, at `/o/{code}`. The order's steps are at `/o/{code}/order` |
| 7 | **The browser's Back control moves between the steps,** with the cart kept and nothing sent again |
| 8 | **A private link carries nothing that depends on an allergy,** which replaces decision 2's neutral notice: every tracking view shows the same general guidance to contact the restaurant |
| 9 | **The customer's press is not the backend's first recording.** Only the tab that took the press repeats a confirmation, inside 120 seconds of that press. A reload begins no window. A page that cannot establish which confirmation it sees, or how much time is left, only reads. No order is said to have failed without proof |
| 10 | The visual mockups are made as an interactive prototype, at a phone's and a desktop's width, outside the application's code |

**What those decisions changed in the design.** The ordering view reads the session once when it loads, with C7, and starts one, with C3, only when a cart is first changed, so that a person who only reads the menu has no session. The checkout's steps and an open item are entries in the browser's history, and the session, never the entry, decides what an entry shows. M1-04's inherited assertions that list the menu's requests gain that one read, and M1-10 names them. **Put to the owner with the prototype, and not decided:** whether an item's own view replaces the list of sizes and options under each dish, which changes three more inherited tests; whether the session is first read when the menu loads, as M1-10 specifies, or only at the order's address, which keeps the menu on the public routes; what the menu says after an order is placed; and every screen's words.

**Rechecked independently that day, a third time,** by the `architecture-reviewer`, after those decisions were recorded. M1-27: ready with minor clarifications. M1-10: changes required, on three Medium findings of wording and of one open choice, with no Critical or High finding, no path to a second order and no isolation or money issue: the inherited-test rules contradicted the named changes, a failed read of the session at the menu had no state, and the menu could go on saying that an order was being placed. All were corrected that day, with eleven smaller points. The same reviewer then verified every finding as resolved, and gave M1-27 "ready for owner approval" and M1-10 "ready with minor clarifications", on three further points of a sentence each. Those three were corrected in the reviewer's wording, and have not themselves been reviewed again.

**Decided by the owner later still on 2027-01-01,** after that recheck, and recorded in M1-10 as W20 to W27. Where this differs from the paragraphs above, this stands.

| # | The owner's decision |
|---|---|
| 1 | **The public menu is independent of the session API.** The menu at `/o/{code}` never reads or creates a session by itself. The read of the session at the menu's load, specified earlier that day, is withdrawn |
| 2 | One menu, with a control for the customer's order that is always there |
| 3 | A session is started or resumed when the customer first adds an item or opens their order. No empty session is made only to look for an order |
| 4 | Once ordering has begun the tab stays at the ordering address, `/o/{code}/order`, while the customer browses the same menu, and a reload there restores the cart and the order from the server |
| 5 | A pending or an accepted order is identified before any change of a cart is attempted |
| 6 | Pricing stays the backend's, a link opens one order only, and nothing of a customer is kept in the browser's storage |
| 7 | The recovery rules stand: a reload, a move through the history and the browser's Back control never begin or restart a confirmation |
| 8 | Accepted: an item's own view; Back closes an item and moves between the steps; guidance at once when the allergy answer is yes; one order for a session in M1; no running price for a customised item; the same general guidance on every tracking view |

**What follows from it.** M1-04's lists of requests no longer change, and two of its assertions do, both about the controls on a dish. A menu that is only read spends nothing of the session counter. The first item added sends C3, whose answer is read for an order or a pending confirmation before any C4. A tab that was hidden reads the session before its next change of a cart, and sends nothing merely for being shown again.

**Rechecked independently, once, as the owner asked,** by the `architecture-reviewer`. M1-27: ready for owner approval, with no dependence on the mockups and no contract to change. M1-10: ready with minor clarifications, on one Medium finding and five Low ones, with no path to a second order and none by which a reload, the browser's Back control, "My order" or a first item begins or restarts a confirmation. The Medium finding was a read of the session on every return to a tab, which contradicted the rules that stop requests; it was replaced by the reviewer's simpler rule above. All were corrected in the reviewer's wording, and those corrections have not themselves been reviewed again. Only the look of the screens and their words remain the owner's, with the prototype. The prototype is not committed until the owner approves its visual design, and `.claude/launch.json` stays out of every commit.

**The prototype** is in `docs/design/m1-10-prototype/`. It is static HTML with no dependency, nothing in the application reads it, and it is not committed.

**M1-27 was approved by the owner on 2027-01-01,** with its four amendments, decisions T10 to T14 and its exact values. The approval carried one clarification, T14: the one 404 is for a link's authorization and validity, and a 429, a 500 and a 503 keep the contracts every route has. The file already gave those statuses separately. Two sentences were tightened and criterion 8a was added to show it, with no change of design. The owner accepted, with the approval: the link's two limits, the provisional notice wording, the provisional public counter for tracking, the four named inherited assertion changes, the baseline of 345 tests, the estimates as provisional, the stated limit when two tabs act in the same moment, and "resolved, and 14 days more" from M1-12.

**M1-27 is next, and Codex implements it. M1-10 follows it, and stays Draft until the owner approves its visual mockups.** M1-11 to M1-17 and M1-24 stay Draft.

### M1-27 closed on 2027-01-01

The task's "Completion" holds the record. What changes the plan is here.

**Reviewed, in two rounds.** Codex ran the feasibility checks and implemented M1-27 on its task branch. Claude Code's full static review, with the `architecture-reviewer`, failed on one required finding, of Low severity: the tracking route's preliminary answer carried `Cache-Control: no-store`, which its exact values do not list. The recheck, with independent reinspection, found it corrected and passed with minor issues.

**Verified once, and closed by its tree.** Codex's one final runtime verification, on an exact export of the reviewed candidate, supported all 31 criteria, the 11 failure scenarios, the 6 feasibility checks and the 13 deliberate faults, every one run and none reused. No observation by the owner was required. The acceptance review found the report to be about the candidate, by its tree, and the implementation commit has that tree, `13b312cb400f5cabaad8e379b073e51c467fe9a7`. No gate was run at closure: the task completes no plan checkpoint.

**The regression baseline is now 300 backend and 60 frontend tests, 360 in all,** by the owner's decision, with all 345 inherited tests kept by name. Fifteen are new.

**Decided by the owner at acceptance:**

| # | Decision |
|---|---|
| 1 | M1-27 is accepted at its candidate tree, and its closure and publication are authorized in one message, with the specification commit published on the task's branch |
| 2 | The baseline: 300 backend, 60 frontend, 360 in all |
| 3 | The two equivalent techniques for criterion 16 are accepted: the boundary takes the offset PostgreSQL gives at the read, and the clock-change test replaces the statement's clock in its own database copy. It assumes the application's role cannot create a function in `public` |
| 4 | Two limits of the verification are accepted: the browser check ran on a derivative with three observer files, provided the production tracking and cross-origin behaviour was unchanged; and fault 12 was caught at the preliminary answer's assertion |
| 5 | The forged-link test added for the review's second optional finding is part of the candidate |
| 6 | O3 is deferred to M1-21 and O4 to M1-14, each with a note in that task's file |

**No setting, dependency, crate feature, lock file, migration or operational event changed.** The settings a development command accepts stay twenty-eight. C8 is built, on the public counter, provisionally: M1-10 measures the traffic and M1-21 decides the final limits.

**M1-10 is next in the owner's sequence, and stays Draft until the owner approves its visual mockups.** M1-11 to M1-17 and M1-24 stay Draft.
