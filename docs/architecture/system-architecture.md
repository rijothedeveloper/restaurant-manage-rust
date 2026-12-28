# System architecture

Status: Phase 2A closed on 2026-12-20 under the owner's authorization. Phase 2B, the [domain and data design](../database/domain-and-data-design.md), and Phase 2C, the [interface design](../api/interface-design.md), closed the same day. Phase 2B settled four of the open items listed below. The owner approved the architecture decisions that day, except sign-in for owners and administrators, which Phase 2D decided provisionally. Phase 2D, the [security and operations design](../security/security-and-operations.md), closed on 2026-12-21. Where it changed something stated here, a dated note says so.

The architecture was reviewed three times before closure: twice by the `architecture-reviewer`, and once independently by Codex for the owner. No material blocker remained. Nothing described here has been built, tested or provisioned, and every provider, device and implementation check is listed as pending under "Open verification items".

## How to read this document

- This is the primary architecture document. It describes the simplest production-capable architecture for the approved milestones M1, M2 and M3 in [mvp-scope-and-delivery-plan.md](../product/mvp-scope-and-delivery-plan.md). M1 is described in enough detail to lay the foundation. M2 and M3 are considered so that M1 does not cause rework.
- It does not repeat the product requirements. Requirements are cited by identifier, for example C7, from [capabilities-and-requirements.md](../product/capabilities-and-requirements.md). "Plan J2" means a section of the scope and delivery plan. "Commercial F4" means a section of the [commercial model](../product/commercial-model-and-unit-economics.md).
- The reasoning behind each approved decision, with the alternatives weighed, is in its ADR under [docs/adr/](../adr/). This document says what the architecture is and how it behaves.
- It contains no code, schemas, migrations, API specifications or infrastructure configuration.

| Label | Meaning |
|---|---|
| **Approved** | Decided by the owner, with the date |
| **Provisional** | Designed on an assumption that outside evidence has not yet confirmed (plan J2) |
| **Verified** | Read from official documentation on 2026-12-20. Sources are listed at the end |
| **Not stated** | Looked for in official documentation and not found. Treated as unknown |
| **To confirm** | Read from official documentation, but not word for word. Re-read before it is relied on |

## Engineering principles

Set by the owner on 2026-12-27. They govern every later design decision, and are the reason for [ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md).

- LogicShades is designed as a production-grade commercial SaaS platform, with established engineering practice, able to serve thousands of restaurants and to be taken on by a future engineering team.
- Engineering standards are not lowered because of the size of the team today. Team size may change the order of work and the estimates. It does not change the standard for architecture, security, reliability, testing, maintainability or product quality.
- Decisions are weighed against: security and tenant isolation; reliability and fault tolerance; scalability and performance; maintainability and extensibility; independent deployment and rollback; automated testing and delivery; observability and disaster recovery; the cost of infrastructure; and long-term product quality.
- Proven technology and justified simplicity are preferred. Premature optimization and unnecessary complexity are avoided, and nothing on the list `AGENTS.md` names is introduced without a demonstrated requirement and the owner's approval.
- A recommended compromise states its benefits, its risks, the alternatives and its long-term consequences.

Where an earlier passage of this document, or an ADR, gives "one person must be able to run it" as a reason for a lower standard, this section governs. `AGENTS.md`'s technology direction was amended the same day, with the owner's authorization. Its "Simplicity" section is unchanged.

## Decisions

| # | Decision | Status | Record |
|---|---|---|---|
| A-1 | Phase 2 in five parts (below) | **Approved** 2026-12-20 | This document |
| A-2 | A modular monolith: one backend, one database | **Approved** 2026-12-20 | [ADR-0001](../adr/0001-one-rust-application-one-postgresql-database.md) |
| A-3 | Axum, Tokio, SQLx and Serde | **Approved** 2026-12-20 | ADR-0001 |
| A-4 | No deployed Python service for M1 to M3 | **Approved** 2026-12-20 | ADR-0001 |
| A-5 | Restaurant isolation in the application and in PostgreSQL row-level security | **Approved** 2026-12-20 | [ADR-0002](../adr/0002-restaurant-isolation-with-row-level-security.md) |
| A-6 | Background jobs in PostgreSQL, run in-process, with Cloud Scheduler as a recovery mechanism | **Approved** 2026-12-20 | [ADR-0003](../adr/0003-background-jobs-in-postgresql-and-short-polling.md) |
| A-7 | Short polling for the order screen | **Approved** 2026-12-20. **Changed on 2026-12-27** by A-15: polling is the fallback, not the primary | ADR-0003, [ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md) |
| A-8 | One React and TypeScript codebase, served by the Rust backend | **Approved** 2026-12-20. **Changed on 2026-12-27** by A-14: the backend serves the built pages locally only | ADR-0001, [ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md) |
| A-9 | Sign-in for owners and administrators: Google Identity Platform, with sessions managed by LogicShades and an authenticator app as the second factor | **Approved provisionally** in Phase 2D (decision S-1), subject to the sign-in checks listed there | The [security and operations design](../security/security-and-operations.md) |
| A-10 | Google Cloud hosting: Cloud Run, Cloud SQL Enterprise with high availability, a load balancer, in us-west1, with separate development and production projects | **Approved** 2026-12-20, with its clarifications. **Changed on 2026-12-27** by A-14: the image no longer holds the web pages, and the load balancer is the entry for the API's own host name | [ADR-0004](../adr/0004-hosting-on-google-cloud.md) |
| A-11 | The voice integration boundary. No provider is selected | **Approved** 2026-12-20 | [ADR-0005](../adr/0005-voice-ai-integration-boundary.md) |
| A-12 | Structured logging and built-in monitoring. Tracing deferred | **Approved** 2026-12-20 | ADR-0004 |
| A-13 | Rust, PostgreSQL 18, React, TypeScript, Google Cloud and Terraform confirmed. dbmate retained | **Approved** 2026-12-20 | ADR-0001, ADR-0004 |
| A-14 | The frontend and the backend are independently built, tested, released and rolled back, in one repository. The frontend is served in production by Firebase Hosting as static files, and the backend is an API application on Cloud Run, on its own host name behind the load balancer and a serverless NEG, never reachable directly, with Cloud Armor attachable. Both are released under S-12, and infrastructure is Terraform. Locally each also runs by itself, and the page calls the backend directly, under the backend's own cross-origin allowlist, with no proxy (amended later on 2026-12-27) | **Approved** 2026-12-27, as the target. Local development is built, by M1-19, completed on 2026-12-28. Nothing of the production target is built: M1-20 and M1-21 are Draft | [ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md) |
| A-15 | A WebSocket carrying JSON is the primary means of live updates for the order screen, from M1-13. REST carries commands, the first load and recovery. Polling is a temporary fallback. PostgreSQL stays the authority, and a notice is raised only by a committed change | **Approved** 2026-12-27, as the target, subject to the feasibility checks of M1-20 | [ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md) |

**The parts of Phase 2.** Each ends in the owner's review.

| Part | Produces | Location |
|---|---|---|
| 2A. System architecture | This document and the ADRs | `docs/architecture/`, `docs/adr/` |
| 2B. Domain and data design | The logical data model, tenancy rules, money rules, and the order and payment state models | `docs/database/` |
| 2C. Interfaces | The outline of the HTTP interface, the ordering operations offered to the voice AI, and provider notifications | `docs/api/` |
| 2D. Security and operations | Sign-in and authorization, secrets, privacy configuration, backups and recovery, monitoring, environments and deployment | `docs/security/`, `docs/infrastructure/` |
| 2E. M1 implementation plan | Task specifications for Codex, in build order, with revised estimates | `tasks/`, `docs/planning/` |

## Overview

