# ADR-0006: Independently deployable frontend and backend, in one repository

- Date: 2026-12-27
- Status: Accepted
- Owner approval: Approved by the owner on 2026-12-27, as the target architecture, with the routing, cookie, release-control and infrastructure decisions the owner made the same day after the independent review. Nothing is built, provisioned or deployed
- Supersedes: ADR-0001 in part: where the web pages are built into and served from. ADR-0004 in part: what the container image holds, and what the load balancer is the entry for. ADR-0003 in part: short polling as the order screen's primary means of updates. Every other decision of the three stands
- Superseded by: None

## Context

ADR-0001 put the built web pages inside the backend's container, served by the backend, and rejected a separately hosted frontend "for no requirement". ADR-0004 followed with one image behind one load balancer. M1-04 built that, for local use.

On 2026-12-27 the owner set an engineering principle for LogicShades and, under it, a requirement that did not exist before: the frontend and the backend must be released and rolled back independently. The principle is in the [system architecture](../architecture/system-architecture.md), "Engineering principles". Nothing is deployed and no cloud service exists, so this changes a design, not a running system.

## Decision drivers

- A fault or a rollback in one application must not force a release of the other.
- A frontend change must not rebuild the backend, and the reverse.
- The backend must not be reachable from the internet except through an entry that can protect it. This is the security design's existing rule, and the owner kept it.
- The backend's production image holds only what the API needs: no Node.js and no frontend build.
- Engineering standards are not lowered because the team is one person today. Team size affects the order of work and the estimates only.
- Proven technology and justified simplicity. No new moving part without a requirement.

## Alternatives considered

- **Keep one image that serves the pages** (ADR-0001 as it stood). The simplest: one release, one address, no hosting platform. Not chosen, because every frontend change is then a backend release, and the two cannot be rolled back apart.
- **Firebase Hosting rewriting API requests to Cloud Run, on one host.** The simplest way to keep one origin. Rejected by the owner on 2026-12-27: Google's documentation states that it requires the backend to accept requests from the internet directly, which the security design forbids. It would also have limited every browser credential to one cookie name, limited a request to 60 seconds, and left no trustworthy caller address.
- **One host on the load balancer, with the static files behind it.** It keeps one origin and a closed backend. Not chosen: Google documents no way to put Firebase Hosting behind a load balancer, and its documented static origin is a storage bucket with no single-page fallback.
- **Separate repositories.** Rejected: the API's examples, the migrations and the two applications are reviewed and tested together, and one repository keeps the combined check.
- **Microservices, an API gateway, Kubernetes.** Rejected: nothing requires them. The backend stays one modular monolith.

## Decision

1. **Two applications, one repository.** `frontend/` is the React, TypeScript and Vite application. `backend/` is the Rust and Axum application. Each has its own dependencies, build, tests, release and rollback. `db/`, `dev/`, `docs/`, `tasks/` and the root `Makefile` stay where they are. Nothing is moved.
2. **The backend stays a modular monolith** on Cloud Run, with PostgreSQL on Cloud SQL, SQLx and dbmate. In production it is an API application: versioned REST JSON, the health and operational endpoints, and any later protocol a requirement justifies. It serves no frontend file and needs no Node.js.
3. **The frontend is served in production by Firebase Hosting** and its CDN, as static files only. Firebase Hosting's own rewrites to Cloud Run are not used for API traffic.
4. **The API has its own host name,** on a global external Application Load Balancer, with a serverless NEG to Cloud Run. Cloud Run's ingress is restricted, so a request sent to the backend directly from the internet is refused. Cloud Armor can be attached there. The host names `order.logicshades.us` and `api.logicshades.us` are illustrations, and no DNS change is authorized.
5. **The page addresses the API by a relative `/api/` address locally,** through Vite's proxy or the backend itself, **and by an API origin read from the environment's configuration in production.** The API's paths and contracts are the same in every environment. This replaces the earlier instruction of the same day that addresses be relative everywhere.
   - Amended on 2026-12-27, later the same day: the page calls the API directly in local development as well, at `http://127.0.0.1:8080` from the page on `http://127.0.0.1:5173`, so that local development uses the same cross-origin model as production. One function in the frontend resolves the API's origin. Only the built page served by the backend, under `make run`, keeps its own origin.
