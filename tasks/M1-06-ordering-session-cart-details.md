# M1-06: Ordering sessions and request security

Status: Completed. Accepted by the owner on 2026-12-29, and merged into `main` that day. "Completion", at the end, records the outcome. What follows is the status as it was written before the closure. Approved by the owner on 2026-12-28. **The pause described next was lifted by the owner on 2026-12-29,** after M1-25 was completed, verified and merged into `main` as `8268fbc1523ca4f58fed42999d0cd7f1edeedd66`. The task stays Approved, and it begins when the owner says so: it starts from `main`, and runs its first feasibility check again before anything else. **From 2026-12-29 it follows [M1-26](M1-26-local-database-destination-safety.md), local database destination safety, and begins after that task is merged. M1-26 was merged into `main` on 2026-12-29, as `cb9ff030e9e3af845b8f09eff4d749203728967c`, so this prerequisite is met:** "Amendment: local database destination safety", below, records it, with the six setting names this task adds to M1-26's list. No business or session-security requirement changes. What follows is the status as it was written while the task was paused. **Paused by the owner later that day:** its first feasibility check stopped the work, because Safari did not return the approved cookie over local HTTP. It resumes when [M1-25](M1-25-trusted-local-https-and-development-domains.md), trusted local HTTPS, is complete, and runs that check again first. The owner approved "Amendment: trusted local HTTPS", below, on 2026-12-28. It stays paused until M1-25 is implemented, verified and merged, and is authorized for implementation by Codex within this scope once resumed. Rewritten on 2026-12-28, after its pre-implementation review and the owner's decisions of that day. The owner split the earlier task in two: this one, and [M1-23](M1-23-cart-management-and-customer-details.md), cart management and customer details. On 2026-12-28 the owner accepted the split, the direction and the exact values under "Exact values", with refinements that are applied below. Later that day the owner approved the challenge sent with a 401, and authorized this task's approval on conditions. One condition was open, the expiry of a private link whose session led to no order, and the owner decided it that day: such a link ends exactly 168 hours after its session was made. With every condition met, the owner approved the task. The file keeps its first name, so that references to it still resolve.

| | |
|---|---|
| Depends on | M1-05, completed and merged. M1-19 and M1-18, whose contracts it extends. From 2026-12-28, M1-25, which must be completed and merged first. From 2026-12-29, M1-26, which must be completed and merged first. Both were merged on 2026-12-29, so every prerequisite is met |
| Followed by | M1-23, then M1-22 |
| Owner's decisions | Decided on 2026-12-28, in four rounds, and recorded below. P-8 is accepted for the values this task uses, the 401's challenge included |
| Checkpoint | None of the plan's |
| Branch | `task/M1-06-ordering-sessions-and-request-security` |
| Estimate | Accepted by the owner on 2026-12-28, as planning figures: founder 13 hours, between 10 and 18. Codex 12 to 16 hours of working time, which includes its runtime and browser verification. Review about 4 hours. More if check V1 stops the work |

## Objective

Give a customer's browser a session at one restaurant location, safely. This is the first credential the system issues and the first time it writes for a customer, so the task builds the protections every later customer request relies on: who the session belongs to, how the browser holds it, and how the backend tells its own page from someone else's.

For a restaurant, it means one customer cannot see or change another's order, a customer of one restaurant can never reach another restaurant's data, and no other website can act in a customer's name.

Nothing can be put in a cart yet. That is M1-23.

## References

- [interface design](../docs/api/interface-design.md): section 1, "Trust boundaries", "Errors", "Fixed by the HTTP foundation" and "Fixed for cross-origin requests"; section 2, C3 and C7
- [security design](../docs/security/security-and-operations.md): section B, the customer session, the private link and "Cookies"; section E; "Cross-origin requests"
- [development and deployment architecture](../docs/infrastructure/development-and-deployment.md), section 5
- [data design](../docs/database/domain-and-data-design.md): section 3 for isolation, section 5 for the session
- [ADR-0002](../docs/adr/0002-restaurant-isolation-with-row-level-security.md) and [ADR-0006](../docs/adr/0006-independently-deployable-frontend-and-backend.md)
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2, section 6 for the crates, and section 13, "M1-06 reviewed and split on 2026-12-28"
- `tasks/M1-19-independent-local-development.md`: "The backend's cross-origin contract", and its deferred findings O2 and O3
- `tasks/M1-18-http-foundation-and-reliability.md`: the error table, the limiter and the request log
- The merged code: `backend/src/http.rs`, `backend/src/http/cors.rs`, `backend/src/http/limit.rs`, `backend/src/http/ordering.rs`, `backend/src/db.rs`, `backend/src/config.rs`, `backend/tests/isolation/catalogue.rs`, `dev/local.sh`

## The owner's decisions

Decided on 2026-12-28, after the pre-implementation review.

| # | Decision |
|---|---|
| D1 | The contracts, error messages, limits, lifetimes and lengths that P-8 left open are written out in full, and their exact values are presented for the owner's final approval. They are under "Exact values", and the owner accepted them on 2026-12-28 |
| D2 | **One session cookie for each location.** It is secure, cannot be read by the page, is `SameSite=Strict` and is host-only. It has an explicit expiry and is cleaned up. Sessions cannot be fixed by another party, sessions at several restaurants work at the same time, the number of cookies is bounded, and no credential reaches a log |
| D3 | A changing request from a browser must name an origin on the exact allowlist, or the backend's own configured origin where the backend serves the page. A missing, `null`, malformed or unlisted origin is refused. The cross-origin policy and the server's own check of a request are separate protections. M1-19's findings O2 and O3 are resolved here |
| D5 | A database column that only a later task needs is left to that task |
| D6 | Each inherited assertion that must change is named. Every other protection is kept |
| D7 | `make db-up` adds a missing generated private-link key. Every existing settings line is preserved. An existing key is never replaced, rotated or regenerated without being asked |
| D8 | Two independent tasks, each with its own implementation, verification, acceptance, closure and pull request |
| D9 | Chrome and Safari on macOS are the browsers for the cookie check. If a secure cookie fails over local HTTP, the work stops and the alternatives are presented, local HTTPS among them. Production's cookie protections are never weakened silently |

D4, on repricing and revisions, belongs to M1-23.

**Decided on 2026-12-28, at the owner's second review.**

| # | Decision |
|---|---|
| N1 | The contract numbering is preserved: C3 is session creation and resumption, C4 cart management, C5 customer details, and C7 the session's state |
| N4 | 60 session requests a minute is approved provisionally. M1-10 measures the requests a realistic order makes, and assesses addresses shared by many customers, before any production deployment |
| N5 | Removing customer data is a task of its own, [M1-24](M1-24-customer-data-retention-and-deletion.md), Draft. It must be complete before any real customer's data is processed |
| A | The cookie keeps `Secure`, `HttpOnly` and `SameSite=Strict`, and the check in Chrome and Safari. Its exposure across ports 5173 and 8080 is verified. Its cleanup, and how many a browser holds, are defined. If a secure cookie fails locally, local HTTPS and the other safe alternatives are presented for approval, and production is never weakened silently |
| B | What refreshes the idle time is stated exactly. `expires_at` is defined against both limits. Activity cannot extend the absolute life. The cleanup of an expired cookie, and resumption, are defined |
| C | The private link's expiry, revocation, permitted operations, binding, behaviour after the session ends, key change and protection from exposure are specified, and the cookie's authority is kept apart from the link's |
| D | The 401 is checked against RFC 9110, with its challenge. The public error shape stays, and nothing about a credential is exposed |
| F | The exact answers of C3 and C7 are defined: before and after M1-23, and for a new, a resumed and an ended session |

**Decided on 2026-12-28, at the owner's third review.**

| # | Decision |
|---|---|
| T1 | The challenge `WWW-Authenticate: LS-Session realm="ordering"` is approved, documented as a custom application authentication scheme. Chrome and Safari are verified to raise no sign-in prompt |
| T5 | The private link's expiry, what it shows after the session has ended, and that it can authorize no change, are to be confirmed before this task is approved. If a link's validity is indefinite, the work stops for the owner's decision. It was indefinite in one case, the work stopped, and the owner decided it: T7 |
| T6 | Approval is conditional on the above. Every feasibility check and stop rule stays, the cookie check in Chrome and Safari stays first, production's cookie security is not weakened, and the baseline stays 112 backend and 59 frontend tests |

**Decided on 2026-12-28, at the owner's fourth review.**

| # | Decision |
|---|---|
| T7 | A private link whose session never led to an accepted order ends exactly 168 hours after the session was made. The server enforces it on every read. Reading or resuming the session never extends it. It does not depend on M1-24's deletion. The policy for an accepted order, and the link's read-only restrictions, are unchanged. M1-10 builds and tests it |
| T8 | What a link can still show of an allergy disclosed after acceptance is recorded for a privacy review during M1-10 |
| T9 | **M1-06 is Approved.** M1-23, M1-22 and M1-24 stay Draft |

**Latitude.** The contracts, the acceptance criteria, the security rules, the approved dependencies, the feasibility checks and the stop conditions are fixed. Rust names, the shape of the types, the organisation of modules and tests, and equivalent techniques are Codex's to choose, and each equivalent technique is reported.

## Amendment: trusted local HTTPS