One backend application, one database, one frontend codebase. From 2026-12-27 the frontend is released separately from the backend ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)). How each is run, released and rolled back is in the [development and deployment architecture](../infrastructure/development-and-deployment.md), which is the one place that describes it.

- **One backend**, written in Rust, deployed as a single service. It holds all business logic as separate modules that call each other in-process.
- **One PostgreSQL database.** Every restaurant shares it, and every restaurant-owned row carries its restaurant.
- **One React and TypeScript codebase** with three surfaces: the customer ordering page, the restaurant order screen, and the console for owners and the LogicShades administrator. In production Firebase Hosting serves it. Locally the backend can serve the built pages, and Vite's development server serves them during development.
- **Providers at the edge.** Telephony, voice AI, texts and payments are outside services. Each is reached through one thin module inside the backend.
- **No other moving parts.** No second service, message broker, cache, separate worker or Python service. From 2026-12-27 there is one more in the target: the hosting platform that serves the web pages (ADR-0006).

Every ordering channel uses the same ordering logic (E10). The AI never decides prices, taxes, availability, payment outcomes or order acceptance: it can only call the ordering operations that the web checkout also calls.

```mermaid
flowchart LR
    CU["Customers: web, QR, telephone"]
    RS["Restaurant: order screen, owner"]
    AD["LogicShades administrator"]
    APP["LogicShades: one backend, one database"]
    TV["Telephony, texts and voice AI, provisional"]
    HC["Helcim, from M3"]
    POS["Restaurant's own POS"]

    CU -- "Web and QR orders" --> APP
    CU -- "Telephone calls" --> TV
    TV -- "Ordering operations" --> APP
    APP -- "Texts" --> TV
    RS --> APP
    AD --> APP
    APP -- "Starts and verifies payments" --> HC
    CU -- "Card details, direct to Helcim" --> HC
    RS -. "Amount keyed by hand" .-> POS
```

## Technology

| Area | Choice | Status |
|---|---|---|
| Core backend | Rust, with Axum, Tokio, SQLx and Serde | **Approved** |
| Database | PostgreSQL 18 | **Approved** |
| Migrations | dbmate, plain SQL files with a committed schema snapshot | **Approved** |
| Frontend | React and TypeScript, one Vite project with three entry points. Served in production by Firebase Hosting and its CDN | **Approved**. Hosting: 2026-12-27, target |
| Python | No separately deployed service for M1 to M3. It may be introduced for specialized AI work or offline evaluation when a demonstrated need justifies it and the owner approves | **Approved** |
| Cloud | Google Cloud, us-west1, defined with Terraform. Separate development and production projects | **Approved** |
| Hosting | One Cloud Run service, for the API, with restricted ingress; Cloud SQL, Enterprise edition, with high availability; one global load balancer, the entry for the API's own host name; Firebase Hosting for the web pages (ADR-0006) | **Approved** |
| Background work | A job table in PostgreSQL, run inside the backend. One Cloud Scheduler job as a recovery mechanism | **Approved** |
| Order screen updates | A WebSocket carrying JSON, as the primary, with the state read by REST for loading and recovery, and polling as a fallback (2026-12-27). Short polling was the primary before | **Approved**, as the target, subject to the prototype |
| Delivery pipeline | GitHub Actions, building one container image. From 2026-12-27 the target is two pipelines, one for each application | **Approved** with A-10. Two pipelines: target, not built |
| Observability | Structured logs and Google Cloud's built-in monitoring | **Approved** |
| Payment processor | Helcim, as a single purchase. Stripe deferred | **Approved** earlier (F5, F14) |
| Money | Never floating point (AGENTS.md). The representation is proposed in 2B | **Approved** rule |
| Sign-in for owners and administrators | Google Identity Platform, with our own sessions | **Approved provisionally** in 2D (S-1) |
| Telephony, texts and voice AI | Telnyx as the working assumption, with two voice candidates | **Provisional** (plan J2) |

Not introduced: microservices, Kubernetes, a message broker, Redis or any cache, a second database technology, event sourcing, CQRS, distributed transactions, a workflow engine.

**What SQLx's build-time checking covers.** Only queries written with SQLx's checked macros are checked against the schema. The project writes its queries that way. **Verified:** the stored query metadata is checked in the pipeline with `cargo sqlx prepare --check`, which is run against a freshly migrated database.

## Components

```mermaid
flowchart TB
    WEB["Web pages: ordering page, order screen, console"]
    subgraph APP["One Rust application"]
        EDGE["Adapters: web interface, voice, texts, payments, provider notifications"]
        CORE["Business modules: restaurants, sign-in, menu, pricing and tax, ordering, calls, consent, callbacks, payments, usage and reports"]
        JOBS["Job runner"]
        EDGE --> CORE
        JOBS --> CORE
    end
    DB[("PostgreSQL: data, sessions, jobs")]
    PROV["Providers: telephony, voice AI, texts, Helcim"]
    WEB --> EDGE
    PROV <--> EDGE
    CORE --> DB
```

The business modules contain no HTTP and no provider code. The adapters contain no business rules.

| Component | Responsibility | Technology | Runs | Communicates by | First needed |
|---|---|---|---|---|---|
| Customer ordering page | Menu, cart, checkout, confirmation and tracking | React, TypeScript | In the customer's browser. Served by the backend locally, and by Firebase Hosting in production | HTTPS and JSON | M1 |
| Order screen | Alerts, order actions, callbacks, rush controls | React, TypeScript | In the device's browser | HTTPS and JSON, with a WebSocket for live updates and polling as the fallback (2026-12-27) | M1 basic, M2 full |
| Console | Owner settings and menu, reports, administrator views | React, TypeScript | In the browser | HTTPS and JSON | M2 |
| Web interface | Accepts requests, checks sign-in, calls the modules | Rust, Axum | Inside the main application | In-process calls | M1 |
| Business modules | All rules: menus, prices, tax, orders, consent, payments, usage | Rust | Inside the main application | In-process calls. SQL through SQLx | M1, growing |
| Voice adapter | Translates the voice provider's protocol into ordering operations | Rust | Inside the main application | See "Voice AI and privacy" | M1 demonstration, M2 real |
| Text adapter | Sends texts, receives replies and delivery reports | Rust | Inside the main application | HTTPS to and from the provider | M1 simulated, M2 real |
| Payment adapter | Starts a checkout, fetches results, refunds and reverses | Rust | Inside the main application | HTTPS to Helcim | M3 |
| Provider notifications | Verifies signatures, records each event once with its work | Rust | Inside the main application | HTTPS in. Job table out | M1 for voice, M2 for texts, M3 for payments |
| Job runner | Runs due jobs and the once-a-minute checks | Rust | Inside the main application | The job table | M1 minimal, M2 full |
| Scheduled call | Calls the job runner once a minute, as a recovery mechanism | Cloud Scheduler | Separately: a managed service | HTTPS, authenticated | M1 |
| Database | All durable state, including jobs and sessions | PostgreSQL 18 | Separately: Cloud SQL | SQL over an encrypted connection | M1 |
| Migrations | Schema changes | dbmate | Separately: a step of each release, run by the founder in production (2D, decision S-12) | SQL | M1 |
| Telephony and texts | Numbers, call forwarding target, texts | Telnyx, provisional | Outside | SIP, HTTPS | M2 |
| Voice AI | Listens and speaks. Calls our ordering operations | Provisional | Outside | See "Voice AI and privacy" | M1 demonstration |
| Helcim | Card payment | Helcim | Outside | Hosted form in the customer's browser. HTTPS from the backend | M3 |
| Restaurant's POS | The restaurant's own sales record | The restaurant's | Outside. No connection | Staff key the amount by hand (H4) | M2 |

