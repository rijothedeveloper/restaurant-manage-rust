# Interface design

Status: Phase 2C closed on 2026-12-20 under the owner's authorization. The owner decided all fifteen of its decisions that day: fourteen approved, several with clarifications or provisionally, and one rejected and replaced. They are listed under "Decisions". Phase 2D closed on 2026-12-21 and added the sign-in and account-security requests in section 4.

## How to read this document

- It defines the interfaces of the one backend: what each group of callers can ask for, what comes back, and how failures and retries behave. It follows the approved [system architecture](../architecture/system-architecture.md), ADR-0001 to ADR-0005 and the approved [data design](../database/domain-and-data-design.md).
- It is an outline, not a specification of every field. It contains no code. The examples are illustrations of shape.
- Sign-in, sessions, credential formats and protection against cross-site requests were designed in Phase 2D, in the [security and operations design](../security/security-and-operations.md). This document says where each kind of caller must be authenticated, and section 4 lists the sign-in requests.
- Requirements are cited by identifier, for example C7, from [capabilities-and-requirements.md](../product/capabilities-and-requirements.md). "Data design D-23" means a decision in the data design.

| Label | Meaning |
|---|---|
| **Approved** | Already decided by the owner |
| **Recommended** | A proposal in this document. The "Decisions" register is the authority on what is approved |
| **Documented** | Read from the provider's official documentation on 2026-12-20. Sources are at the end |
| **Not stated** | Looked for in the provider's documentation and not found |
| **Provisional** | An assumption that design proceeds on until it is verified |
| **Developer testing** | Can only be settled by trying it, in the milestone named |

Nothing here has been built or run.

## 1. Conventions

### Groups

One backend serves six groups of callers. Each has its own path prefix, its own way of proving who is calling, and its own way of finding the restaurant.

| Group | Prefix | Caller | Authenticated by | Restaurant and location from |
|---|---|---|---|---|
| Customer ordering | `/api/v1/o/{code}` | A customer's browser | Nothing to see the menu. A session credential to build and confirm an order. The private link to see status | The public code in the path |
| Order screen | `/api/v1/screen` | A paired device | The device credential. For pairing, a pairing code issued by the owner's console | The public code at the start of the device credential or pairing code |
| Owner console | `/api/v1/console` | A signed-in owner | The owner's session | The owner's restaurant. A location named in the path must belong to it |
| Administrator | `/api/v1/admin` | The LogicShades administrator | The administrator's session, and a recorded support access to enter a restaurant | The restaurant named, after support access is recorded |
| Voice operations | `/api/v1/voice` | The voice provider, during a call | The provider's secret, and the per-call value | The public code at the start of the per-call value, which was issued when the call started from the number called |
| Provider notifications | `/hooks/{provider}` | Telnyx, OpenAI, Helcim | The provider's signature on each request | The number called, or the public code in the path |

One more path, `/internal/tick`, is called once a minute by Cloud Scheduler and by nothing else. On a developer's computer, where there is no scheduler, the development-only program makes the same call, with a local secret that is accepted in the `local` environment alone (owner, 2026-12-30; section 6, H6).

**These are the backend application's contracts.** From 2026-12-27 ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)) the target separates the two in production: Firebase Hosting serves the pages and their files on the web host, and the backend answers on an API host of its own, behind a load balancer, and is never reachable directly. Everything this document states about a status, a body or a header is what the backend answers, on the same paths in every environment. What the web host answers for itself, such as its 404 page for an unknown address, is in the [development and deployment architecture](../infrastructure/development-and-deployment.md), section 3. The page addresses the backend directly, at an API origin the frontend resolves in one place: the backend's own address in local development, the API host when deployed, and the page's own origin only when the backend serves the built page. Two things are added to the backend for it, first in task M1-19, for local development, by the owner's direction of 2026-12-27: answers that an exact list of the site's own origins may read; and an answer to a browser's permitted preliminary OPTIONS request from such an origin, which is a narrow exception to the rule that OPTIONS is 404 on every address. With no list configured the backend answers exactly as before. A third, a mark on every answer that it is not to be stored, comes with the first deployment.

**Fixed for cross-origin requests** (2E, decision P-8, approved by the owner on 2026-12-27 for task M1-19). The exact rows, with their tests, are in [task M1-19](../../tasks/M1-19-independent-local-development.md).

- **The allowlist** is the setting `CORS_ALLOWED_ORIGINS`: exact origins, compared as text, empty by default. With it empty no answer changes. In the `local` environment an entry must be `http://127.0.0.1` with an explicit port. **Approved by the owner on 2026-12-28, in task [M1-25](../../tasks/M1-25-trusted-local-https-and-development-domains.md), and not built:** the development-only program that ends TLS locally accepts exactly `https://order.logicshades.test:` and a port, and refuses the plain HTTP form. The shipped program, which the automated tests run, keeps the rule unchanged. Neither accepts the other's form. No wildcard, no `null`, no pattern, and never the request's own origin sent back.
- **It applies to addresses that begin with `/api/`,** and to nothing else.
- **An origin on the allowlist** gets `Access-Control-Allow-Origin` naming it, on every answer, the errors included. Any other origin, and a request with none, gets no such header, and is otherwise answered as before. `Vary: Origin` is added to every answer under `/api/`, beside whatever `Vary` it had.
- **OPTIONS.** A permitted preliminary request, which names an allowed origin, a registered route, an approved method and only approved headers, is answered 204 with `Access-Control-Allow-Methods` and `Access-Control-Max-Age: 600`. Every other OPTIONS request is 404 with `not_found`, as before. No `Allow` header is ever sent.
- **Approved so far:** the method GET. No request header, no credentials, and no answer header for the page to read. Each later task approves what it needs.
- **Decided by the owner on 2026-12-28, for the session's addresses.** The exact rows are in tasks [M1-06](../../tasks/M1-06-ordering-session-cart-details.md) and [M1-23](../../tasks/M1-23-cart-management-and-customer-details.md), of which M1-06 was approved by the owner on 2026-12-28 and M1-23 on 2026-12-29. The owner accepted the exact values of both on 2026-12-28. Credentials are allowed only on the session's routes, only for an origin on the allowlist, and never with a wildcard. A preliminary request is permitted only for the method its own route takes and for the headers approved for that route: `x-ls-request`, and `content-type` where a body is sent. One for another method is 404, which closes M1-19's finding O3.
- **It is not access control.** The request log, the limiter and the error shape are unchanged, a preliminary request is counted and logged like any other, and nothing about authentication, authorization or the restaurant's isolation depends on these headers.

**The restaurant is never a value the caller is free to choose.** It comes only from one of three things: the public code in a path, which is then checked against the credential presented; a credential LogicShades issued, which begins with that code; or the telephone number a provider reports. These are the sources the data design allows (D-7), and every database transaction is then opened for that restaurant.

### Trust boundaries

What each caller must present, and what that does and does not allow. How each credential is made, stored, ended and protected is in the [security and operations design](../security/security-and-operations.md), section B.

| Caller | Must present | Allows | Never allows |
|---|---|---|---|
| Anyone with a location's public code | Nothing | The location's public profile and its menu | Anything private. **A public code identifies a location. It never authorizes anything by itself** |
| A customer | The session credential | That one session: its cart, details, confirmation and payment | Another session, another order, or anything found by a telephone number alone (C12) |
| A holder of a private link | The link's secret, in a header | A read-only view of one order or checkout | Any change, any other order, any customer history (E7) |
| A device being paired | A pairing code the owner's console issued, valid once and briefly | Exchanging it for a device credential for that one location | Anything else |
| An order screen | The device credential | The orders, callbacks and controls of its one location, at the staff level | Another location, owner-only actions such as refunds and settings, and anything once revoked |
| The voice AI, during a call | The provider's secret and the per-call value | The seven operations, for that one call's session | Another restaurant, another call's session, any order not verified under D4, and anything after the call session has ended |
| An owner | The owner's session | Everything for the owner's own restaurant. Sensitive actions need the owner to authenticate again (A2) | Another restaurant |
| The administrator | The administrator's session, and a recorded support access for the restaurant entered | What support needs, and nothing before the access is recorded | Acknowledging an order, marking one ready, or a refund (A6). Authorization is checked on the server for every request, separately from the owner's, and every action is audited |
| A provider | A valid signature for that provider and, where there is one, that account | Delivering a notification, which is then checked against what the backend already knows | Naming a restaurant, an order or an amount that the backend then trusts. A notification only prompts the backend to look for itself |
| Cloud Scheduler | Google's signed token for the scheduler's own account. In the `local` environment alone, a local secret stands in for it (2E, decision P-8) | Running due work | Anything else. No other caller can use that path |

- A value that only identifies, such as a public code, an order number, a request reference or a provider's message identifier, is never accepted as proof of who is calling.
- Every request is authorized on the server, whatever the page that sent it chose to show (AGENTS.md).

### Structure and naming

- Paths are lower case with hyphens, and name things in the plural. Fields in requests and responses are lower case with underscores, matching the data design.
- A change of state is a named action on the thing it changes, for example `POST /orders/{id}/acknowledge`. It is not a general update of a status field. Each action is then one authorized, audited operation.
- Money is always a whole number of cents, in a field ending `_cents`. Where a person or the AI will read an amount aloud or show it, the response also carries the same amount as display text, so that nothing outside the backend formats or adds money.
- Times are in UTC, in the standard international text form. A response that a device uses for timers also carries the server's current time.
- Identifiers are the opaque values from the data design. An order's short number is a separate field, for people.

### Requests and responses

- Requests and responses are JSON.
- **Nothing secret is ever in a path or a query,** because request addresses are logged (architecture, "Logs and sensitive data"). Credentials travel in cookies or headers, and codes in bodies.
- A successful read returns the thing asked for. A list returns `items`, and `next_cursor` where the list is paged.
- **A business refusal is an outcome, not an error.** **Approved** (I-2): when a valid, authorized request is answered "no" by a business rule, the response is successful and says so in an `outcome` field, with a reason the caller can act on. An order that cannot be accepted, a payment that was declined and a status that had already changed are all outcomes. The web page and the voice AI then handle "no" as ordinary data.

### Errors

Errors are for requests that are wrong, not for answers that are "no". Every error has one shape:

```json
{
  "error": {
    "code": "validation_failed",
    "message": "The request could not be read.",
    "fields": [{ "field": "lines[0].quantity", "problem": "below_one" }],
    "request_id": "0195c2e4-7a10-7b2e-9a4f-2f0d6f1c8e11"
  }
}
```

| Status | Meaning | Examples |
|---|---|---|
| 400 | The request is malformed or fails validation | A missing field, a quantity of zero, an option that does not belong to the item, an option named twice in one line |
| 401 | The caller is not authenticated | No session, an expired device credential, a bad signature |
| 403 | The caller is authenticated and not allowed | A device attempting a refund |
| 404 | The thing does not exist for this caller | Also returned for another restaurant's data, so that nothing reveals its existence |
| 409 | The request conflicts with a durable record | A refund request reference replayed with a different amount (data design D-23) |
| 429 | Too many requests | Abuse limits (X5) |
| 503 | The service cannot take this request now | The database is temporarily unavailable (owner, 2026-12-22). The recovery hold, for a confirmation, a payment or a refund. Phase 2D (decision S-21) changed what else happens under the hold: every device is revoked, and nothing on an existing order can be changed until its restaurant reopens |
| 500 | An unexpected failure | The code `internal`, with no detail (2E, decision P-8) |