Approved by the owner on 2026-12-28, with M1-25, after feasibility check V1 stopped the work. Until M1-25 is implemented, verified and merged, this task is paused.

**What happened.** V1 ran on 2026-12-29 at 01:43 UTC, with disposable listeners and no change to the repository. The record is `M1-06-V1-cookie-probe-20261229T0143Z.md`, in the owner's verification folder.

- Safari 27.3 did not return the cookie that was set from `http://127.0.0.1:8080`. An ordinary cookie beside it was returned.
- Chrome 157 stored and returned it, and also sent it to port 5173.
- The stop rule applied, and the owner chose trusted local HTTPS with separate host names. M1-25 builds it.

**What does not change.** Every business decision of this task. The cookie's name, prefix and attributes. The session's life. The credential. The rule of the forged-request check. The cross-origin rows. The errors, the limits and the private link. The database. Every production requirement. Every automated criterion: the tests start the backend themselves, over plain HTTP on `127.0.0.1`, and keep doing so.

**The local addresses, wherever a browser is involved.**

| Where this task says | Read |
|---|---|
| The page on `http://127.0.0.1:5173` | `https://order.logicshades.test:5173` |
| The backend on `http://127.0.0.1:8080` | `https://api.logicshades.test:8080` |
| The allowlist under `make dev` | Exactly `https://order.logicshades.test:5173` |
| The backend's own origin, `http://127.0.0.1:` and its port | For M1-25's development program, which ends TLS locally: `https://api.logicshades.test:` and its port. The name is fixed and is never read from a request. For the shipped program, which the tests run over plain HTTP, it is unchanged. This task builds the own origin for both. M1-25 does not |

**What this replaces.**

| Item | New text |
|---|---|
| "The cookie", the bullets "Local development" and "If V1 stops the work" | The same name and attributes are used locally, over HTTPS, set by `https://api.logicshades.test:8080`. The page's host is another host, so it never receives the cookie, and a script there cannot set one the API receives. Nothing is weaker locally than when deployed |
| V1 | Run again, against M1-25 as built and merged, before V2 to V9. It is the same disposable probe as M1-25's check V2, on the merged commands' certificates and addresses: a response from the API's name sets the cookie, and a credentialed call from the page at `https://order.logicshades.test:5173` returns it, in Chrome and in Safari on macOS. **Stop if** either browser does not store and return it, or sends it to the page's host. The owner then decides. Production's attributes are not changed |
| V2 | A page on an origin that is not allowed, `https://order.logicshades.test:5174`, calls C7 with credentials and posts to C3. The browser sends the cookie, because it is the same site. The page reads nothing, and the change is refused. **Stop if** the page reads an answer or a session is made |
| Criterion 35 | **Storing.** After C3 from the page at `https://order.logicshades.test:5173`, the browser holds the cookie for the API's host, with its attributes, and a script on the page cannot read it |
| Criterion 38 | **A forged request.** A form on a page at `https://order.logicshades.test:5174` posts to C3. The browser sends it with the cookie, because it is the same site. The backend answers 403 and makes no session. A form on a page of another site, at `http://127.0.0.1:5174`, is sent with no cookie, and is refused the same way |
| Criterion 39 | **Another origin.** From a page at `https://order.logicshades.test:5174`, a credentialed read of C7 cannot be read by the page |
| Criteria 41 and 51 | **Hosts.** No request to `https://order.logicshades.test:5173` carries the cookie, in either browser. The record says so, and that it is the separation production has |
| Criterion 52 | **A cookie from the page.** A script on the page sets a cookie named `__Host-ls-o-all-hours` with a well-formed value. It is held for the page's host only and never reaches the API. A C7 from that browser answers as it did before |
| Criteria 36, 37, 40, 53 and 54 | Unchanged, at the new addresses |
| Failure scenario 7 | **A browser refuses the cookie over trusted local HTTPS.** The work stops at V1. Nothing is weakened to get past it |
| Criterion 42, and the baseline | Every backend and frontend test that passes on `main` when this task resumes is present by name and passes, with no assertion changed but the four named. That is the 112 and the 59, and those M1-25 added: 118 backend and 60 frontend tests, 178 in all, as verified when M1-25 closed on 2026-12-29 |

**One criterion is added.**

55. With M1-25's development program, and an authority made inside the test and trusted by the test's client alone, through the helper M1-25 leaves under the tests' support: C3 from `https://api.logicshades.test:` and the port, with the allowlist empty, succeeds; C3 from `http://127.0.0.1:` and the port is 403; the own origin is never taken from the request; and the cookie's text is byte for byte what the shipped program sends over plain HTTP.

**One sentence of "The forged-request check" is replaced.** Trusted origins are the entries of `CORS_ALLOWED_ORIGINS`, and, in the `local` environment, the backend's own origin, as the table above has it for each mode.

Nothing else of this task is changed by the amendment. Its estimate stands: the check that stopped was run once, and is run once more.

## Amendment: local database destination safety

Approved by the owner on 2026-12-29, with [M1-26](M1-26-local-database-destination-safety.md). **No business or session-security requirement of this task changes.** It records one dependency and one consequence for the development tooling.

| What | The amendment |
|---|---|
| Order | This task follows M1-26, and begins from `main` once it holds M1-26. It does since 2026-12-29: merge commit `cb9ff030e9e3af845b8f09eff4d749203728967c` |
| The list of accepted names | M1-26 makes the development script read the settings file as data, and accept only the names on a list. This task adds its six names to that list in `dev/local.sh`: `SESSION_IDLE_SECONDS`, `SESSION_MAX_SECONDS`, `SESSION_RATE_LIMIT_REQUESTS`, `SESSION_RATE_LIMIT_WINDOW_MS`, `REQUEST_BODY_MAX_BYTES` and `PRIVATE_LINK_KEY`. Without them, every command would refuse the file as soon as `make db-up` wrote the link key |
| M1-26's test | The same six names are added to the list of accepted names in `backend/tests/tooling.rs`. It is an addition to that list. No assertion there changes, and it is not one of this task's four named changes |
| The values | Each of the six fits the settings file's form as M1-26 has it: decimal digits, and for the key 64 lowercase hexadecimal characters |
| The link key in an existing file | Unchanged: `make db-up` adds one line for a missing key and changes no other byte, as check V8 has it. M1-26 forbids changing or removing any existing byte of a settings file, and any change to a refused file. The one line added to an accepted file that lacks the key is this task's own, and is made only after M1-26's reader has accepted the file |
| The baseline | Criterion 42's tests are those `main` holds once it holds M1-26: 127 backend and 60 frontend, 187 in all, which are the 118 and the 60 with the nine tests M1-26 added. Corrected when M1-26 closed, on 2026-12-29 |
| Where the names go, as M1-26 was built | Three places, in the same change: the list in `read_settings` in `dev/local.sh`; `NAMES` in `backend/tests/tooling.rs`; and the list of accepted names in `README.md`, under "Local database settings", which Claude Code updates from Codex's report. The line for a missing link key is added only after `read_settings` has accepted the file |

## Three protections, kept apart

By the owner's decision of 2026-12-27, these are never offered as one another.

| Protection | What it decides | Where |
|---|---|---|
| The cross-origin policy | Whether a browser lets a page on another origin **read** an answer. It never decides whether a request is processed | The layer M1-19 built, extended below |
| The forged-request check | Whether a changing request came from one of our own pages. A request that fails is refused before anything is done | "The forged-request check" |
| Authorization | Whose session this is, and at which restaurant and location | "The credential" |

## Scope

### The two requests

| | Request | Needs | Does |
|---|---|---|---|
| C3 | `POST /api/v1/o/{code}/sessions` | The forged-request check. No credential | Starts a session, or returns the one the browser already holds for this location |
| C7 | `GET /api/v1/o/{code}/session` | The session's credential | Returns the session's own state. In this task that is the session and its private link, with no quote. M1-23 adds the quote and the details |

Both are in a new limited group, "session requests", with a counter of its own. **A session request** is any request whose address matches a route of this group, whatever its method. Every answer to one carries `Cache-Control: no-store`, its errors included. A preliminary answer is the one exception.

**C7 is in this task** so that a credential can be verified without any cart request. The owner confirmed the numbering on 2026-12-28: C7 is the session's state. This task builds it for the session alone, and M1-23 adds the quote and the details to it.

### The order of the checks

Every session request is checked in this order, and stops at the first refusal.

| Step | Check | Refusal |
|---|---|---|
| 1 | The request limit for session requests | 429 `rate_limited` |
| 2 | For a changing method: the forged-request check | 403 `forbidden` |
| 3 | The public code's form; then the location is active and its restaurant is active | 404 `not_found` |
| 4 | The body, where one is read: its size and its form | 400 `validation_failed` |
| 5 | For a request that needs the credential, which here is C7: the credential | 401 `unauthorized` |

- A preliminary request is answered at step 1 and no further, as M1-19 built it.
- **The table is the order in which a refusal is reported.** No database connection is held while a body is read: the body is read to its limit before step 3 opens a transaction. A slow sender therefore never holds one of the pool's connections.
- A method a session route does not take is refused at step 2 when it is a changing method without the two headers, and is otherwise 404, as M1-18 has it.

### The credential