## Business responsibilities

Logical boundaries inside one application. None is deployed separately.

| Responsibility | Owns | Does not own | First milestone |
|---|---|---|---|
| Restaurant and location management | Restaurants, locations, time zones, capabilities, devices | Menus and orders | M1 by hand, M2 managed |
| Sign-in, authorization and isolation | Accounts, sessions, roles, device credentials, the restaurant context of every operation, the audit trail | Business decisions | M1 minimal |
| Menu, hours and availability | Items, modifiers, prices, tax settings, sold-out state, hours | Calculating a total | M1 |
| Pricing and tax | The one calculation of a price, tax and total, to the cent | Where prices come from | M1 |
| Ordering and the order lifecycle | Quotes, eligibility (ER2), acceptance, statuses, corrections, cancellations, pauses, escalation | Payment status. Orders and payments have independent lifecycles | M1 |
| Restaurant order screen | The staff's view of orders and the actions on them | The rules, which are in ordering | M1 |
| Telephone and AI conversations | Call sessions, the ordering operations offered to the AI, call summaries (X2), usage seconds | Prices, tax, availability, acceptance. It asks ordering for all of them | M1 demonstration |
| Web and QR ordering | The checkout session and the private page | Ordering rules. It calls the same operations as the voice adapter | M1 |
| Messaging and consent | Consent records, opt-outs, the list of notifications (C9), codes | Whether an order exists | M1 simulated, M2 real |
| Callbacks and catering inquiries | Requests, their alerts and outcomes | Orders. A request is never an order (C5) | M2 |
| Payments and refunds | Payment attempts, verification, returns, refunds, reconciliation, financial exceptions | Order status | M3 |
| Reporting and usage metering | Usage records, alerts, the spending limit, reports | The data it reads | M2 |
| Platform administration | Restaurant setup, restrictions, exception and usage views, recorded support access | Acting on a restaurant's orders (A6) | M2 |

**Reuse.** Menus, pricing and tax, ordering, payments, permissions, audit and reporting contain no telephone or web assumptions. That is what makes them usable by a future native POS (plan J4). Nothing further is built for it.

## Ordering correctness

```mermaid
sequenceDiagram
    participant Cu as Customer
    participant Ch as Web page or voice AI
    participant Or as Ordering
    participant Db as PostgreSQL
    participant Sc as Order screen

    Cu->>Ch: Chooses items
    Ch->>Or: Price this cart
    Or->>Db: Save the quote
    Or-->>Ch: Quote with items, total and pickup estimate
    Ch-->>Cu: Summary and allergy question
    Cu->>Ch: Answers the allergy question
    Cu->>Ch: Confirms the order
    Ch->>Or: Confirm this quote
    Or->>Db: One transaction, recheck everything, save the order
    Or-->>Ch: Accepted, with the order number
    Ch-->>Cu: Order number and pickup estimate
    Sc->>Or: Polls for changes
    Or-->>Sc: Active orders and alerts
```

The web page and the voice AI are one participant on purpose. They call the same operations, and neither can accept an order by another route.

**A quote is issued by the backend and saved.** It holds the items, prices, tax, total and pickup estimate the customer was shown. It carries a revision, and it belongs to one restaurant, one location, and one checkout session or call session. A confirmation is bound to all of these.

**Two separate prerequisites.** A quote can be confirmed only when it holds both:

- **An explicit allergy answer.** Silence or an unclear answer is never a "no" (B7), and "no" is never pre-selected on the web (E4).
- **An explicit confirmation of the order** by the customer.

A "yes" or an uncertain allergy answer, or free-text special instructions on the web, means the order is not accepted automatically and nothing is charged. It follows the existing human review and callback route (B7, E4, C5).

**Acceptance is one database transaction.** Inside it:

1. **The quote is locked.** A second confirmation of the same quote waits, then finds the order already made. Concurrent confirmations produce one order.
2. **A superseded quote is refused.** Any material change to the cart issues a new revision and marks the old one superseded. Only the current revision can be confirmed, and it needs a fresh confirmation.
3. **The location's ordering state is locked and read:** the channel state, any pause or closure, and order screen readiness.
4. **Safety deadlines are worked out from the data** at that moment, not from a flag that a job may not yet have set. See "Background work".
5. **Everything is recalculated against current data:** prices, tax, availability, hours and the eligibility rule (ER2). If the price, the contents or the preparation commitment differ from what the customer confirmed, nothing is accepted, and a new quote goes back for confirmation (C1, C4). The clock moving on during the conversation is not a change.
6. **The order is saved** with its own copy of the prices and tax (B2), together with the jobs that follow from it.

**A retry returns the first result.** Confirming a quote that has already become an order returns that order, even if the menu has changed since. It is returned to the session that owns the quote and to no other. Nothing depends on a key invented by a browser or by the AI (C12).

**Which side wins a race.**

| Racing with acceptance | Rule |
|---|---|
| A second confirmation of the same quote | It waits for the first, then returns the same order |
| A price or menu change, or an item marked sold out | If the change is committed before acceptance finishes its recheck, the change wins, and the order is not accepted on the old terms. If acceptance commits first, the order stands with its own prices, and staff handle a sold-out item as for any accepted order |
| A pause or an emergency closure | Setting one takes the same lock on the location's ordering state. Whichever takes it first is first, and the table of stops below then applies |

A transaction by itself does not settle these outcomes. **Verified:** under PostgreSQL's default isolation level, Read Committed, "two successive SELECT commands can see different data". The rules above are the required outcomes. The locks or isolation level that enforce them are designed in 2B and 2C.

**The stops stay distinct** (A4, C1). The backend records when it received the customer's confirmation, before it begins acceptance. A confirmation of an order that needs no online payment first lasts at most 120 seconds from that moment, and the telephone grace period over a routine pause or cutoff is two minutes at most (data design, D-14 and D-28).

| Stop | Effect at acceptance |
|---|---|
| Routine pause or normal cutoff | A telephone confirmation received before the pause took effect is honoured where operationally possible. New checkouts stop, and open web checkouts expire |
| Safety pause | Nothing is accepted, whenever the confirmation was received. It is worked out from the data ("Background work") |
| Emergency closure | Overrides everything not already accepted |
| Order screen not ready | Nothing is accepted |

Clearing one of these never clears another. A reconnection or a device takeover never clears any of them.

**M3 uses the same operation.** For an online payment, acceptance is called after the payment is verified. Until then the saved checkout is a pending order that the kitchen never sees and no report counts (F5). Saving quotes from M1 is what keeps M3 from reworking the order model.

## Order screen

- **Changed on 2026-12-27** ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)). A WebSocket is the screen's primary means of live updates, from M1-13. The state read described here stays exactly as it is, for the first load, for recovery after a disconnection, as the device's heartbeat on a slower timer, and as the fallback when no WebSocket can be held. Everything below about readiness, synchronization, alerts and the safety pause is unchanged: each is worked out from the data, and none depends on a message arriving. The design is in the [development and deployment architecture](../infrastructure/development-and-deployment.md), section 13.
- **Polling.** While it is in the foreground, the order screen asks for changes every two seconds. The interval is **provisional**. The objective that an accepted order is displayed within five seconds (plan I1) is measured on the real device, from acceptance to display, including the network and the drawing of the screen. It is not assumed.
- **Three separate facts.** None is ever inferred from another.

  | Fact | What establishes it | What it is used for |
  |---|---|---|
  | The device is in contact | A poll arrived from the designated primary alert device | The first half of readiness |
  | The screen has refreshed | The same device reports, with its next poll, the latest answer it applied to the display | The second half of readiness. Measuring the five-second objective |
  | Staff have acknowledged an order | An explicit staff action, or the owner's explicit confirmation under A2 | Stopping escalation (C7) |