**For ordering sessions** (2E, decision P-8; written out on 2026-12-28 by the owner's decision D1 of that day, and accepted by the owner that day, with task [M1-06](../../tasks/M1-06-ordering-session-cart-details.md), which the owner then approved). Three rows join the four M1-18 built: 400 `validation_failed`, "The request could not be read."; 401 `unauthorized`, "Authentication is required."; and 403 `forbidden`, "This request is not allowed.". `fields` is filled only for a 400. Its `problem` is a short reason code and never a sentence, as M1-05 fixed for a malformed cart: the page chooses the words. The example above was corrected to show a code. A request that is wrong is never answered 500. **A 401 carries a challenge,** as RFC 9110 requires of every 401: the header `WWW-Authenticate`, naming a scheme of our own and a realm and nothing else. Its exact value is `LS-Session realm="ordering"`, a custom application authentication scheme, approved by the owner on 2026-12-28. **Where a body has several defects, the one reported is the first in the contract's field order** (owner, 2026-12-28), never the order in which the sender wrote the fields. The codes for each defect of a cart or of the details are in task [M1-23](../../tasks/M1-23-cart-management-and-customer-details.md).

**Fixed for the first implementation task** (2E, decision P-8, approved by the owner on 2026-12-21 for task M1-01).

- The codes in use: `validation_failed` (400), `not_found` (404), `unavailable` (503) and `internal` (500). The codes for the other statuses are in the [M1 implementation plan](../planning/m1-implementation-plan.md), section 2, and are pending.
- An unknown path, or a method a path does not take, is a 404 with `not_found`.
- Every response carries `X-Request-Id`, a version 7 UUID that the backend generates. One sent by the caller is ignored.
- `GET /health` answers 200 with `{"status":"ok"}`, or 503 with `unavailable` and no detail. It is not under `/api/v1`, and needs no credential. It is the one health path in every environment, and the uptime check and the release check of the security design read it. Its name does not end in z, because Google's documentation reserves some such paths on Cloud Run. There is no `/healthz` alias.

- The `code` is stable and meant for programs. The `message` is plain and safe to show.
- An error never reveals whether another customer, order or restaurant exists (C12).
- Every input is validated on the server, including every value sent by the voice AI and every provider notification (AGENTS.md).

**Fixed by the HTTP foundation** (2E, decision P-8, approved by the owner on 2026-12-22 for tasks M1-18 and M1-03). The owner revised it on 2026-12-23, after the independent review of M1-18. Each revised point is marked.

- **The codes built by M1-18:** `not_found` (404, "Not found."), `rate_limited` (429, "Too many requests."), `internal` (500, "Internal error.") and `unavailable` (503, "Service unavailable."). `validation_failed` is defined above and is first built by the task that first returns it.
- **The codes built by M1-06:** `validation_failed` (400, "The request could not be read."), `unauthorized` (401, "Authentication is required.", sent with `WWW-Authenticate: LS-Session realm="ordering"`) and `forbidden` (403, "This request is not allowed."). Every error now carries `fields`, which is empty for every status but 400. A handler supplies the entries of a 400, each a field path and a short reason code, and M1-06's only entry is `body` with `too_large`.
- **The entries built by M1-23,** for C4 and C5 (owner, 2026-12-28 and 2026-12-29). A 400 holds one entry: a path the contract names and one reason code, from `unreadable`, `missing`, `invalid`, `too_long`, `unknown_field`, `too_many` and pricing's own `below_one`, `unknown` and `repeated`. The table of defects and the order in which the first is chosen are in task [M1-23](../../tasks/M1-23-cart-management-and-customer-details.md), under "What a 400 says".
  - **A field the contract does not name** is refused with `unknown_field` at its parent's path: `body` for a field of the root, and `lines[i]` for a field of a line. Its own name and its value are never returned and never written to a log. An entry never holds anything a sender wrote.
  - **An identifier is accepted in its canonical form only:** 36 characters, as 8, 4, 4, 4 and 12 lower-case hexadecimal digits joined by hyphens. Upper case, no hyphens, braces, a `urn:uuid:` prefix or a space before or after is `invalid` at the identifier's path. One in the canonical form that names nothing on the menu is pricing's `unknown`.
  - **A body is read only when it is sent as JSON:** exactly one `Content-Type` whose media type is `application/json`, in any letter case, with any parameter ignored. Otherwise the entry is `body` with `unreadable`, as it is for a body that is not JSON or not an object.
  - **A number the JSON library cannot read at all,** such as `1e999` or a whole number of 400 digits, is `body` with `unreadable`: the whole body is refused as it is parsed, so no field can be named. A number that can be read and is not a whole number in range, such as `2.0`, `1e2` or `-0`, is `invalid` at its own path.
  - **`null` is not a way to leave a detail out.** It is `invalid` at that detail's path, and changes nothing.
- **A database failure has two answers.** When the database is temporarily unavailable the answer is 503 with `unavailable`: the wait for a connection ran out, a connection could not be opened, PostgreSQL refused the session, or an open session was lost. Any other database failure is unexpected and is answered 500 with `internal`. The class depends on the step that failed, obtaining a connection or running a statement, so the same PostgreSQL code can give either answer (2026-12-23). The exact classes are in task M1-18. Not every database error is an outage.
- **A panic in a handler** is answered 500 with `internal`.
- **A status that the backend has no code for never leaves it.** It is answered 500 with `internal`, and its original status is logged.
- **Every answer with a 5xx status has exactly one failure line in the log** (2026-12-23): its recorded cause, or, where none was recorded, its status. `/health` keeps its own line.
- **A method a path does not take** is answered 404 with `not_found`, as above, and the response carries no `Allow` header. HEAD is such a method on every route in M1, and a response to HEAD has no body (2026-12-23).
- **A value in a path that cannot be decoded,** such as `%FF` where a public code belongs, is answered 404 with `not_found`.
- **Past a request limit** the answer is 429 with `rate_limited`, for every method. Every request to a limited path is counted, whatever its method. Within the limit a method the path does not take is 404 (owner, 2026-12-23, replacing the decision of 2026-12-22, which left such a request uncounted and answered it 404 past the limit).
- **No error answer carries a detail.** What is logged for a failure, and what is never logged, is in the M1 implementation plan, section 2.
- `GET /health` is unchanged.

The four answers, each with the header `X-Request-Id` holding the same identifier:

```json
404   { "error": { "code": "not_found",    "message": "Not found.",
                   "fields": [], "request_id": "0195c2e4-7a10-7b2e-9a4f-2f0d6f1c8e11" } }
429   { "error": { "code": "rate_limited", "message": "Too many requests.",
                   "fields": [], "request_id": "0195c2e4-7a10-7b2e-9a4f-2f0d6f1c8e12" } }
500   { "error": { "code": "internal",     "message": "Internal error.",
                   "fields": [], "request_id": "0195c2e4-7a10-7b2e-9a4f-2f0d6f1c8e13" } }
503   { "error": { "code": "unavailable",  "message": "Service unavailable.",
                   "fields": [], "request_id": "0195c2e4-7a10-7b2e-9a4f-2f0d6f1c8e14" } }
```

**Fixed for the menu page** (2E, decision P-8, approved by the owner on 2026-12-24 for task M1-04). The page is not under `/api/v1`. It is HTML, and its errors stay in the one shape above. What follows is the backend serving the built page, which from 2026-12-27 is the local arrangement. In production the hosting platform serves the page and its files, with the same two headers, the content policy gaining one permitted connection for the API's origin, and a 404 for a malformed code ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)).

- `GET /o/{code}` answers the ordering page for any code in the public code's form. It looks nothing up and uses no database, so it also answers for a code that no restaurant has, and the page then learns from C1 that there is none. A code that is malformed or cannot be decoded is 404 with `not_found`.
- `GET /assets/{*path}` answers the page's own built files. A missing file, a directory, a path that leaves the directory and a value that cannot be decoded are each 404 with `not_found`. No redirect is ever issued.
- Any other method on either path, HEAD included, is 404, as on every route.
- These two paths answer 200 or 404, or 304 to a conditional request. A `Range` header is ignored.
- Every 200 answer of the two carries `Content-Security-Policy: default-src 'self'; frame-ancestors 'none'` and `X-Frame-Options: DENY`.
- Neither path is behind a request limit in M1.
- When the built files are absent, both are 404 and the application still starts.
- Each later page adds its own path: `/o/{code}/order` in M1-27, for the page M1-10 builds, and `/screen` in M1-13.

**No conflict with an earlier approved contract was found.** 503 already meant "the service cannot take this request now", for the recovery hold and for Google's identity service being out of reach, both later in this document, and `/health` already answers 503 when the database cannot be reached. The one change to approved text is the added example in the 503 row above. On 2026-12-23 the owner changed one answer in this block: past a request limit, a method the path does not take is 429, where the day before it was 404.

### Idempotency and retries

**Approved** (I-3): there is no general idempotency header. Every operation that creates an order or moves money has an identity of its own, as the data design requires.

| Operation | Its identity | A repeat |
|---|---|---|
| Confirm an order | The quote revision | Returns the first recorded outcome |
| Start a payment | The session: one open payment at a time | Returns the payment already open |
| Refund | A request reference the backend issues when the form is opened | An identical repeat returns the first result. A different one is refused with 409 |
| A staff action on an order | The version of the order the screen was showing, sent as `expected_version` | If the order has already moved, nothing changes, and the outcome carries the order as it now is |
| A provider notification | The provider's own identifier | Does nothing |
| Replace the cart | The whole cart, with the revision it was built on | An identical repeat returns the current revision and issues no new one, while that revision is still usable. A stale one changes nothing. Section 2 gives the full rule |
| Save session details | The values, with the details version they were built on | An identical repeat changes nothing. A stale one changes nothing |
| Ask to be called, or a catering inquiry | A submission identifier the backend issues, tied to the session or call | An identical repeat returns the first result. The same identifier with different information is a conflict. A new request has a new identifier |
| Flag an order, pause ordering, resolve an exception | The record it would create or close | Returns the record as it already is |

- Every read is safe to repeat.
- A caller that gets no answer repeats the same request. It never builds a new one.

### Versioning and compatibility

- **Approved** (I-11): one version, `v1`, in the path. Within it, changes only add: a new field, a new outcome reason, a new endpoint. Nothing is renamed or removed.
- The web pages were to ship in the same image as the backend, and so to change together. **From 2026-12-27** ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)) they are released separately, so a released page is an outside contract too: it must keep working against a newer backend. The rules that keep the two compatible are in the [development and deployment architecture](../infrastructure/development-and-deployment.md), "Compatibility rules". The other outside contracts are an order screen left open on a device, the voice provider's stored tool definitions, and the addresses registered with providers.
- The order screen's poll carries the oldest page version the backend still supports. An older page asks staff to reload it. It does not reload itself, because a browser may then refuse to play sound until someone touches the screen. After a reload the audible readiness check is done again (ER3). This is part of the M1 device test.
- The printed QR codes and published ordering addresses are a fourth outside contract. A location's public code never changes (data design).
- A breaking change to an outside contract would be a `v2` path, run beside `v1`. None is expected in M1 to M3.

### Pagination

Only a list that grows without limit is paged, by a cursor. In M1 to M3 that is the owner's order history. The active orders on the order screen, the menu and the exceptions list are returned whole.

## 2. Customer ordering

