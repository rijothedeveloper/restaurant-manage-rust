# ADR-0001: One Rust application, one PostgreSQL database, one web codebase

- Date: 2026-12-20
- Status: Accepted
- Owner approval: Approved by the owner on 2026-12-20 (decisions A-2, A-3, A-4, A-8 and A-13)
- Supersedes: None
- Superseded by: In part, by [ADR-0006](0006-independently-deployable-frontend-and-backend.md), on 2026-12-27: where the web pages are built into and served from. Every other decision here stands

## Context

LogicShades is built and operated by one founder. An AI coding agent writes the code, and one architect reviews it. Every ordering channel must share one set of rules for menus, prices, tax and orders, and the AI must never decide any of them. The proposed baseline listed a separate Python service for AI work.

## Decision drivers

- One person must be able to build, deploy, monitor and debug the whole system.
- A business rule must live in exactly one place.
- Financial and isolation correctness depend on exactly which SQL runs.
- Low running cost.

## Alternatives considered

- **Several services, split by area or by channel.** Rejected: more to deploy and monitor, and rules could drift between services. Nothing in M1 to M3 needs independent scaling.
- **A separate Python service for AI.** Rejected for M1 to M3: both voice candidates run the conversation on the provider's side and reach us over HTTPS or a WebSocket, which Rust handles. A second service would add a deployment, a language in production, a network hop before every ordering operation, and about $53 a month.
- **Actix Web, or a full-stack Rust framework.** Capable. Axum is the framework most Rust libraries and examples assume, and adds little of its own.
- **Diesel or SeaORM.** Rejected in favour of SQL written by hand and checked at build time, so that the SQL reviewed is the SQL that runs.
- **Three frontend applications, or a separately hosted frontend.** Rejected: more builds and deployments, and cross-site sign-in configuration, for no requirement.

## Decision

- **One backend, a modular monolith in Rust,** deployed as a single service. Business logic sits in modules that contain no HTTP and no provider code. A thin outer layer holds the web interface, the provider adapters and the job runner. Modules call each other in-process.
- **Libraries:** Axum on Tokio, SQLx with hand-written SQL, and Serde. Queries are written with SQLx's checked macros, which are the only ones checked against the schema at build time. The pipeline verifies the stored query metadata against a freshly migrated database.
- **One PostgreSQL database,** version 18. dbmate remains the only way the schema changes.
- **One React and TypeScript codebase,** built with Vite as three entry points: the customer ordering page, the order screen and the console. The built files ship in the backend's container and are served by it.
  - Note, 2026-12-27: [ADR-0006](0006-independently-deployable-frontend-and-backend.md) replaces that last sentence. The frontend and the backend are released independently, and in production the pages are served by Firebase Hosting. The backend still serves the built pages locally. The one codebase and its entry points stand.
- **No separately deployed Python service for M1 to M3.** Rust owns all authoritative business logic and transactional operations. Python may be introduced for specialized AI work or offline evaluation when a demonstrated technical need justifies it and the owner approves it.
- Rust, PostgreSQL, React and TypeScript are confirmed.

## Consequences and tradeoffs

- One image to deploy, one address, and no cross-service failure modes.
- More SQL is written by hand than with an ORM, and the build needs query metadata kept current.
- All modules are deployed together, so a fault in one can take the others down.
- The module boundaries keep menus, pricing, tax, orders and payments free of channel assumptions, which is what a future native POS would reuse. Nothing else is built for it.

## Risks

- Axum and SQLx are below version 1.0. An upgrade with breaking changes will come, at a time of our choosing.
- Module boundaries inside one codebase hold only if reviews enforce them.
- **Revisit when** measurement shows a module needs to scale or deploy separately, when the custom speech pipeline is taken up as a cost reduction, or when a needed AI library exists only for Python.

## Related documents

- [System architecture](../architecture/system-architecture.md)
- [MVP scope and delivery plan](../product/mvp-scope-and-delivery-plan.md), sections C2 and J4
- `AGENTS.md`, "Technology direction" and "Architecture boundaries"