- **Readiness needs both of the first two.** Within the last 60 seconds the primary device must have asked and must have confirmed applying an answer, with the opening check done (ER3). A device whose requests arrive while its display has stopped updating is not ready, so a lost response cannot hide a stale screen for longer than that. This is how "in contact" in ER3 is implemented. It adds no timer.
- **Only the primary alert device determines readiness.** Other authorized devices, and the owner's mobile browser, can view and act. Their contact never makes a location ready, and never hides a primary screen that has gone quiet.
- **Full synchronization.** Whenever anything has changed, and always after a reconnection, the screen receives the complete set of active orders and replaces what it holds. A restaurant's active orders are few, so this stays cheap. Synchronizing never acknowledges an order.
- **Alerts come from the data.** The alert and its repeat at one minute are worked out from each unacknowledged order when the screen polls. They do not depend on the job runner.
- **Polling cannot prove that an alert was heard.** The audible readiness check at opening (ER3) and the escalation steps (C7) stay exactly as approved.
- **A safety pause is resumed explicitly.** Reconnecting, taking over a device, or a late acknowledgement by itself never resumes ordering (A4, ER3).
- **Pending, on the real device.** **Verified:** browsers slow the timers of a hidden page, in Chrome after 10 seconds, and a page that is playing audio is exempt. The device test already planned (plan J2) covers the screen while locked, hidden, muted, offline and reconnected.

## Background work

Delayed and repeated work sits in a job table in PostgreSQL. A job is written in the same transaction as the change that causes it. The backend runs due jobs itself.

**Cloud Scheduler is a recovery mechanism.** One job calls the runner once a minute, so that work resumes even if the in-process loop has stopped, and so that the recurring checks run. The call is authenticated: the application accepts it only with Google's signed token for the scheduler's own service account (**Verified** as the supported mechanism). **Verified:** a scheduled call can arrive more than once, which the claim rule below absorbs.

**Safety never waits for a job.** The rules that protect customers are enforced where they are needed, from durable timestamps and the current state of the orders:

- **The safety pause.** A location is safety-paused if any order reached its two-minute mark without being acknowledged or cancelled, and that mark falls after the last safety pause was cleared, even if the order has been acknowledged since. The precise rule is in the [data design](../database/domain-and-data-design.md), section 6. This is worked out from the orders themselves, and the pause is recorded at whichever comes first: an acceptance attempt, a poll from the order screen, the start of a call, the acknowledgement itself, or the job. It then stays until an authorized person clears it (A4, C7). An order accepted at 6:00 and still unacknowledged at 6:02 stops a checkout at 6:02:01, whether or not any job has run.
- **Readiness.** The 60-second rule is worked out from the primary device's last confirmed refresh at the moment of acceptance (ER3).
- **Checkout expiry.** An expired checkout cannot be accepted, whether or not a job has marked it expired.

Jobs then carry only the consequences: the owner's text at two minutes, the customer's warning at five, reminders, and the owner's alert when the primary device goes quiet. A late job delays a message. It never lets an order through.

**How a job runs.**

| Situation | Handling |
|---|---|
| Two instances | A job is claimed under a database lock, so only one runs it |
| An interrupted job | A claim expires after a set time. The job then becomes available again |
| An abandoned claim | The same: nothing has to detect the failed instance |
| Duplicate execution | Every job reads the current state first and does nothing if the work is done |
| A job that keeps failing | It stops after a limited number of attempts and appears as an exception for a person (J8) |

**A message is rechecked immediately before it is sent.** The job confirms that the text is still due: the order's current state, its location, the customer's consent and any opt-out. A scheduled reminder never overrides a cancellation, a collection or an opt-out.

**Jobs with an outside effect** are a text, a payment correction, a refund or a reversal. They are never simply retried:

1. A unique reference for the operation and its attempt are recorded and committed.
2. The provider is called. No database transaction is open during the call.
3. The verified result is recorded and committed.

If the backend stops between steps 1 and 3, the outcome is unknown. The next step is then to ask the provider what happened, using our own reference. If that cannot be established, the job becomes a visible exception for a person. It is never sent again blindly. This keeps a text to at most once (C9) and a correction to never twice (F5), without relying on the provider's own duplicate protection (F6).

**No transaction stays open during a provider call or a voice connection,** in a job or in a request.

## Restaurant isolation

Row-level security is in place from M1 (ADR-0002).

- **In the application:** the restaurant comes from the authenticated session, the device credential or the call session. It is never taken from a request. Every database transaction is short and is scoped to that trusted restaurant.
- **In the database:** a policy on every restaurant-owned table, keyed to a value set for each transaction. Policies fail closed: with no value set, a query returns no rows and a write is refused.
- **Roles.** The application's database role does not own the tables, is not a superuser and cannot bypass row security. Migrations run under a separate role with the authority they need.
- **Before the restaurant is known:** a few lookups must run first, for a session, a device credential, a called number, a private link, a public ordering address and a provider notification. Each is given the least access that does its job. The job runner reads the job queue across restaurants, and establishes a job's restaurant before it processes that job's contents. 2B lists these tables and paths. Nothing else is exempt, and the administrator's path is audited.

**Restaurant and location.** Pilot restaurants have one location (A1), and the distinction is still kept from M1, because adding it later means touching every table.

| Belongs to | Examples |
|---|---|
| The restaurant | Owner accounts, text consent and opt-outs (C8) |
| One location | Capabilities, the subscription and its usage allowance (A5), menu and prices (B1), tax settings, hours, devices and order screen readiness, the telephone number, pauses, orders, call summaries |

A device credential is bound to one location and reaches nothing at another location of the same restaurant. The owner reaches every location of the restaurant. Where a payment account belongs is decided in 2B.

**Isolation tests.** Automated, in the delivery pipeline, with the application's real database role and populated data for two restaurants. A test that reads nothing from an empty table proves nothing.

| Test | Expected |
|---|---|
| No restaurant set | Reads return nothing and writes are refused, on every restaurant-owned table. A new table without a policy fails the build |
| The wrong restaurant set | The other restaurant's rows cannot be read, inserted, updated or deleted |
| The wrong location | A device reaches nothing at another location |
| A row that refers to another restaurant's row | Refused |
| A pooled connection reused after a commit, and after a rollback | Carries nothing over |
| A background job | Sees only its own restaurant |

The mechanism is tried with SQLx and its connection pool in the first development step, before anything is built on it.

## Voice AI and privacy

No provider is selected. Telnyx and the two voice candidates stay provisional (plan J2). Everything in this section is documented behaviour. None of it has been tested, and what a test shows is recorded separately from what the documentation says.

**The boundary** (ADR-0005). A small, fixed set of ordering operations that a voice AI may call: find menu items, price a cart, record the allergy answer, confirm a quote, create a callback request, and so on. They are the operations the web checkout uses. Each candidate gets one thin adapter. At most two are written, and one is deleted.

```mermaid
sequenceDiagram
    participant Vp as Voice provider
    participant Be as Backend

    Vp->>Be: Call started, signed, with the number called
    Be-->>Vp: This restaurant's values for the call
    Vp->>Be: Ordering operation, bound to this call
    Be-->>Vp: Result from the ordering module
    Vp->>Be: Call ended, with its duration
    Note over Vp,Be: With OpenAI, the backend opens<br/>the connection for the operations
```

With Telnyx these are HTTPS requests to the backend. With OpenAI the first is an HTTPS notification, and the ordering operations and the end of the call travel over a connection that the backend opens to OpenAI for that call.

**Which restaurant a call belongs to is never the AI's to say.** When a call starts, the backend finds the restaurant and location from the number called and opens a call session. Every ordering operation must then be:

- **authenticated,** as coming from the provider, and
- **bound** to a live call session, and through it to one restaurant and one location, by a value the provider's platform attaches and the language model can neither read nor change.

A call identifier alone is not authorization. An operation whose context is absent, stale or mismatched is refused.

**If the call session cannot be opened, or the restaurant is unknown,** the AI gets no ordering operations for that call. A transfer is attempted, or a callback taken, only where the restaurant is known, its destination is verified and a working receiving path exists. A callback is never created against a guessed restaurant. Otherwise the approved behaviour for an unavailable service applies (D3): the caller is told that staff cannot be reached and is asked to try again, with no promise of a callback.

**What the documentation says.** The two kinds of traffic are treated separately.

| | Telnyx | OpenAI GPT-Live |
|---|---|---|
| Call-start notification | **Verified:** signed. Carries the number called and a call identifier. Must be answered within 1.5 seconds by default, up to 10 seconds, or the call proceeds "best effort" | **Verified:** signed. Carries a session identifier and the number called. Duplicates are possible, and delivery is retried for up to 72 hours |
| Authenticating an ordering operation | **Verified:** a tool request carries headers we configure, including a stored secret. **Not stated:** that tool requests are signed | **Verified:** operations travel on a connection the backend opens for that session, authenticated with our key |
| Binding an operation to its call | **Verified:** "preset" parameters are fixed in the assistant's configuration, can carry per-call values, and the model "can neither read them nor be prompted into changing them". A per-call credential can also travel in a header in encrypted form. The call identifier header is described on the asynchronous tools page. Its presence on synchronous requests is **to confirm** by test | The session itself |
| Time allowed for an operation | **Verified:** Telnyx's configuration guide recommends 1 to 5 seconds. **To confirm:** a default of 5 seconds and a maximum of 60 | **Not stated** |
| Call-end notification | **Verified:** signed. Retried on some failures, with an optional failover address. The number of retries is **not stated** | **Verified:** the final usage in seconds arrives on the session's own connection. A call-end webhook is **not stated** |

A preset parameter is placed in the request body, not in the address, because addresses are logged.

**Privacy.** The requirement is a structured call summary, with no audio recordings and no full transcripts by default (X2). The providers' defaults do not match it.

| Topic | Telnyx | OpenAI GPT-Live |
|---|---|---|
| Call recording | **Verified:** "call recordings are enabled by default". Turned off with its own setting. Where recordings are kept, and for how long, is **not stated** | **Verified:** storage is off by default. A stored recording is kept for 30 days |
| Conversation history | **Verified:** data retention is "enabled by default". It is a separate setting from recording. Turning it off stops the keeping of messages, transcripts and insights | Covered by the same storage setting |
| Logs of our tool traffic | **Verified:** with retention off, "webhook-tool response bodies are still written to the webhook logs". Request bodies are **not stated** | **Not stated** |
| Transcripts sent to us | **Verified:** full history in the call-end notification is off by default | Events arrive on the session's connection |

Three consequences:

1. **Privacy settings are configured explicitly, never left to defaults.** For Telnyx, recording is turned off and conversation retention is turned off. That is the approved default behaviour (X2).
2. **No real customer call is authorized until the settings are proved.** Synthetic test calls are placed, and the provider's logs, privacy settings and retained data are inspected. This is pending. It is done in M1 testing and again before the first real call in M2.
3. **Tool traffic carries the minimum.** A request carries the menu items, references, and the pickup name and contact number an order needs (ER2). A response carries items, totals and references, and never repeats the customer's details, because the provider keeps response bodies. Neither ever carries a verification code, a private link, a credential or payment data.

**Voice evaluation.** The M1 evaluation of each candidate (plan I1) is pending, and needs separate authorization. Beside accuracy and latency, it includes:

- Authentication and binding of synchronous ordering operations, as above.
- The effective time limit on an operation, actual performance against it, and what the caller hears when an operation is slow or fails.
- The privacy check above.
- **For OpenAI, interruptions.** **Verified:** on attaching, "the sideband first replays events from the preceding 3 seconds", and events must be de-duplicated by their identifier. What happens to the call when the connection closes is **not stated**, so call continuity stays unverified. The tests cover: a short interruption; one longer than the replay period; duplicate events; an application instance being replaced; a deployment during a call; a lost result; and recovering the state of the order from the backend, which holds it. A Cloud Run instance can be stopped at any time (**Verified**), so these decide whether that candidate needs anything beyond the single service.
- Whether the AI is given a restaurant's menu at the start of a call, or looks items up as it goes. Either way, the price and availability the customer hears come from the ordering operations.

Latency is part of the evidence, so the development service is switched to always-on during voice testing, at about $1.75 a day.

## Payments in M3

```mermaid
sequenceDiagram
    participant Br as Customer's browser
    participant Be as Backend
    participant He as Helcim

    Br->>Be: Pay for this quote
    Be->>He: Start a checkout for this amount
    He-->>Be: Checkout token
    Be-->>Br: Checkout token
    Br->>He: Card details, in Helcim's own form
    He-->>Br: Result shown to the customer
    Br->>Be: Payment attempted
    Be->>He: What is the outcome of this payment
    He-->>Be: Verified outcome
    Be-->>Br: Order accepted, or the payment returned
```

- **Card details go from the browser to Helcim.** They never reach the backend (F2).
- **The browser's report is never trusted.** The backend asks Helcim for the outcome, and accepts the order only on a verified payment and a fresh eligibility check (F5).
- **A pending order and a payment reference exist before payment starts.** The call to Helcim is made outside any database transaction.

**Three periods, kept apart.**

| Period | Length | Meaning |
|---|---|---|
| The application's checkout | The payment form is removed at ten minutes. The checkout's own deadline is at most five minutes after that (F5) | After its deadline, this checkout can never become an order |
| Helcim's checkout token | **Verified:** it "expires after 60 minutes, or once the transaction is processed" | A payment could still complete at Helcim until then. Whether one can complete after our page stops showing the form is **not stated**, so it is assumed possible |
| Resolving an unknown outcome | No limit | A job keeps asking Helcim for as long as Helcim's token can be used. After that the daily comparison and a person remain. Nothing is assumed, and nothing is charged again |

- **A purchase that succeeds after the application's checkout has expired** enters the corrective payment workflow and is returned (F5). It never produces a kitchen order.
- **An unresolved outcome stays visible** under reconciliation until it is resolved (J8).
- The design is conservative where Helcim's documentation is silent (F15).

## Failure and recovery

| Case | Handling |
|---|---|
| An order is saved, and the response is lost | The retry returns the same order ("Ordering correctness") |
| Concurrent confirmations, or a superseded quote | One order. A superseded quote is refused |
| A menu, price or availability change during an order | See "Which side wins a race" |
| Duplicate provider notifications | A notification is recorded under the provider's own identifier in the same transaction as the work it causes. A second copy does nothing (F6) |
| A provider notification never arrives | None is treated as guaranteed. A delivery report is helpful only. A send the provider refuses stops further texts to that number, and is recorded as an opt-out once the provider's own opt-out list confirms it. Call durations for billing come from the provider's records |
| The restaurant loses its connection | Readiness lapses after 60 seconds and nothing more is accepted. The once-a-minute check alerts the owner once for that outage (ER3) |
| An accepted order is not acknowledged | The screen alerts from the data. The safety pause is enforced from the data. Jobs send the texts (C7) |
| The voice AI provider is unavailable | Ordering does not depend on it. Web ordering continues (E9), and in Staff-first the restaurant's telephone still rings (D3) |
| A text fails | A failure never blocks or cancels an order. The flag for staff is created from the failure (C9). It is not re-sent blindly |
| A payment outcome is unknown | See "Payments in M3" |