- **Made by the backend, never accepted from a caller.** No value from an address, a body or a header ever becomes a session.
- **Its form:** the location's public code, a period, and the secret. The secret is 32 bytes from the system's random source, written as 43 characters of URL-safe base64 with no padding.
- **Only its hash is stored:** the SHA-256 of the secret's 32 bytes. The secret has 256 bits of randomness, so a plain hash is enough and no salt or slow hash is used.
- **Where the restaurant comes from.** The public code in the path is resolved with the existing lookup, and the transaction is opened for that restaurant and location. The credential's own code must equal the path's code, byte for byte, before anything is looked up. The session is then found by restaurant, location and hash together, under the restaurant's policy.
- **A credential is refused,** with 401, when: the cookie for this location is missing; its name appears more than once; its code is not the path's; its secret is not 43 characters of that alphabet; no session has that hash at this location; or the session has ended.
- **Nothing tells the refusals apart.** Each has the same status and the same body.
- **A location that is no longer active, or a restaurant that is suspended,** is 404 at step 3, before any credential is read. The session's row is untouched, and the cookie is not cleared.

### The session's life

- It ends 2 hours after its last use, and 24 hours after it was made, whichever comes first. Both are settings. It has ended when the database's time is at or past either moment.
- **A use** is any request that presents the credential and is accepted. It is recorded on the session, in the request's own transaction, and stands when that transaction commits. A request that fails after its credential was accepted rolls back, and records no use.
- **C7 is a read that records a use,** and has no forged-request check. Another page of the same site could therefore keep a session from going idle, never past its 24 hours, and could read nothing. That is accepted.
- Time is read from the database's clock, after the session's row is locked.
- An ended session is never revived. C3 then starts a new one.

**What refreshes the idle time, exactly.**

| Request | Effect on the session |
|---|---|
| C3 that makes a session | Sets when it was made and when it was last used to the same moment |
| C3 with a valid credential, answered 200 | Refreshes |
| C7, answered 200 | Refreshes |
| From M1-23, C4 and C5 answered 200, `stale` included. From M1-08, C6 | Refreshes. **One exception, stated on 2026-12-31, at M1-08's closure, by the owner's decision:** a C4 or a C5 answered `locked`, which is one sent after the session's order was accepted, records no use and does not refresh the idle time, because nothing in the session changes. A late allergy answer is such a request: it still writes its one warning on the order, raises the order's version and the location's change counter, and answers `allergy_alert` true. C3, C6 and C7 still refresh a session that has an order |
| Any request that is refused: 400, 401, 403, 404, 429 or 500 | None |
| A preliminary request, the public profile and menu, and a read through the private link (C8, M1-10) | None. They present no credential |

**The two limits.**

- `expires_at` is the earlier of two moments: the last use plus the idle time, and the making plus the longest life. It is written in UTC to the whole second, with any fraction dropped.
- **Activity moves only the first.** When the session was made is written once. The application's role has no privilege to change it, so no request and no fault in the application can extend the 24 hours.
- **The browser's copy ends with it.** The cookie's `Max-Age` is sent once, when the session is made, and never again on a later request. The browser therefore drops the cookie no later than 24 hours after the session was made, however it is used.

**An ended session, and coming back.**

| The browser presents | C3 | C7 |
|---|---|---|
| No cookie for this location. This is also the case once the browser has dropped it | 201. A new session, and its cookie | 401. No cookie is set or cleared |
| A valid cookie | 200. The same session. No cookie is sent | 200 |
| The cookie of a session that has ended, by either limit | 201. A new session with a new secret and a new link. Its cookie replaces the old one, which has the same name | 401, and the cookie is cleared |
| A cookie that is malformed, unknown, or carries another location's code | 201, as above | 401, and the cookie is cleared |

The page starts every visit with C3, so a customer whose session ended is given a new one without seeing an error. Nothing of the ended session is carried into the new one.
- Rows of ended sessions are not removed in this task. The application's role cannot delete. Removal is recorded under "Pending after this task".

### The cookie

One cookie for each location, so that a customer can hold a session at two restaurants at once, and so that starting an order at one never cuts off an order at another.

| | Value |
|---|---|
| Name | `__Host-ls-o-` followed by the location's public code. For `all-hours`: `__Host-ls-o-all-hours` |
| Value | The credential |
| Prefix | `__Host-`. A browser then refuses the cookie unless it is secure, has `Path=/` and has no `Domain`. Another host of the same site, or a page loaded without encryption, cannot plant one |
| `Path` | `/`, which the prefix requires. The backend reads only the cookie named for the path's own code |
| `Domain` | Never set. The cookie is host-only |
| `Secure`, `HttpOnly`, `SameSite=Strict` | Always, in every environment |
| `Max-Age` | The session's longest life in seconds, 86400 by default. No `Expires` |
| Set | Only by C3, and only after the session's row is committed |
| Cleared | By an answer of 401 to a request that presented a cookie for this location: the same name and attributes, an empty value and `Max-Age=0` |

- **Fixation.** The backend never adopts a value it is shown. C3 given an unknown, malformed or ended credential makes a new one. C3 itself needs the forged-request check, so another site cannot start or replace a session in someone's browser.
- **Several restaurants.** Each location's cookie is separate. One location's credential presented under another's name is refused, by its code.
- **Cleanup.** A cookie leaves a browser in three ways: the browser drops it at its `Max-Age`; a 401 for its location clears it; and a new session at its location replaces it. No request ever sets or clears the cookie of another location. M1 has no sign-out.
- **Bounded.** A browser holds at most one cookie for each location visited in the last 24 hours. Each is at most 52 characters of name and 84 of value. A customer who visits 50 locations in a day sends about 7 KB of cookies with a request, and check V9 confirms the backend takes it. A browser that reaches its own limit for one host drops the oldest, and a dropped cookie only means a new session at that location.
- **Local development.** The same name and attributes are used on `http://127.0.0.1`. Whether Chrome and Safari accept them there is feasibility check V1, which is run before anything else is built. Two ports on one host do not separate cookies. That is true only locally, and the browser checks record it in both directions:
  - **From 8080 to 5173.** The cookie the backend sets is also sent to the development server on port 5173. That server does nothing with it, and its output must not show it.
  - **From 5173 to 8080.** A page or a response on port 5173 may try to set a cookie of the same name, which the backend on port 8080 would then receive. The backend treats it as any value it is shown: it is never adopted, C7 answers 401 and C3 makes a new session with a secret of its own.
- **If V1 stops the work,** the alternatives are presented for the owner's approval, each with its risk, and none is chosen by Codex: local HTTPS for both servers, with a certificate the computer trusts; the host name `localhost` in place of `127.0.0.1`, which changes M1-19's origins; one browser for local development, with the other verified in a deployed environment; or a cookie without `Secure` and the prefix that the program accepts only in the `local` environment. The last weakens local development only, and is the least preferred. In every case production's attributes stay exactly as this section has them.

### The forged-request check

It applies to every session request whose method is POST, PUT, PATCH or DELETE, whether or not its route takes that method. It lives in `http`, and every later group of browser requests reuses it. **The public profile and menu are outside it:** a changing method sent to either is 404, exactly as on `main`, with or without the two headers.

A request passes only when both hold:

1. It carries the header `X-LS-Request` with the value `1`.
2. It carries exactly one `Origin`, equal as text to a **trusted origin**.

**Trusted origins** are the entries of `CORS_ALLOWED_ORIGINS`, and, in the `local` environment, the backend's own origin: `http://127.0.0.1:` followed by its configured port. That origin is built from the configuration. It is never read from the request's `Host`.

- A request with no `Origin`, with `null`, with two, with one that is not an origin, or with one that is not trusted, is refused with 403. Nothing is read or written for it, and it is still counted by the limiter and logged.
- **With the allowlist empty,** as under `make run`, the only trusted origin is the backend's own. The check is never skipped.
- A tool that is not a browser must send both headers. Every test and every `curl` example does.
- **When deployed,** the API host serves no page, so only the allowlist is trusted there. The allowlist is today both who may read an answer and who may send a change. M1-21 decides whether the two lists ever differ.
- **O2 is closed here:** `make run` removes `CORS_ALLOWED_ORIGINS` before it starts the backend, so a value set by hand cannot widen the trusted origins of the built site.

### The cross-origin policy, extended

M1-19's layer and all its rules stand. This task adds credentials, and makes a preliminary request depend on the route.

| Route | Method | Request headers approved | Credentials |
|---|---|---|---|
| `/api/v1/o/{code}` and `/api/v1/o/{code}/menu` | GET | None | No. Unchanged from M1-19 |
| `/api/v1/o/{code}/sessions` | POST | `x-ls-request` | Yes |
| `/api/v1/o/{code}/session` | GET | None | Yes |

- **Credentials.** An answer from a route marked "Yes", to an origin on the allowlist, carries `Access-Control-Allow-Credentials: true` beside the origin. That includes its errors and its preliminary answer. No other answer ever carries it, and it is never sent with a wildcard.
- **A preliminary request is permitted** only when: the origin is on the allowlist; the address is a registered route; the method it asks for is the one that route takes; and every header it asks for is approved for that route. Header names are compared without regard to case, and the list may hold spaces.
- **The answer** is 204 with `Access-Control-Allow-Origin`, `Access-Control-Allow-Methods` naming only the method asked for, `Access-Control-Allow-Headers` naming that route's approved headers in lower case when the request asked for any, `Access-Control-Max-Age: 600`, the credentials header where the route has it, and `Vary` as M1-19 has it.
- **O3 is closed here:** a preliminary request for GET to the POST route, or for POST to a GET route, is 404.
- No answer header is exposed to the page. The page reads the request identifier from an error's body.

