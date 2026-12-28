# M1-20: Production architecture prototype

Status: Draft. Awaiting the owner's approval. Not authorized for implementation. Created on 2026-12-27 by the owner's direction, with ADR-0006. It needs the owner's separate authorization to provision cloud resources and to spend, which is not given.

| | |
|---|---|
| Depends on | The owner's authorization to provision. Nothing in the repository. It does not depend on M1-05 to M1-19, and nothing in M1's local work depends on it |
| Owner's decisions | Decided on 2026-12-27 ([ADR-0006](../docs/adr/0006-independently-deployable-frontend-and-backend.md)): the architecture this proves. The conflict between Firebase Hosting's own rewrites and a closed backend is already established from Google's documentation, and is not tested again |
| Checkpoint | None. Its report is read by the owner before M1-21 is approved |
| Branch | None. It changes nothing in the repository |
| Estimate | Founder 8 to 10 hours. Codex 5 to 7 hours, with the WebSocket checks added on 2026-12-27. A few dollars of cloud use, for a few days. Outside M1's totals |

## Objective

Prove, in a disposable project and before anything is built for deployment, that the approved production architecture behaves as the documents assume: a static site on Firebase Hosting, and an API on its own host name behind a global external Application Load Balancer, a serverless NEG and a Cloud Run service whose ingress is restricted. Find what the providers' documentation leaves unstated, so that M1-21 builds on evidence.

## References

- [Development and deployment architecture](../docs/infrastructure/development-and-deployment.md), sections 3 to 7, 10 and 13
- [Security and operations](../docs/security/security-and-operations.md), sections B, E and I
- [Interface design](../docs/api/interface-design.md), section 1

## Scope

- **A disposable Google Cloud project,** made for this and deleted afterwards, because adding Firebase to a project cannot be undone. Not the development project and not production.
- **A stand-in for the backend:** a small program made for the prototype, kept outside the repository, that answers a few addresses as the real API does: a public read, a call that needs a cookie and a required header, `/health`, and an address that reports the headers and the peer address it received. It holds no LogicShades code, data, secret or customer detail.
- **A stand-in for the frontend:** one static page that calls those addresses from its own origin.
- **Host names** on a domain the owner provides for the test, with the web host and the API host on one registrable domain. No change is made to any domain without the owner's authorization for that domain.
- **Created by Terraform where it supports the resource,** so that the prototype also shows what must be managed another way.

## What it must verify

Each has an expected result. A result that differs is reported and does not stop the others.