The same interface serves the web page and a page opened from a QR code. The channel is recorded when the session is created. **Corrected on 2026-12-28:** the QR code is M2 (E8, and the owner console's download of it), so M1 records no channel on a web session. The channel arrives with the first task that has a second one: M1-15, for the telephone.

| # | Request | Purpose | Milestone |
|---|---|---|---|
| C1 | `GET /o/{code}` | The location's name, address, hours, notices, payment options, and whether it can take orders now with the reason if not (ER1) | M1 |
| C2 | `GET /o/{code}/menu` | Categories, items, modifier groups and options, with prices and sold-out state | M1 |
| C3 | `POST /o/{code}/sessions` | Start an ordering session. Sets the session credential, and returns the private link. A page opened from a QR code says so, and the session is recorded as QR (E8), from M2 | M1, task M1-06. The QR marking is M2 |
| C4 | `PUT /o/{code}/session/cart` | Replace the cart, naming the revision it was built on. Prices it and returns a quote revision | M1, task M1-23 |
| C5 | `PUT /o/{code}/session/details` | Pickup name, contact number, the allergy answer, special instructions, the choice about texts, and the payment choice | M1, task M1-23, for the name, the number, the allergy answer and the choice about texts. The M1 web checkout has no special instructions (P-4), and its only payment choice is pay at pickup |
| C6 | `POST /o/{code}/session/confirmation` | Confirm a quote revision | M1 |
| C7 | `GET /o/{code}/session` | The session's own state: its current quote, details and last outcome, and from M2 the identifier to use for its next callback submission. Used after a refresh | M1. Task M1-06 for the session alone, M1-23 for the quote and details, M1-08 for the last outcome |
| C8 | `GET /o/{code}/tracking` | Read-only status of the order or checkout, for the private link (E7) | M1 basic, task M1-27. M2 full, M3 with payment states |
| C9 | `POST /o/{code}/session/verification-code` and `POST .../verification-code/check` | Send a code to the contact number, and check it (E6) | M2 |
| C10 | `PUT /o/{code}/session/callback-requests/{submission}` | Ask to be called, carrying the unconfirmed cart (E4, C5). The submission identifier comes from C7 | M2 |
| C11 | `PUT /o/{code}/session/catering-inquiries/{submission}` | The catering inquiry form (G4), in the same way | M2 |
| C12 | `POST /o/{code}/session/payment` | Start an online payment for a quote revision, with the customer's tip choice where tipping is on (F8) | M3 |
| C13 | `POST /o/{code}/session/payment/attempted` | The browser reports that Helcim's form returned a result | M3 |

**The menu.** A size is shown and returned as the full price of each size, although it is stored as an addition (data design D-9). The page never adds prices together to show a total: every total comes from a quote.

**C1 and C2 in detail.** **Approved** by the owner on 2026-12-22, for task M1-03: the field names, the naming conventions and the structure, with three clarifications that are applied below. They cover an item with a required group that cannot be satisfied, the pricing contract, and the reason codes. This is the one place the contract is written. It was built by M1-03, which was completed on 2026-12-24.

Rules for both requests:

- **Access.** Neither needs a credential. Both are behind one request limit for an address (security design, section E).
- **Not found.** An unknown code, a code not in the public code's form, a code that cannot be decoded, a location that is not active, and a restaurant that is suspended or offboarded are all answered 404 with `not_found`, with the same body. Nothing tells them apart.
- **Outside hours.** A restaurant that is active and outside its hours is answered 200. Its profile and its menu stay readable, and C1 says why an order cannot be placed.
- **Identifiers.** A UUID in its usual lower-case text form.
- **Instants.** UTC, as `YYYY-MM-DDTHH:MM:SSZ`, in whole seconds. `as_of` is the database's time at which the answer was worked out, with the part of a second dropped.
- **Time zone.** `time_zone` is the location's named zone, such as `America/Chicago`. Every count of minutes in `hours` is on that zone's wall clock. Every instant is UTC.
- **Money.** Whole cents, in a field ending `_cents`, with its display text beside it. The text is a dollar sign, the dollars with no separator, a period and two digits: `$8.99`, `$1250.00`. An amount that an option adds is written with a plus sign: `+$1.00`, `+$0.00`.
- **Presence.** No field is ever absent. A field is `null` only where the table says it can be. A list with nothing in it is `[]`, never `null` and never absent.
- **Yes or no** fields begin with `is_` or `has_`, as in the data design.

C1, `GET /api/v1/o/{code}`:

| Field | Type | Null | Meaning |
|---|---|---|---|
| `restaurant.name` | Text | No | The restaurant's name |
| `location.code` | Text | No | The public code in the address |
| `location.name` | Text | No | The location's name |
| `location.address` | Text | No | Its address, as one line |
| `location.contact_number` | Text | No | The restaurant's own public telephone number |
| `location.time_zone` | Text | No | The location's named time zone |
| `location.preparation_minutes` | Whole number, zero or more | No | The estimated preparation time |
| `hours` | List | No. Empty when the location has no hours | One entry for each service period, ordered by `weekday` and then `opens_minute` |
| `hours[].weekday` | 1 to 7 | No | The day the period begins on. 1 is Monday and 7 is Sunday |
| `hours[].opens_minute`, `hours[].closes_minute` | Whole numbers | No | **Business hours:** when the restaurant is open to customers. Minutes after local midnight of that weekday. A value of 1440 or more is on the next calendar day |
| `hours[].ordering_starts_minute`, `hours[].ordering_stops_minute` | Whole numbers | No | **Ordering hours:** when a new order can be placed, inside the business hours, counted the same way |
| `is_business_open` | Yes or no | No | Whether `as_of` is inside the business hours of a period |
| `ordering.is_available` | Yes or no | No | Whether an order can be placed at `as_of`: it is inside the ordering hours of a period |
| `ordering.reason` | Text | Yes, exactly when `is_available` is yes | `outside_hours`: the location has hours, and this moment is outside its ordering hours. `no_hours`: the location has no service period |
| `ordering.next_opening_at` | An instant | Yes. Present exactly when the reason is `outside_hours` | The next moment at which ordering starts. Always later than `as_of`. A period whose ordering hours are lost to a clock change on some date is passed over for that date (owner, 2026-12-24) |
| `payment_options` | List of text | No | In M1, `["pay_at_pickup"]` |
| `notices` | List | No. Empty in M1 | The location's notices |
| `as_of` | An instant | No | |

A period runs from its start up to, and not including, its end. Hours are written as minutes and evaluated as actual instants in the location's time zone (approved by the owner on 2026-12-22). The exact rules, including the nights the clocks change, are in the data design, section 4.

**The reason codes are shared.** `outside_hours` and `no_hours` mean the same wherever an order is refused for the hours: here, and on `not_accepted` when a confirmation is refused (C6). The owner asked for one set of codes on 2026-12-22.

**Example 1. Open and accepting orders.** Complete. `GET /api/v1/o/all-hours`, at 12:15 pm in Los Angeles.

```json
{ "restaurant": { "name": "All Hours" },
  "location": { "code": "all-hours", "name": "Main", "address": "1 Demo St",
                "contact_number": "+12025550101", "time_zone": "America/Los_Angeles",
                "preparation_minutes": 15 },
  "hours": [
    { "weekday": 1, "opens_minute": 0, "closes_minute": 1440, "ordering_starts_minute": 0, "ordering_stops_minute": 1440 },
    { "weekday": 2, "opens_minute": 0, "closes_minute": 1440, "ordering_starts_minute": 0, "ordering_stops_minute": 1440 },
    { "weekday": 3, "opens_minute": 0, "closes_minute": 1440, "ordering_starts_minute": 0, "ordering_stops_minute": 1440 },
    { "weekday": 4, "opens_minute": 0, "closes_minute": 1440, "ordering_starts_minute": 0, "ordering_stops_minute": 1440 },
    { "weekday": 5, "opens_minute": 0, "closes_minute": 1440, "ordering_starts_minute": 0, "ordering_stops_minute": 1440 },
    { "weekday": 6, "opens_minute": 0, "closes_minute": 1440, "ordering_starts_minute": 0, "ordering_stops_minute": 1440 },
    { "weekday": 7, "opens_minute": 0, "closes_minute": 1440, "ordering_starts_minute": 0, "ordering_stops_minute": 1440 } ],
  "is_business_open": true,
  "ordering": { "is_available": true, "reason": null, "next_opening_at": null },
  "payment_options": ["pay_at_pickup"],
  "notices": [],
  "as_of": "2026-12-23T20:15:00Z" }
```

**Example 2. Open, and outside ordering hours.** Complete. `GET /api/v1/o/night-owl`, on Wednesday 23 December 2026 at 2:15 pm in Chicago. Lunch is open until 2:30 pm and stopped taking orders at 2:00 pm. Ordering starts again at 5:00 pm, which is 23:00 UTC.

```json
{ "restaurant": { "name": "Night Owl" },
  "location": { "code": "night-owl", "name": "Downtown", "address": "3 Demo St",
                "contact_number": "+12025550103", "time_zone": "America/Chicago",
                "preparation_minutes": 20 },
  "hours": [
    { "weekday": 2, "opens_minute": 1020, "closes_minute": 1320, "ordering_starts_minute": 1020, "ordering_stops_minute": 1290 },
    { "weekday": 3, "opens_minute": 660,  "closes_minute": 870,  "ordering_starts_minute": 660,  "ordering_stops_minute": 840 },
    { "weekday": 3, "opens_minute": 1020, "closes_minute": 1320, "ordering_starts_minute": 1020, "ordering_stops_minute": 1290 },
    { "weekday": 4, "opens_minute": 660,  "closes_minute": 870,  "ordering_starts_minute": 660,  "ordering_stops_minute": 840 },
    { "weekday": 4, "opens_minute": 1020, "closes_minute": 1320, "ordering_starts_minute": 1020, "ordering_stops_minute": 1290 },
    { "weekday": 5, "opens_minute": 1020, "closes_minute": 1500, "ordering_starts_minute": 1020, "ordering_stops_minute": 1470 },
    { "weekday": 6, "opens_minute": 1020, "closes_minute": 1500, "ordering_starts_minute": 1020, "ordering_stops_minute": 1470 },
    { "weekday": 7, "opens_minute": 660,  "closes_minute": 900,  "ordering_starts_minute": 660,  "ordering_stops_minute": 870 } ],
  "is_business_open": true,
  "ordering": { "is_available": false, "reason": "outside_hours",
                "next_opening_at": "2026-12-23T23:00:00Z" },
  "payment_options": ["pay_at_pickup"],
  "notices": [],
  "as_of": "2026-12-23T20:15:00Z" }
```

Friday's and Saturday's periods close at 1:00 am the next day, written as 1500, and stop taking orders at 12:30 am, written as 1470. Monday has no period.

**Example 3. Outside business hours.** Complete. The same location on Monday 21 December 2026 at noon in Chicago. Monday has no period. Ordering next starts on Tuesday at 5:00 pm.

```json
{ "restaurant": { "name": "Night Owl" },
  "location": { "code": "night-owl", "name": "Downtown", "address": "3 Demo St",
                "contact_number": "+12025550103", "time_zone": "America/Chicago",
                "preparation_minutes": 20 },
  "hours": [
    { "weekday": 2, "opens_minute": 1020, "closes_minute": 1320, "ordering_starts_minute": 1020, "ordering_stops_minute": 1290 },
    { "weekday": 3, "opens_minute": 660,  "closes_minute": 870,  "ordering_starts_minute": 660,  "ordering_stops_minute": 840 },
    { "weekday": 3, "opens_minute": 1020, "closes_minute": 1320, "ordering_starts_minute": 1020, "ordering_stops_minute": 1290 },
    { "weekday": 4, "opens_minute": 660,  "closes_minute": 870,  "ordering_starts_minute": 660,  "ordering_stops_minute": 840 },
    { "weekday": 4, "opens_minute": 1020, "closes_minute": 1320, "ordering_starts_minute": 1020, "ordering_stops_minute": 1290 },
    { "weekday": 5, "opens_minute": 1020, "closes_minute": 1500, "ordering_starts_minute": 1020, "ordering_stops_minute": 1470 },
    { "weekday": 6, "opens_minute": 1020, "closes_minute": 1500, "ordering_starts_minute": 1020, "ordering_stops_minute": 1470 },
    { "weekday": 7, "opens_minute": 660,  "closes_minute": 900,  "ordering_starts_minute": 660,  "ordering_stops_minute": 870 } ],
  "is_business_open": false,
  "ordering": { "is_available": false, "reason": "outside_hours",
                "next_opening_at": "2026-12-22T23:00:00Z" },
  "payment_options": ["pay_at_pickup"],
  "notices": [],
  "as_of": "2026-12-21T18:00:00Z" }
```

**Example 4. No hours.** Complete. `GET /api/v1/o/closed-cafe`.

```json
{ "restaurant": { "name": "Closed Cafe" },
  "location": { "code": "closed-cafe", "name": "Park", "address": "4 Demo St",
                "contact_number": "+12025550104", "time_zone": "America/New_York",
                "preparation_minutes": 10 },
  "hours": [],
  "is_business_open": false,
  "ordering": { "is_available": false, "reason": "no_hours", "next_opening_at": null },
  "payment_options": ["pay_at_pickup"],
  "notices": [],
  "as_of": "2026-12-23T20:15:00Z" }
```

C2, `GET /api/v1/o/{code}/menu`:

| Field | Type | Null | Meaning |
|---|---|---|---|
| `categories` | List | No. Empty when there is nothing to show | Ordered by the category's display order and then its identifier. An archived category, and one with no item to show, is absent |
| `categories[].id`, `.name` | Identifier, text | No | |
| `categories[].items` | List | No. Never empty | Ordered by the item's display order and then its identifier. An archived item is absent. So is an item with a required group that cannot be satisfied: one whose least is 1 or more and that has fewer options to show than its least. This holds for a size group and for any other required group. A sold-out item is present |
| `items[].id` | Identifier | No | The value C4 sends as `item_id` |
| `items[].name` | Text | No | |
| `items[].description` | Text | No. May be the empty text | |
| `items[].price_cents`, `.price_text` | Whole cents, and its text | No | For an item without sizes, its price. For an item with sizes, the full price of its cheapest size shown |
| `items[].has_sizes` | Yes or no | No | Whether the item has sizes. When it has, `price_cents` is the least it can cost, and the page says "from" |
| `items[].is_sold_out` | Yes or no | No | Whether the item is sold out at `as_of` |
| `items[].dietary_labels` | List of text | No. May be empty | The restaurant's own statements about the item, such as `vegetarian`, in the order the restaurant gave them. They are never a statement that the item is safe for an allergy |
| `items[].modifier_groups` | List | No. May be empty | Ordered by the group's place on the item and then its identifier. An optional group, one whose least is 0, is absent when it has no option to show, and its item is still shown |
| `modifier_groups[].id`, `.name` | Identifier, text | No | |
| `modifier_groups[].is_size` | Yes or no | No | Whether the group is the item's sizes. An item has at most one |
| `modifier_groups[].min_options`, `.max_options` | Whole numbers | No | The fewest and the most options a customer may choose. A size group has 1 and 1. A least of 1 or more makes the group required |
| `modifier_groups[].options` | List | No. Never empty | Ordered by the option's display order and then its identifier. An archived option is absent |
| `options[].id` | Identifier | No | A value C4 sends in `option_ids` |
| `options[].name` | Text | No | |
| `options[].price_cents`, `.price_text` | Whole cents, and its text | No | **In a size group, the full price of the item at that size.** In any other group, what the option adds |
| `as_of` | An instant | No | |

C2 does not carry an item's other spoken names, whether it is taxable, or whether it needs staff. Those are for the backend's own use. Availability is carried by what is present, by `is_sold_out`, and by C1's `ordering`.

**The pricing contract.**

- **A size option's price is a full price:** what one unit of the item costs at that size, before any other option.
- **Every other option's price is an addition,** written with a plus sign.
- **An item's own price is a starting price.** For an item with sizes it is the full price of its cheapest size shown. It is never added to a size's price: choosing a size replaces it.
- **The server is the authority for every final price.** The page shows these texts and adds nothing. What a cart costs comes only from a quote (C4).

**Example 5. A whole menu.** Complete: this is everything C2 returns for the seeded Closed Cafe. `GET /api/v1/o/closed-cafe/menu`.

```json
{ "categories": [
    { "id": "01900000-0000-7000-8002-000000000301", "name": "Dosa", "items": [
        { "id": "01900000-0000-7000-8003-000000000301", "name": "Masala Dosa",
          "description": "Crisp rice crepe filled with spiced potato.",
          "price_cents": 899, "price_text": "$8.99", "has_sizes": true,
          "is_sold_out": false, "dietary_labels": ["vegetarian"],
          "modifier_groups": [
            { "id": "01900000-0000-7000-8004-000000000301", "name": "Size", "is_size": true,
              "min_options": 1, "max_options": 1, "options": [
                { "id": "01900000-0000-7000-8005-000000000301", "name": "Regular",
                  "price_cents": 899, "price_text": "$8.99" },
                { "id": "01900000-0000-7000-8005-000000000302", "name": "Large",
                  "price_cents": 1199, "price_text": "$11.99" } ] },
            { "id": "01900000-0000-7000-8004-000000000306", "name": "Filling", "is_size": false,
              "min_options": 1, "max_options": 1, "options": [
                { "id": "01900000-0000-7000-8005-000000000314", "name": "Potato",
                  "price_cents": 0, "price_text": "+$0.00" },
                { "id": "01900000-0000-7000-8005-000000000315", "name": "Paneer",
                  "price_cents": 150, "price_text": "+$1.50" } ] },
            { "id": "01900000-0000-7000-8004-000000000302", "name": "Spice level", "is_size": false,
              "min_options": 1, "max_options": 1, "options": [
                { "id": "01900000-0000-7000-8005-000000000304", "name": "Mild",
                  "price_cents": 0, "price_text": "+$0.00" },
                { "id": "01900000-0000-7000-8005-000000000305", "name": "Medium",
                  "price_cents": 0, "price_text": "+$0.00" },
                { "id": "01900000-0000-7000-8005-000000000306", "name": "Hot",
                  "price_cents": 0, "price_text": "+$0.00" } ] },
            { "id": "01900000-0000-7000-8004-000000000303", "name": "Extras", "is_size": false,
              "min_options": 0, "max_options": 2, "options": [
                { "id": "01900000-0000-7000-8005-000000000307", "name": "Extra sambar",
                  "price_cents": 100, "price_text": "+$1.00" },
                { "id": "01900000-0000-7000-8005-000000000308", "name": "Ghee",
                  "price_cents": 75, "price_text": "+$0.75" } ] } ] },
        { "id": "01900000-0000-7000-8003-000000000302", "name": "Plain Dosa",
          "description": "Crisp rice crepe.",
          "price_cents": 749, "price_text": "$7.49", "has_sizes": false,
          "is_sold_out": true, "dietary_labels": ["vegetarian", "vegan"],
          "modifier_groups": [] } ] },
    { "id": "01900000-0000-7000-8002-000000000302", "name": "Drinks", "items": [
        { "id": "01900000-0000-7000-8003-000000000305", "name": "Mango Lassi",
          "description": "",
          "price_cents": 399, "price_text": "$3.99", "has_sizes": true,
          "is_sold_out": false, "dietary_labels": [],
          "modifier_groups": [
            { "id": "01900000-0000-7000-8004-000000000304", "name": "Size", "is_size": true,
              "min_options": 1, "max_options": 1, "options": [
                { "id": "01900000-0000-7000-8005-000000000310", "name": "Small",
                  "price_cents": 399, "price_text": "$3.99" },
                { "id": "01900000-0000-7000-8005-000000000311", "name": "Large",
                  "price_cents": 549, "price_text": "$5.49" } ] } ] },
        { "id": "01900000-0000-7000-8003-000000000306", "name": "Masala Chai",
          "description": "Spiced milk tea.",
          "price_cents": 249, "price_text": "$2.49", "has_sizes": false,
          "is_sold_out": false, "dietary_labels": ["vegetarian"],
          "modifier_groups": [] } ] } ],
  "as_of": "2026-12-23T20:15:00Z" }
```

What the example shows, and what the seed holds that it does not show:

| Case | In the example | In the seed, and left out of C2 |
|---|---|---|
| A regular item | Plain Dosa, Masala Chai | |
| An item with sizes | Masala Dosa, Mango Lassi. Each shows its cheapest size, with `has_sizes` | |
| A required group that is not a size | Filling and Spice level, each with a least of 1 | |
| A required option that costs more | Paneer, in Filling, at `+$1.50` | |
| An optional group | Extras, with a least of 0 and a most of 2 | |
| A sold-out item | Plain Dosa | |
| An archived size option | | Masala Dosa's third size, Family, stored as an addition of 700. Option `…0303` is absent |
| An item whose sizes are all archived | | Mini Dosa, item `…0304`, with its two archived sizes. The item is absent and the menu still loads |
| An item whose other required group has no option left | | Rava Dosa, item `…0309`, whose required group Batter has two archived options. The item is absent |
| An optional group with no option left | Masala Chai is shown, with no group | Its optional group Sweetener, whose one option is archived |
| An archived item | | Paper Dosa, item `…0303` |
| A category with nothing to show | | Specials, whose one item is archived |
| An archived category | | Seasonal, with an item that is not archived |
| Dietary labels | One, two and none | |

- **Stored and shown.** Masala Dosa's base price is 899. Large is stored as an addition of 300 and shown as 1199. One Large with Paneer costs 1199 + 150 = 1349, and never 899 + 1199 + 150. Mango Lassi's base price is 399, and its Large is stored as 150 and shown as 549. The page shows these and never adds to them. What a cart costs comes only from a quote (C4).
- The menus of the other two seeded restaurants are not written here. The seed files hold them.

**The cart is replaced whole.** **Approved** (I-4): the page keeps the cart on the device (E3), and sends all of it each time it changes. The backend prices it and answers with a quote revision. There are no separate "add a line" or "remove a line" requests, so a lost answer or a repeated request cannot leave the two sides disagreeing.

```json
PUT /api/v1/o/spice-garden/session/cart
{ "based_on_revision": 2,
  "lines": [
    { "item_id": "0195…a1", "quantity": 2, "option_ids": ["0195…c4", "0195…d9"] },
    { "item_id": "0195…b7", "quantity": 1, "option_ids": [] } ] }
```

```json
{ "quote": {
    "revision": 3,
    "lines": [
      { "name": "Chicken Biryani", "quantity": 2, "options": ["Large", "Medium spice"],
        "line_total_cents": 3398, "line_total_text": "$33.98" },
      { "name": "Garlic Naan", "quantity": 1, "options": [],
        "line_total_cents": 399, "line_total_text": "$3.99" } ],
    "subtotal_cents": 3797, "tax_cents": 313, "total_cents": 4110, "total_text": "$41.10",
    "pickup_estimate_minutes": 25 },
  "problems": [] }
```

- **The quote holds every line the customer asked for.** Nothing is dropped.
- `problems` lists what stops this cart being ordered as it is. Each is one of two kinds:
  - **The customer must change the cart:** an item that is sold out, with alternatives; an item that is no longer offered, with alternatives; a chosen option that is no longer offered; a category not offered at the pickup time; a required choice not made, or more options chosen than a group allows; more of one item on a line than is allowed (B5, B4). A revision with a problem of this kind cannot be confirmed. Confirming it returns `incomplete`.
  - **Staff must decide:** an item marked as needing staff (B3). The line stays on the quote, and confirming it returns `needs_staff`. The order is never accepted without it.
- When the same cart is priced again and nothing has changed, the current revision is returned and no new one is issued, while that revision is still usable. A second tab therefore does not force a needless reconfirmation. The full rule is under "Stale, repeated and out-of-order requests".
- On the web, an unknown item, an option that does not belong to its item, an option named twice in one line, or a quantity below one, is a 400. A sold-out item, an item or an option that is no longer offered, and a quantity above the most for one line are problems, not errors.

**Fixed for pricing** (2E, decision P-8, approved by the owner on 2026-12-26 for task M1-05). The exact rules, with their precedence and worked amounts, are in [task M1-05](../../tasks/M1-05-pricing-and-tax.md).

| Kind of problem | Who must act | When | Carries |
|---|---|---|---|
| `unavailable` | The customer | The item is archived, its category is archived, or a required group has too few options left | The line, and alternatives |
| `sold_out` | The customer | The item is sold out for the business day | The line, and alternatives |
| `option_unavailable` | The customer | A chosen option is archived, on an item that can still be ordered | The line, the group and the option |
| `choice_required` | The customer | Fewer options of a group than its least. Never given where no valid choice exists | The line and the group |
| `too_many_options` | The customer | More options of a group than its most | The line and the group |
| `quantity` | The customer | More of one item on a line than the most, which is 50 | The line |
| `needs_staff` | Staff | The item is marked as needing staff | The line |

- **An item-level problem, `unavailable` or `sold_out`, is its line's only problem.** Problems are listed by line, and within a line in the table's order.
- **Alternatives** are up to three items of the same category, in the menu's order, that can be ordered, are not sold out, are not marked as needing staff, and are not the item itself. Each is an identifier and a name. The list may be empty.
- **A malformed cart is refused whole, and nothing is priced.** The answer names the first defect, by line and then in this order: a quantity below one, at `lines[i].quantity`; an item that is not on this location's menu, at `lines[i].item_id`; an option that is not one of that item's, or that was already named in the line, at `lines[i].option_ids[j]`. An identifier of another location or another restaurant is answered exactly as one that never existed. A defect of the cart as a whole is at `lines`.
- **An empty cart is priced,** with no lines and zero amounts. It cannot be confirmed (P-10).
- **A cart with a problem is priced provisionally.** Every line is kept and priced exactly as it was sent, an archived option and a quantity above the most included, and every line counts in the subtotal, the tax and the total. Nothing is substituted, assumed or dropped. A quote with a problem the customer must change cannot be confirmed.
- **The amounts.** One unit is the item's base price plus what each chosen option adds, a size included, with nothing counted twice. Tax is calculated once, on the order's taxable subtotal, and rounded half up to the cent. An option is taxed as its item is.
- **Once an order is accepted, or while a payment is started or unknown,** C4, C5 and C12 change nothing and answer with the outcome `locked` and the reason. The page then shows the session's state from C7.
- **One thing is never lost to `locked`.** An allergy answer of yes or uncertain that arrives after the order was accepted, from the web or through `set_order_details`, raises the allergy warning on the accepted order, as an allergy disclosed after acceptance (B7). The answer is still `locked`, and it says that the restaurant has been alerted and has not confirmed any accommodation.

**Stale, repeated and out-of-order requests.** Both the cart and the details carry a number that only rises: the quote's revision, and a version of the session's details. Every change names the number it was built on. The same rule serves the web page and the voice AI.

| A request to replace the cart arrives | Result |
|---|---|
| Built on the current revision, with a different cart | A new revision |
| With exactly the cart of the current revision, whatever it says it was built on, while that revision is still usable | The current revision is returned. No new one is issued. This is a repeat |
| With exactly the cart of the current revision, **built on that revision,** after it was refused or expired, or after a pause or closure was set since it was issued | A new revision, priced and checked again. This is the customer deliberately reviewing the order, and it must then be confirmed deliberately (data design D-28) |
| With exactly the cart of the current revision, **built on an older one,** in the same circumstances | The current revision is returned with its recorded outcome. No new one is issued. A delayed copy of an old request can never revive a refused, expired or paused checkout |
| Any cart, after an order was accepted | `locked`. The accepted order is final for that session |
| Built on an older revision, with a different cart | Outcome `stale`. Nothing changes. The answer carries the current revision, so the caller can show it and start again from it |

```json
PUT /api/v1/o/spice-garden/session/cart          (a delayed request from an old tab)
{ "based_on_revision": 2, "lines": [ { "item_id": "0195…b7", "quantity": 1, "option_ids": [] } ] }

→ { "outcome": "stale", "quote": { "revision": 4, "total_text": "$45.09", "…": "…" } }
```

**Decided by the owner on 2026-12-28, for task M1-23** (decision D4; the task holds the exact rule and its worked steps, and was completed on 2026-12-30).

- **Every cart that is sent is priced again,** whatever it says it was built on.
- **"Exactly the cart of the current revision" means two things together:** the same normalized cart, which is the lines in the order sent with each line's options as a set; and a freshly priced snapshot equal in every stored value to the current revision's, its problems included. Equal totals are not enough. Two different carts that cost the same are two revisions, and the same lines after a price, a sold-out mark, the rate or the preparation time has changed are a new revision.
- **The order of the decision,** under the session's lock: equivalent, so the current revision is returned; otherwise built on the current revision, so a new one; otherwise `stale`.
- **A priced answer carries `outcome`,** with the value `priced`, so that the field is never absent. A session with no quote is built on revision 0.
- **The session's state** (C7) returns the current revision as stored, and prices nothing. `quote` and `last_outcome` are `null` where there is none, and are never absent.
- The rows above that follow a refusal, an expiry, a pause or an acceptance are M1-08's. **From 2026-12-31, by the owner's decision:** the rows that follow a refusal or an acceptance are M1-08's, the row that follows an expiry is M1-09's, and a pause is M2.
- **The numbering stands** (owner, 2026-12-28): C3 is session creation and resumption, C4 cart management, C5 customer details, and C7 the session's state.
- **A quantity a request may carry is at most 9999** (owner, 2026-12-28). From 51 to 9999 the line is priced with the problem `quantity`, as approved. Above 9999, or a value that cannot be represented, such as `2.0`, `1e2` or a number too large for 64 bits, is a 400 with `invalid`. One exception, decided by the owner on 2026-12-29: a number the JSON library cannot read at all is a 400 at `body` with `unreadable`, as "Errors" has it. With 50 lines, that bound and supported prices and rates, no cart can overflow the calculation. The voice operations carry the same bound.
- **A body is at most 16384 bytes.** With no spaces that holds 50 lines and about 312 option identifiers in all, which is more than any valid cart of the seeded menus. A larger body is refused for its size, whole.
- **C3 and C7 answer with one body.** Each answer, for a new, a resumed and an ended session, before and after M1-23, is in the two tasks. A list is always a list, only a field named as nullable is ever `null`, and the contact number is returned only as its last four digits.

- The details work the same way: the pickup name, the contact number, the allergy answer, special instructions and the choice about texts. A change built on an older details version is `stale` and changes nothing. A late or duplicated request can therefore never replace a newer allergy answer or a newer choice about texts.
- **Confirmation names both numbers:** the revision the customer reviewed and the details version that was current when they did. If either has moved, the answer is `reconfirm`, saying which. An order is never accepted on a cart, an allergy answer or a choice the customer did not last see.
- **The confirmed details version is stored with the confirmation.** Acceptance compares it with the session's details at the moment it decides, including when a job completes it later. If the details changed while the confirmation was being processed, nothing is accepted, a new revision of the same cart is issued, and the answer is `reconfirm` with that revision. The customer confirms the new revision with the new details version, which records a fresh confirmation. The details are not locked meanwhile, so a late allergy answer of "yes" is always recorded.

**Confirmation.** The request names the revision and the details version the customer saw.

```json
POST /api/v1/o/spice-garden/session/confirmation
{ "revision": 3, "details_version": 5 }
```

| `outcome` | Meaning | What the page does |
|---|---|---|
| `accepted` | An order exists. The response carries its number, total and pickup estimate | Shows the confirmation and tracking page |
| `reconfirm` | The price, the contents or the preparation time changed. The response carries the new revision and what changed | Shows the change and asks again (C4) |
| `needs_staff` | An allergy answer of yes or uncertain, web special instructions, a telephone kitchen note that mentions an allergy, an item needing staff, a large order or the unpaid-order safeguard | Says that no order was placed and nothing was charged, and offers a callback request (E4, C12) |
| `not_accepted` | Ordering is not possible now: paused, closed, outside hours, or the order screen is not ready. The response carries a reason safe to show | Says that no order was placed |
| `incomplete` | A prerequisite is missing: the allergy answer, the name, the number, a verified number, or a cart problem the customer must fix. Nothing is recorded, and it is not final: the same revision can be confirmed once the gap is filled | Returns the customer to that step |
| `processing` | The confirmation is safely recorded, and the decision is not ready yet. Nothing has been decided either way | Shows that the order is being placed, and asks again with the same request |
| `expired` | The confirmation was not acted on within 120 seconds (data design D-28) | Says that no order was placed, and offers to review the order again |

```json
{ "outcome": "accepted",
  "order": { "number": "042", "total_cents": 4110, "total_text": "$41.10",
             "pickup_estimate_minutes": 25, "payment": "pay_at_pickup" } }
```

- **A repeat returns the first recorded outcome,** for that revision and that session (C12). `accepted`, `needs_staff`, `not_accepted` and `expired` are recorded and final for the revision. `incomplete` and `processing` are not. `reconfirm` always comes with a new revision to confirm. Reviewing the order again issues a new revision.
- Confirming a revision that is no longer the current one always answers `reconfirm`, with the current revision.
- The reason on `needs_staff` for the unpaid-order safeguard is neutral, and reveals nothing about any other order (C12).
- **Recovery after expiry or a lost answer.** `GET /session` returns the last outcome. The page never guesses.
- **Decided by the owner on 2026-12-31, for task M1-08,** which was rewritten that day and which the owner approved that day. The outcomes are decided in one fixed order, and the first check that applies gives the answer: an accepted order of the session; then the recorded final outcome of the revision named; then a stale revision or details version, which is `reconfirm`; then a missing prerequisite, which is `incomplete`; then the allergy answer, the ordering hours, the price check, the hours at the pickup time, and last an item needing staff and the large-order limit. A large order is judged by the food subtotal before tax, on every channel. M1-08 answers in one transaction, and `processing` and `expired` arrive with M1-09, which also records a confirmation before its outcome. The exact bodies, the codes of `incomplete`, the body of `locked`, the shape of `last_outcome` and the confirmation limits are in [task M1-08](../../tasks/M1-08-confirmation-and-acceptance.md) under "Exact values". The owner approved them on 2026-12-31, and the task holds them, as M1-23's task holds its own. One of them reads a sentence above more narrowly: `reconfirm` always carries the revision to confirm, and a new revision is issued only when the price, the contents or the preparation time changed, or, from M1-09, when the details moved after a confirmation was recorded. Two more sentences above are read with the task: "Confirming a revision that is no longer the current one always answers `reconfirm`" holds for a revision with no recorded final outcome, and one that has a recorded refusal returns that refusal; and where the table of cart requests says the current revision "is returned with its recorded outcome", the cart's answer is `stale` with that revision, and the recorded outcome is read from `GET /session`.
- **Decided by the owner on 2026-12-31, for task M1-09,** which was rewritten that day and approved by the owner that day. `processing` is answered only when the confirmation is durably recorded and the decision is still pending, inside a response budget of three seconds from the request's arrival. When the durable record cannot be established inside that budget, the answer is a retryable 503, and never `processing`. Neither an acceptance nor a refusal is ever answered when a transaction's result is unknown. A confirmation expires at exactly 120 seconds or later, and `expired` is final for that revision. The confirmed details version is fixed when the confirmation is recorded, and a retry that names another never replaces it. The exact bodies, the place of each check and the recovery when a job has used its attempts are in [task M1-09](../../tasks/M1-09-completing-a-confirmation.md), approved by the owner on 2026-12-31, with the five states an answer can stand for: a 500 or a 503 is never proof that no confirmation or order exists. They are added to this section's tables when the task is closed.

**Tracking.** The private link's secret is the part of the address after `#`, which the browser does not send. The page reads it and sends it in a header on `GET /tracking`. The response shows one order or checkout, its status, its payment state, and nothing else (E7). It is read-only. **Built by task [M1-27](../../tasks/M1-27-order-tracking-and-what-the-page-needs.md), completed on 2027-01-01, which holds the exact contract:** the secret is sent in the header `X-LS-Link`, with no cookie; every failure of a link's authorization or validity, a wrong link, an ended one and an unknown location alike, is one 404, while a 429, a 500 and a 503 keep the contracts every route has; the answer holds no reason, no customer detail and no identifier; the answer carries nothing that depends on an allergy, and the page shows the same general guidance to contact the restaurant on every order (owner, 2027-01-01, replacing the neutral notice decided earlier that day); and the request counts against the public limit. The same task adds two fields to the session's answers: `option_ids` on every quote line, and `pending_confirmation` on C3 and C7.

**In M1, where texts and callbacks are simulated,** C7, C8 and the order screen's poll carry a `notices` list of what would have been sent or raised: the acceptance text, and the staff callback after a failed confirmation (data design D-28). They are shown, not sent.

**Online payment, M3.** `POST /session/payment` runs every acceptance check first (data design D-23). If they pass, the response carries what Helcim's form needs to open. The tip is chosen by the customer and worked out by the backend on the food subtotal (F8). If the answer from Helcim was lost before the form could open, that attempt is closed as never opened, and a repeat starts a new attempt with a new reference. Nobody holds the first one's token, so nothing can be paid on it. When the form returns a result, the page calls `POST /session/payment/attempted`. That request tells the backend to ask Helcim now. It carries Helcim's transaction number as a hint, and is never treated as proof (F5). The page then reads `GET /session` until the outcome is known.

## 3. Restaurant order screen

Every request is from a paired device, and acts only on that device's location.

| # | Request | Purpose | Milestone |
|---|---|---|---|
| S1 | `POST /screen/pairing` | Exchange a pairing code from the owner's console for a device credential | M1 basic, M2 full |
| S2 | `GET /screen/state` | The poll. Carries the last change counter the screen applied | M1 |
| S3 | `POST /screen/orders/{id}/acknowledge` | Acknowledge, optionally setting the pickup time | M1 |
| S4 | `POST /screen/orders/{id}/ready` | Mark ready | M1 |
| S5 | `POST /screen/orders/{id}/collect` | One of the final actions: collected, paid and collected, or payment exception (F4) | M1 collected only, M2 full |
| S6 | `GET /screen/orders/{id}/cancellation-preview` and `POST /screen/orders/{id}/cancel` | Show what a cancellation would mean, including the money that would be returned. Then cancel with a reason (C11) | M2 |
| S7 | `POST /screen/orders/{id}/correct` | Undo an accidental ready or collected, or correct a mistaken record that payment was collected (C10, F4) | M2 |
| S8 | `POST /screen/orders/{id}/pickup-time` | Change the pickup time | M2 |
| S9 | `POST /screen/orders/{id}/flags` and `POST /screen/flags/{id}/resolve` | Flag an allergy on an order, and resolve a flag explicitly (B7) | M2 |
| S10 | `PUT /screen/items/{id}/availability` | Sold out for the day, sold out until restored, or available (B5) | M1 |
| S11 | `PUT /screen/rush` | Normal, busy, very busy, or a custom preparation time (C6) | M2 |
| S12 | `POST /screen/pauses` and `POST /screen/pauses/{id}/clear` | Pause new orders, and resume. Clearing a safety pause is this same explicit action (A4) | M2 |
| S13 | `POST /screen/readiness-check` | Staff confirm they heard the alert (ER3) | M2 |
| S14 | `POST /screen/callback-requests/{id}/open` and `.../outcome` | Mark a request seen, and record its outcome (C5) | M2 |

**The poll.** The screen asks every two seconds while it is in front (data design D-18). **Changed on 2026-12-27** ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)): from M1-13 a WebSocket tells the screen that the counter has moved, and the screen then makes this same request. The request, its answer and every rule below are unchanged. It is also the screen's first load, its recovery after a disconnection, its heartbeat on a slower timer, and its fallback, at this two-second interval, when no WebSocket can be held. The WebSocket's address and its messages are fixed when M1-13 is reviewed (P-8). The design is in the [development and deployment architecture](../infrastructure/development-and-deployment.md), section 13.