### Errors

M1-18's table has four rows. This task adds three, and lets an error carry its `fields`.

| Status | Code | Message | When |
|---|---|---|---|
| 400 | `validation_failed` | "The request could not be read." | A body that is too large or, from M1-23, malformed |
| 401 | `unauthorized` | "Authentication is required." | No valid credential. Sent with the header `WWW-Authenticate: LS-Session realm="ordering"` |
| 403 | `forbidden` | "This request is not allowed." | The forged-request check |

- **The 401 and RFC 9110,** read on 2026-12-28. Section 15.5.2 requires a server that answers 401 to send `WWW-Authenticate` with at least one challenge. Section 11.4 says that mechanisms built on cookies are not defined by the specification, and the registry of schemes holds none for a cookie or a session. So the challenge names a custom application authentication scheme, `LS-Session`, with a realm and nothing else. It is our own and is not registered. It is not `Basic`, so no browser shows a sign-in prompt. It says nothing of how the credential is made, stored or checked, and the body is the one public error shape. The header is not exposed to a page on another origin. **Approved by the owner on 2026-12-28,** on condition that Chrome and Safari are shown to raise no sign-in prompt for it, which criterion 54 requires.
- **`fields`** is a list of `{ "field": …, "problem": … }`. `problem` is a short reason code, never a sentence: the page chooses the words. In this task the only entry is `{ "field": "body", "problem": "too_large" }`. For 401 and 403 the list is empty. The error type carries any field path and any reason code, so that M1-23 adds entries without changing it.
- **A request that is wrong is never answered 500 and never writes a failure line.** A status the web framework produces for a body it will not read is answered 400 here.
- **An error's answer keeps three headers of this task:** the cookie that a 401 clears, the 401's `WWW-Authenticate`, and `Cache-Control`. M1-18's request layer rebuilds every error from its status, and is changed to keep them.
- Every other rule of M1-18 stands: one error shape, the request identifier, one `request` line with the route's pattern, and one failure line for every 5xx.

### Limits

| Limit | Value | Past it |
|---|---|---|
| Session requests for an address | 60 in a minute, on one counter shared by every session request, with its own two settings. It is separate from the public pages' counter, and bounded by the existing `RATE_LIMIT_MAX_ADDRESSES`. **Approved provisionally by the owner on 2026-12-28.** One address may be many customers, and every cart change and preliminary request counts. M1-10 measures the requests a realistic order makes, and assesses addresses that many customers share, before any production deployment | 429 |
| A request's body | 16384 bytes, for every session request | 400, with the entry above. No more than the limit is ever held in memory |

C3 expects no body. It reads up to the limit and does not interpret what it reads.

### The private link

- **Its form,** as the plan's section 2 has it: `/o/{code}/order#`, the session's identifier, a period, and a keyed hash.
- **The keyed hash** is HMAC-SHA-256, keyed with the 32 bytes the setting decodes to, of the identifier's 36 characters as lower-case text. It is written as 43 characters of URL-safe base64 with no padding.
- **C3 and C7 return it as a path,** in `private_link`. The page adds its own origin.
- **Nothing about it is stored.** It is worked out when asked for, so it is the same every time for one session and differs for every other.
- It grants nothing in this task. Reading an order through it is M1-10's.

### Two authorities: the cookie and the link

They are different credentials, with different powers, and neither ever stands in for the other.

| | The session cookie | The private link |
|---|---|---|
| Held by | The browser that started the session, where the page cannot read it | Anyone who has the address |
| Presented as | A cookie the browser sends | The part of the address after `#`, which a browser never sends. The page reads it and sends it in the header `X-LS-Link`, to C8 and to nothing else |
| Allows | Everything on that one session: reading it, and from M1-23 and M1-08 changing its cart and details and confirming it | Reading the status of that one session's order or checkout, through C8. M1-10 builds it |
| Never allows | Another session | Any change. C3, C4, C5, C6 and C7 never read the link. It never becomes, renews or replaces a cookie |
| Bound to | One restaurant and one location: the path's code opens the transaction, the credential's code must equal it, and the session is found by restaurant, location and hash | One restaurant and one location, the same way: the path's code opens the transaction, the session is read by restaurant, location and identifier, and only then is the keyed hash checked. A link presented at another location finds nothing |
| Ends | 2 hours without use, 24 hours at most | By the security design's section B: when the order is resolved and 14 days more, and never more than 60 days after the order's business date. M1-10 builds those limits. The link therefore outlives the cookie, and after the session has ended it still shows the order's status, and still changes nothing |
| Revoked by | Time alone | A change of the key, which ends every link at once. That is the only revocation in M1. Ending one link by itself needs a mark on the session, which the security design names and which the first task that needs it adds |

- **When a link ends, as the approved design has it.** The sources are the security design's section B, the data design's section 5 and task M1-10.

  | The session led to | The link ends | Enforced by |
  |---|---|---|
  | An accepted order | When the order is resolved and 14 days more, and never more than 60 days after the order's business date. Both are settings. This is finite, and independent of the cookie's 2 and 24 hours | The server, on every read. C8 answers a link past its limit exactly as it answers a wrong one, with 404 (M1-10) |
  | No order: a checkout that was never accepted, or a session that was never used | Exactly 168 hours after the session was made, by the owner's decision of 2026-12-28. Also when the session's row is deleted, if that comes first | The server, on every read, from the session's making time. It does not depend on the deletion, which is M1-24's |

- **The second row was a gap, and the owner closed it on 2026-12-28.** Until then such a link ended only when its session was deleted, and nothing checked the time when it was read. Now C8 refuses it at 168 hours and after, counted from when the session was made, whether or not the row still exists.
  - **Nothing extends it.** The making time is written once, and the application's role cannot change it. Resuming a session, reading it, and reading through the link move nothing the check uses.
  - **Nothing in this task's code changes.** This task makes links and accepts none, and already stores the making time. M1-10 builds the check, with C8, and tests it one second before 168 hours, exactly at 168 hours and after, with the session's row still present.
- **What a link shows after the session has ended.** By the interface design, one order or checkout, its status and its payment state, "and nothing else". M1-10 has it as: for an accepted order, the order's number, status, lines, totals, pickup time and notices; for a checkout with no order, the last outcome and the notices, and no order.
  - It never shows the pickup name, the contact number or any part of it, the allergy answer, the details, the cart of a checkout that was not accepted, or anything of another order.
  - One notice can say that an allergy was disclosed after the order was accepted. A holder of the link therefore learns that much. **The owner recorded this for a privacy review during M1-10,** which decides whether the link shows that notice.
- **A link authorizes no change, anywhere.** No request that edits a cart, changes a detail or submits an order reads it: C4 and C5 in M1-23, and C6 in M1-08, need the cookie. M1-23 has a criterion that C4 and C5 presenting only a link are refused, and M1-10 has one for every changing request, C6 included.
- **A change of key.** M1 has one key and honours no second one, so changing it invalidates every link immediately. Honouring two keys while one is being replaced is the production design of the security design's section B, and is built before a deployed environment depends on it.
- **Where the link can and cannot appear.**
  - It is never in a path or a query, so it is in no request log, no proxy's log and no `Referer`. A browser sends none of an address's part after `#`.
  - The header `X-LS-Link` is never logged. M1-18 logs no header.
  - `private_link` is returned only to the session's holder, in an answer that is `no-store`.
  - It is in no error body and no failure line.
  - It holds no personal data: an identifier and a keyed hash.
  - **It is in the browser's history, and in a bookmark if the customer makes one.** That is how a customer returns to an order, and it is the reason the link's authority is read-only, limited to one order's status, and limited in time.
  - M1 has no analytics. Whatever is added later is given an address without its part after `#`, and no script from another origin runs on a page that holds a link. The page's content policy already refuses one.

### The link key, and the settings file

Decision D7.

- **The setting** is `PRIVATE_LINK_KEY`: exactly 64 lower-case hexadecimal characters, which are 32 bytes. It has no built-in value in any environment.
- **The built program does not start without a valid key.** It stops with the existing message, naming the setting and never its value.
- **`make db-up` and a new settings file:** the key is generated with the other values, from the system's random source, in a file its owner alone can read, as today.
- **`make db-up` and an existing file with no key:** one line is added at the end, after a line break if the file lacks one. No other byte of the file changes.
- **An existing key is never touched.** A valid one is left alone. An invalid one stops `make db-up` with a message naming the setting, and is not replaced. A key that appears on two lines stops it too.
- **A file that lacks the key and that others can read** stops `make db-up` before a key is added to it, with a message that says so. Its permissions are not changed for the developer. A file that already holds a valid key is left alone whatever its permissions, as today.
- Changing the key ends every link already given out. There is one key in M1 and no rotation.

### What a log never holds

The cookie, the credential, the secret, the hash, the link's keyed hash, the link key, and a public code. M1-18's rules already keep headers, bodies and codes out of the log. The tests search the captured output for each.

## Exact values