6. **Sessions keep purpose-specific cookies.** They are host-only, secure, unreadable by the page and same-site, with an exact allowlist of origins, explicit credentialed requests and the existing forged-request checks. A cookie's name or path is never an authorization boundary.
7. **An unknown address on the web host is answered by the hosting platform's 404 page,** with the security headers and the page's own not-found wording. API errors stay the backend's.
8. **Locally the two run independently too.** Vite's development server on `127.0.0.1:5173` proxies `/api/` to the backend on `127.0.0.1:8080`, with PostgreSQL in Docker, through `make dev-frontend`, `make dev-backend` and `make dev`. `make run`, which serves the built page from the backend, and `make check`, the complete gate, are kept. This replaces the deferral of `make dev` of 2026-12-24.
   - Amended on 2026-12-27, later the same day: the development server does not proxy the API, or an application WebSocket. The backend owns the cross-origin policy, and locally allows exactly the page's origin. The development server's own cross-origin setting stays off. Vite keeps only its socket for hot module replacement.
   - Amended on 2026-12-28: locally the page and the API are served over HTTPS that the browser trusts, on host names of their own, `https://order.logicshades.test:5173` and `https://api.logicshades.test:8080`, both resolving to the loopback address only. The reason is evidence: the approved session cookie, with the `__Host-` prefix and `Secure`, was not returned by Safari over `http://127.0.0.1`, and Chrome sent it to both ports. Two host names under one site give locally the cookie separation and the same-site behaviour that production has. The shipped backend gains no TLS: Cloud Run ends it, and the container must not. Locally a development-only program ends TLS for the backend, and the shipped program is unchanged. Task [M1-25](../../tasks/M1-25-trusted-local-https-and-development-domains.md), approved by the owner on 2026-12-28, holds the design, and nothing is built.
9. **Both applications are released under decision S-12.** Each has its own pipeline, builds one immutable artifact, and is promoted to production by the founder without being rebuilt, with the commit and the artifact's digest recorded, a smoke test after, and its own rollback.
10. **Terraform is the standard for infrastructure.** Every cloud resource it supports is defined in version-controlled configuration, with a separate state for each environment, a remote state that locks, reviewed plans, drift detection, the owner's approval for production, and no secret value in configuration or in Git.
11. **A WebSocket carrying JSON is the primary means of live updates for the kitchen order screen,** from its first implementation in M1-13. REST and JSON carry everything a customer or a member of staff asks for or does, the screen's first load, and recovery after a disconnection. Polling remains only as a temporary fallback, when a WebSocket cannot be held and ordinary requests still work. PostgreSQL stays the authority: an order is committed before any notice of it exists, and no message decides whether an order is accepted or acknowledged. This is subject to the feasibility checks of M1-20, and a genuine blocker goes back to the owner before the decision changes.

The detail, with the diagrams, the routing, the request rules between the two hosts, the release controls, the compatibility rules, the infrastructure rules, the real-time design and the cost, is in one place: [development and deployment architecture](../infrastructure/development-and-deployment.md).

## Rationale

Independent release and rollback is the requirement. A static host with versioned releases gives it to the frontend, and Cloud Run's revisions already give it to the backend. A dedicated API host behind the load balancer is the route Google documents for a backend that must stay closed, and it keeps what the security design already relied on: a caller's address the backend can trust, a place for a managed firewall, and no hosting platform's limits on an API request. It is also the address that a later mobile application, a POS or an approved third party would use. Keeping the monolith and the single repository keeps one place for each business rule and one combined check.

## Consequences and tradeoffs

- Two releases to make, verify and roll back, where there was one. Compatibility between them is a rule, not a property of the image: the API only grows within a version, the backend is released first, and an older page must keep working.
- **Two origins.** A browser applies its cross-origin rules to every API call. The backend must answer requests from an exact list of origins, including the preliminary OPTIONS request, which changes one rule M1-18 built. The page's content policy gains one permitted connection. Local development has the same two origins from 2026-12-27, so these rules are exercised there every day, and M1-19 builds them first. The rule M1-18 built is amended narrowly, by the owner's direction.
- The web host and the API host must be the same site, so each cloud environment needs host names of its own, and a session cannot work on a hosting platform's default address.
- The build names no environment, so that one build can be promoted. The page reads its API origin when it starts.
- A page's addresses and its content policy exist in two places: the backend's file routes, for local use, and the hosting configuration. A check keeps them equal.
- Firebase is a further service to operate. Adding it to a Google Cloud project cannot be undone.
- A content delivery network arrives now, where the system architecture had deferred one until usage justified it.
- **A held connection for each screen.** ADR-0003 rejected WebSockets because a connection is cut at the request limit and instances do not share connections. Both remain true, and are designed for: every screen reconnects and reads the state again, and a change reaches every instance through PostgreSQL's own notifications, with no new service. One library is added, the web framework's WebSocket feature, which the owner approves when M1-13 is reviewed.