```json
GET /api/v1/screen/state        (headers: poll number 532, applied counter 1187)
```

```json
{ "counter": 1188, "server_time": "2026-12-20T18:02:07Z", "minimum_page_version": 14,
  "ordering": { "state": "automatic", "banner": null, "ready": true, "rush": "normal" },
  "orders": [
    { "id": "0195…e2", "number": "042", "status": "accepted", "version": 1, "accepted_at": "2026-12-20T18:00:01Z",
      "alert": "repeat", "channel": "telephone", "pickup_name": "Priya",
      "total_cents": 4110, "total_text": "$41.10", "payment": "pay_at_pickup",
      "lines": [ { "name": "Chicken Biryani", "quantity": 2, "options": ["Large", "Medium spice"] } ],
      "flags": [] } ],
  "callback_requests": [],
  "notices": [] }
```

- **Every poll returns everything:** the ordering state, the active orders with their alerts, and the callback requests. Initial loading, an ordinary poll and reconnection are the same request and the same answer. A restaurant's active orders are few, so there is no shorter form. An alert that changes only because time passed, such as the repeat at one minute, therefore always reaches the screen.
- **The counter rises with anything the answer carries:** an order, a flag, a callback request, a pause or the ordering state.
- **The screen replaces what it holds** with each answer. It never patches a list.
- **The counter the screen sends is its confirmed refresh.** That, on the primary device, is what readiness reads. A poll that arrives is contact. Neither is ever an acknowledgement.
- `alert` is worked out by the backend for each unacknowledged order: `new`, `repeat` at one minute, and so on. The screen only sounds what it is told.
- `ordering.ready` is false when the opening check is not done or the primary device has gone quiet, with the reason in `banner`.