**Three kinds of database event, handled differently.**

| Event | What is lost | Handling |
|---|---|---|
| The application restarts | Nothing. The application keeps no state of its own | It reconnects and recovers outstanding work. Claims on interrupted jobs expire. A commit whose reply was lost is settled by its stable reference: the quote, or the operation's reference |
| Cloud SQL fails over to its standby | Nothing committed. **Verified:** writes reach both zones "before a transaction is reported as committed". Existing connections are closed, and the database is unavailable for about a minute | The application reconnects. Requests fail for that minute, and retries are safe. A transaction whose outcome is unclear is settled by its stable reference, and an outside effect caught in the middle follows the unknown-outcome rule |
| The database is restored to an earlier point in time | Everything recorded after that point. The outside world has moved on, and the database no longer knows it | The recovery hold, below |

**Restoring to an earlier point.** **Verified:** a point-in-time recovery "always creates a new instance". The original instance is kept isolated: the application is connected to one database only, and nothing writes to the original once the restored one is in use.

**Recovery hold.** The application is connected to a restored database only with the recovery hold switched on. The hold is part of the service's configuration. It is never a value stored in the database, because a restored database would not contain it. It is not a new component. While it is on:

- Automatic acceptance is suspended on every channel.
- No job with an outside effect runs: no text, payment correction, refund or reversal.
- Staff can still see existing orders. Phase 2D (decision S-21) replaced this: every device is revoked at a restore, and only a confirmed owner or the administrator, signed in again, can see orders until the restaurant reopens.

The LogicShades administrator, who is the founder during the pilot, reconciles the period between the restore point and the failure. Only the administrator is authorized to release the hold, and does so explicitly.

| The restored database may predate | Source used to reconcile |
|---|---|
| A successful payment | Helcim's transaction records. Each is matched to an order, or returned |
| A completed refund or reversal | Helcim's records. None is issued a second time. Phase 2D found that Helcim's documentation does not link a refund to its payment, so every older payment is refund-restricted until cleared (security design, section G) |
| A text already delivered | The provider's message records. None is re-sent |
| An accepted or completed order | The restaurant's own knowledge of what it received and prepared. Affected customers are contacted |
| A customer's withdrawn text consent | The provider's record of opt-outs, applied before any text is sent again. Consent granted in the gap is treated as not given |

The pilot procedure is one short written runbook, produced in 2D. Restoring a backup is already an exit criterion before the first real order (plan I2), and the runbook is exercised then.

## Logs and sensitive data

Three places keep logs, and each is treated separately. In all three, these are kept out: private tracking credentials, password-reset secrets, verification codes, sign-in credentials, telephone numbers, names and payment information.

| Where | How |
|---|---|
| Application logs | Logs are structured, with a fixed list of permitted fields: a request identifier, the restaurant, internal references, outcomes and timings. Request and response bodies are never written |
| Infrastructure request logs | **Verified:** Cloud Run writes a request log automatically, and it cannot be turned off from Cloud Run. The logged address includes "the path and the query portion", and the entry also holds the caller's IP address, browser identification and referring address. So no secret ever appears in a path or a query string. Load balancer request logging stays off |
| Provider logs | Tool traffic carries the minimum, and per-call values are passed in the request body or in the provider's encrypted form ("Voice AI and privacy"). Helcim receives only what a payment needs |

How each sensitive item travels:

| Item | Carried in |
|---|---|
| Private tracking link (E7) | The part of the address after `#`, which a browser never sends to a server. The page reads it and sends it in a request header |
| Verification code (E6) | A request body |
| Owner and administrator session | A cookie |
| Device credential | A cookie or a header |
| Per-call voice value | A request body or a header |
| Provider notifications | Fixed addresses, with signatures in headers |

**Other ways a private link could leak, checked.**

- The part after `#` is not sent in a request, and so cannot appear in a referring address.
- The tracking page loads no third-party scripts, which could otherwise read it.
- The page never copies it into an address that it requests.
- It remains in the customer's own browser history and in the text message, which the messaging provider and the carriers necessarily see. The link gives access to one order and nothing else (E7).

2D reviews the mechanism once more, sets the lifetime of a link, and decides how long infrastructure logs are kept, since they hold customers' IP addresses.

## Sign-in for owners and administrators

**Decided provisionally in Phase 2D** (A-9, decision S-1): Google Identity Platform, with sessions managed by LogicShades and an authenticator app as the only second factor. The design, and the checks it still depends on, are in the [security and operations design](../security/security-and-operations.md). What follows is the evaluation as it stood when Phase 2A closed, kept as the record. Google Identity Platform was then a preferred candidate. The owner prefers managed authentication if it materially reduces the workload. Whatever is chosen, these stay in LogicShades: restaurant permissions and roles, isolation, device credentials and pairing, authorization, sessions, the audit trail, and guest checkout, which stays account-free.

| | Google Identity Platform | Our own |
|---|---|---|
| Password storage | Google's | Ours: Argon2id at the parameters OWASP publishes |
| Password recovery | **Verified:** it sends reset and verification emails itself, and a custom sending domain can be set. Up to 10,000 reset emails a day | Needs an email service, which is a new outside service, or recovery by the administrator. See the requirements below |
| Second factor | **Verified:** texts and authenticator apps. The user's email must be verified first. Authenticator apps are switched on through the REST interface | Built by us, with recovery codes |
| Session management | Ours, if the backend issues its own session after checking Google's token once | Ours |
| Account revocation | Immediate for our own session. **Verified:** detecting a token revoked at Google needs "an extra network round trip" | Immediate |
| Password policy and attack protection | **Verified:** a configurable policy, and blocking of unusual activity. No figures are given | Ours to build (X5) |
| Rust integration | **Verified:** there is no SDK for Rust. A Google-signed token is checked against Google's published keys. Suitable Rust libraries are evaluated in 2D | Nothing outside |
| Frontend | Google's JavaScript library in the console only. Second-factor flows over the plain REST interface are **not stated** | Our own forms |
| Local development | **Verified:** an emulator exists, and supports the text second factor. Authenticator apps in the emulator are **not stated**. It sends no email | Nothing extra |
| Recurring and incidental charges | **Verified:** the first 50,000 monthly users are free. A second factor by text costs $0.01 a message in the US, after ten free a day. A charge for authenticator apps is **not stated**, so it is not described as free until verified | None, plus an email service if recovery is self-service |
| Provider outage | **Verified:** a 99.95% objective. New sign-ins depend on Google. Existing sessions of our own do not | Depends only on our application |
| Support workload | Recovery is self-service | Each recovery is handled by the administrator, unless an email service is added |
| Leaving | **Verified:** password hashes can be exported | Nothing to leave |

**If recovery is managed locally,** it requires: independent verification of the account owner; a recovery credential that expires and works once; a password chosen by the owner, never set for them; revocation of existing sessions; a notification to the owner; and an audit record.

**Why Identity Platform is preferred, subject to 2D.**

- **What it removes:** password storage, the recovery flow with its email service, and the second factor. These are the security-sensitive parts least worth building alone, and the second factor matters once owners can issue refunds in M3.
- **What it adds:** Google's library in the console, token checking in Rust without an SDK, and one more thing in local development.
- **How it would fit:** the browser signs in with Google, and the backend checks the token once and issues its own session. Requests then do not depend on Google, and disabling an account is ours to enforce. The order screen and guest checkout never touch it.

**Left for 2D, and settled there:**

- The second factor: authenticator apps, evaluated alongside texts and any other suitable option, with the published charge for each.
- Enrolling an authenticator app end to end, including in the emulator.
- The sending domain for emails, and where the reset link lands. A reset secret must not arrive in an address that our own infrastructure logs.
- How the owner authenticates individually for a sensitive action on a shared device (A2).
- What M1 needs, so that sign-in is built once.