These are P-8's values for this task. **The owner accepted them on 2026-12-28,** subject to the refinements recorded above, which are applied. The owner then approved the one value the refinements had added, the 401's challenge, and approved the task itself later that day.

**Settings.** A missing one takes its default. A value outside its range stops the start, as today.

| Setting | Default | Range | Meaning |
|---|---|---|---|
| `SESSION_IDLE_SECONDS` | `7200` | 60 to 86400, and no more than the next | A session ends this long after its last use |
| `SESSION_MAX_SECONDS` | `86400` | 60 to 604800 | A session ends this long after it was made. Also the cookie's `Max-Age` |
| `SESSION_RATE_LIMIT_REQUESTS` | `60` | 1 to 100000 | Most session requests for one address in one window |
| `SESSION_RATE_LIMIT_WINDOW_MS` | `60000` | 1 to 3600000 | The window's length |
| `REQUEST_BODY_MAX_BYTES` | `16384` | 1024 to 1048576 | The largest body a session request may send |
| `PRIVATE_LINK_KEY` | None | 64 lower-case hexadecimal characters | The link's key. Required |

**C3 and C7, the answer.** One shape for both. C3 answers 201 when it made a session and 200 when it returned the one presented.

| Field | Type | Meaning |
|---|---|---|
| `private_link` | Text | The path, as above |
| `session.expires_at` | Instant | When the session ends if it is not used again: the earlier of its last use plus the idle time and its making plus the longest life. UTC, whole seconds |
| `quote` | Null | The current quote. Always null until M1-23 |
| `problems` | List | Always empty until M1-23 |
| `last_outcome` | Null | Always null until M1-08 |
| `notices` | List | Always empty until M1-08 |

No field is ever absent. M1-23 adds one field, `details`. That is deliberate: the four fields above are the frame the interface design and the plan already fix, and `details` arrives with the columns that give it a value.

**The error messages** are the three in the table under "Errors".

**Every answer of C3 and C7, case by case.** Before M1-23, which is this task:

| Case | Status | Cookie | Body |
|---|---|---|---|
| C3, no valid credential | 201 | Set | The six fields. `quote` is `null`, `problems` is `[]`, `last_outcome` is `null`, `notices` is `[]` |
| C3, valid credential | 200 | Not sent | The same six fields, the same `private_link`, and an `expires_at` that is never earlier |
| C7, valid credential | 200 | Not sent | Exactly what C3 answers for that session |
| C7, no valid credential, an ended session included | 401 | Cleared, when one was presented | The error shape, with `fields` as `[]`, and the challenge |
| C3 or C7 at a location that is not active | 404 | Untouched | The error shape |

After M1-23 the same cases answer the same way, with one field added and two filled. They are in M1-23, under "Every answer, case by case".

- **`null` and empty, the same everywhere.** A list is always a list, and is `[]` when it holds nothing. Only a field this document names as nullable is ever `null`: here `quote` and `last_outcome`. No field is ever left out.
- **A session has no revision of its own.** The revision belongs to the quote, and the details version to the details. Both arrive with M1-23.

### A worked example

A new session at `all-hours`, from the development page.

```
POST /api/v1/o/all-hours/sessions
Origin: http://127.0.0.1:5173
X-LS-Request: 1
```

```
201 Created
Set-Cookie: __Host-ls-o-all-hours=all-hours.AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8; Path=/; Max-Age=86400; Secure; HttpOnly; SameSite=Strict
Access-Control-Allow-Origin: http://127.0.0.1:5173
Access-Control-Allow-Credentials: true
Cache-Control: no-store
Vary: Origin

{ "private_link": "/o/all-hours/order#0195c2e4-7a10-7b2e-9a4f-2f0d6f1c8e11.y4Zvci_8hXeEyfbqV7rCOCvVLKmlcTZGDayD9j-L9gY",
  "session": { "expires_at": "2026-12-29T02:00:00Z" },
  "quote": null, "problems": [], "last_outcome": null, "notices": [] }
```

The same session, read after it has ended.

```
GET /api/v1/o/all-hours/session
Origin: http://127.0.0.1:5173
Cookie: __Host-ls-o-all-hours=all-hours.AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8
```

```
401 Unauthorized
WWW-Authenticate: LS-Session realm="ordering"
Set-Cookie: __Host-ls-o-all-hours=; Path=/; Max-Age=0; Secure; HttpOnly; SameSite=Strict
Access-Control-Allow-Origin: http://127.0.0.1:5173
Access-Control-Allow-Credentials: true
Cache-Control: no-store
Vary: Origin

{ "error": { "code": "unauthorized", "message": "Authentication is required.",
             "fields": [], "request_id": "0195c2e4-7a10-7b2e-9a4f-2f0d6f1c8e12" } }
```

The literal values a test uses, with nothing calculated by the code under test. They were produced on 2026-12-28 with Python's standard `hashlib`, `hmac` and `base64`, and Codex's report reproduces them with a tool of its choice that is not the application:

| Input | Expected |
|---|---|
| The secret bytes 0 to 31 | The text `AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8`, and the stored hash `630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd` |
| The key `fffefdfcfbfaf9f8f7f6f5f4f3f2f1f0efeeedecebeae9e8e7e6e5e4e3e2e1e0` and the identifier `0195c2e4-7a10-7b2e-9a4f-2f0d6f1c8e11` | The keyed hash `y4Zvci_8hXeEyfbqV7rCOCvVLKmlcTZGDayD9j-L9gY` |
| The same key and the identifier ending `…8e12` | `jxhnG9wQZI1mRv9BAs7DJIR5J1YCJwID9h1Pm54J0C0` |
| A session made at 18:00:00 and last used at 19:30:00, with the defaults | `expires_at` of 21:30:00 that day. Last used at 17:00:00 the next day: 18:00:00, the longest life |

## Database changes

One migration, with the schema snapshot and the query metadata regenerated and committed.

**`ordering_session`**

| Column | Type | Rule |
|---|---|---|
| `id` | `uuid` | Primary key. Made by the database, as the other tables' are |
| `restaurant_id`, `location_id` | `uuid` | Not null. Together they refer to `location (restaurant_id, id)` |
| `credential_hash` | `bytea` | Not null. Exactly 32 bytes. Unique |
| `created_at` | `timestamptz` | Not null. The database's time |
| `last_used_at` | `timestamptz` | Not null. Never before `created_at` |

- Unique on `(restaurant_id, location_id, id)`, for the tables M1-23 adds.
- Row-level security with the standard policy for the application's role, as on every restaurant-owned table.
- The migration adds no database function. The catalogue test allows exactly the four that exist.
- **Not in this task, by decision D5:** the channel, the details and their version, a status, the call's reference, the payment choice and everything else the data design lists. Each arrives with the task that first uses it. M1-15 makes the hash optional for a telephone session.

**What the application's role may do.** Select and insert on the table. Update on the one column `last_used_at`. Nothing else: no delete, no other column.

**Inherited assertions that change (D6).** In `backend/tests/isolation/catalogue.rs`, and nowhere else:

1. The list of tables that must exist gains `ordering_session`.
2. The list of expected unique rules gains the table's two.
3. The list of tables the application's role may select from gains `ordering_session`.
4. The assertion that neither role holds any further privilege on any table or column is made exact for this one table, and is unchanged for every other. For `ordering_session` the test asserts precisely: the application's role holds insert on the table and update on `last_used_at`, and no update on any other column, no delete, truncate, references, trigger or maintain, and no grant option; and the resolver's role holds nothing. The table is never simply skipped.

**Transactions.** Each request is one transaction, opened for the path's restaurant and location.

| Request | In the transaction |
|---|---|
| C3, no valid credential | Insert the session. Commit. Only then is the cookie sent |
| C3 with a valid credential, and C7 | Lock the session's row. Read the database's clock. Refuse if it has ended. Record the use. Commit |

The session's row is the first lock taken by anything that touches a session, as the plan's lock order has it: session, then quote, then location.

## Files this task may change

| File | Change |
|---|---|
| One new file in `db/migrations/`, `db/schema.sql`, `backend/.sqlx/` | The table, the snapshot and the metadata |
| `backend/src/ordering.rs`, or a folder of that name | New. Starting, resuming and reading a session. It takes values and returns outcomes, and knows nothing of HTTP |
| `backend/src/lib.rs` | One line that declares the module |
| `backend/src/config.rs` | The six settings, their validation and unit tests |
| `backend/src/http.rs` | The three error rows and `fields`; the three headers an error keeps; the session group and its limiter; the body limit. The group's routes are registered in this task's new file, so that M1-23 adds a route there |
| `backend/src/http/cors.rs` | Credentials, and the route's method and headers for a preliminary request |
| `backend/src/http/limit.rs` | Only what a second counter needs |
| New files under `backend/src/http/` | The two routes, the cookie and the forged-request check |
| `backend/Cargo.toml`, `backend/Cargo.lock` | Four crates already approved for this task in the plan's section 6: `sha2`, `hmac`, `rand` and `base64`. Their versions and what they bring are confirmed by V5. `subtle` is not added: nothing here compares a secret in the application |
| New test files under `backend/tests/` | This task's tests |
| `backend/tests/isolation/catalogue.rs` | The four named changes |
| `backend/tests/support/`, the tests' start helpers, and the existing test roots | Additions only: the one setting a start now needs, and a line that declares a new test module. **A test's setup may change. Its assertions may not.** Each place is listed in the report. `backend/src/http.rs` has one unit test that builds the error type, whose construction changes with the type and whose assertion does not |
| `dev/local.sh` | `make db-up` adds a missing key. `make run` removes a hand-set allowlist. By the amendment of 2026-12-29, the six names are added to M1-26's list of accepted names |
| `backend/tests/tooling.rs`, which M1-26 adds | By the amendment of 2026-12-29: the six names are added to its list of accepted names. A fixture's setup may change with them, and no assertion does |
| `.env.example` | Placeholders for the six settings |