**Old answers and repeated actions.**

- **One poll at a time, in the screen's own order.** The screen numbers its polls, and sends the next one only when the last has been answered or has timed out. It applies an answer only if it is the answer to its latest poll. An answer to any earlier poll, arriving late, is dropped. The order of answers is therefore decided by the screen's own numbering, and never by comparing clocks, which could differ between backend instances.
- **A poll that gets no answer in two seconds is abandoned,** and the next goes out. The two seconds are **provisional**. One lost poll therefore costs about two seconds, which keeps the five-second display objective within reach. It is measured on the real device (plan I1).
- **Time-driven changes always arrive.** An answer is applied whether or not its counter has changed, so an alert that repeats, or readiness that lapses, reaches the screen on the next poll.
- **An answer to a poll sent before the screen's last action is dropped.** The screen notes the number of its latest poll when it applies an action's answer. Any poll answer with that number or a lower one was built on an older state, so it is discarded whole. This covers everything on the screen, not only orders: an order just closed, a callback request just opened, a flag just resolved and a pause just cleared cannot be shown again in their earlier state.
- **The counter is what the screen reports back** as its confirmed refresh. It plays no part in ordering answers, so the screen is unaffected if the counter ever restarts, as it would after the database was restored to an earlier point. The server's time in an answer is used only to draw timers.
- **An action answer updates only its own order,** and only if that order's version is higher than the one the screen holds. It does not move the screen's counter, so the next poll is never dropped because of it.
- **A poll answer never lowers an order.** As a second safeguard, when a poll answer is applied, an order the screen already holds at a higher version is kept as it is. The following case is settled by both rules:

  | Step | What the screen holds |
  |---|---|
  | A poll is sent while order 042 is Accepted, version 1 | Accepted, version 1, alert sounding |
  | Staff acknowledge. The action answer arrives: Acknowledged, version 2 | Acknowledged, version 2. The alert stops |
  | The earlier poll's answer arrives late, still showing version 1 | Unchanged. The poll was sent before the acknowledgement was applied, so its answer is dropped by its number. Even if it were applied, version 1 is lower than version 2. The alert does not restart |
  | The next poll arrives, showing version 2 | Acknowledged, version 2 |
- **Every order carries a version** that rises with each change to it. An action names the version the screen was showing. A status alone is not enough, because an order can be corrected back to Acknowledged and made Ready again, and a late copy of the first "ready" would then look valid.
- **A repeated action is recognized, not applied again.** If the order's last change was this same action, with the same values, from this same version, the answer is `already_done`. Any other mismatch is `stale`, and the answer carries the order as it now is. A second device that sent a different pickup time, or a different final action, is therefore told `stale`, not that its own request was done.
- **A correction never repeats an effect** (C10). Marking an order Ready a second time, after a correction, sends no second Ready text, because a text of one kind is sent once for an order (data design D-17). A payment recorded as collected is not recorded again by repeating the final action: it changes only through an explicit correction of that entry.
- Contact, confirmed refresh and acknowledgement stay three separate facts. Applying an answer confirms a refresh. Nothing but a staff action acknowledges.

**Actions.** Each carries the version of the order the screen was showing.

```json
POST /api/v1/screen/orders/0195…e2/acknowledge
{ "expected_version": 1, "pickup_minutes": 25 }
```

```json
{ "outcome": "done", "order": { "id": "0195…e2", "status": "acknowledged", "version": 2, "…": "…" }, "counter": 1189 }
```

| `outcome` | Meaning |
|---|---|
| `done` | The change was made |
| `already_done` | This same action, with the same values, was already applied from this version. Nothing changed |
| `stale` | The order has changed since the version the screen was showing. Nothing changed. The response carries the order as it now is |
| `blocked` | A rule stops it: an unresolved allergy flag before ready or collection (B7), or an overdue order before a safety pause is cleared (data design D-19). The response says which |

- A repeat of any action is safe: it answers `already_done` or `stale`, and changes nothing.
- Two devices acting at once cannot both change an order (A2).
- `cancel` requires `confirm: true`, sent only after the screen has shown the consequences from the preview (C11).
- Acknowledging the last overdue order can offer to resume ordering in the same response. Resuming is still a separate, explicit request.

## 4. Owner and administrator

Every request below needs an owner's or an administrator's session, and each change is recorded as an audit event (data design D-27). The console is served on its own host name (2D, decision S-15), and its session cookies are sent nowhere else.

### Sign-in and account security

Designed in Phase 2D. The rules behind each request are in the [security and operations design](../security/security-and-operations.md), sections A to C. All are M2. Owner requests are under `/api/v1/console` and the administrator's under `/api/v1/admin`. Neither group accepts the other's session.

| Area | Requests | Notes |
|---|---|---|
| Sign in | Exchange Google's token for a session. The token travels in the request body, once | Outcomes: `signed_in`; `enrol`, when no authenticator is recorded and an enrolment window is open; `refused`, which never says why. One sign-in gives one session |
| Authenticate again | Present a fresh Google token on an existing session, before a sensitive operation | Lasts for that operation, or five minutes. A sensitive request without it has the outcome `verify` |
| Sessions | Sign out. End all my sessions | Ending is immediate |
| Recovery code | Replace a lost recovery code, authenticated again with the authenticator, and with a one-time code sent to the trusted alert number. The old code stops working when the new one is issued. The new code is in that one response and never again | Outcome `restricted` while the account is restricted |
| Authenticator | Record that an authenticator was added or replaced, authenticated again. The backend reads the new factors from Google itself | Ends the account's other sessions and starts the restriction, except before the restaurant's first location is activated |
| Contact details | Change the alert number or the email, authenticated again | Both the old and the new value are notified |
| A recovery in progress | Freeze a pending recovery in the owner's own restaurant, with no further authentication. Confirm another owner's recovery, authenticated again | |
| Administrator | Open a recovery and enter the recovery code as the owner reads it. Open an enrolment window. End an account's sessions. Disable an account. Revoke a device in an emergency (S-7) | None of these can read the recovery code, shorten a wait, lift a restriction or a freeze, or pair a device |

- **A restricted account** receives the outcome `restricted` on each operation the 24-hour restriction covers. Nothing else changes for it.
- **When Google's identity service cannot be reached,** a request that needs a verification it cannot get is answered 503. The allowances are in the [security and operations design](../security/security-and-operations.md), section B.
- **Under the recovery hold,** a console request that would change an order, a payment, a text or a setting has the outcome `held`. Confirmations, payments and refunds are answered 503, as in section 1. Who may read anything is in section G of that document.

### Owner console

| Area | Requests | Milestone |
|---|---|---|
| Restaurant and location | Read and change a location's profile, notices, automatic acceptance limit and preparation times, and whether catering inquiries are taken (G4). Download the QR code for the ordering address (E8) | M2 |
| Hours | Replace the weekly service periods. Dated exceptions in M3 | M2 |
| Menu | Create, change and archive categories, items, modifier groups and options. Link groups to items. The owner types each size's full price | M2 common edits, M3 full |
| Restaurant knowledge | Create, change and archive approved questions and answers (B6) | M2 |
| Channels | Set the mode of the web channel and the telephone channel (A3) | M2 |
| Devices | Create a pairing code, revoke a device, make a device the primary alert device (A2) | M2 |
| Closure and pauses | Declare and end an emergency closure. Clear a pause remotely, only when the order screen is ready (A4, C1) | M2 |
| Live orders | The same actions as the order screen, from a mobile browser. Acknowledging remotely requires `kitchen_confirmed: true` (A2) | M2 |
| Order history | Search by order number, telephone number, name and date. The search terms are sent in the request body, never in the address. Paged (I3) | M2 |
| Exceptions | The needs-attention list. Resolve a pay-at-pickup payment exception as paid or unpaid, with a reason (F4) | M2 |
| Reports | Daily summary, orders and sales, telephone performance, callbacks and catering, each for a day, week or month (J4) | M2 essential, M3 full |
| Export | The orders export as CSV, with no customer names or numbers (J6) | M3 |
| Subscription and usage | Read the subscription, the month's usage and the notices sent. Authorize a higher spending limit | M2 |
| Refunds | Open the refund form, which returns the refundable balance and a request reference. Submit the refund with that reference. Submit a pending refund once it has become possible. Record that no refund is due (F9) | M3 |
| Payment account | Read whether the Helcim account is approved and tested. Turn online tipping on or off (F8). The credential itself is never shown or accepted here | M3 |

Every request acts on a location or a record that must belong to the owner's restaurant. Anything else is a 404.

**Refunds.**

```json
POST /api/v1/console/payments/0195…f3/refund-requests
→ { "request_reference": "rr_7Qd2…", "refundable_cents": 4000, "refundable_text": "$40.00" }

PUT /api/v1/console/payments/0195…f3/returns/rr_7Qd2…
{ "amount_cents": 1000, "reason": "Missing item" }
→ { "outcome": "confirmed", "return": { "amount_cents": 1000, "method": "refund", "state": "confirmed" } }
```

The reference is in the path of a `PUT`, so the request is naturally the same request when repeated. It is not a secret.

| `outcome` | Meaning |
|---|---|
| `confirmed` | Helcim confirmed the return |
| `pending` | Recorded, and not yet possible. Shown to the owner until it is. The owner then completes it with `POST .../returns/{reference}/submit`, which checks the balance again and sends it (F9) |
| `in_progress` | Sent, with the result not yet known. Nothing more can be requested for this payment until it is |
| `not_possible` | The balance does not cover it, or another return is unresolved. Nothing was sent |
| `failed` | Helcim refused |

### Administrator

| Area | Requests | Milestone |
|---|---|---|
| Restaurants and locations | Create a restaurant and a location. Set the public code, which never changes afterwards | M2. In M1 they are entered by hand |
| Subscription | Set a location's capabilities, price, included minutes and spending limit (A5) | M2 |
| Restrictions | Apply and lift a platform restriction, for one location or for all (A3) | M2 |
| Exceptions | The operational and financial exceptions across restaurants, without customer details (J8) | M2 |
| Usage | Usage by location and month. Close a month. Enter an adjustment (data design D-25) | M2 |
| Support access | Enter one restaurant, with a stated reason. Recorded before anything is shown (A6) | M2 |
| Exceptional cancellation | Cancel an order with the restaurant's authorization and a recorded reason (A6) | M2 |

- **Approved** (I-12): after support access is recorded, the administrator reads through the owner console's own read requests, limited to what support needs. No second set of read requests is built. The one change the administrator may make there is to the menu, and only when the recorded reason states the owner's authorization (A6).
- The administrator has no request to acknowledge an order, mark one ready, or issue a refund (A6).
- A view across restaurants works through the list of active locations, one restaurant at a time (data design D-7).

## 5. Voice AI ordering operations

**Approved** (ADR-0005): the AI can do only what the web checkout can do, and it never decides a price, a tax, availability, acceptance or a payment outcome.

Seven operations, and no more. Each is a request from the voice provider to the backend during a call.

| # | Operation | Purpose | Milestone |
|---|---|---|---|
| V1 | `find_items` | Find menu items by what the caller said | M1 |
| V2 | `price_cart` | Price a whole cart, with an optional short kitchen note, and return a quote revision | M1 |
| V3 | `set_order_details` | Record the pickup name, contact number, allergy answer and choice about texts | M1 |
| V4 | `confirm_order` | Confirm a quote revision | M1 |
| V5 | `create_callback_request` | Record a request to be called, including a catering inquiry, or a safety report about an existing order | M2 |
| V6 | `find_information` | Look up the restaurant's approved information (B6) | M2 |
| V7 | `get_order_status` | Read-only status of an order, after verification (D4) | M3 |

What the AI does not get: any operation to change or cancel an order, to take a payment, to change the menu, or to name the restaurant. A transfer to staff is the provider's own tool. Its only destination is the verified staff number the backend supplied when the call started (D3).

**Trusted call context, for every operation.** The request must carry the provider's secret and the per-call value. The backend finds the call session from that value and takes the restaurant, the location and the ordering session from it. Nothing the language model writes can change them. A request with a missing, unknown or finished call session is a 401 and does nothing (data design D-7, ADR-0005).

**What every answer looks like.** An outcome, the facts, and amounts as display text. The AI is instructed to speak only amounts and availability that an answer gave it.

| Operation | Inputs | Outputs | Validation | Target time | Safe to repeat |
|---|---|---|---|---|---|
| `find_items` | The caller's words. Optionally a category | Up to five matches, each with its name, price text, whether it is available, and its modifier groups with their options and price texts | The text is limited in length. No match is an empty list, not an error | 0.5 s | Yes. It reads only |
| `price_cart` | The revision it was built on. The whole cart: item and option identifiers from `find_items`, and quantities. Optionally one short kitchen note | A quote revision: lines, total text, pickup estimate, and any problems with alternatives | Every identifier must belong to this location's menu, and every option to its item. Required choices must be made | 0.7 s | Yes. An identical repeat returns the current revision, while it is still usable |
| `set_order_details` | The details version it was built on. Any of: name, number, allergy answer (no, yes, uncertain), texts wanted or not | Which details are now recorded and which are still missing. The values themselves are never sent back, because the provider keeps what it is sent | The number must be a valid telephone number. An allergy answer is one of the three values | 0.5 s | Yes. It saves the same values |
| `confirm_order` | The quote revision and the details version | The same outcomes as the web confirmation in section 2, including `processing` | A revision that is not the current one answers `reconfirm` | 1.5 s | Yes. It returns the first recorded outcome |
| `create_callback_request` | The submission identifier. The reason, name, number and notes. Optionally the quote revision; for catering the event details; and for a report about an existing order, its number | A reference, and whether staff can be reached now. Nothing about any order | The reason is one of a fixed set. The call session supplies the location. An order number is matched silently against the contact number, and attaches the report to that order only when exactly one active order matches (B7). Otherwise the report is still recorded, without an order | 0.7 s | Yes. A repeat with the same identifier and the same information returns the first result |
| `find_information` | The caller's question | Matching approved answers, or none | The text is limited in length | 0.5 s | Yes. It reads only |
| `get_order_status` | The order number and a contact number | The status and pickup time, or "cannot be confirmed" | Both must match exactly one active order at this location. See "Telephone order status" below | 0.7 s | Yes. It reads only |

- **The target times are provisional.** **Documented:** Telnyx recommends a tool time limit of one to five seconds. The tools would be configured with five. Real times are measured in the M1 voice evaluation.
- **A wrong input from the AI is an outcome too.** On the web a malformed request is a 400. On the voice interface, an unknown item, an option that does not belong to its item, an option named twice in one line, a quantity below one, or a missing value is answered successfully with the outcome `invalid` and what to ask or do again, because what the provider passes to the model on an error status is not stated. Only a failed check of the provider's secret or the per-call value is refused outright.
- **Errors and recovery.** A business "no" is an outcome the AI can explain. If an operation fails or times out, the AI says it could not complete that step and tries once more. If it fails again, the AI says that step could not be completed and offers a transfer or a callback where one is available (D3). **`confirm_order` is the exception:** once it has been sent, the AI never says that no order was placed unless it has received a final outcome that says so, and never says an order is being placed unless it has received `processing`. The wording for each situation is below. For `confirm_order`, the AI never tells the caller that an order was placed unless the outcome was `accepted`.
- **If the call drops after `confirm_order` was received,** processing continues without the caller, for up to 120 seconds (data design D-28).
- **The allergy question** is asked by the AI before `confirm_order`, and its answer is sent with `set_order_details`. `confirm_order` returns `incomplete` if it was never recorded (B7). That the AI never sends "no" for silence is a rule of its instructions, checked in the conversation tests (D9). The backend cannot tell silence from a spoken answer.
- **A safety report about an order placed earlier in the same call** attaches to that order from the call session, with no number needed.

**Kitchen notes on telephone orders.** The owner rejected the first proposal, which allowed none, and kept requirement B7. A telephone order may carry one short note of ordinary preparation and packaging preferences, such as "no onions", "sauce on the side", "less oil" or "pack rice separately".