## Security implications

- The security design's rule that the backend is reachable only through the load balancer stands, and is now a stated requirement of this architecture.
- The content policy and the no-framing header that the backend sets on the page today are set by the hosting platform, on every address it serves, with one addition for the API origin.
- Cookies are host-only on the API host. The console's API needs a host name of its own, so that an owner's session is never sent with an ordering page's calls (S-15).
- The backend trusts one source for a caller's address: the entry the load balancer appends. When a firewall policy is on, a limit by address is enforced at the load balancer for all instances, with the backend's own limiter as a second layer. Whether one is on from the first release is decided in M1-21.
- The scheduled call is authenticated and does not pass through the public entry. Internal-only addresses are refused before the backend and still checked by it.
- A WebSocket is authenticated and its origin checked by the backend when it is opened, because a browser applies no cross-origin rule to one and a firewall sees only its first request. It is bound on the server to one location, and closed when its credential ends.
- Tenant isolation, authorization, secret handling and the database's reachability do not change.

## Operational implications

- Production releases stay with the founder, for both applications.
- Infrastructure changes are Terraform plans, reviewed before they are applied.
- The operating cost is recalculated in the deployment document. It replaces ADR-0004's baseline as the planning figure when the owner accepts it.
- No workflow, configuration, container file, Terraform file or cloud resource is created by this record.

## Migration from local combined serving

Nothing is removed. The backend's serving of built files, the setting `FRONTEND_DIR`, `make run` and the tests of M1-04 remain, for the local environment and for checking the built page. The application already starts without those files and answers them 404, which is what the production image will do. The production side is added by task M1-21, when the owner approves it and authorizes provisioning.

## Independent deployment and rollback

A Hosting rollback releases an earlier version of the files. A Cloud Run rollback moves traffic to an earlier revision. Neither is tied to the other. A database migration is not rolled back: code can be, because migrations only add.

## Open points

None reopens a decision above. Each is listed in the deployment document, section 10, with the task or the person that settles it, and the list there is the complete one: the feasibility of the WebSocket design on Cloud Run; how a change is distributed to every instance; the development commands on Linux; the name of the environment before production; the change to M1-18's OPTIONS rule; how the page reads its API origin; whether a firewall policy is on from the first release; the host names; the console's API host; a cookie prefix on the loopback address; checking a revision before it takes traffic; and where the frontend's artifact is kept.

## Risks

- Cross-origin behaviour is exercised locally from 2026-12-27, over plain HTTP. What depends on HTTPS and on real host names is not: secure cookies, the secure-transport header, a secure WebSocket, and two hosts counted as one site. A mistake there would appear first in a deployed environment. The prototype, M1-20, exists to find it earlier.
- Several points are not stated in the providers' documentation and are proved in the prototype before they are relied on.
- Two release procedures and an infrastructure tool, run by one person, are more to get wrong than one release.
- A held connection adds ways to fail that a request does not have: a connection that looks open and is not, a burst of reconnections after a release, and a notice missed by a listener. The design treats every notice as a hint and every read as the truth, so each of these costs seconds and never an order. The prototype tests them.
- **Revisit when** the prototype disproves an assumption this rests on; when Firebase Hosting's limits or price no longer fit; or when a requirement appears that the single backend service cannot meet.

## Related documents

- [Development and deployment architecture](../infrastructure/development-and-deployment.md), the canonical description
- [System architecture](../architecture/system-architecture.md), "Engineering principles" and "Deployment and cost"
- [Security and operations](../security/security-and-operations.md), sections B, E and I
- [ADR-0001](0001-one-rust-application-one-postgresql-database.md), [ADR-0003](0003-background-jobs-in-postgresql-and-short-polling.md), [ADR-0004](0004-hosting-on-google-cloud.md). ADR-0003 carries dated notes of what this record replaces in it
- Tasks M1-19, approved on 2026-12-27, and M1-20 and M1-21, both Draft
- `AGENTS.md`, "Technology direction"