Nothing else. In particular: nothing under `frontend/`, no change to `backend/src/pricing.rs` or `backend/src/menu/`, no seed change, and no workflow. `README.md` and the design documents are updated by Claude Code from Codex's report.

## Out of scope

- The cart, the quote, the details and everything of M1-23.
- Confirmation and acceptance (M1-08), and reading an order through the private link (M1-10).
- The telephone's session (M1-15), the QR channel (M2) and verification codes (M2).
- Any page change. The page first starts a session in M1-10.
- Removing ended sessions.
- Any deployed origin, and anything of M1-21.

## Acceptance criteria

**Starting and resuming**

1. C3 with the two headers and no cookie answers 201, with the answer's exact shape and `Cache-Control: no-store`, and sets one cookie with exactly the name, value form and attributes of "The cookie".
2. C3 again with that cookie answers 200, makes no session, sets no cookie, and returns the same `private_link`.
3. C3 with a cookie that is malformed, unknown or ended answers 201 with a new credential. The value presented is never stored or returned.
4. C7 with a valid credential answers 200 with the same shape and the same `private_link` as C3 gave. Every answer to a session request, a 400, 401, 403, 404 and 429 included, carries `Cache-Control: no-store`.
5. The worked example's four literal rows hold.

**The credential**

6. The stored value is the SHA-256 of the secret's bytes, and the secret is nowhere in the database.
7. C7 is 401, with the same body each time, for: no cookie; the cookie's name twice; another location's code in the value; a secret of the wrong length; a secret with a character outside the alphabet; a secret that matches no session; and a session of another location presented under this location's name.
8. A 401 to a request that presented a cookie for this location clears it. A 401 with no cookie sets none.
9. A session made at restaurant A is not found at restaurant B. The test presents, under B's cookie name, B's own code, a period and A's secret, so that the code comparison passes and only the lookup refuses it. It is 401.
10. A session is found by restaurant, location and hash together. A restaurant has one active location at a time, so the fixture makes a session at one location, deactivates it and activates the restaurant's other location, and presents that location's code with the first session's secret. It is 401. The same is shown on the `ordering` function directly, with both locations' identifiers.

**The session's life**

11. A session whose last use is older than the idle time, and separately one made longer ago than the longest life, is refused. The tests move the stored times.
12. A use moves `last_used_at`, and `expires_at` follows it, never past the longest life.
13. An ended session is not revived by C3 or C7.

**The forged-request check**

14. C3 is 403, makes no session and sets no cookie, for each of: no `X-LS-Request`; a value other than `1`; no `Origin`; `Origin: null`; two `Origin` values; an origin that is not one; `http://localhost:5173`; `http://127.0.0.1:5174`; and the allowed origin in capitals.
15. With the allowlist empty, C3 from the backend's own origin succeeds, and from `http://127.0.0.1:5173` is 403. The test starts the built program on a known port: the in-process helper binds port 0, which names no origin.
16. With a `Host` header naming another origin and an `Origin` to match, C3 is 403.
17. A refused request is counted by the limiter and has its one `request` line with status 403.
18. `make run` with `CORS_ALLOWED_ORIGINS` set by hand starts the backend without it.

**The cross-origin policy**

19. From the allowed origin, C3 and C7 carry the origin and `Access-Control-Allow-Credentials: true`, on a success and on a 401, 403, 404 and 429. From any other origin they carry neither.
20. The public profile and menu never carry the credentials header.
21. A preliminary request for POST to C3 that asks for `x-ls-request`, in any letter case, is 204 with each header at its exact value. One that asks for another header as well, or for PUT, is 404.
22. A preliminary request for GET to C3's address, and for POST to C7's, to the profile's and to the menu's, is 404.
23. Every row of M1-19's contract still holds for the profile and the menu.

**Errors and limits**

24. The three new errors have exactly their status, code and message, in the one shape, with the request's identifier.
25. A body one byte over the limit is 400 with its `fields` entry and writes no failure line. A body at the limit is accepted. With the database pool at one connection, a session request whose body has not finished arriving does not delay a request for the public menu.
26. The sixty-first session request in a minute from one address is 429, and the public pages' counter is unaffected. That another address is unaffected is shown in the limiter's unit test, because every local request comes from one address.
27. A preliminary request to a session route is counted by the session counter.

**The key and the settings file**

28. The built program stops at start, naming `PRIVATE_LINK_KEY`, when the key is missing, too short, too long, in capitals or not hexadecimal.
29. `make db-up` with no settings file writes one with a valid key, readable by its owner alone.
30. `make db-up` with a file that lacks the key adds one line, and every earlier byte is unchanged. Run again, it changes nothing.
31. `make db-up` with a valid key leaves the file byte for byte. With an invalid key, with the key twice, or with no key in a file others can read, it stops with its message and changes nothing.

**Secrecy**

32. With sessions started, resumed, read and refused, the captured log holds none of: a cookie, a credential, a secret, a hash, a link's keyed hash, the key or a public code.

**The database**

33. The application's role can select and insert on `ordering_session` and update `last_used_at`. An update of any other column, a delete and a truncate are each refused with PostgreSQL's code `42501`.
34. The four named catalogue changes are the only changes to an inherited assertion, and the catalogue test fails if the application's role is given any privilege on `ordering_session` beyond the three named.

**In a browser, recorded, in Chrome and Safari on macOS**

35. **Storing.** After C3 from the page on `http://127.0.0.1:5173`, the browser holds the cookie with its attributes, and a script on the page cannot read it.
36. **Sending.** A credentialed C7 from that page is read. The same call without credentials is 401.
37. **Preliminary requests.** The browser's own preliminary request for C3 is answered 204 and the POST follows. A call that adds another header is stopped by the browser.
38. **A forged request.** A form on a page at `http://127.0.0.1:5174` posts to C3. The browser sends it, with the cookie, because a port is not a site. The backend answers 403 and makes no session.
39. **`localhost` and `127.0.0.1`.** From a page at `http://localhost:5173` the cookie is not sent and the page cannot read an answer.
40. **Two restaurants.** Sessions at `all-hours` and `night-owl` are held together, and each C7 answers for its own.
41. **Ports.** A request to the development server on port 5173 carries the cookie. The record says so, and that only separate host names prevent it. Criteria 51 and 52 add what the owner's refinements require of it.

**Earlier work**

42. All 127 backend tests and all 60 frontend tests that pass on `main` once it holds M1-26, 187 in all, are present by name and pass, with no assertion changed but the four named. The nine tests M1-26 added are among them: see "Amendment: local database destination safety". The count was 118 and 60 once `main` held M1-25, and was corrected when M1-26 closed, on 2026-12-29. The count was 112 and 59 when this task was approved. M1-25 added six backend tests and one frontend test, and the count was corrected when it closed, on 2026-12-29.
43. With no allowlist and no session request, every answer is what it is on `main`. A POST to the public profile or menu, with and without the two headers, is still 404.

**Added by the owner's refinements of 2026-12-28**

44. **Idle time.** Each row of "What refreshes the idle time" holds: a C3 that resumes and a C7 move `last_used_at`; a request refused with 401, 403, 404 or 429, a preliminary request and a read of the public menu leave it exactly as it was.
45. **The absolute life.** A session made 23 hours 59 minutes ago and used a moment ago has an `expires_at` of its making plus 24 hours, and is refused one minute later however often it is used. The application's role cannot update `created_at`: the attempt is refused with `42501`.
46. **No second `Set-Cookie`.** No answer but a 201 from C3 and a clearing 401 carries `Set-Cookie`. A resumed session's cookie is never sent again, so its `Max-Age` is never renewed.
47. **Every case of "An ended session, and coming back"** gives its status and its cookie. After a C3 that follows an ended session, the old secret is still refused, and the new answer carries a different `private_link`.
48. **The 401's challenge.** Every 401 of a session request carries exactly `WWW-Authenticate: LS-Session realm="ordering"`. No other status carries the header. From the allowed origin, the answer names no exposed header.
49. **The link is not a credential here.** C7 with a valid `X-LS-Link` value and no cookie is 401. C3 with one makes a new session whose link is another.
50. **Every row of "Every answer of C3 and C7, case by case"** gives its status, its cookie and its body, field for field.
51. **In a browser, ports, from 8080 to 5173.** With the cookie seen on a request to port 5173, as criterion 41 records, the development server's output does not show it.
52. **In a browser, ports, from 5173 to 8080.** In Chrome and Safari, a script on the page at port 5173 tries to set a cookie named `__Host-ls-o-all-hours` with a well-formed value. The record says what each browser did, with no session held and with one held. Whatever it did, the planted value is never accepted: a C7 that presents it is 401, a C3 that presents it makes a session with a secret of its own, and a session already held is neither replaced nor adopted by it.
53. **Several locations.** With cookies held for `all-hours` and `night-owl`, a 401 at one clears only its own cookie, and a new session at one leaves the other's untouched.
54. **No sign-in prompt.** In Chrome and Safari, recorded: a 401 from C7 that carries the challenge raises no authentication prompt, when the page calls it with credentials and when its address is opened directly in a tab.