- **One note for an order,** in M1 to M3. There is no note for each item, and none is stored.
- **A preference for a particular dish names the dish,** and the quantity where it matters, inside the note. For example: "Chicken biryani — no onions. Butter chicken — sauce on the side."
- **When it is unclear which dish is meant, the AI asks.** It does not guess.
- **It travels with the cart.** The note is an optional field of `price_cart`. It is part of the quote revision, so the AI reads the complete note back with the order and the customer confirms it. Changing it issues a new revision. No new operation is added.
- **It is kept with the order** as the kitchen note the data design already has, and is shown to the kitchen as the customer's own words.
- **The system never acts on it.** It is displayed and nothing else. It cannot change a price, an item, an option, availability or any rule, and it is never read as an instruction by any part of the system.
- **A configured modifier is always used where one fits.** The AI is instructed to choose "no onions" as an option when the menu has it, and to use the note only for what the menu cannot express.
- **What a note must never be,** and where that is enforced:

  | A note must never | How it is prevented |
  |---|---|
  | Add something that has a price | The note is never priced. A paid extra exists only as a modifier option. The AI is instructed to refuse it as a note |
  | Override availability or a restriction | Availability and eligibility are checked from the cart alone. The note is not consulted |
  | Bypass a required choice | Required choices are validated on the cart, whatever the note says |
  | Bypass allergy handling | The allergy question is still asked and recorded separately. As a second net, a note that mentions an allergy sends the order to staff. Safety never rests on that check alone (B7) |
  | Authorize a substitution | Items change only through the cart |
  | Alter the system's behaviour | It is stored and displayed as text, limited in length, and never interpreted |

- **Anything that needs staff judgement, a price change or allergy handling** is not a note. Nor is a change that cannot be put safely and clearly into a short note. Each follows the existing transfer or callback workflow (C4, C5).
- **The web is unchanged.** Free-text special instructions on the web still send the order to human review (E4).
- That the AI keeps to these rules is checked in the conversation tests (D9). The backend enforces the ones marked above, and cannot judge the meaning of a sentence.

**Voice confirmation, and what the AI knows.** `confirm_order` aims to answer in 1.5 seconds, and the tool allows five. The backend may process a confirmation for up to 120 seconds (data design D-28). Five situations are kept apart:

| Situation | How the AI knows | What is true |
|---|---|---|
| Received and processing | The answer `processing` | The confirmation is durably recorded. The order may still be accepted or refused |
| Receipt unknown | No answer at all: a timeout or a failure | The backend may or may not have the confirmation. Nothing is known |
| Accepted | The answer `accepted` | An order exists |
| Definitively refused | The answer `not_accepted` or `needs_staff` | No order exists, and this confirmation can never produce one |
| Expired | The answer `expired` | No order exists. The customer may confirm afresh |

1. The backend first records the valid confirmation durably. That is quick, and from that moment the order can still be accepted even if the call drops.
2. It then tries to decide. If the decision is ready within about three seconds, the answer is the final outcome.
3. If it is not, the answer is `processing`. The AI says that the order is being placed, and calls `confirm_order` again with the same revision and details version.
4. A repeat returns the recorded outcome as soon as there is one. It never records a second confirmation, never restarts the 120 seconds, and never creates a second order.

```json
POST /api/v1/voice/operations/confirm-order
{ "revision": 2, "details_version": 5 }
→ { "outcome": "processing", "say": "still_placing_order", "retry_after_seconds": 2 }

(the same request again, two seconds later)
→ { "outcome": "accepted",
    "order": { "number": "042", "total_text": "$41.10", "pickup_estimate_minutes": 25 } }
```

| The AI has received | The AI may say |
|---|---|
| `processing` | That the order is being placed. Never that it was placed, and never that it was not |
| `accepted` | The order number, total and pickup estimate |
| `not_accepted`, `needs_staff`, `expired` | That no order was placed, and what happens next |
| `reconfirm` | What changed, and the new total or details. It asks the customer to confirm again |
| `incomplete` | What is still needed, such as the allergy answer. It asks for it and confirms again |
| Nothing, after a failure or a timeout | Only that it is checking whether the order went through. **It does not say the order is being placed,** because receipt has not been established. It sends the same request again, which either returns the recorded outcome or, if the first never arrived, records the confirmation now |
| Still nothing, after trying again | That it could not confirm whether the order was placed. It promises neither outcome. It says the customer will receive a text if the order went through, where texts are permitted, and offers a transfer or a callback |

- If the AI has to end the call while the answer is still `processing`, it says that the order is still being placed and that the customer will receive a text if it goes through, where texts are permitted, or can call back. It promises neither outcome.
- A repeat of `confirm_order` is the only way the AI retrieves the result. It is always the same revision and details version. No other operation is added.
- The web page uses the same outcome, and asks again in the same way.

**Telephone order status.** `get_order_status` arrives in M3 (D4). Order numbers restart each business day (data design D-15), so a number alone identifies nothing.

| Question | Answer |
|---|---|
| The same number on different business dates | Only active orders are searched: not collected and not cancelled. An order from an earlier day is found only if it is still active |
| What must match | The order number and the contact number recorded on that order, at this call's location. The contact number is the one the caller states or is calling from (D4). Caller ID alone is never enough |
| More than one match, or none | The same answer: it cannot be confirmed. The AI offers a transfer or a callback. Nothing says which case it was, or whether any order exists (C12) |
| A caller who gives someone else's number | Needs that order's number as well. Even then the answer is only the status and the pickup time: no items, no name, no total, no payment detail |
| Repeated attempts | A small limit for each call, for each calling number and for each contact number stated, since a caller chooses what to state. Past it, every answer is "cannot be confirmed". The limits are set in 2D |

- **A match is not an identity.** An order number together with a contact number is something a caller knows. It is not proof of who the caller is, and it is never treated as authentication. It unlocks only the status and pickup time of that one order.
- How a caller is authorized for anything more, the limits on attempts, and their privacy review are carried into Phase 2D.

A safety concern can always be reported without verifying anything (B7).

Other outcomes of `confirm_order`:

```json
→ { "outcome": "reconfirm", "changed": ["price"],
    "quote": { "revision": 3, "total_text": "$42.75", "pickup_estimate_minutes": 25 } }

→ { "outcome": "not_accepted", "reason": "ordering_paused",
    "can_transfer": true, "can_take_callback": true }
```

## 6. Provider integrations and notifications

For every notification the restaurant is found first, from the path or the number. The signature is then checked, with that account's key where the provider has one for each account, before anything in the notification is acted on. It is recorded once under the provider's own identifier, and is answered quickly. The work it causes is a job (data design, section 6). **No notification is treated as guaranteed to arrive,** so each has a fallback.

| # | Request | From | Purpose | Restaurant from | Milestone |
|---|---|---|---|---|---|
| H1 | `POST /hooks/telnyx/call-start` | Telnyx | A call is starting. The answer supplies the call's values | The number called | M1 |
| H2 | `POST /hooks/telnyx/calls` | Telnyx | A call ended, with its duration | The number called, which the notification carries. The call record is then found under that restaurant | M1 |
| H3 | `POST /hooks/telnyx/messages/{code}` | Telnyx | An incoming text, or a delivery report | The public code in the path, checked against the receiving or sending number. A delivery report uses the address sent with that text. An incoming text uses the address set on that restaurant's messaging profile | M2 |
| H4 | `POST /hooks/openai/calls` | OpenAI | An incoming call, if that candidate is used | The number called | Only when testing that candidate is authorized |
| H5 | `POST /hooks/helcim/{code}` | Helcim | A card transaction occurred | The public code in the path | M3 |
| H6 | `POST /internal/tick` | Cloud Scheduler | Run due jobs and the recurring checks | None. It works through the list of locations | M1 |

**H6, the scheduled call** (2E, decision P-8; approved by the owner on 2026-12-30 with task [M1-07](../../tasks/M1-07-durable-jobs.md), whose "Exact values" hold the full text.) The request carries the header `X-LS-Tick-Secret` and no body is read. 204, with no body, when the secret was accepted: the call is recorded and a pass of due work ran, or one was already running. A job that failed does not change that answer. 401 `unauthorized` for a missing, empty, repeated or wrong secret, and whenever no secret is configured: nothing is recorded and nothing runs. Its challenge is `WWW-Authenticate: LS-Tick realm="internal"`, a scheme of its own, as every 401 carries one. 503 `unavailable` when the database is temporarily unavailable. Any other method is 404. The path is outside the request limits and the cross-origin routes. The secret is accepted in the `local` environment alone, is compared in constant time and is in no log line. An environment added later refuses every call until the check of Google's signed token is built.

### Telephone calls

| Step | What is documented | What the design does |
|---|---|---|
| Call start | **Documented:** Telnyx sends `assistant.initialization` with the number called, the caller's number and a call identifier, and expects variables wrapped in `dynamic_variables`. It waits 1.5 seconds by default | Finds the location from the number called, opens the call session, and returns: the restaurant's name; the channel state, which is one of ordering, information only or disabled, with the reason; whether a callback can be taken now; whether catering inquiries are taken; the verified staff number for transfers, if any; the first callback submission identifier; and the per-call value. Target 0.5 seconds |
| If the answer is late | **Documented:** the call proceeds with defaults | The defaults give the AI no ordering operations, and the unavailable-service wording (D3) |
| Tool requests | **Documented:** fixed "preset" values, hidden from the model, can carry per-call variables. What Telnyx does with a failed or slow answer is **not stated** | Section 5. How the AI behaves on a failure is **developer testing**, M1 |
| Transfer | **Documented:** transfer targets can be supplied as a variable. Which event reports that a transfer was answered is **not stated** | The destination comes only from the backend. The transfer result is **developer testing**, M2 |
| Call end | **Documented:** `call.conversation.ended` carries `duration_sec`. A later event carries the billed duration | Completes the call record. If it never arrives, a job completes the record from the provider's records (data design, section 9). Which records give the duration is **provisional** |

For OpenAI, the incoming-call notification is answered by accepting the call with that restaurant's instructions, and the operations of section 5 then travel over a connection the backend opens for that call (architecture, "Voice AI and privacy"). The operations and their answers are the same.

### Texts, consent and opt-outs

| Topic | What is documented | What the design does |
|---|---|---|
| Sending | **Documented:** a send can carry its own notification address, and an idempotency key honoured for 24 hours | Each text is sent once, from the location's own number, with a notification address that carries the public code. Our reference is sent as the key, only as protection against an accidental duplicate |
| Delivery | **Documented:** `message.sent`, then `message.finalized` with a status such as delivered or failed. A message can be fetched by its identifier for about ten days | Stores the delivery outcome on the text. A failure raises the staff flag where C9 requires one |
| An unknown send | **Documented:** a message can be fetched only by the identifier Telnyx returned. Phase 2D found, also from documentation, that Telnyx's detail records can be searched by time and direction. They show that a message existed, not reliably what it said, and are used only in recovery after a restore | A text whose answer was lost has no identifier to ask with. It is left as unknown, and flagged where C9 requires. It is never sent again, as the approved data design requires (D-17) |
| Incoming text | **Documented:** `message.received`, with the sender, the receiving number and the text | Classified, not stored (data design, section 7) |
| Opt-out words | **Documented:** Telnyx itself blocks on STOP, UNSUBSCRIBE, CANCEL, END, QUIT and others, replies itself, and marks the incoming notification with the kind of automatic response. Blocks apply to one messaging profile | Records an opt-out event for that number at that restaurant. Does not reply a second time (D5). **CANCEL is treated by Telnyx as an opt-out,** unless the restaurant's profile is set otherwise. The opt-out is recorded, and the active order for that number is flagged for staff to call. **The order itself is never cancelled automatically** (D5) |
| A send is refused with error 40300 | **Documented, and inconsistent.** Three Telnyx pages call it "Blocked due to STOP message". One page gives it as a number "not assigned to a messaging profile". Another lists it as "Destination number unreachable" | The code alone is not treated as proof of an opt-out. See the table below |
| A stop request in ordinary words, and any other reply | **Not stated:** whether Telnyx recognizes anything but its keywords | The backend classifies the text itself. A clear request to stop is recorded as an opt-out. Any other reply gets the one contact response, where permitted (D5) |
| Re-subscription | **Documented:** START and UNSTOP unblock | Records a re-subscription event |
| Reliability | **Documented:** Telnyx "makes up to 2 attempts per URL, with no delay between them". That is two in all, or four when a failover address is set. The notification is then dropped | No text notification is relied on. The refusal above and the delivery lookup are the fallbacks |
| What the notification address may contain | | Only the location's public code, which is not secret. It never carries a credential, a telephone number, a name, an order reference or our message reference, because addresses are logged |
| Matching a report to a text | **Documented:** the report carries Telnyx's message identifier | Matched to our text by that identifier, after the signature is verified. The identifier only finds the record. It authorizes nothing |

**What is concluded from each signal.** Nothing is inferred beyond what was actually received.

| Signal | Messaging | Staff | The order |
|---|---|---|---|
| An incoming text whose word is CANCEL | An opt-out is recorded | The active order for that number is flagged for staff to call, because the customer may have meant the order (D5) | Never cancelled automatically |
| An incoming text with another opt-out word, such as STOP | An opt-out is recorded | Only what C9 requires when a text is not permitted | Unchanged |
| A confirmed provider block: a send is refused, and Telnyx's own list of opt-outs holds that number for that profile | An opt-out is recorded, with the keyword Telnyx stored where it gives one | What C9 requires for that text. If the stored keyword is CANCEL and it was sent after the active order was accepted, the same flag as the first row. Otherwise nothing is concluded about what the customer wanted | Unchanged |
| A sender configuration failure, such as a number not assigned to its profile or not registered | No opt-out is recorded. The customer has withdrawn nothing | What C9 requires for that text. It is also an operational exception for LogicShades (J8) | Unchanged |
| An ambiguous provider error, including a 40300 that the opt-out list does not explain | A **temporary suppression** is recorded for that number at that restaurant, across all its orders. It is not an opt-out and is not recorded as the customer's choice. Nothing is re-sent | What C9 requires for that text. A visible operational exception is raised, with the reason | Unchanged |

- **Documented:** Telnyx can list opt-outs for a messaging profile, with the number, the time and "the keyword that triggered the opt-out". That list, not an error code, is what confirms a block.
- **An error code never establishes that a customer asked to cancel an order.**
- **Temporary suppression. Approved** by the owner on 2026-12-20. It is kept distinct from a confirmed opt-out:

  | | Temporary suppression | Confirmed opt-out |
  |---|---|---|
  | Set by | An ambiguous provider error | The customer's own word, or the provider's opt-out list |
  | Means | Texts are held until the cause is known | The customer has withdrawn consent |
  | Recorded with | The reason and the provider's error, as an operational exception visible to LogicShades | The source, the keyword where known, and the time, as consent evidence (C8) |
  | Released by | The administrator, after establishing the cause, with a recorded reason. If the provider's list shows an opt-out, it becomes a confirmed opt-out. If the cause was on the sending side and is fixed, the suppression is lifted | Only a valid re-subscription started by the customer (C8). Never by the administrator, and never silently |
  | Effect on held texts | None is sent afterwards. A text that was not sent stays not sent | The same |
- **Texts stop at once in every row.** A refused send means no text went out, and no further text is sent to that number until the cause is known. So an opt-out still takes effect immediately (C8, D5). What differs between the rows is only whether it is recorded as the customer's own withdrawal.
- An earlier reading of Telnyx's documentation, recorded in the requirements, described retrieving the opt-out list as "coming soon". The page read on 2026-12-20 documents it. That it works as described is checked before the first real text.
- Whether an incoming CANCEL arrives with its original word, and whether CANCEL can be taken out of a profile's opt-out words, are **not stated** clearly and are settled before the first real text.

Whether Telnyx's own replies can be worded for each restaurant, and the HELP reply, are **provisional**.

### Helcim

Covered in section 7.

## 7. Payment interface consistency

**The question:** how is LogicShades' own payment attempt reference tied to the transaction Helcim records?

**What is documented.**