| # | Check | Expected |
|---|---|---|
| 1 | Restricted ingress | With ingress "Internal and Cloud Load Balancing", the service answers through the load balancer |
| 2 | Direct access | A request to the service's own `run.app` address from the internet is refused, on the plain address and on a revision's tagged address |
| 3 | Browser to API | A page on the web host reads the public address and gets the answer, with the backend's status, body and headers unchanged, `X-Request-Id` included |
| 4 | Cross-origin rules | With an exact allowlist: the allowed origin succeeds; another origin and the site's default `web.app` address get no cross-origin headers; a read that sends no origin, as an uptime check or a provider does, is answered with none; a credentialed changing call without an allowed origin is refused; the preliminary OPTIONS request is answered for the allowed origin and not for others; no wildcard is ever sent. A 404, a 429 and a 503 from the backend are readable by the page as such, and an error the load balancer returns for itself is seen as a failed request. How often a browser repeats the preliminary request is measured, with the permission's lifetime stated and without it |
| 5 | Cookies | A host-only, secure, same-site cookie that the page cannot read, set by the API host, is sent on the page's credentialed calls and on no call from another site. A call from a sibling host of the same site does carry it, and is refused by the allowlist and the required header. The `__Host-` prefix is accepted. The same is tried on the loopback address over plain HTTP, in the browsers the owner names |
| 6 | Forged requests | A changing call without the required header, or from another origin, is refused. A form posted from another site carries no cookie |
| 7 | The caller's address | The entry before the last in `X-Forwarded-For` is the caller's real address. Entries a caller adds appear before it and do not displace it. No request reaches the backend without the load balancer's entries, except the scheduler's |
| 8 | Rate limiting | A Cloud Armor rate rule by caller address limits a caller across two instances of the service, and a forged forwarding header does not evade it. What the Standard tier includes is recorded |
| 9 | Security headers | The web host sends the content policy, with the API origin as its one permitted connection, and the no-framing header, on a page, a file, the root, `/index.html` and its 404 page. The secure-transport header is sent on the custom domain, and plain HTTP is redirected |
| 10 | Caching | The API's answers are not stored by the load balancer or the browser when marked `no-store`. A changed static file is served after a release |
| 11 | Health | `/health` is read through the API host by an uptime check. A way is found to check a new revision before it takes traffic |
| 12 | Independent rollback | The static site is rolled back without touching the service, and the service is rolled back without touching the site. Neither is tied to the other |
| 13 | The scheduled call | Cloud Scheduler, with a service account of its own, reaches the service directly with a signed token, and an unauthenticated call to the same address from the internet is refused. With traffic split between two revisions, the call follows the same split as the load balancer |
| 14 | Internal-only addresses | An address under `/internal/` is refused before the backend, shown both with a Cloud Armor policy and with the load balancer's routing alone |
| 15 | A held connection | A request longer than 60 seconds, and a WebSocket, pass through the load balancer |
| 16 | The page's API origin | One built page, released unchanged to two sites, reads a different API origin on each, under the production content policy, with each site's hosting configuration generated from one template |
| 17 | Releases and audit | A Hosting release made from a stored archive serves files whose checksums match it. Whether the release appears in the project's audit log is recorded |
| 18 | Terraform | Which of the resources used are in the stable provider, which only in the beta provider, and which had to be made another way |
| 19 | What it cost | The charges for the days it ran, by service |
| 20 | A WebSocket through the load balancer | A page on the web host opens a secure WebSocket to the API host, with the cookie sent and the origin checked by the stand-in, under the production content policy. One from another origin, one that names no origin and one without the cookie are refused by the stand-in when the connection is opened |
| 21 | How long it lasts | When and how a connection is closed at the request limit, by Cloud Run and by the load balancer, and what the client sees. A client that reconnects with a growing delay and a random part recovers |
| 22 | Several instances | With two instances, a change made on one reaches a WebSocket held by the other, through PostgreSQL's notifications on a Cloud SQL instance made for the test, and through a timed check when a notification is withheld on purpose, and after the listening connection is dropped on purpose |
| 23 | A release and a stop | After traffic moves to a new revision, what happens to connections on the old one, and when. A stopping instance closes its connections inside its ten seconds |
| 24 | Reconnecting together | A hundred simulated screens that all lose their connection at once reconnect without a failure, and the spread of their return is recorded |
| 25 | Limits and firewall | A connection ceiling set in the stand-in holds. Whether a Cloud Armor rule can refuse a connection, and how a rate rule counts one, is recorded. Messages after the first request are not examined by it |
| 26 | Capacity and billing | How many open connections one instance of 1 vCPU and 1 GiB holds, the concurrency setting it needs, and what an instance with one open connection is billed |
| 27 | Fallback | With WebSockets blocked and requests allowed, the page's timed read keeps it current |
| 28 | Logs | Whether a request log entry is written for each connection, and when |

## Out of scope

- Proving again that Firebase Hosting's own rewrites need the backend open. That is established.
- Any LogicShades code, schema, data, secret or customer detail. One small Cloud SQL instance is made, for check 22 only, with an empty database, and is deleted with the project.
- The development or production projects, and anything left running afterwards.
- Any change to the repository, including a workflow.
- Load or performance testing beyond checks 24 and 26.

## Acceptance criteria

1. Every check in the table has a recorded result, with the exact command or step and its real output, redacted of any secret.
2. Every result that differs from the expected one is stated plainly, with what it means for the deployment document and for M1-21.
3. The points the deployment document's section 10 assigns to this task are each answered.
4. The project is deleted, and the report shows that it is, with the final charges.
5. Nothing in the repository changed.

## Failure scenarios

1. **A check cannot be made** because a product does not offer what was assumed: it is recorded as such, with the nearest thing that does work.
2. **The domain's records cannot be set** within the time allowed: the checks that do not need a custom domain are completed, and the rest are reported as not done.
3. **A charge appears that was not expected:** the work stops, the resource is removed and the owner is told.
4. **A result contradicts the approved architecture:** it goes back to Claude Code and the owner before M1-21 is considered. Nothing is redesigned inside this task.

## Required tests

The table is the test plan. Each check is repeated once after a pause, to show the result is stable.

## Verification

The report: the table with every result, the Terraform used, kept outside the repository, the charges, and the proof of deletion. Claude Code reviews it against the deployment document and proposes the corrections it calls for.

## Definition of done

Every check has a result, the project is deleted, the report is accepted by the owner, and the deployment document is corrected where a result requires it.