The rest of the application depends only on an authenticated account, whichever way it was established. 2B and 2C therefore leave the storage of credentials and the sign-in operations themselves to 2D.

## Deployment and cost

**Changed on 2026-12-27.** This section describes the design approved on 2026-12-20: one image, behind one load balancer. [ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md) takes the web pages out of the image and releases them separately. The target, with its diagrams, is in the [development and deployment architecture](../infrastructure/development-and-deployment.md). The diagram and the costs below are left as they were approved on 2026-12-20. The current diagrams are in that document, and so is the recalculated cost, in its section 12.

```mermaid
flowchart LR
    U["Browsers"]
    PR["Providers"]
    GH["GitHub Actions"]
    subgraph GCP["Google Cloud, us-west1"]
        LB["Load balancer"]
        RUN["Cloud Run: one always-on instance"]
        SQL[("Cloud SQL: primary and standby")]
        SCH["Cloud Scheduler"]
        SM["Secret Manager"]
    end
    U --> LB
    PR -- "Notifications in" --> LB
    LB --> RUN
    RUN -- "Calls out" --> PR
    RUN --> SQL
    RUN --> SM
    SCH -- "Once a minute" --> RUN
    GH -- "Image, released by the founder" --> RUN
    GH -- "Migrations, run by the founder at release" --> SQL
```

- **One container image** holds the backend and the built web pages. From 2026-12-27 the target image holds the backend only. A deployment is one image and, when needed, one migration step before it. Migrations stay compatible with the running version, so a deployment needs no downtime.
- **Separate projects.** Development and production are separate Google Cloud projects, so that nothing in development can reach production data.

**Clarifications to A-10,** approved by the owner on 2026-12-20.

| Topic | Position |
|---|---|
| Region | **Approved:** us-west1, Oregon, as the initial region |
| Cloud SQL edition | **Approved:** Enterprise, with high availability, for production. It must be chosen explicitly. **Verified:** new instances of PostgreSQL 16 and later default to Enterprise Plus, which offers no machine as small as the pilot needs |
| PostgreSQL version | **Approved:** 18 |
| Projects | **Approved:** separate development and production projects |
| What Enterprise gives | **Verified:** a 99.95% availability agreement that excludes maintenance; maintenance downtime under 30 seconds; point-in-time recovery, with up to 7 days of logs |
| What Enterprise Plus would add | **Verified:** 99.99% including maintenance, maintenance under a second, up to 35 days of logs, a data cache. At 2 vCPU and 16 GiB with high availability it would cost about $369 a month. That size is an **assumption**: the smallest Enterprise Plus machine is not stated |
| Maintenance | The window is set outside ordering hours |
| Database connection | **Verified:** Cloud Run's built-in connection is encrypted and needs no network setup. It does not support IAM database authentication, so the database password is held in Secret Manager |
| Custom domain | The global load balancer. **Verified:** Google marks Cloud Run's own domain mapping as "not production-ready" |
| Scheduled call | One Cloud Scheduler job in each environment, authenticated |
| Deletion protection, the pipeline's route to the database, and whether the console has its own host name | Decided in 2D |

**The planning baseline stays at about $196 a month.** The calculation below matches the selected region and edition. **Verified** on 2026-12-20: with Oregon selected, Google's Cloud SQL price table shows the same rates as Iowa. Cloud Run prices us-west1 in its lower tier, and the load balancer's forwarding-rule price is global. A month is taken as 730 hours. Prices are rechecked before anything is provisioned.

| Item | Calculation | Monthly |
|---|---|---|
| Cloud Run, one always-on instance, 1 vCPU and 1 GiB | $0.000018 a vCPU-second and $0.000002 a GiB-second: $52.56, less the free allowance of $5.22 | $47.34 |
| Cloud SQL Enterprise, 1 vCPU and 3.75 GiB, high availability | 730 × ($0.0826 + 3.75 × $0.014) | $98.62 |
| Database storage and backups | As in commercial F4: $0.34 a GiB with high availability, $0.08 a GiB of backup | $9.45 |
| Load balancer | $0.025 an hour for the forwarding rule | $18.25 |
| Egress, secrets, registry, DNS and the domain | As in commercial F4, which also allowed for object storage. One bucket now holds Terraform state only (2D, decision S-11). The scheduled call is free | $5.60 |
| **Production** | | **$179** |
| Development environment | As in commercial F4 | $16.37 |
| **Total** | | **$196** |

**Free-allowance assumptions.** All are **Verified** as published, and all are counted once for a single billing account.

- Cloud Run: 240,000 vCPU-seconds and 450,000 GiB-seconds a month for an always-on instance, used by production. If it is not fully available, production costs up to $5.22 more. A separate allowance for request-billed services covers most of development.
- Cloud Scheduler: three jobs free. Two are used.
- Secret Manager: six secret versions free, then $0.06 each a month.
- Artifact Registry: 0.5 GiB free.
- Logging: the first 50 GiB a month for each project.
- Google's credit for new customers is not counted.

**Budgeted separately from the baseline.**

- Voice testing: about $1.75 a day while the development service is always-on.
- A temporary additional instance, during a deployment or a burst: about $0.07 an hour.

**Environments.**

| Environment | What it is | Monthly |
|---|---|---|
| Local development | The backend, the frontend build tool and PostgreSQL in a container on the founder's computer, with simulated providers | $0 |
| Development, in the cloud | The same application, billed by request, with a small shared-core database | About $16 |
| Production | As itemized | About $179 |

**Deferred until usage justifies it:** a second permanent instance; a content delivery network (**changed on 2026-12-27:** Firebase Hosting brings one for the web pages, by ADR-0006); a larger database; private networking for the database; tracing; a web application firewall beyond the application's own limits (X5) (**from 2026-12-27** one can be attached to the API's load balancer, and switching it on is decided with the first deployed environment); any separate process for voice.

Nothing is provisioned, and no expenditure is authorized. Provisioning needs separate authorization.

## Milestone progression

| | M1, internal demonstration | M2, operational pilot | M3, commercial MVP |
|---|---|---|---|
| Backend | The application, with isolation and minimal sign-in | Owner and device sign-in, restaurant management | Unchanged |
| Modules | Menu, pricing, ordering with saved quotes, a basic order screen, a voice adapter for testing | Consent and texts, callbacks, safeguards, usage, reports, administration | Payments and refunds |
| Jobs | The job table and runner, with simulated texts | Escalation texts, reminders, real texts, the quiet-screen check, usage notices | Checkout expiry, payment checks, reconciliation |
| Providers | Simulated texts and forwarding. A real voice candidate when authorized | Telephony, texts and voice for real | Helcim |
| Hosting | A development environment | Production, with high availability, backups and monitoring | Unchanged |
| Rework expected | | None in the foundation. M2 adds modules | None, given saved quotes and a single acceptance operation from M1 |

The parts of M1 that everything later depends on are isolation, the pricing calculation, quotes and acceptance, and the job table. They are designed first in 2B and 2C.

## Open verification items

All of these are pending. None has been performed. Each is assigned to the phase or milestone that must settle it, and none blocks Phase 2B.