| Fact | Source |
|---|---|
| Starting a checkout accepts `invoiceNumber`, which is "the number of an existing invoice in Helcim" | Helcim, initialize |
| It also accepts `invoiceRequest`, which creates "a new invoice based on the given information", including "the unique invoice number. If blank, it will be automatically generated" | Helcim, initialize |
| With `invoiceRequest`, "the payment amount and the total of your invoice line items must be the same" | Helcim, guide |
| The transaction the browser is told about, and every card transaction fetched later, carries `invoiceNumber` | Helcim, render and transactions |
| Card transactions can be listed by `invoiceNumber`, by date and by batch | Helcim, transactions |
| A notification carries only a transaction identifier and a type. It is signed, and delivery is retried for up to ten hours | Helcim, webhooks |
| A batch reports whether it is closed, and its totals of sales, refunds and reversals | Helcim, batches |
| The API allows 5 calls at once, 100 a minute and 3,000 an hour for a merchant account | Helcim, rate limits |

**Not stated:** what happens if an invoice number is used twice; whether a refund or reversal appears in the list of card transactions, whose documented types are purchase, preauthorization and verify only; whether a decline can be retried on the same checkout; whether notifications are sent for refunds; any event when the customer submits the form.

**The simplest supported approach. Recommended:**

1. The backend creates the payment attempt, with its own reference, before calling Helcim (data design D-23).
2. It starts the checkout with `invoiceRequest`, giving that reference as the invoice number, and one line for the order with the tip separate. One call creates the invoice and the checkout together.
3. Helcim's transaction then carries that invoice number. A transaction is attached to an attempt when its invoice number is that attempt's reference and it was fetched with that attempt's account credential. Type, amount and currency are then checked. Its identity is always Helcim's own transaction identifier, as fetched from Helcim. Nothing is created from a value the browser supplied.
4. The backend always fetches the transaction from Helcim itself. It does this three ways, so that no one of them is needed: when the browser reports an attempt, when Helcim's notification arrives, and from a job that lists transactions by invoice number until Helcim's token has expired.

The alternative, creating the invoice in a first call and paying it in a second, is also supported. It is two calls where one will do, and is kept as the fallback if a test shows `invoiceRequest` will not take our number.

**Recovery, case by case.** I-7 stays provisional until the behaviour of `invoiceRequest` is verified in M3 developer testing.

| Case | Handling |
|---|---|
| Starting the checkout times out after Helcim received it | The backend has no token, so no form was shown. That attempt is closed as never opened, and a new attempt starts with a new reference. The job still looks for a transaction on the first reference for as long as Helcim's token could live, so a charge on it cannot be missed |
| Attempt A was closed that way, attempt B started, and then A reports a successful charge | A's own checkout ended when it was closed, so A can never create an order. Its charge is recorded as succeeded and returned in full by the automatic correction. If that return fails or is unknown, it is an open financial exception |
| B then also succeeds | B is the attempt whose checkout is still valid, so B alone settles the order. The result is the same in either order of arrival: one order, from B, and A returned |
| The browser never reports that payment finished | The notification, or the job listing by our invoice number, finds the transaction. The browser is never needed |
| A decline, then a distinct successful transaction on the same checkout | Two different Helcim transaction identifiers with one invoice number. The decline ends that payment. The approval is recorded as a payment of its own and settled: an order if the checkout is still valid and has none, otherwise a return. Whether Helcim allows this at all is **developer testing** |
| The same notification more than once | Recorded once by Helcim's notification identifier, and the transaction once by its own identifier. The second does nothing. **Nothing is ever returned because a notification repeated** |
| Two distinct successful charges | Two transaction identifiers. The first settles the order. The second is returned automatically, because it carries the same reference (F5) |
| The invoice number is missing or was changed | The transaction cannot be attached by reference. It is surfaced for review, below. It is never attached or returned on amount, currency and timing |
| The invoice number is duplicated | Our references are unique, so two attempts never share one. Two transactions on one number are the cases above. What Helcim does if asked to create a second invoice with a used number is **not stated** |
| A refund issued directly through Helcim | The daily comparison checks each batch's refund and reversal totals against ours. A difference makes the day not clean and is an exception. This detects that a refund happened, not which payment it was for. Reading the individual refund, which the per-payment balance needs (F9), is **developer testing** |

**A dedicated processing account. Approved provisionally** by the owner on 2026-12-20 (I-14), for the first online-payment activation in M3.

- It applies only to online payment. A restaurant that uses pay at pickup needs no Helcim account at all, and stays eligible for every ordering service.
- **Documented:** a Helcim business account can hold "one or more processing accounts", and one reason Helcim gives is to "separate your reporting for different products or services". Helcim's support creates "a new terminal", which "will automatically create a new merchant account within your existing Helcim account".
- **Not assumed:** that a new legal business, a physical card reader or a separate bank account is needed. Helcim lists a different bank account as a reason for one, not a condition. Cost and approval are **not stated**.
- **How a payment is sent to it.** **Documented:** starting a checkout accepts `terminalId`, "used to process the card transaction on the specified terminal", and it is "only required if you have more than one card terminal of the same currency type". The location holds the terminal's identifier, and every checkout names it.
- **How a transaction's account is known.** **Documented:** a card transaction carries its batch, and a batch carries "the card terminalId that the transactions in this card batch were processed on". A transaction has no terminal field of its own, and the list of transactions cannot be filtered by terminal. So the backend reads a transaction's batch to learn its terminal. Batches can be listed by terminal.
- **Notifications cover the whole business account.** **Documented:** one delivery address is set for the account, and a notification fires for any card transaction on it. So notifications will also arrive for the restaurant's own sales on its other terminals. Each is fetched. Its invoice number is checked first, and then its batch is read to learn its terminal, in every case.

  | The transaction | Its terminal | Result |
  |---|---|---|
  | Carries one of our references | That payment's own terminal | Attached to that payment, after type, amount and currency are checked |
  | Carries one of our references | Another terminal | Recorded for review. Never attached or settled automatically |
  | Carries one of our references | Cannot be established | Recorded for review |
  | Carries none of our references | The dedicated terminal | Recorded for review |
  | Carries none of our references | Another terminal | Ignored. It is the restaurant's own business |
  | Carries none of our references | Cannot be established | Recorded for review, not dropped |

  A terminal "cannot be established" when Helcim positively has no batch for the transaction. A batch read that merely fails for the moment is tried again, and until it succeeds the payment stays unknown.
- **Not stated:** that an API credential can be limited to one terminal, and that batches are always separate for each terminal. Both, and the actual isolation, are **developer testing** in M3. The onboarding requirement and any commercial condition stay subject to that.

**An unmatched transaction. Approved** by the owner on 2026-12-20 (I-8), as an amendment to requirement F5 and to data design D-23.

- A transaction that carries one of our references follows the approved rules.
- **On the dedicated terminal, every other transaction is surfaced.** A transaction there that cannot be attached by reference is unexplained. It is recorded as in need of review, and makes that day's comparison not clean, until a person resolves it (J8).
- Where one of our payment attempts on that terminal has no transaction, could still have been paid at that moment, and has the same type, amount and currency, the review record points at it as a possible match. That is a hint for the person. **Nothing is attached, settled or returned on amount, currency and timing.**
- **A transaction with no reference of ours on any other terminal** of the restaurant's Helcim account is the restaurant's own business. It is ignored, as F5 already says.
- **A transaction that carries one of our references on an unexpected terminal,** or any transaction whose terminal cannot be established, is kept for investigation. It is never accepted and never returned automatically.
- Each payment keeps the business account and terminal it was made on, for good (data design).

**Deciding between a reversal and a refund.** The backend reads the transaction's batch and whether it is closed, immediately before returning money (F9). No closing time is assumed.

**What the browser's result is used for.** Helcim's form gives the page a result with a check value. **Documented:** the value is a hash of the result and a secret token. The exact text that is hashed is not fully specified. **Recommended:** the backend does not depend on it. The page's report only prompts the backend to fetch, which is what establishes the outcome. The secret token is not stored.

**Sharing Helcim's capacity.** **Documented:** "Concurrent Limit: 5 calls in progress at one time", "Minute Limit: 100 calls per minute", "Hourly Limit: 3000 calls per hour", "enforced per Helcim merchant account". Past a limit Helcim answers 429, and its answers carry `minute-limit-remaining` and `hour-limit-remaining`.

| Use | Priority | How often |
|---|---|---|
| Starting a checkout, and checking a payment the customer is waiting on | First | Once for each, when asked |
| Returning money | Second | The balance check and the return, for each return |
| Checking a payment that is started or unknown | Third | At widening intervals: about 5, 10, 20 and 40 seconds, then 1, 2, 5 and 10 minutes, then every 10 minutes until Helcim's token has expired. That is about a dozen calls for a payment that never resolves, and one or two for one that does |
| Checking a lapsed payment | Third | Three times more before the token expires |
| Checking a notified transaction and its batch | Third | Once for each notification. A batch already read is not read again |
| The daily comparison | Last | One listing for each account and day, and its batches |

- **A simple bound, inside the backend:** at most two calls in progress for a merchant account, of which background work may use one. Background work also stops for the moment when a quarter of the minute's allowance or half of the hour's remaining allowance has been used, so that a waiting customer always has room. With one always-on instance this is a counter in memory. No shared store is introduced.
- **The limit is Helcim's, and the counter is each instance's.** Helcim counts across the whole merchant account. Each backend instance counts only itself. Two instances at two calls each is four, inside Helcim's five. Three would be six, and could exceed it.
  - **Approved provisionally** by the owner on 2026-12-20: a service-level maximum of two Cloud Run instances for the first M3 online payment rollout. The M1 and M2 hosting decisions are unchanged. It is an operational setting, not a permanent limit on the architecture, and is revisited when application capacity, merchant traffic or payment throttling justifies it.
  - **The setting is not a guarantee.** **Documented:** Cloud Run's maximum "can be exceeded for a brief period due to circumstances such as traffic spikes". So the application must stay safe when there are more instances than configured, and it does: the rules for a 429 below do not depend on the instance count.
  - **During a deployment or a brief excess of instances,** the calls in progress could together exceed five. Helcim then answers 429. That is safe: a 429 changes nothing about any payment, a waiting customer's check is tried again after a short pause, and background work waits.
  - **A call that only reads** (checking a payment, listing transactions, reading a batch) is simply tried again later at a widening interval after a 429, a timeout or a provider error. The record stays as it was, and background work pauses for that account until the remaining allowance recovers.
  - **A call that moves money is never tried again while its outcome is uncertain.** If a return times out, or fails without a definite answer, it is unknown. Helcim is asked what happened. Nothing is re-sent, and no replacement return can be created, until the outcome is positively established, exactly as the data design requires (D-17, D-23). A timed-out checkout start is closed and replaced by a new attempt, as above, because no one holds a token for it.
  - **A definite rejection may be recorded as failed.** Where the provider's answer establishes that the operation was not executed, the return is recorded as failed with that reason, and a new return may then follow, as it may after a refused reversal. A 429 is treated as such an answer. **Provisional:** that Helcim never executes a request it answers with 429 is confirmed in M3 developer testing. Until then a 429 on a return is treated as unknown.
  - **If more than two instances are ever needed,** or 429s are seen in normal running, the count moves into the existing PostgreSQL database, as one small row for each merchant account. That is a later change, made only on that evidence. No other store or service is added.
- **Helcim's own figures are used:** the backend slows when the remaining allowance is low, and waits when it receives a 429.
- **A 429 or a timeout is never an answer about a payment.** The payment stays as it was, and is asked about again later.
- **In figures.** Thirty online payments in an hour, each resolved at once, is about 90 calls: start, check and a batch read. If every one of them stayed unresolved it would be about 400. The restaurant's own sales on other terminals add one or two calls for each notification. All of this is well inside 3,000 an hour. The numbers are estimates, to be measured in M3.

**Notifications.** **Documented:** the signature covers the notification's identifier, its time and its body, and is checked with a key for that merchant account. The address is set in the merchant's Helcim account. **Documented:** one address is set for the whole business account. It carries the location's public code, which is not secret.

**Developer testing, M3,** before the first real payment: that `invoiceRequest` takes our number and what a duplicate does; that every transaction returns it; a decline followed by a retry on one checkout; how refunds and reversals made at Helcim appear; and the form of the transaction identifier that Helcim's API accepts.

## 8. Cross-channel consistency

Every channel calls the same operations of the ordering module. An interface differs only in how the caller is authenticated and how the answer is presented.

| Business operation | Web and QR | Telephone | Rules applied |
|---|---|---|---|
| Read the menu | C2 | V1 `find_items` | The same menu, prices and sold-out state |
| Price a cart into a quote revision | C4 | V2 `price_cart` | The one price and tax calculation |
| Record details and the allergy answer | C5 | V3 `set_order_details` | The same prerequisites (ER2, B7) |
| Confirm a quote | C6 | V4 `confirm_order` | The one acceptance transaction, and the same outcomes |
| Ask to be called | C10, C11 | V5 `create_callback_request` | The same request, list and alerts (C5), and the same protection against a duplicate submission |
| See status | C8 | V7 `get_order_status` | The same order, read-only |

- The outcomes of confirmation are the same list on both channels. A new reason for refusal appears on both at once, because it is produced in one place.
- Two differences are deliberate, and both are approved rules, not separate logic: only a telephone confirmation has the grace period over a routine pause (data design D-14), and only a web order can be paid online in the MVP (F3).
- **A future channel,** such as text ordering or a counter sale, would be one more thin interface over the same six operations, with its own way of authenticating the caller. Nothing is designed or built for one now.

## 9. Failure and recovery scenarios

| Scenario | What the caller sees | What is true afterwards |
|---|---|---|
| The answer to a confirmation is lost | The page or the AI repeats the request and gets the first outcome | One order, or none |
| The same confirmation arrives twice at once | Both get the same outcome | One order |
| The customer changes the cart in one tab and confirms an old revision in another | `reconfirm`, with the current revision | Nothing accepted on the old terms |
| The price changes between the quote and the confirmation | `reconfirm`, saying the price changed | The customer decides again (C4) |
| A confirmation is not acted on within 120 seconds | `expired` | No order. The expiry is recorded, and telling the customer is attempted |
| The call drops just after the caller says yes | Nothing: the caller has gone | If the confirmation reached the backend, processing continues for up to 120 seconds and the order is accepted or not by the usual rules. The acceptance text is sent if the order is accepted and texts are permitted (C9). If it never arrived, no order exists |
| A voice operation times out | The AI says it could not complete that step, and tries once. After `confirm_order` it says only that it is checking whether the order went through | A repeat is safe for every operation |
| The voice provider is down | Calls are not answered by the AI | Web ordering continues. In Staff-first the restaurant's own telephone still rings (D3) |
| Two devices acknowledge the same order | One gets `done`, the other `already_done` | One acknowledgement |
| A screen marks ready an order that was just cancelled | `stale`, with the order as it now is | Nothing changed |
| The order screen loses its connection | Its next poll returns everything | Readiness lapsed after 60 seconds, and returns after two polls. No pause was cleared |
| A device is revoked | Its next request is a 401 | It no longer counts toward readiness |
| The backend restarts during a request | The caller repeats the request | Each operation's identity makes the repeat safe |
| The database is restored to an earlier time | New orders and outside effects are refused with 503 | The recovery hold, until the administrator releases it (architecture) |
| A text's answer is lost | Nothing | It stays unknown and is flagged where C9 requires. It is never sent again |
| An opt-out notification is lost | Nothing | The next send is refused. The opt-out is recorded once Telnyx's own opt-out list confirms it |
| Helcim's form succeeds and the page is closed | Nothing | The notification or the job finds the transaction. The order is accepted, or the payment is returned |
| The payment outcome is unknown at the checkout's deadline | The page says no order was placed, and that the payment is being checked (F5) | No order from this checkout. The payment stays under reconciliation |
| A payment is approved after its checkout expired | The private page shows the return in progress | Recorded as succeeded and returned. No order |
| A refund request is sent twice | The second shows the first's result | One return |
| A refund reference is replayed with another amount | 409 | Nothing created |
| A Helcim notification arrives for a transaction with no reference of ours | Nothing | On the dedicated terminal, or where its terminal cannot be established, it is recorded for review. On any other terminal it is ignored (I-8) |
| A transaction carries our reference but was made on an unexpected terminal | Nothing | Recorded for review. Never accepted or returned automatically |
| A return times out | The owner sees it as in progress | Unknown. Helcim is asked. It is never sent again |

