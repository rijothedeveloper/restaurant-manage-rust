# M1-21: First deployed environment

Status: Draft. Awaiting the owner's approval. Not authorized for implementation. Created on 2026-12-27 by the owner's direction, with ADR-0006. It is an outline of scope and acceptance, to be completed and independently reviewed after M1-20 reports, and it may then be split: it holds backend code, infrastructure and two pipelines. It needs the owner's separate authorization to provision cloud resources and to spend, which is not given.

| | |
|---|---|
| Depends on | M1-20, reported and accepted. The order screen's WebSocket is released to a deployed environment only after M1-20's WebSocket checks have succeeded (owner, 2026-12-27). M1-07, for the scheduled path, whose token this task checks: if M1-07 is not yet built, that item waits for it. The owner's authorization to provision. The owner's host names for the environment. It also takes the points already queued for the first deployed environment, listed under "Scope". It does not block M1-05 to M1-19, and M1's local exit criteria do not depend on it (P-1) |
| Owner's decisions | Decided on 2026-12-27 ([ADR-0006](../docs/adr/0006-independently-deployable-frontend-and-backend.md)): the architecture, the release controls and Terraform. Still the owner's: answering a permitted OPTIONS request, which changes a rule M1-18 built; whether a Cloud Armor policy is on from the first release; and the name of this environment |
| Checkpoint | To be set when the task is completed for approval: the owner loads the menu page from the deployed web host |
| Branch | `task/M1-21-first-deployed-environment` |
| Estimate | A planning figure until M1-20 reports: founder 30 to 45 hours, Codex 12 to 20 hours. Outside M1's totals. The delivery plan allowed 22 founder hours for deployment before any of this was designed |

## Objective

Build the development environment in the cloud as the approved architecture describes it, so that the frontend and the backend are each released, verified and rolled back by themselves, with production later promoted from the same artifacts. Nothing here creates the production environment.

## References

- [Development and deployment architecture](../docs/infrastructure/development-and-deployment.md), the whole document
- [Security and operations](../docs/security/security-and-operations.md), sections B, E, F, G, H and I, and decisions S-11 and S-12
- [ADR-0004](../docs/adr/0004-hosting-on-google-cloud.md), [ADR-0006](../docs/adr/0006-independently-deployable-frontend-and-backend.md)
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 8, "Deferred verification"

## Scope

**Infrastructure, by Terraform,** with a plan the founder reviews before it is applied, and a plan that shows no change afterwards. The development project's services and permissions; the Cloud Run service with restricted ingress and its own service account; Cloud SQL for PostgreSQL 18; the global external Application Load Balancer with its certificate, its serverless NEG and a Cloud Armor policy that can be switched on; Secret Manager's containers; the scheduler's job with its own service account; the registries; the Hosting site. A separate state for the environment, in the approved bucket, with locking. What Terraform cannot manage is listed, with how it is managed.

**The backend, as an API application.**

- A container image that holds the backend only: no frontend file and no Node.js.
- A second supported value of `APP_ENV`, with listening beyond loopback only under it.
- Answers to requests from an exact allowlist of origins, by caller group, including the preliminary OPTIONS request. This changes M1-18's rule for OPTIONS, and needs the owner's decision before it is built.
- `Cache-Control: no-store` on every answer, `/health` included.
- The caller's address taken from the entry the load balancer appends, and from nothing else.
- The scheduled call's signed token, checked, once M1-07 has built the scheduled path.
- For the order screen's WebSocket, once M1-13 has built it: a secure WebSocket through the load balancer; the service's request limit set to 60 minutes, where the default is 5; the service's concurrency setting and its ceilings on connections; connections closed when an instance is told to stop; one listening database connection for each instance beside the pool; and a measure of connected devices that the founder can see.
- The secure-transport header.
- The points already queued: the limiter's behaviour on two instances and when its table is full; the proof of restaurant isolation on Cloud SQL itself (data design, D-7); the mislabelled reason when PostgreSQL ends a session during the health read; and the removal of the hidden SQLx transaction constructor, which must be done before production.

**The frontend, as a static site.**

- One build that names no environment. The page reads its API origin when it starts, from the environment's configuration, and uses relative addresses when there is none, as locally.
- The hosting configuration: the page's addresses by explicit rule, no catch-all, the custom 404 page, the security headers on every address, and the caching rules.
- A check that the page's addresses, the public code's form and the content policy agree between the backend and the hosting configuration.

**Releases.** The two pipelines of the deployment document's section 6, with the artifact stores, the promotion without rebuilding, the records, the smoke tests and the two rollbacks. Production's own release is exercised only as a procedure, against this environment.

## Out of scope

- The production environment, any real restaurant's data, and any real provider account.
- Sessions, carts and orders beyond what M1's merged tasks provide when this is built.
- The console and its host names (M2).
- A second region, private networking for the database, tracing.
- Any change to an approved API contract other than the OPTIONS rule named above.

## Database changes

None expected. The existing migrations are applied by dbmate under the migration role.

## Interface

No new address. Two additions to every answer: the cross-origin headers for an allowed origin, and `no-store`. One changed rule: a permitted preliminary OPTIONS request is answered. Each is added to the interface design when approved.

## Acceptance criteria

To be made exact after M1-20. At the least:

1. Each application is released, verified and rolled back without touching the other.
2. The image holds no Node.js and no frontend file, and the backend starts and reports healthy without them.
3. A request sent directly to the service's own address from the internet is refused.
4. A page, a file, the root, `/index.html` and the 404 page are fetched through the web host, each with the content policy and the no-framing header at their exact values.
5. The menu page loads from the web host and reads the profile and the menu from the API host, with no console message.
6. A request from an origin not on the allowlist gets no cross-origin headers, a credentialed changing call without an allowed origin is refused, a read that sends no origin is answered as today, and no answer ever carries a wildcard.
7. A forged forwarding header does not move a limit's count. With a firewall policy on, a limit by address holds across two instances. Without one, the task states what each instance's own limit then allows.
8. A 404 from the API is not stored anywhere.
9. `/internal/` is refused before the backend, by the mechanism M1-20 proved, and the scheduled call succeeds only with a valid token.
10. Every earlier test still passes locally, with no assertion changed except those the OPTIONS decision names.
11. The page's addresses, the public code's form and the content policy agree between the two places that hold them, by a check that fails when they differ.
12. No release to production is possible from automation. A release is made from a stored artifact whose digest or checksum is recorded with its commit.
13. Terraform shows no change on a second plan, and its state holds no secret value.
14. Restaurant isolation is proved on Cloud SQL as the application's role.
15. The cost of the environment for its first month is compared with the estimate.
16. Where the order screen's WebSocket exists: a screen reconnects by itself after a release and after an instance stops, misses no order, and shows that it was disconnected. A connection from another origin, or without a valid device credential, is refused.

## Failure scenarios

At the least: a release whose smoke test fails is rolled back and leaves the previous one serving; a frontend released before the backend it needs is refused by the order of the procedure; a migration that would not be compatible with the running version is stopped before it is applied; the database is unavailable and the API answers 503 through the load balancer, readable by the page; a host is missing from the allowlist and the page shows its error state, not a blank screen.

## Required tests

Automated tests, run locally, for everything in the backend that this adds: the allowlist, the preliminary request, `no-store`, the caller's address and the new environment value. Recorded checks, in the environment, for everything that only a deployed system can show.

## Verification

`make check` locally, then the acceptance criteria in the environment, with the exact commands and their real output, redacted.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full, with the environment's checks added.