| Item | Settled in |
|---|---|
| The locks or isolation level that enforce the race rules for acceptance | Settled in 2B: section 5 of the [data design](../database/domain-and-data-design.md). The interface side follows in 2C |
| Where a payment account belongs: restaurant or location | Settled in 2B: the location (D-24) |
| The representation of money | Settled in 2B: whole cents (D-5) |
| The tables and paths exempt from row-level security, with least access | Settled in 2B: five read-only functions (D-7). Runtime tests are pending |
| Telnyx: the documented time limit on a synchronous tool, re-read word for word | 2C, because the confirm operation is sized against it |
| Texts: that the outcome of a send can be looked up by our own reference | 2C, from documentation |
| Sign-in for owners and administrators (A-9), including the charge for an authenticator-app second factor and suitable Rust libraries | Decided provisionally in 2D. The charge is not stated by Google, and the libraries are chosen in implementation |
| Authentication of the scheduled call, in detail | Settled in 2D |
| The recovery runbook | Designed in 2D. Written out and drilled before the first real order |
| The lifetime of a private tracking link, and how long infrastructure logs are kept | Settled in 2D |
| Telnyx: where recordings are kept, whether tool request bodies are logged, the number of retries for voice notifications | 2D, from documentation. Otherwise the provider questions (plan J2) |
| Row-level security with SQLx and the connection pool, and the isolation tests | M1, first development step |
| The two-second polling interval and the five-second display objective, measured on the real device. From 2026-12-27 the objective is measured over the WebSocket, and again on the polling fallback | M1 |
| The order screen device while locked, hidden, muted, offline and reconnected | M1 device test (plan J2) |
| Voice: authentication and binding of synchronous ordering operations | M1 voice evaluation, when authorized |
| Voice: the effective time limit on an operation, actual performance, and what the caller hears | M1 voice evaluation, when authorized |
| Voice: OpenAI interruptions, replay, instance replacement and recovery | M1 voice evaluation, when authorized |
| Voice: the provider's privacy settings, proved with synthetic test calls | M1 testing, and again before the first real call in M2 |
| A rehearsed restore, using the runbook | Before the first real order (plan I2) |
| Helcim's undocumented behaviour (F15), including a payment completing after the form is removed | Before payment activation, M3 |
| Published prices for us-west1, rechecked | When provisioning is authorized |
| The smallest Enterprise Plus machine, for comparison only | Not needed unless the edition is reconsidered |

## Trade-offs and risks

| Trade-off or risk | Position |
|---|---|
| Row-level security adds discipline to every database operation | Accepted. Isolation failures are the defect the project can least afford |
| Polling is not instant | Accepted. Two seconds is expected to meet the objective, and is measured. From 2026-12-27 this applies to the fallback only |
| A single always-on instance | Accepted. Cloud Run replaces a failed instance, jobs wait in the database, and safety rules do not depend on jobs |
| A point-in-time restore loses recent records | Accepted, with the recovery hold. High availability makes a restore rare |
| One voice candidate needs a held connection | Open. Decided on evidence from the evaluation |
| Provider privacy defaults do not match X2 | Controlled by explicit configuration and a proof before real calls |
| Axum and SQLx are below version 1.0 | Accepted. Both are the mainstream choice |
| The foundation is over-built before the first order | Guarded by the build order: the first web order is step 2 (plan H2) |

## Sources

Read on 2026-12-20.

- Google Cloud: [Cloud Run pricing](https://cloud.google.com/run/pricing), [billing settings](https://docs.cloud.google.com/run/docs/configuring/billing-settings), [container contract](https://docs.cloud.google.com/run/docs/container-contract), [logging](https://docs.cloud.google.com/run/docs/logging), [WebSockets](https://docs.cloud.google.com/run/docs/triggering/websockets), [custom domains](https://docs.cloud.google.com/run/docs/mapping-custom-domains), [Cloud SQL pricing](https://cloud.google.com/sql/pricing), [Cloud SQL editions](https://docs.cloud.google.com/sql/docs/postgres/editions-intro), [connecting from Cloud Run](https://docs.cloud.google.com/sql/docs/postgres/connect-run), [high availability](https://docs.cloud.google.com/sql/docs/postgres/high-availability), [point-in-time recovery](https://docs.cloud.google.com/sql/docs/postgres/backup-recovery/pitr), [Cloud Scheduler authentication](https://docs.cloud.google.com/scheduler/docs/http-target-auth), [log entry format](https://docs.cloud.google.com/logging/docs/reference/v2/rest/v2/LogEntry), [network pricing](https://cloud.google.com/vpc/network-pricing), [Cloud Scheduler pricing](https://cloud.google.com/scheduler/pricing), [Secret Manager pricing](https://cloud.google.com/secret-manager/pricing), [Artifact Registry pricing](https://cloud.google.com/artifact-registry/pricing), [logging pricing](https://docs.cloud.google.com/stackdriver/pricing).
- Identity Platform: [pricing](https://cloud.google.com/identity-platform/pricing), [authenticator apps](https://docs.cloud.google.com/identity-platform/docs/admin/enabling-totp-mfa), [second factor on the web](https://docs.cloud.google.com/identity-platform/docs/web/mfa), [password policy](https://docs.cloud.google.com/identity-platform/docs/password-policy), [REST interface](https://docs.cloud.google.com/identity-platform/docs/use-rest-api), [verifying tokens](https://firebase.google.com/docs/auth/admin/verify-id-tokens), [sessions](https://firebase.google.com/docs/auth/admin/manage-sessions), [custom email domain](https://firebase.google.com/docs/auth/email-custom-domain), [emulator](https://firebase.google.com/docs/emulator-suite/connect_auth), [limits](https://firebase.google.com/docs/auth/limits), [export](https://firebase.google.com/docs/auth/import-export-users-cli).
- Telnyx: [create an assistant](https://developers.telnyx.com/api-reference/assistants/create-an-assistant.md), [voice assistant](https://developers.telnyx.com/docs/inference/ai-assistants/no-code-voice-assistant.md), [dynamic variables](https://developers.telnyx.com/docs/inference/ai-assistants/dynamic-variables.md), [per-caller credentials](https://developers.telnyx.com/docs/inference/ai-assistants/per-caller-credentials.md), [asynchronous tools](https://developers.telnyx.com/docs/inference/ai-assistants/async-tools.md), [delete a conversation](https://developers.telnyx.com/api-reference/conversations/delete-a-conversation.md), [data residency and retention](https://developers.telnyx.com/docs/inference/data-residency), [preset webhook parameters](https://developers.telnyx.com/docs/inference/ai-assistants/preset-webhook-parameters), [configuration walk-through](https://support.telnyx.com/en/articles/12232444-comprehensive-ai-assistants-configuration-walk-through), [voice webhooks](https://developers.telnyx.com/docs/voice/programmable-voice/voice-api-webhooks.md), [receiving webhooks](https://developers.telnyx.com/docs/messaging/messages/receiving-webhooks.md).
- OpenAI: [telephony and SIP](https://developers.openai.com/api/docs/guides/voice-sip), [server controls](https://developers.openai.com/api/docs/guides/voice-server-controls?api=live), [delegation](https://developers.openai.com/api/docs/guides/live-delegation), [conversations](https://developers.openai.com/api/docs/guides/live-conversations), [webhooks](https://developers.openai.com/api/docs/guides/webhooks).
- Helcim: [starting a checkout](https://devdocs.helcim.com/docs/initialize-helcimpayjs).
- Tools: [Axum](https://github.com/tokio-rs/axum), [SQLx](https://github.com/launchbadge/sqlx), [SQLx checked queries](https://docs.rs/sqlx/latest/sqlx/macro.query.html), [PostgreSQL transaction isolation](https://www.postgresql.org/docs/18/transaction-iso.html), [browser timer throttling](https://developer.mozilla.org/en-US/docs/Web/API/Page_Visibility_API), [dbmate](https://github.com/amacneil/dbmate), [Vite](https://vite.dev/guide/), [PostgreSQL row security](https://www.postgresql.org/docs/current/ddl-rowsecurity.html), [OWASP password storage](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html).