## Endpoint inventory by milestone

| Group | M1 | Added in M2 | Added in M3 |
|---|---|---|---|
| Customer ordering | C1 to C8 (C8 basic) | C8 full, C9, C10, C11 | C12, C13, and payment states on C8 |
| Order screen | S1 basic, S2, S3, S4, S5 collected only, S10 | S1 full, S5 full, S6 to S9, S11 to S14 | Prepaid orders on the same requests |
| Owner console | None. Data is entered by hand | Everything except export, refunds and the payment account | Export, refunds, payment account, dated hours, full menu and reports |
| Administrator | None | All | Unchanged |
| Sign-in and account security | None. M1 has device pairing with a code issued by hand | All | Unchanged |
| Voice operations | V1 to V4 | V5, V6 | V7 |
| Provider notifications | H1, H2, H6. H4 only if that candidate's testing is authorized | H3 | H5 |

M1 is twenty-one requests: eight for the customer, six for the order screen, four voice operations, two call notifications and the scheduled call, with one more notification if the OpenAI candidate is tested. That is the foundation, and M2 and M3 add to it without changing it.

## Decisions

Decided by the owner on 2026-12-20.

| # | Decision | Status |
|---|---|---|
| I-1 | Six groups of callers, each with its own prefix, authentication and way of finding the restaurant | **Approved** |
| I-2 | A business refusal is an outcome in a successful response. Errors are only for requests that are wrong, in one shape | **Approved** |
| I-3 | No general idempotency header. Each order-creating or money-moving operation has its own identity | **Approved,** with the clarifications in "Stale, repeated and out-of-order requests" and in decision I-15 |
| I-4 | The cart is replaced whole, and each replacement returns a quote revision | **Approved,** with the revision it was built on, so that a stale request changes nothing and an identical repeat issues no new revision while the current one is still usable |
| I-5 | The order screen has one poll that returns everything, and named actions | **Approved,** with a counter on every answer and a version on every order |
| I-6 | Seven voice operations and no more, including `find_information`, with amounts returned as display text and provisional target times | **Approved** |
| I-7 | Helcim: our payment attempt reference is sent as the invoice number when the checkout starts. The backend always fetches the transaction itself | **Approved provisionally,** until the complete behaviour of `invoiceRequest` is verified in M3 |
| I-8 | On the dedicated terminal, every transaction that cannot be attached by reference is surfaced for review. So is a transaction carrying one of our references on an unexpected terminal, and any transaction whose terminal cannot be established. Nothing is attached, settled or returned on amount, currency and timing. A transaction with no reference of ours on another terminal is ignored | **Approved,** as an amendment to requirement F5 and data design D-23, with the last two cases added by the owner's clarification of 2026-12-20 |
| I-9 | The daily comparison also checks each batch's refund and reversal totals, as detection only | **Approved** |
| I-10 | A text carries its own notification address with the public code only, and our reference as Telnyx's key. A text with an uncertain outcome is never sent again | **Approved,** with nothing secret or personal in an address, and no identifier treated as authorization |
| I-11 | One version in the path, additive changes only | **Approved** |
| I-12 | The administrator reads a restaurant through the owner console's read requests after recorded support access | **Approved,** subject to separate authorization on the server and auditing |
| I-13 | No free-text kitchen note on telephone orders | **Rejected.** Requirement B7 is kept. **Approved in its place:** one short, customer-confirmed kitchen note for a telephone order in M1 to M3, naming the dish where a preference applies to one, within the limits in section 5. No note is stored for each item |
| I-14 | A Helcim processing account dedicated to LogicShades online orders | **Approved provisionally,** for the first online-payment activation in M3, for online payment only, and subject to M3 provider verification |
| I-15 | Protection against a duplicate callback submission | **Approved as modified** by the owner, twice: the identity is a stable submission identifier tied to the session or call. A content fingerprint is not the identity |

**I-15, as finally approved.** Every callback submission has a stable submission identifier, issued by the backend and tied to one ordering session or one telephone call.

| What arrives | Result |
|---|---|
| A new identifier | A new request. This is so even when its reason and wording are the same as an earlier one |
| The same identifier with the same information | The first result is returned. This holds after staff have opened, answered or closed the request. Nothing new is created, and staff are not alerted again |
| The same identifier with materially different information | A conflict. The earlier request is not changed, and the earlier result is not returned as if nothing differed. On the web this is a 409, after which the page reads C7 again for the identifier to use. On the voice interface it is the outcome `conflict`, which carries a fresh identifier and asks the AI to send the request again as a new one |
| The same identifier with different information, where the reason given is a safety report | It is never held back or dropped. It is recorded at once as a new request under a fresh identifier, staff are alerted, and the answer says so. This is decided by the reason field, not by reading the notes |

- **What counts as materially different:** the reason, the order it concerns, the contact number, the catering details, or the notes. A difference in spacing or capital letters does not.
- **How the identifier is established.**
  - **On the web,** the session's state (C7) carries the identifier to use for the next submission. The page sends it in the address of C10 or C11. After a submission is made, C7 carries a new one.
  - **By telephone,** the values returned when the call starts carry the first identifier. Each answer from `create_callback_request` carries the identifier to use for the next, intentionally new, request. The AI passes the one it holds.
- **How it survives a retry.** A retry sends the identifier the AI already holds, because it has received no other. So a retry after a timeout or a lost answer reaches the same submission. A request the caller means as new is made only after an answer has supplied the next identifier.
- **The fresh identifier is worked out from the used identifier and the content,** so the same differing submission sent twice receives the same fresh identifier, and is recorded once.
- **Deferred to evidence:** that the provider's own automatic retries, if it makes any, re-send the same arguments; that the model reliably re-sends the identifier it holds; and how often a retry rewords the notes, which is a material difference and so a conflict. All three are part of the voice evaluation.
- **The fingerprint keeps a smaller job.** It is how "the same information" is recognized under one identifier, and it lets the order screen mark two requests as possible duplicates for staff. It never merges, replaces or suppresses a request.
- It is two fields on the existing `callback_request` table: the submission identifier, unique across the restaurant, and the fingerprint. No table is added.

## Outstanding assumptions

None has been tested. Each is assigned.

| Assumption | Kind | Settled in |
|---|---|---|
| The target times for voice operations, and what the caller hears when one is slow or fails | Developer testing | M1 voice evaluation, when authorized |
| What Telnyx passes to the model from a tool's answer, and on a failure | Not stated | M1 voice evaluation |
| That a per-call value can be carried by a preset or an encrypted header on synchronous tools | Provisional | M1 voice evaluation |
| That a reloaded order screen can still sound an alert without a touch | Developer testing | M1 device test |
| Whether Telnyx recognizes a stop request that is not one of its keywords | Not stated | Before the first real text, M2 |
| What error 40300 means in practice, which Telnyx's pages describe three ways; whether an incoming CANCEL keeps its word; whether CANCEL can be removed from a profile's opt-out words | Documented inconsistently | Before the first real text, M2 |
| That a retry of `create_callback_request` re-sends the same submission identifier, from the provider and from the model | Developer testing | M1 and M2 voice evaluation |
| Authorization, privacy review and attempt limits for telephone order status | Design | Designed in 2D (decision S-14, provisional). The privacy review remains, before M3 |
| Helcim's limits across instances: behaviour at 429 during a deployment overlap | Developer testing | M3 |
| That Telnyx's opt-out list can be read, and returns the keyword | Documented | Before the first real text, M2 |
| Which provider records give a call's duration when the call-end notification is lost | Provisional | M2, before the first invoice |
| Which event reports that a transfer was answered | Not stated | M2 |
| Whether Telnyx's own opt-out replies can be worded for each restaurant, and the HELP reply | Provisional | Before the first real text, M2 |
| That `invoiceRequest` accepts our number, and what a duplicate does | Not stated | M3 developer testing |
| That naming `terminalId` sends a checkout to the dedicated processing account, that its batches are separate, and that a transaction's terminal can be read from its batch | Documented in part | M3 developer testing |
| Whether an API credential can be limited to one terminal, and the cost and approval of an added processing account | Not stated | M3, before the first activation |
| How Helcim's rate limits behave in practice, and the remaining-allowance values | Documented | M3 developer testing |
| Whether refunds and reversals made at Helcim can be listed individually | Not stated | M3 developer testing |
| Whether a decline can be retried on the same Helcim checkout | Not stated | M3 developer testing |
| That the AI keeps kitchen notes to ordinary preferences, names the dish, asks when unsure, uses modifiers first, and never promises an outcome it has not received | Developer testing | Conversation tests, M1 and M2 (D9) |
| The limits on repeated order-status attempts | Design | Set in 2D (decision S-14, provisional) |
| Credential formats, sessions, sign-in, protection against cross-site requests, and rate limits | Design | Designed in 2D |

## Independent review

The `architecture-reviewer` read the first draft on 2026-12-20, without web access. Its verdict: not overengineered, with no service, framework or table added, and a sound basis for the next phase once its findings were corrected. Each was checked against the requirements and the data design. All held, and all are applied in this version.

| Finding | Severity | Resolution |
|---|---|---|
| A short "unchanged" poll answer could not deliver an alert that repeats with time, or a new callback request | High | The short form is removed. Every poll returns everything |
| A quote dropped lines it could not order, so an item needing staff could be left out and the rest accepted | High | The quote holds every line. A cart problem blocks confirmation, and an item needing staff returns `needs_staff` |
| A safety report by telephone about an existing order could not attach to it | Medium | An optional order number on `create_callback_request`, matched silently |
| No request completed a pending refund | Medium | A submit action on the existing reference |
| Three decisions changed approved rules more than stated: re-sending a text with a key, I-8, and I-9 | Medium | No text is ever re-sent. I-8 was narrowed and stated as an amendment to F5, and has since been approved by the owner in the form given in section 7. I-9 is detection only |
| The "outcome, not error" rule was applied unevenly on the voice interface | Medium | A wrong input from the AI is the outcome `invalid`. A superseded revision is always `reconfirm`. `incomplete` is not final |
| `set_order_details` sent the customer's details back to the provider | Medium | It returns only which details are recorded |
| Callback and catering requests had no identity | Medium | An identity was added. The owner then changed it to one submission (I-15 as modified) |
| What C4, C5 and C12 do after acceptance or during a payment was undefined | Medium | The outcome `locked`. A payment attempt whose start was lost is closed and replaced |
| Three restaurant sources were not ones the data design allows | Low | Each is named, and the rule reworded |
| A page that reloads itself may lose the ability to play sound | Low | Staff reload it, and repeat the audible check |
| Coverage gaps: correcting a payment entry, administrator menu help, catering and tip settings, QR, the cancellation preview, simulated notices in M1, the call-start contents | Low | All added. A telephone kitchen note is put to the owner as I-13 |
| Internal inconsistencies | Low | Corrected |
| Simplifications: drop the short poll, page only what is read, build no OpenAI notification before its test is authorized | Advisory | All taken |

The reviewer could not check any provider claim. Those rest on the documentation read for this document.

**Second review, focused on the owner's decisions and targeted checks.** Verdict: not overengineered, with no table, service or operation added. It found three High defects in the corrections themselves, each a matter of wording, and said they should be fixed before closure. All findings are applied.

| Finding | Severity | Resolution |
|---|---|---|
| "Apply only a higher counter" would drop a poll answer whose only change came from time passing, and would drop the next poll after an action | High | Only a poll answer moves the counter, an equal counter is applied, and an action answer updates one order by its version |
| After a final outcome, sending the same cart returned the same revision, so the customer could never confirm again | High | The identical-repeat rule applies only while the revision is still usable. Otherwise a new revision is issued |
| A general rule let the AI say no order was placed after two failures, even of `confirm_order` | High | `confirm_order` is exempt. The wording for each situation was then set out in full after the owner's clarification |
| The details version the customer confirmed was not stored, so a change during processing could be accepted | Medium | It is stored with the confirmation and compared at acceptance |
| Leftover voice text contradicted the cart rule, and an example lacked the details version | Medium | Corrected |
| I-15: an identical request after staff had closed the first was silently returned | Medium | Corrected at the time. The owner then replaced the fingerprint with a submission identifier, under which an identical retry does return the first result |
| The capacity scheme allowed background work the whole hourly limit | Medium | Wider intervals, one of two slots, and a share of the hourly allowance |
| `already_done` could not be decided from what was stored; a reference must be checked before the terminal; a lost CANCEL raised no flag; three smaller gaps | Low | The order event stores the resulting version and the action. The rest corrected |
| Approved documents and older text were out of step | Low | Synchronized |

**Third review, the final consistency check before closure.** Verdict: not overengineered, with every fix a sentence and not a component, and no blocker once its findings were applied. All are applied.

| Finding | Severity | Resolution |
|---|---|---|
| One sentence said every Helcim call is tried again after a timeout, which would include a refund | High | Limited to calls that only read. A call that moves money is never tried again. A 429 on a return is recorded as failed, not sent |
| A transaction carrying our reference was attached without its terminal being read | Medium | The batch is read in every case, and a wrong or unestablished terminal goes to review |
| "Terminal cannot be established" was missing from four places | Medium | Added to the decision, the requirement, the data design and the scenarios |
| `locked` after acceptance would have dropped a late allergy "yes" | Medium | It raises the allergy warning on the accepted order |
| A details change during processing answered `reconfirm` with no new revision, a dead end | Medium | A new revision is issued |
| I-15: repeats of a differing submission, and judging "safety information" from notes | Low | The fresh identifier is derived, and the safety case is decided by the reason |
| The order screen rules protected orders only, and would not recover from a restarted counter | Low | An answer to a poll sent before the last action is dropped, and ordering uses the server's time |
| Stale statements; `already_done` ignored values; opt-out text out of step | Low | Corrected |

No finding from any review was verified at runtime.

## Sources

Read on 2026-12-20.

- Helcim: [starting a checkout](https://devdocs.helcim.com/docs/initialize-helcimpayjs), [checkout reference](https://devdocs.helcim.com/reference/checkout-init), [showing the form](https://devdocs.helcim.com/docs/render-helcimpayjs), [validating the result](https://devdocs.helcim.com/docs/validate-helcimpayjs), [card transactions](https://devdocs.helcim.com/reference/getcardtransactions), [invoices](https://devdocs.helcim.com/reference/createinvoice), [webhooks](https://devdocs.helcim.com/docs/webhooks), [card batches](https://devdocs.helcim.com/docs/card-batches), [rate limits](https://devdocs.helcim.com/docs/api-rate-limits), [processing terminals](https://devdocs.helcim.com/docs/processing-terminals.md), [accounts and processing accounts](https://learn.helcim.com/docs/about-merchant-accounts), [refund](https://devdocs.helcim.com/reference/refund), [reverse](https://devdocs.helcim.com/reference/reverse).
- Telnyx: [receiving webhooks](https://developers.telnyx.com/docs/messaging/messages/receiving-webhooks.md), [receiving a message](https://developers.telnyx.com/docs/messaging/messages/receive-message.md), [sending a message](https://developers.telnyx.com/api-reference/messages/send-a-message.md), [opt-in and opt-out](https://developers.telnyx.com/docs/messaging/messages/advanced-opt-in-out.md), [messaging error codes](https://developers.telnyx.com/docs/messaging/messages/error-codes.md), [API errors](https://developers.telnyx.com/docs/development/api-fundamentals/api-errors.md), [sending guide](https://developers.telnyx.com/docs/messaging/messages/send-message.md), [list opt-outs](https://developers.telnyx.com/api-reference/opt-out-management/list-opt-outs.md), [dynamic variables](https://developers.telnyx.com/docs/inference/ai-assistants/dynamic-variables.md), [preset webhook parameters](https://developers.telnyx.com/docs/inference/ai-assistants/preset-webhook-parameters.md), [voice assistant](https://developers.telnyx.com/docs/inference/ai-assistants/no-code-voice-assistant.md), [create an assistant](https://developers.telnyx.com/api-reference/assistants/create-an-assistant.md).