## Failure scenarios

1. **Another site posts to C3 or forges a request with the customer's cookie.** Refused with 403, and nothing is made. Criteria 14 and 38.
2. **A customer's credential is used at another restaurant, or another location.** Nothing is found. Criteria 7, 9 and 10.
3. **Someone plants a session in a browser.** A planted value is never adopted, and the cookie's prefix stops another host setting one. Criterion 3.
4. **A session outlives its limits,** or an ended one comes back. Criteria 11 and 13.
5. **A credential is read from a log, an address or the database.** Criteria 6 and 32.
6. **The key is missing, or `make db-up` damages a settings file.** Criteria 28 to 31.
7. **A browser refuses the cookie on `http://127.0.0.1`.** The work stops at V1. Nothing is weakened to get past it.
8. **A large or unreadable body.** 400, never 500, and never held in memory beyond the limit. Criterion 25.
9. **An address floods C3.** 429, with other addresses and the public pages unaffected. Criterion 26.
10. **Two C3 requests arrive together with no cookie.** Two sessions are made and the browser keeps one. The other ends by time. Nothing is shared between them.

## Feasibility checks

Codex runs these before implementing, in disposable copies with their own database, and removes them afterwards. A check that meets its stop condition stops the work and is reported. V1 is first.

| # | Check | Expected | Stop if |
|---|---|---|---|
| V1 | A cookie with the name, prefix and attributes above, set by `http://127.0.0.1:8080`, then a credentialed call from the page on port 5173, in Chrome and in Safari on macOS. Then what each browser sends to port 5173, and what it does when a script on port 5173 sets a cookie of that name | Unverified. Both store it and send it to both ports | Either refuses to store or send it. Codex then reports what each browser did and the alternatives listed under "The cookie". The owner decides. Production's attributes are not changed |
| V2 | A page on `http://localhost:5173` calls C7 with credentials, and posts to C3 | The cookie is not sent, and the page reads nothing | The cookie is sent |
| V3 | The browser's preliminary request for C3. Then a preliminary request for GET to the POST route | 204, then 404 | A route's method cannot be known to the layer without restructuring M1-18's router |
| V4 | A body over the limit, sent to C3 through the request layer | 400 with its entry, no failure line, and no more than the limit read | It needs a change this task does not name |
| V5 | The four crates: versions, licences, what each brings, and the source of randomness | The plan's versions, permissive licences, the system's random source, and no further crate or feature | A fifth crate or a new feature is needed, or a planned version is not available |
| V6 | The session's row locked and its one column updated, as the application's role under the policy | Both succeed, and an update of another column is refused | The grant on one column does not work with the policy |
| V7 | The key as a required setting | Every existing test still passes with no assertion changed, and each place that now supplies the key is listed. The tests that reject a named setting still name that setting, so the key is supplied by their helper or validated after the settings they name | An existing assertion would have to change |
| V8 | `make db-up` adding a key to an existing file, in POSIX shell | One line added, every other byte the same, on macOS's `sh`. Linux and `dash` join M1-19's deferred item, before the checks workflow is adopted | It cannot be done without rewriting the file |
| V9 | One request to C7 that carries 50 session cookies of the longest name and value, about 7 KB. Added on 2026-12-28 | Answered as any other, by the cookie for its own location | The HTTP library refuses a header of that size, or the answer is not the one the path's own cookie gives |

## Required tests

- **Integration, against the built program,** as the foundation tests start it: every row of "The order of the checks", the cookie's exact text, the forged-request refusals, the cross-origin rows, the errors, the limits and the log.
- **Integration, with the database:** the session's life with moved times, the credential's refusals, isolation between restaurants and between locations, the grants, and the catalogue test.
- **Unit:** the credential's form, the cookie's reading, the trusted origins, the keyed hash's literal values and the settings.
- **By hand, recorded:** the browser criteria, in both browsers, and `make db-up` against each kind of settings file.

## Verification

`make db-up`, `make migrate`, `make prepare` and `make check`, on a fresh database. Then each criterion as it describes, and by hand with `curl`, sending both headers and keeping the cookie: C3, C3 again, and C7. The report gives the commands and their real output, the result of each feasibility check, the browsers and their versions, each equivalent technique, the count of tests by program, and each place where an existing test's start now supplies the key.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition, each fault below is shown, in a disposable copy with that one change, to fail a named test or check, beside a passing control. None is committed.

1. The cookie without `HttpOnly`. Without `Secure`. Without `SameSite=Strict`. With a `Domain`.
2. The secret stored in place of its hash.
3. The secret written to a log line.
4. The credential's code not compared with the path's.
5. The session looked up without its location.
6. An ended session accepted, by the idle time and by the longest life.
7. A value presented to C3 adopted as the session.
8. A cookie named twice accepted.
9. The header check removed.
10. The origin check removed.
11. A missing `Origin` accepted.
12. The trusted origin taken from the request's `Host`.
13. With the allowlist empty, the check skipped.
14. The request's origin sent back with the credentials header, whatever it is.
15. The credentials header sent on the public profile.
16. A preliminary request approved for any method, and for any header.
17. The link's hash made without the key.
18. `make db-up` replacing an existing key. Rewriting another line.
19. A body over the limit answered 500. Read whole into memory.
20. A 401 answered as 500.
21. The session counter shared with the public pages'.
22. `Cache-Control: no-store` left off a session answer, and off its error.
23. A POST to the public menu answered 403.
24. The application's role given update on the whole of `ordering_session`.
25. A database connection held while a body is read.
26. The cookie sent again when a session is resumed, renewing its `Max-Age`.
27. `created_at` moved by a use, so that activity extends the 24 hours.
28. A refused request, and a preliminary request, counted as a use.
29. The 401 sent without its challenge. Sent with `Basic`.
30. A valid private link accepted in place of the cookie.
31. A 401 at one location clearing another location's cookie.

## Pending after this task

- **M1-23** builds the cart and the details on this session, and adds the routes that take PUT.
- **Ended sessions are never removed here.** The application's role cannot delete. M1-24 removes them.
- **M1-08** adds what locks a session, and M1-15 the telephone's session.
- **M1-21** lists deployed origins, verifies the cookie over HTTPS between two host names, and decides whether the API host's own origin is ever trusted there. It is not: the API host serves no page. It also honours two link keys while one is being replaced, before a deployed environment depends on links.
- **M1-22** carries the settings file's rules into the new tooling.
- **[M1-24](M1-24-customer-data-retention-and-deletion.md)** removes ended sessions and what they hold. It is Draft, and must be complete before any real customer's data is processed.
- **M1-10** builds the link's read, its limits and the page's handling of it, under "Two authorities" above, and measures the requests a realistic order makes against the session limit.

## How this task moves

**The owner approved this task on 2026-12-28,** with every condition of that approval met. Every feasibility check and stop rule stands, production's cookie security is not weakened, and the regression baseline is 112 backend and 59 frontend tests, which became 118 and 60 when M1-25 closed on 2026-12-29, and 127 and 60 when M1-26 closed that day. Codex runs the feasibility checks, V1 first, implements on the branch above, and reports. Claude Code reviews the changes and the evidence. The owner accepts. With the owner's authorization the branch is pushed, a pull request is opened and merged into `main`, and the task is closed. M1-23 follows, from `main` once it holds this task.

## Completion

**Completed, and accepted by the owner, on 2026-12-29,** on the acceptance review's verdict, "ready with minor issues". This section records the outcome. When the task was closed, the text above this section was changed in two places only: the status line and the branch's row. Times in UTC fall on 2026-12-30 where they are given.

- **Specification commits:** `4e556d6dee1463b40f2e9163c49aaa049a3c4628` approves this task. The amendments came with M1-25 and M1-26. `ed6960b3c3b27f0b9ffdeb80a972f1215e31c953`, "docs: record M1-26 merge and M1-06 prerequisites met", was local on `main` and is published with this task's branch.
- **Implementation commit:** `11fcfbb48c87c5b900850b9576a906cb40b1b422`, "feat(ordering): add ordering sessions and request security (M1-06)", on the branch `task/M1-06-ordering-sessions-and-request-security`. Twenty-four paths: fifteen changed and nine new. This is the commit that was verified.
- **What was built.**
  - **Two requests.** `POST /api/v1/o/{code}/sessions` starts a session, or resumes the one its cookie names. `GET /api/v1/o/{code}/session` reads it. Both answer with the six fields of "The two requests" and `Cache-Control: no-store`. One handler in `backend/src/http/sessions.rs` serves both, and `backend/src/ordering.rs` holds the session itself and knows nothing of HTTP.
  - **The credential and the cookie.** Thirty-two random bytes from the system's source, sent once in `__Host-ls-o-{code}` with `Secure`, `HttpOnly`, `SameSite=Strict`, `Path=/` and `Max-Age=86400`. Only the SHA-256 is stored. A session is found by restaurant, location and hash together, ends after two idle hours or 24 hours by the database's clock, and is never revived.
  - **The forged-request check.** A changing request carries `X-LS-Request: 1` and exactly one `Origin` that is on the allowlist or is the backend's own origin, which comes from configuration for both programs and never from the request.
  - **Cross-origin.** The credentials header is sent on the two session routes only. A preliminary request is answered for a route's own method and approved header, and is otherwise 404.
  - **Errors.** 400 `validation_failed`, 401 `unauthorized` with `WWW-Authenticate: LS-Session realm="ordering"`, and 403 `forbidden`. An error carries `fields`, which a handler supplies with `validation_failed` in `backend/src/http.rs`, and which the request layer carries through.
  - **Limits.** Session requests have their own counter. A body is read to its limit before any database connection is taken.
  - **The private link** is `/o/{code}/order#{id}.{keyed hash}`, signed with `PRIVATE_LINK_KEY`. Nothing reads it yet.
  - **The settings file.** `make db-up` adds a missing key as one line, to a file it has validated, and stops for an invalid key, a key given twice, or a file without a key that others can read by its mode or by an access-control entry. `make run` removes a hand-set allowlist. Frontend processes are not given the key.
  - **The database.** Migration `202612290001_ordering_session.sql` adds `ordering_session` with row-level security. The application's role may select, insert and update `last_used_at`, and nothing else.
  - **Four crates,** as the plan approved: `sha2` 0.11.3, `hmac` 0.13.0, `rand` 0.10.5 and `base64` 0.23.1. Each was already in the lock file through another crate, so it gains four lines and no package.
  - Nothing under `frontend/`, no seed change, no workflow, and nothing of M1-23.
- **Feasibility checks.** V1 stopped the work on 2026-12-28 over plain HTTP, as "Amendment: trusted local HTTPS" records. Run again on M1-25 as merged, it passed in Chrome 157 and Safari 27.3. V2 to V9 passed. V9 was repeated on the final files.
- **Independent review:** Claude Code's static review with the `architecture-reviewer`, on 2026-12-29. Its verdict was FAIL on two Low findings, and no security or isolation defect. R1: the error type could not carry a field path or reason that a handler supplies, which this task's "Errors" requires for M1-23. R2: the rule that the idle time is no more than the longest life had no test. Codex corrected both in three files, each with a test that fails when the defect returns, and the recheck found no required finding. Three optional findings, O1 to O3, are below.
- **Runtime verification by Codex,** on 2026-12-30 from 01:05 to 01:12 UTC, on a copy of the reviewed files with its own database projects.
  - All 55 acceptance criteria, the 10 failure scenarios, the 9 feasibility checks and the 31 deliberate faults were supported. The faults were 39 changes in Rust and two in the shell script, with two more for the frontend's environment and the access-control check, and each was caught beside a passing control.
  - `make check` passed twice on the candidate, each time with 147 backend tests (44 in the library, 8 development, 55 foundation, 13 isolation, 16 menu and 11 tooling) and 60 frontend tests, none failed, ignored, skipped or filtered. A gate on the commit beneath passed with the 127 and 60 it inherited.
  - All 187 inherited tests are present by name, with no assertion changed but the four named in the catalogue test. Twenty are new.
  - Live, over HTTPS with `make run` and a hand-set allowlist: the page's origin was refused, the API's own origin was served, both routes answered 400 with their one entry for a body over the limit, and a request with 50 session cookies was answered by its own.
  - The schema snapshot and the query metadata were unchanged by `make migrate` and `make prepare`.
- **Clean checkout by Claude Code, on 2026-12-30 from 01:22 UTC:** in an export of the implementation commit, with its own database project, volume, network and port, a cleared environment, an empty home folder and a build from nothing, offline.
  - **The gate.** `make db-up`, `make migrate`, `make prepare`, `make check` and `make seed` passed. `make db-up` wrote a settings file readable by its owner alone, with one valid key. Five migrations were applied and the seed wrote 105 rows. The gate passed with 147 backend and 60 frontend tests, and all 207 names are those of Codex's gates.
  - **Run again,** `make db-up` left the settings file byte for byte.
  - **By hand, with `curl`,** against the shipped program over plain HTTP on a loopback port: another origin and a missing `X-LS-Request` were each 403; a start was 201 with the cookie's exact text; a resume and a read were 200 with the same link and no cookie; no cookie was 401 with the challenge; a wrong secret was 401 with the challenge and the clearing cookie; a body one byte over the limit was 400 with its entry; an unknown code was 404. Every answer carried `Cache-Control: no-store` and no cross-origin header.
  - **The log** held one `request` line for each answer, with the answer's identifier and the route's pattern, and none of: a secret, the link's keyed hash, the key, the cookie's name, a public code or a password. The database held one row, with a hash of 32 bytes.
  - **Afterwards** all 164 exported files were byte for byte the same, the schema snapshot and the fifteen query metadata files among them. Only the checkout's own container, volume and network were removed. The containers, volumes and networks that existed before were unchanged, and the founder's own settings file was neither opened nor changed.
- **Exceptions and retries, none of them a fault of the product.** V1's first run stopped on Safari over plain HTTP, which M1-25 answered. In V1's second run a browser window was closed too early once, and both phases were repeated. In Codex's live check a fixture tried to give a restaurant a second active location and was refused by the database's own rule; the fixture was changed to use a restaurant of its own. `make prepare` writes query metadata with mode 0644 where three local copies were 0600; the bytes were the same, and Git records neither.
- **The owner's decisions at acceptance, on 2026-12-29.**
  - **The four recorded limits are accepted,** and no further browser or deliberate-fault verification was required before closure. They are under "Limitations" below.
  - **Criterion 54 is confirmed by the owner:** no sign-in prompt was observed in Chrome or in Safari.
  - **O1 and O2 are deferred to M1-22, and O3 to M1-23,** as the table below has them.
  - **The regression baseline for later tasks** is 147 backend and 60 frontend tests, 207 in all. Criterion 42 above names the 127 and 60 that this task inherited.
  - **The clean checkout of the committed implementation stayed mandatory,** and passed, above.
- **Limitations.**
  - The browser observations were made before the review's two corrections and were not repeated on the final files. The corrections changed the 400's entry and two tests, and the gate asserts the cookie and every header byte for byte on the final files.
  - The deliberate faults were shown on files whose fingerprints are those of the commit, and were not repeated in the final run or the clean checkout.
  - Codex's gates ran on a copy of the uncommitted files. The clean checkout above is the run on the commit.
  - Verified on macOS, on the founder's computer, only. Linux stays deferred, as V8 has it. Nothing here is evidence of deployed origins, other browsers or data retention.
- **Publication.** On 2026-12-29 the owner authorized pushing this branch, with the documentation commit beneath it, and opening a pull request into `main`. The merge was the owner's separate decision, and the next point records it.
- **Merged on 2026-12-29.** The owner merged pull request 8 into `main` as merge commit `5a42fa1a3ffce02afd3cb0dedb7d2d336ddc3579`, at 01:32 UTC on 2026-12-30, whose parents are `cb9ff030e9e3af845b8f09eff4d749203728967c` and the verified head, `181af5ed083d856a668ab2c33d3f87cc636d92f3`. Its content is that of the verified head: the two trees are the same. No workflow ran and no tag was added. With the owner's authorization the local `main` was brought up to it by fast-forward. Nothing was verified again after the merge: the merged content is the content that was verified.

### Deferred, and when each returns

By the owner's decision of 2026-12-29. Each is recorded in the review, and none blocks this task.

| Finding | What it is | Returns |
|---|---|---|
| O1 | Most of the settings-file rules of `make db-up` have no committed test: a new file's key and mode, the refusal by mode bits, an invalid key, the line break added before the key, and a second run that changes nothing. One test, on macOS only, covers the access-control refusal and one append. The task classes these checks as by hand, and they were made by hand on the final script | M1-22, at its formal review, with the tooling's tests |
| O2 | The key path of `make db-up` uses macOS's forms of `stat` and `ls`, and every first `make db-up` reaches it. Elsewhere it stops with "Cannot check .env permissions": it fails closed. The access-control check is kept | M1-22, in its second experiment, when the gate first runs on Linux |
| O3 | Two behaviours are correct and not asserted by a committed test: a body over the limit is answered 400 before the credential is looked at on the session's read, and one request may carry 50 session cookies. Both were shown live on the final files | M1-23, which adds routes to the same handler |

### What later tasks rely on

- **A route that needs the session** is registered in `backend/src/http/sessions.rs`, inside the session group, and so passes the session limiter, the preliminary-request rule and the forged-request check in that order. The preliminary-request rule knows the two routes of this task: a route that takes another method or header extends it.
- **A 400 names its fields.** A handler answers with `validation_failed` and its own list of entries. Every other error has an empty list. An entry is a path and a short reason code, never a sentence and never what a customer typed: nothing in the type enforces that, so each task's review does.
- **The cookie is set in one place,** after the transaction commits, and cleared only by a 401 to a request that presented one for that location.
- **The session's times** are read from the database's clock after the row is locked. `created_at` cannot be updated by the application's role.
- **Six settings** joined the list a development command accepts, which makes twenty-one. `PRIVATE_LINK_KEY` has no built-in value, and the program does not start without it.
- **Ended sessions are never removed here.** M1-24 removes them.
