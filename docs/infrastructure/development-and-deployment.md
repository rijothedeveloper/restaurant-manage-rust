# Development and deployment architecture

Status: the owner approved this target on 2026-12-27 ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)), and decided its routing, cookies, release controls and infrastructure tooling the same day. It is an architecture, not a build: nothing of the production side exists, no cloud service is provisioned, no domain is registered or changed, and no deployment is authorized. This document is the one place that holds how the frontend and the backend are run, hosted, released and rolled back. Other documents link here and do not repeat it.

## How to read this document

- **Implemented** means built, tested and merged. **Target** means approved as the direction and not built. **Open** means not yet settled, with the task that settles it.
- **Verified** means read in the provider's current official documentation on 2026-12-27, with the source in section 14. **Not stated** means that documentation is silent, so the point is proved in the prototype (task M1-20) before it is relied on.
- The host names `order.logicshades.us` and `api.logicshades.us` are illustrations. No domain is approved, and no DNS change is authorized.
- The environment before production is called development in ADR-0004 and in the security design. The owner's instruction of 2026-12-27 on Terraform calls it staging. This document says development, and section 10 lists the name as a point to confirm.

## 1. Implemented, and target

| Part | Implemented today | Target | Built by |
|---|---|---|---|
| The frontend as its own project | `frontend/`, with its own packages, lint, type check, tests and build (M1-04) | The same | Done |
| The backend as its own project | `backend/`, with its own build and tests (M1-01 onwards) | The same | Done |
| How the page addresses the API | Directly, at an API origin that one function in the frontend resolves from the runtime configuration `/assets/config.json`: `http://127.0.0.1:8080` in local development, and the page's own origin under `make run` (M1-19) | The same, with the API host when deployed. The paths and the contracts are the same everywhere | M1-19, done. M1-21 for a deployed environment |
| The backend serves the built frontend | Yes, from `FRONTEND_DIR`, in the `local` environment (M1-04) | Kept for local verification of the built page and for the integration tests. Never in production | Done |
| The frontend running by itself in development | Yes: Vite's development server on `127.0.0.1:5173`. The page calls the backend directly, with no proxy (M1-19) | The same | Done, on macOS. Linux's `dash` is not verified (section 10) |
| Separate development commands | `make dev-frontend`, `make dev-backend` and `make dev`, with `make run` and `make check` kept (M1-19) | The same | Done |
| The backend's cross-origin policy | An exact allowlist of origins, owned by the backend, and empty unless a development command sets it. Locally it holds only `http://127.0.0.1:5173` (M1-19) | The same allowlist in every environment, with deployed origins over HTTPS | M1-19 for local development, done. M1-21 for deployed origins |
| The frontend in production | Nothing | Firebase Hosting and its CDN, serving static files only | M1-21, Draft |
| The backend in production | Nothing. The application starts only as `local` | An API application on Cloud Run, closed to direct access, behind a load balancer on its own host name | M1-21, Draft |
| Infrastructure | Nothing | Terraform, for every resource it supports | M1-21, Draft |
| Two release pipelines | One uncommitted checks workflow, never run (P-14) | A frontend pipeline and a backend pipeline, each releasing a verified artifact, each with its own rollback | M1-21, Draft |

## 2. Local development

Two ways of running locally, for two purposes.

| | Independent development (implemented by M1-19) | Built page (implemented) |
|---|---|---|
| Command | `make dev`, or `make dev-frontend` and `make dev-backend` in two terminals | `make run` |
| Frontend | Vite's development server, `http://127.0.0.1:5173`, with hot module replacement | Built once by `make run`, then served by the backend |
| Backend | `http://127.0.0.1:8080`, the JSON API only. A page or a file there is 404, and an older built page is never served | `http://127.0.0.1:8080`, the API and the built page |
| How the page reaches the API | Directly, at `http://127.0.0.1:8080`, which allows exactly the origin `http://127.0.0.1:5173` | A relative `/api/` address, on the same server, with no cross-origin rule involved |
| Database | PostgreSQL 18 in Docker, from `make db-up` | The same |
| Use it for | Writing frontend and backend code. A frontend change needs no backend restart, and a backend change needs no frontend build | Checking the built files under the backend's copy of the content policy: the headers, the file routes, the checkpoints |

```mermaid
flowchart LR
    B["Browser"]
    subgraph DEV["Independent development: make dev"]
        V["Vite development server<br/>127.0.0.1:5173<br/>hot module replacement"]
        R1["Rust API<br/>127.0.0.1:8080"]
    end
    subgraph BUILT["Built page: make run"]
        R2["Rust: API and built page<br/>127.0.0.1:8080"]
        D["frontend/dist"]
    end
    PG[("PostgreSQL 18<br/>Docker, loopback")]
    B -- "pages, scripts, styles,<br/>hot module replacement" --> V
    B -- "API calls, direct,<br/>allowed for this one origin" --> R1
    R1 --> PG
    B -. "page and /api/" .-> R2
    R2 -. "reads" .-> D
    R2 --> PG
```

**Rules.**

- Both servers listen on the loopback address only. Nothing is reachable from another machine.
- `make dev-frontend` needs no backend, no database and no local settings file, and the development server inherits no database address.
- **Direct calls, as when deployed** (owner, 2026-12-27, replacing the proxy decided earlier that day). The page calls the backend at its own origin. There is no proxy in the development server, for the API or for an application WebSocket.
- One function in the frontend resolves the API's origin, from a configuration read when the page starts and checked before it is used. The configuration is data, a small JSON file, and never script, so the page's content policy does not change. No component names a backend address, and one build serves every environment.
- The backend decides who may read its answers. In local development it allows exactly `http://127.0.0.1:5173`: not another name for the loopback address, not another port, never a wildcard and never whatever origin a request names. The contract is in [task M1-19](../../tasks/M1-19-independent-local-development.md).
- The development server grants nothing to any other origin: its own cross-origin setting is off. That is a different thing from the backend's policy.
- `make check` stays the complete gate, and `make run` stays the check of the built page. Neither changes.
- No new package or tool is needed. A tool that restarts the backend when its source changes would be a new tool, and needs the owner's approval.
- Under `make dev`, if either process fails or ends, the other is stopped and the command fails, saying which ended. The exact requirements are in task M1-19.
- From M1-07 the local stand-in for the scheduler runs with the backend, under `make run`, `make dev-backend` and `make dev`.
- **Decided by the owner on 2026-12-28, for task [M1-06](../../tasks/M1-06-ordering-session-cart-details.md), which the owner approved that day and which is not built.**
  - **A changing request** from a page is processed only when it names a trusted origin: an entry of the allowlist, or the backend's own origin, which is built from its configuration. Under `make dev` that admits the page on port 5173, and under `make run` only the backend's own page. `make run` removes a hand-set allowlist, so a value left in the settings file cannot widen it.
  - **The local settings file gains a key for private links.** `make db-up` generates it with a new file. For an existing file that lacks it, `make db-up` adds one line at the end and changes no other byte. A key that is present is never replaced, rotated or regenerated. The backend does not start without a valid key.
  - **The session's cookie is the same locally as when deployed:** secure, unreadable by the page, `SameSite=Strict`, host-only, under the `__Host-` prefix. Whether Chrome and Safari on macOS accept it from `http://127.0.0.1` is the task's first feasibility check. If either does not, the work stops and the owner chooses among the alternatives, local HTTPS among them. The same check records the cookie's exposure across the two local ports, in both directions: what the backend sets reaches the development server, and a cookie of the same name set from port 5173 reaches the backend, which never adopts it.
- **Decided by the owner on 2026-12-28, and built by M1-25, which was merged on 2026-12-29: trusted local HTTPS, on two host names.** Task [M1-25](../../tasks/M1-25-trusted-local-https-and-development-domains.md) holds the record. The table and the diagram above still show M1-19's plain HTTP addresses. Read them with the addresses below, which replaced them, and with `README.md` for the commands.
  - **Why.** M1-06's first feasibility check, on 2026-12-29 at 01:43 UTC, showed that Safari does not return a `Secure` cookie with the `__Host-` prefix that was set over `http://127.0.0.1`, and that Chrome sends it to both local ports.
  - **The addresses.** The page at `https://order.logicshades.test:5173`, and the API at `https://api.logicshades.test:8080`. Under `make run` the backend serves the built page and the API at its own name. Both names resolve to `127.0.0.1` only, and both servers still listen there only.
  - **What it gives.** Two hosts, so the API's cookie is never sent to the development server. One site, so `SameSite=Strict` behaves as it will when deployed. A secure context in every browser.
  - **Certificates** are made with mkcert, one for each host name, and kept in the developer's own folder. Nothing is committed. A development command never touches the system trust store or the hosts file: those are a developer's one-time steps.
  - **TLS is ended locally by a development-only program,** which calls the same library as the shipped one. The shipped program holds no TLS code. Automated tests keep plain HTTP on `127.0.0.1`, so `make check` needs no certificate and no trusted authority.
  - **Two rules above are amended by this, knowingly.** "No new package or tool is needed" becomes one new tool, mkcert, and a few development-only crates. And `make run` serves HTTPS. `make check` does not change.
  - Every other rule of this section stands: direct calls, the backend's own allowlist, no proxy, hot module replacement, the strict port, supervision and the five seconds.
- **Kept, by the owner's decision of 2026-12-30.** These commands are run by a shell script, `dev/local.sh`, and stay so. The decision of 2026-12-28 to replace it with a small Rust program run by Cargo is withdrawn. Task M1-22, approved on 2026-12-30, keeps every command and every guarantee of this section, and adds a read-only `make doctor`, plain messages for a missing tool, a guard against two checkouts sharing one database, and tests. `make dev-frontend` stays free of Rust, and `make dev-backend` of Node.
- From M1-13 the order screen's WebSocket connects directly to the backend too (section 13). Vite's own socket for hot module replacement is a separate connection, and stays independent of it. A browser applies no cross-origin rule to a WebSocket, so the backend's own check of the origin is what protects it, locally as when deployed.

**Where local differs from production.** In local development the page and the API are two origins on one site, as in production, so the rules of section 5 are exercised every time the page loads. Under `make run` they share one origin, and no cross-origin rule is involved. What local development still cannot show is everything that depends on HTTPS and on real host names: secure cookies and a name bound to its host, the secure-transport header, a secure WebSocket, two host names counted as one site, the content policy with the API on another origin, because the development server sends no policy, credentials across origins from end to end, and a preliminary request passing through the load balancer. Those are verified in a deployed environment, in M1-20 and M1-21. One more difference matters from M1-06: two ports on one host do not separate cookies, so a cookie the backend sets for `127.0.0.1` is also sent to the development server on port 5173, where in production the two host names keep them apart.

**Where the development server differs from a release.** These are differences of the tool, and are the reason `make run` is kept.

| Point | Vite's development server | The built page |
|---|---|---|
| The content policy and the no-framing header | Not sent. Hot module replacement needs an inline script and a socket, which the policy forbids | Sent on the page and on every file |
| An address that is not a page | Answered with the page, with status 200 | 404 |
| The page's origin | `http://127.0.0.1:5173`, with the API on another origin | The backend's own under `make run`. The public web host when deployed |
| The files | Unbundled modules | Hashed files under `/assets/` |

## 3. Production

```mermaid
flowchart LR
    U["Browser"]
    PR["Providers"]
    subgraph FB["Firebase Hosting, with its CDN"]
        ST["order.logicshades.us<br/>index.html, /assets/**<br/>static files only"]
    end
    subgraph GCP["Google Cloud, us-west1"]
        ARM["Cloud Armor policy"]
        LB["Global external<br/>Application Load Balancer<br/>api.logicshades.us"]
        NEG["Serverless NEG"]
        RUN["Cloud Run: Rust API<br/>ingress: internal and load balancer<br/>no frontend files, no Node.js"]
        SQL[("Cloud SQL<br/>PostgreSQL 18")]
        SM["Secret Manager"]
        SCH["Cloud Scheduler"]
    end
    U -- "pages and files" --> ST
    U -- "API calls, with an exact<br/>origin allowlist" --> LB
    U -- "order screen: live updates<br/>over a secure WebSocket" --> LB
    PR -- "signed notifications,<br/>voice operations" --> LB
    ARM -. "attached" .- LB
    LB --> NEG --> RUN
    RUN --> SQL
    RUN --> SM
    SCH -- "signed token, direct,<br/>not through the load balancer" --> RUN
    U -. "direct to run.app: refused" .-x RUN
```

| Part | Target |
|---|---|
| Frontend | The Vite production build, released to Firebase Hosting, which serves static files only. One Hosting site for the ordering and order-screen pages, and one for the console, which has its own host name (security design, S-15) |
| API host | A dedicated host name for the API, on a global external Application Load Balancer, with a serverless NEG as its backend |
| Backend | One Cloud Run service in us-west1, the modular monolith. Ingress is "Internal and Cloud Load Balancing". **Verified:** with it, "Direct requests to the `run.app` URL from the internet are not allowed" |
| Firewall | Cloud Armor can be attached to the load balancer's backend. **Verified:** "You can use Cloud Armor security policies with a serverless NEG backend that points to a Cloud Run … service" |
| Database | Cloud SQL for PostgreSQL 18, as [ADR-0004](../adr/0004-hosting-on-google-cloud.md) decided, reached only from the backend, with SQLx and dbmate as now |
| Environments | `local`; a development project; a production project. Firebase is added to each Google Cloud project, one Firebase project for each environment, as Google recommends. **Verified:** adding Firebase to a Google Cloud project cannot be undone |

**Firebase Hosting's own rewrites to Cloud Run are not used.** **Verified:** they "require your Cloud Run service's Ingress setting to be All", and Google's stated alternative for a closed backend is this load balancer with a serverless NEG.

### Which Firebase Hosting restrictions apply

| Restriction | Applies to rewrites to Cloud Run, which are not used | Applies to this architecture |
|---|---|---|
| Only a cookie named `__session` reaches the backend | Yes | No. API calls do not pass through Hosting |
| A 60-second limit on a request | Yes | No. **Verified:** behind a serverless NEG the load balancer's limit is 60 minutes, and it proxies WebSockets |
| A 404 from the backend cached for 10 minutes | Yes | No |
| The backend must accept requests from the internet directly | Yes | No |
| The order in which Hosting answers: its reserved addresses, redirects, an exact static file, rewrites, a custom 404 page, the default 404 page | | Yes |
| Static files are cached on the CDN and cleared on each release | | Yes |
| Response headers are configured by address, and matched before any rewrite | | Yes |
| The secure-transport header on a custom domain is whatever is configured. Its default is not stated | | Yes |
| The default `web.app` address of a site stays reachable beside the custom domain | | Yes. A page loaded there is not on the allowlist of origins, so it cannot use the API |
| Adding Firebase to a project cannot be undone | | Yes |

### What the web host answers

| Address | Answered by | Rule |
|---|---|---|
| `/assets/**` | A static file | An exact match. A missing file is Hosting's 404 |
| `/o/{code}` | `index.html` | A rewrite limited to the public code's form, as the backend checks it today. A malformed code is Hosting's 404 |
| `/` and `/index.html` | The file `index.html` | Hosting serves a file that exists. The page then shows its own not-found state |
| Anything else | A custom 404 page | Accepted by the owner on 2026-12-27. It carries the same security headers, and the same words as the page's own not-found state |

**The page is never a fallback.** There is no `**` rewrite to `index.html`. Each page added later, such as the order screen, is one more explicit rule. The web host has no rule for `/api/` or `/health`: a request for them there is a 404, never the page and never the backend.

### What the API host answers

Everything the backend answers today, with its own statuses, bodies and headers: the one error shape, 404 for an unknown address, no `Allow` header, `X-Request-Id`, 429 and 503. API errors stay the backend's. Two things are added when it is deployed, both in section 5: answers to requests from the web host's origin, and a mark on every answer that it is not to be stored. One kind of answer is not the backend's: an error the load balancer or a firewall policy returns for itself, such as a refused request or an unreachable backend. It has neither the one error shape nor the cross-origin headers, so the page sees it as a failed request, and shows its "cannot reach" state.

## 4. The API's entry: load balancer and ingress

| Subject | Design |
|---|---|
| Restricted ingress | The Cloud Run service accepts requests only from the load balancer and from Google Cloud's internal sources. A request sent to its own `run.app` address from the internet is refused. The prototype proves it |
| What the load balancer forwards | The API's addresses, `/health`, and the provider notification addresses. `/internal/` is never public: it is refused before the backend, by the load balancer's routing or by a firewall rule, and the prototype shows which works, with a policy and without one |
| Cloud Armor | A policy can be attached to the backend, and is the place for rules by caller address. Whether a policy is on from the first production release is decided in M1-21, with its cost, which rises with every request |
| The caller's address | **Verified:** the load balancer writes `X-Forwarded-For` as the existing value, then the client's address, then its own, and "does not verify any IP addresses that precede" those two. Because nothing from the internet can reach the backend any other way, the entry before the last is the caller's address, and everything before it is ignored. The backend trusts no other header for it |
| Limits across several instances | Three layers. When a Cloud Armor policy is on, which M1-21 decides, its rate rules by caller address at the load balancer, which every instance shares. **Verified:** they are "enforced independently in each of the Google Cloud regions" and "are approximate", so they are a ceiling against abuse and never an exact count. The backend's own limiter, which is held in memory and so applies to each instance by itself, kept as a second layer, and as the only layer by address when no policy is on. And limits that must be exact, such as confirmations for a contact number, counted in PostgreSQL, as the security design already plans for more than two instances |
| Provider notifications | They arrive at the API host. The load balancer authenticates nothing: each is checked by the backend against that provider's signature, a time limit and an identifier seen once, as the interface design already requires |
| The scheduled call | Cloud Scheduler calls the service's own address directly, with Google's signed token for a service account of its own, and the backend checks the token. It does not pass through the load balancer. **Verified:** Cloud Scheduler in the same project is among the internal sources the ingress setting allows, on the default address |
| Internal-only addresses | `/internal/tick` is refused before the backend, as above, and still requires the signed token at the backend. The token check is the one that must hold by itself |
| Health and uptime | `/health` stays the one health address. The uptime check reads it through the API host. **Verified:** "Health checks are not supported for serverless backends", so the load balancer does not probe the service: Cloud Run's own startup check and the uptime check do. How a new revision is checked before it takes traffic, when the internet cannot reach it directly, is settled in the prototype |
| Service identities | A dedicated service account for the backend, another for the scheduler, another for each pipeline in the development project. None is shared, and none holds more than its work needs. Production's are used only by the founder's release (S-12) |

Not everything enters through the public load balancer: the scheduler does not, and a later internal caller need not.

## 5. Security

The security design is the [security and operations design](../security/security-and-operations.md). This section holds only what two origins change.

### A request from the web host's origin

The page and the API are on different origins, so a browser applies its cross-origin rules to every API call. From 2026-12-27 that is true in local development as well, where the same rules are built first, in M1-19, with an allowlist of one. The exact contract, with what each kind of request is answered, is in that task.

| Rule | Design |
|---|---|
| Allowed origins | An exact list, in the backend's configuration, of the site's own web origins for that environment. Never a wildcard, never a pattern, never an echo of whatever origin asked |
| By caller group | Each group of addresses allows only the origins of its own pages. The console's addresses allow only the console's origin |
| Credentials | Allowed only for the groups that use a cookie, and only together with an exact origin. The public profile and menu are read without credentials |
| The preliminary request | A browser first sends an OPTIONS request for any call that carries one of our headers. The backend answers it, for an allowed origin and a real address, with what is permitted, and with nothing for anyone else |
| Headers | A request header is approved by name, by the task that first needs it. M1-19 approves none, because no feature sends one yet. The same holds for a method, where M1-19 approves GET, and for an answer's headers the page may read, where M1-19 needs none |
| How long a browser keeps the permission | Stated in the answer, so that a preliminary request is not repeated before each call. It is 600 seconds, which is inside every browser's own ceiling (owner, 2026-12-27). Without it a browser asks again every few seconds, and the order screen's poll would nearly double its requests. The prototype measures the repeat rate |
| Storing | Every answer of the backend is marked `no-store`, `/health` included |

**This changes one approved rule.** M1-18 answers OPTIONS with 404 on every address, because no address takes that method. A permitted preliminary request is answered instead. Everything else stays: any other OPTIONS is still 404, no `Allow` header is ever sent, and a limited address still counts every request. The owner directed this narrow exception on 2026-12-27 and approved its specification, in M1-19, the same day. With no allowlist set, nothing changes at all.

**It is not a substitute for anything.** The cross-origin headers say who may read an answer. They never decide whether a request is processed. Authentication, authorization, the restaurant's isolation, the forged-request checks, device and session validation and the limiter do not depend on them.

### Session cookies

The owner decided on 2026-12-27 that sessions are not given one shared name. API calls do not pass through Firebase Hosting, so its cookie rule does not apply.

| Requirement | Design |
|---|---|
| One cookie for one purpose | The customer's ordering session, the device credential, the owner's session and the administrator's session each have a cookie of their own name. Staff act through the device credential. Individual staff accounts are not designed |
| Host-only | Set by the API host, with no `Domain` attribute, so no other host receives it |
| `Secure` and `HttpOnly` | Always when deployed. The page cannot read a credential. Whether a browser accepts a secure cookie from `http://127.0.0.1` is not established: the documented exception names `localhost` only, and one browser does not have it. M1-06 settles what local development does. **Decided on 2026-12-28:** the attributes are the same in every environment, the check is run in Chrome and Safari on macOS before anything is built, and a failure stops the work for the owner's decision. Nothing is weakened silently |
| `SameSite` | `Strict` is the target. The page and the API are the same site, so the page's own calls carry the cookie, and another site's never do |
| One site | The web host and the API host must share a registrable domain. If they did not, the cookie would be a third-party cookie, which browsers block. A site's default `web.app` address is another site, so no session works there, and each cloud environment needs host names of its own. Every host under a registrable domain is the same site, so `SameSite` gives no protection against a sibling host: the allowlist of origins and the required header do. Development's host names are therefore on a different registrable domain from production's |
| Sending | The page asks for credentials explicitly, and only on calls that need them |
| A name bound to its host | The `__Host-` prefix is the target, because it makes a browser refuse the cookie unless it is secure and host-only. Whether a browser accepts it over plain HTTP on the loopback address decides whether local development can use the same name. M1-06's review and the prototype settle it. **Decided on 2026-12-28:** the customer session's cookie is named `__Host-ls-o-` and the location's public code, one for each location, with `Path=/`, which the prefix requires. The backend reads only the one named for the path's code. The same feasibility check covers the prefix |
| Ports | Two ports on one host do not separate cookies. Locally a cookie set by the backend is also sent to the development server. Only different host names separate them, which is what production has |
| Forged requests | Four layers, as designed for M1-06: `SameSite`, the required header `X-LS-Request`, a check of the request's origin against the allowlist, and the browser's preliminary request. **Decided on 2026-12-28:** the origin check also admits the backend's own configured origin where the backend serves the page, as locally under `make run`. The API host serves no page when deployed, so only the allowlist applies there. A missing, `null`, malformed or unlisted origin is refused |
| Authorization | Always on the server, from the credential, for every request. A cookie's name or path is never an authorization boundary, and the restaurant always comes from the credential or the public code, never from a caller's choice |
| Expiry and revocation | As the security design's section B has them: only a hash is stored, the backend decides expiry, and revoking is immediate |

**The console.** Decision S-15 says an owner's session is never sent to the public ordering pages. With one API host, a host-only cookie is sent on every call to that host. So the console's API needs a host name of its own, on the same load balancer and the same backend. That is designed with the console, in M2.

### The content policy

| | Value |
|---|---|
| Locally, as M1-04 built it | `default-src 'self'; frame-ancestors 'none'`. **Verified:** `'self'` does not cover a WebSocket in every browser, and never covers another port. So when M1-13 adds one, the policy must name the WebSocket's origin, locally as when deployed |
| In production, on the web host | The same, with one addition: connections are allowed to the environment's API origin, over HTTPS and over a secure WebSocket, and to nothing else. Scripts, styles, images and framing are unchanged |

Hosting sends the policy and `X-Frame-Options: DENY` on every address it serves, the root, `/index.html` and its 404 page included. The policy then has two sources, the backend for local use and the hosting configuration, and M1-21 adds a check that they agree apart from that one addition.

### What does not change

Tenant isolation, row-level security, how the restaurant is found, secret handling, and the database's reachability. The frontend build holds no secret: everything in it is public.

## 6. Releases

The owner extended decision S-12 of the security design to both applications on 2026-12-27.

```mermaid
flowchart TB
    C["A change merged to main"]
    C --> F0{"Touches frontend/ or<br/>the shared examples?"}
    C --> B0{"Touches backend/, db/ or<br/>the shared examples?"}
    subgraph FP["Frontend pipeline"]
        F1["Install from the lock file"] --> F2["Lint, type check, tests"] --> F3["One production build,<br/>for every environment"] --> F4["Store the files<br/>with their checksum"]
        F4 --> F5["Release to development,<br/>smoke test"]
        F5 --> F6["Founder promotes the same files<br/>to production, smoke test"]
    end
    subgraph BP["Backend pipeline"]
        B1["Format, Clippy"] --> B2["Tests, query metadata,<br/>schema and migrations"] --> B3["One container image,<br/>by digest"]
        B3 --> B4["Release to development,<br/>smoke test"]
        B4 --> B5["Founder promotes the same image:<br/>migrations, then Cloud Run, smoke test"]
    end
    F0 -- yes --> F1
    B0 -- yes --> B1
    F6 -. "roll back: an earlier Hosting release" .-> F6
    B5 -. "roll back: traffic to the earlier revision" .-> B5
```

| Control | Backend | Frontend |
|---|---|---|
| Its own pipeline | Runs for a change to `backend/`, `db/` or the shared examples | Runs for a change to `frontend/` or the shared examples |
| An immutable, verified artifact | A container image, named by its digest | The built files, as one archive, named by its checksum |
| Built once | The image is built by the main-branch run and never again | The files are built by the main-branch run and never again. The build names no environment: the API origin is read when the page starts, from that environment's configuration |
| Promotion, not rebuilding | The founder copies that exact image into production's registry and deploys it by digest | The founder copies that exact archive into production and releases those files. Nothing is built in the release session |
| What is recorded | The commit, the build run, the digest, the migrations applied, the smoke test, and the revision to return to | The commit, the build run, the checksum, the Hosting version, the smoke test, and the version to return to. Also the hosting configuration released with the files, which names the environment's API origin in the content policy: it is generated from the committed template and the environment's values, and its checksum is recorded |
| Authorization | The founder, signed in to Google Cloud with a second factor. Automation holds no production credential | The same |
| Audit history | Google's audit log and the release log (S-12) | The same. Whether a Hosting release appears in the audit log behind the production alert is not stated, and is proved in the prototype |
| Rollback | Traffic moves to an earlier revision | An earlier version of the files is released |
| After the release | A smoke test: `/health`, and one read through the API host | A smoke test: a page, a file, the security headers, and one read from the page's origin |

- **A frontend-only change runs the frontend pipeline only,** and a backward-compatible backend-only change runs the backend pipeline only.
- **The combined check stays.** `make check` runs every check of both, locally, and remains the acceptance gate (P-14).
- **A Hosting release is never tied to a Cloud Run revision,** so each rolls back alone.
- **Where the frontend's archive is kept** between the build and the release, and which tool releases it, are settled in M1-21. An image has a registry. The files need the same: a store in which an archive is not overwritten, which M1-21 confirms. **Verified:** Artifact Registry's generic format, for arbitrary files, is generally available, and is the proposed store.
- **No workflow is created, changed or run** until the owner authorizes it.

### Compatibility rules

These are what keep the two independently deployable.

1. **The API only grows within a version.** Inside `/api/v1` a field or an address may be added. Removing or changing one needs a new version, with the old one kept until no released frontend uses it.
2. **The backend goes first.** A feature that needs both is released backend first, checked, then frontend. It is rolled back in the opposite order.
3. **An older page must keep working.** The backend stays compatible with every frontend release that was live within the longest session. The order screen has its own rule for an old page, in the interface design, "Versioning and compatibility".
4. **The frontend accepts what it does not know.** A field the backend adds must not break a released page.
5. **Migrations only add,** before the code that needs them, and remove only after no released version needs what is removed (`AGENTS.md`). A migration is not rolled back. Rolling the code back is safe only because of this rule.
6. **One set of examples is shared.** `backend/tests/support/examples.json` is read by the backend's tests and by the frontend's. It is the contract test between them, and a change to it runs both pipelines.
7. **A page loads everything it needs at once.** One bundle for each page, with nothing fetched later by name, because a release replaces the files.
8. **What exists in two places is checked.** A page's addresses, the public code's form and the content policy are held by the backend, for local use, and by the hosting configuration. M1-21 adds a check that they agree. A new page is a declared change to both.
9. **The allowlist of origins moves with the hosts.** A new web host is added to the backend's list before any page is released on it.

## 7. Infrastructure as code

The owner adopted Terraform as the standard on 2026-12-27. `AGENTS.md` already named it. Nothing is written yet: no Terraform file exists, and none is created before M1-21 is approved.

| Requirement | Design |
|---|---|
| Everything supported is in Terraform | Every cloud resource Terraform supports is defined in version-controlled configuration. Nothing is created by hand and left unrecorded |
| Separate state | One state for each cloud environment, in separate paths with separate configurations, so that a run for one cannot change the other (security design, S-11) |
| Secure remote state, with locking | The one Cloud Storage bucket S-11 already approves, readable only by the founder and the emergency account, as S-11 has it. Cloud Storage's backend locks the state |
| Modules where justified | A module is written when the same resources are needed twice, as for the two environments. Not before |
| Drift | The founder runs a plan for each environment before each release, and at least once a month, and records that it shows no change. Running it automatically would need an identity and a service that S-11 does not allow today, and is the owner's decision (section 10) |
| Reviewed plans | A plan is produced, read and approved before it is applied. What is applied is that saved plan |
| Production | Applied by the founder, with the owner's approval, from Google Cloud |
| Secrets | No secret value is in configuration, in a variable file or in Git. Terraform creates the secret's container, and the value is added outside it, so that it never enters the state |

**Who owns what.**

| Terraform | The release pipelines | Neither |
|---|---|---|
| Projects' services and permissions; the Cloud Run service and its settings; Cloud SQL; the load balancer, its certificate, the serverless NEG and the Cloud Armor policy; Secret Manager's containers; the scheduler's job; the registries; the Hosting sites and their domains | Which image a Cloud Run revision runs, and where traffic goes; which files a Hosting site serves; the hosting configuration released with those files | Database migrations, which are dbmate's. Database roles and grants, which are SQL. Secret values |

Terraform sets the Cloud Run service up and then leaves its image and its traffic to the releases, so that neither undoes the other. A setting whose change makes a new revision, such as the allowlist of origins, is applied through the release procedure and recorded there, so that it is checked before it takes traffic.

**Managed another way, and why.**

| Resource | Mechanism | Reason |
|---|---|---|
| Adding Firebase to a project, and the Hosting sites and custom domains | Terraform's beta provider, if the prototype shows it dependable. Otherwise once, by hand, recorded in the release log | The resources exist only in the beta provider, and adding Firebase cannot be undone |
| A Hosting release | The frontend pipeline | A release is a deployment, not infrastructure |
| DNS records at a registrar | By hand, recorded, unless the zone is moved into Google Cloud | Outside Google Cloud |
| Database roles, grants and migrations | SQL and dbmate, as now | They are schema, reviewed as SQL |
| Secret values, and provider accounts and keys | Entered directly, by the founder | They must not enter the state or Git |
| The sign-in service's consent and provider settings | By hand where Terraform has no resource, recorded | To be listed when the console is designed |

## 8. A customer's request

```mermaid
sequenceDiagram
    participant B as Browser
    participant H as Firebase Hosting
    participant L as Load balancer, API host
    participant A as Rust API on Cloud Run
    participant P as PostgreSQL
    B->>H: GET /o/spice-garden
    H-->>B: index.html, with the content policy
    B->>H: GET /assets/index-HASH.js
    H-->>B: The script, from the CDN
    B->>L: GET /api/v1/o/spice-garden, from the web origin
    L->>A: With the caller's address appended
    A->>P: Read the profile, under the restaurant's policy
    P-->>A: Rows
    A-->>B: 200 JSON, readable by that origin, no-store
    B->>L: OPTIONS, before a call that carries X-LS-Request
    L->>A: The same
    A-->>B: What that origin may send
    B->>L: PUT /api/v1/o/spice-garden/session/cart, with the session cookie
    L->>A: The same
    A->>P: Price and store the quote
    A-->>B: The quote
```

The backend calculates every amount. The page shows what it is sent.

## 9. Later products

Every product uses the same backend and the same ordering engine, through the API host. None is added or widened here.

| Consumer | Reaches the backend by |
|---|---|
| Customer web ordering | Its pages on the web host, calling the API host |
| Order and kitchen screens | Their own pages, calling the API host, with a WebSocket to it for live updates (section 13) |
| Restaurant administration | The console's own host, calling its own API host name (S-15) |
| AI telephone ordering | The voice operations on the API host, called by the provider (ADR-0005) |
| Mobile applications, a LogicShades POS, approved third parties | The API host directly, with authentication of their own, designed when the first one is approved |

## 10. Open points

The owner's decisions of 2026-12-27 settled the routing, the cookies, the 404 page, the load balancer, `AGENTS.md`, the tasks and the release controls. These remain.

| Point | Settled by |
|---|---|
| Whether "staging" is the development environment under another name, or a third environment | The owner |
| How a deployed environment is given its API origin, with the mechanism M1-19 built | M1-20, then M1-21 |
| Whether a Cloud Armor policy is on from the first production release | M1-21, with the cost table |
| Host names for each cloud environment, which cookies need | The owner, before M1-21 |
| The console's API host name | The console's design, in M2 |
| A secure cookie, and the `__Host-` prefix, on the loopback address over plain HTTP | **Settled on 2026-12-28:** Safari does not return it, and Chrome sends it to every port of the host. Local development moves to trusted HTTPS on two host names, in M1-25, approved that day. M1-20 still verifies it between real host names |
| How a revision is checked before it takes traffic | M1-20 |
| Whether the WebSocket design holds on Cloud Run behind the load balancer: the points listed in section 13 | M1-20. A genuine blocker goes back to the owner before the decision changes |
| How a change is distributed to every backend instance, and the WebSocket's address and messages | M1-13's review. M1-13 is local work and does not wait for M1-20 (owner, 2026-12-27) |
| Turning on the web framework's WebSocket feature, which adds a library and others beneath it | The owner. It is evaluated, with what it brings in and the revised estimate, at M1-13's pre-implementation review. Nothing of it is authorized before then |
| The development commands on Linux. M1-19 is verified on macOS only, and its supervision depends on the shell. **Decided by the owner on 2026-12-30:** full Linux development support is deferred, and M1-22 no longer takes it. What the checks workflow needs is the gate's path only, `make db-up` and `make check` with the tooling tests, verified on a native Linux x86-64 runner before the workflow is adopted: the Linux CI checkpoint, in the M1 implementation plan's section 8. The serving commands on Linux return only if a developer needs them | The gate's path: before the checks workflow is adopted, with M1-21. The rest: only if a developer needs Linux |
| Where the frontend's archive is kept, the release tool, and where the hosting configuration's values for an environment come from | M1-21 |
| Whether drift detection is run automatically, which needs an identity and a service S-11 does not allow today | The owner |
| Accepting the recalculated cost as the planning baseline | The owner |

## 11. Work this needs

Three task specifications were added on 2026-12-27. M1-19 was approved by the owner that day, revised for direct calls, built, and accepted by the owner on 2026-12-28. The owner merged it into `main` on 2026-12-28, by pull request 4. M1-20 and M1-21 are Draft, and each needs the owner's approval before any work. A fourth, M1-22, was added on 2026-12-28, and was narrowed and approved by the owner on 2026-12-30.

| Task | What | Needs first |
|---|---|---|
| [M1-19](../../tasks/M1-19-independent-local-development.md) | The three development commands, direct calls from the page to the backend, the backend's cross-origin policy for local development, and the frontend's one API origin | M1-04. Completed: the owner accepted it on 2026-12-28 |
| [M1-20](../../tasks/M1-20-production-architecture-prototype.md) | A prototype of this architecture in a disposable project, to prove what the documentation leaves unstated | The owner's authorization to provision |
| [M1-21](../../tasks/M1-21-first-deployed-environment.md) | The development environment, built as sections 3 to 7 describe | M1-20, and the owner's authorization to provision |
| [M1-25](../../tasks/M1-25-trusted-local-https-and-development-domains.md) | Trusted local HTTPS on two host names, so that the session cookie works locally as it does when deployed | M1-19. It runs immediately before M1-06, which is paused for it |
| [M1-22](../../tasks/M1-22-development-tooling-modernization.md) | Development tooling reliability and onboarding on macOS, with the shell script kept: a read-only `make doctor`, plain messages, a guard against two checkouts sharing a database, and tests. Narrowed by the owner on 2026-12-30 from a move to a Rust program run by Cargo | M1-23, by the owner's sequence as revised on 2026-12-28. It runs before M1-07 |

## 12. Cost

Recalculated on 2026-12-27 from Google's and Firebase's published prices for us-west1, read that day. Nothing is provisioned and no expenditure is authorized. A month is 730 hours. Figures are rounded, so a column may differ from its total by one. These are estimates for planning: every traffic and sizing figure is an assumption until it is measured, and the sizes of the service and the database at 100 and 1,000 restaurants are the least certain figures here.

**Unit prices, verified.**

| Item | Price |
|---|---|
| Cloud Run, instance billing, us-west1 | $0.000018 a vCPU-second and $0.000002 a GiB-second. No charge for each request. The first 240,000 vCPU-seconds and 450,000 GiB-seconds a month are free, for a billing account |
| Cloud SQL for PostgreSQL, Enterprise, high availability | $0.0826 a vCPU-hour and $0.014 a GiB-hour. Storage about $0.34 a GiB a month. Backups about $0.08 a GiB a month. Recovery logs add no charge |
| Cloud SQL shared core, for development | db-f1-micro, $0.0105 an hour. Zonal storage about $0.17 a GiB a month |
| Global external Application Load Balancer | $0.025 an hour for the first five forwarding rules. $0.008 a GiB processed, in each direction |
| Egress to the internet, Premium Tier | The first GiB free, then $0.12 a GiB to 1,024 GiB and $0.11 a GiB to 10,240 GiB, to North America |
| Cloud Armor, Standard | About $5 a month for a policy and $1 for a rule. $0.75 for each million requests |
| Firebase Hosting, on the paid plan | 10 GB stored and 360 MB a day transferred at no cost. Then $0.026 a GB stored and $0.15 a GB transferred |
| Artifact Registry | 0.5 GiB free, then about $0.10 a GiB a month. Its generic format, for files, is generally available |
| Secret Manager | Six versions free, then about $0.06 a version a month |
| Cloud Scheduler | Three jobs free, for a billing account |
| Cloud Logging | 50 GiB free for a project each month, then $0.50 a GiB. An excluded entry is not charged |
| Cloud Monitoring | Google Cloud's own metrics are not charged. One million uptime-check executions free for a project. Alerting is free until at least 1 September 2027 |
| Certificates | No charge for a Google-managed certificate with a standard key |

**Not stated, and so assumed:** that Cloud Armor's Standard tier includes rate-limiting rules; and that Cloud Run's request log is charged like any other log. The prototype records the first.

**Assumptions.**

| Subject | Assumption | Source |
|---|---|---|
| A restaurant's hours | Open 12 hours a day, 30 days a month | Security design, section F |
| Order screens | 1.5 devices for a restaurant, each polling every 2 seconds while open: 972,000 polls a month | The same |
| Orders | 30 a day, 900 a month | An assumption |
| Other API calls | 115,000 a month for a restaurant: about 120 for each order, most of them the confirmation page reading its order every 10 seconds, and two for each of 3 menu visits an order | An assumption |
| Sizes | A poll's answer 1 KiB. Other answers 3 KiB on average. A request 1 KiB | Estimates, to be measured |
| Page visits | 3,600 a month for a restaurant, 100 KiB each from the CDN | An assumption |
| Logs | Successful polls excluded, as the security design approves in principle. 0.2 GiB a month for a restaurant from everything else. Load balancer logging off | Security design, section F |
| Backend capacity | One instance of 1 vCPU and 1 GiB, always on, for each 150 requests a second at the peak. Never fewer than two from 100 restaurants, and one spare at 1,000, which makes six | An assumption, to be measured |
| Development | Cloud Run billed by request, a shared-core database with 10 GiB, its own load balancer, and almost no traffic | ADR-0004, with the load balancer added |
| Preliminary requests | Not counted. They are assumed to be kept by the browser, as section 5 requires | An assumption, measured in the prototype |
| Database size | 1 vCPU and 3.75 GiB to 10 restaurants. 2 vCPU and 7.5 GiB at 100. 8 vCPU and 30 GiB at 1,000 | An assumption, to be measured |
| Database storage | 20 GiB to 10 restaurants. 40 GiB at 100. 350 GiB at 1,000, after a year. Backups one and a half times that | An assumption |
| The peak | 7.5 requests a second at 10 restaurants, 75 at 100, 750 at 1,000 | From the polls |

**Each month, in US dollars.**

| | Development | Initial production, to 5 restaurants | 10 restaurants | 100 restaurants | 1,000 restaurants |
|---|---|---|---|---|---|
| *Capacity, sized for the traffic shown* | | | | | |
| Cloud Run | 3 | 47 | 47 | 100 | 310 |
| Cloud SQL, with high availability in production | 8 | 99 | 99 | 197 | 789 |
| Database storage and backups | 2 | 9 | 9 | 18 | 161 |
| Load balancer, forwarding rule | 18 | 18 | 18 | 18 | 18 |
| Secrets, registry, DNS, the domain, Terraform's state | 4 | 6 | 6 | 6 | 10 |
| **Capacity** | **35** | **179** | **179** | **339** | **1,288** |
| *By use* | | | | | |
| Load balancer, data processed | 0 | 0 | 0 | 2 | 18 |
| Egress to the internet | 0 | 1 | 1 | 15 | 148 |
| Firebase Hosting, transfer | 0 | 0 | 0 | 4 | 50 |
| Logs | 0 | 0 | 0 | 0 | 75 |
| Monitoring, uptime checks, certificates, the scheduler | 0 | 0 | 0 | 0 | 0 |
| **By use** | **0** | **1** | **2** | **20** | **292** |
| **Total, without a Cloud Armor policy** | **35** | **180** | **181** | **360** | **1,580** |
| Cloud Armor: a policy and three rules | 8 | 8 | 8 | 8 | 8 |
| Cloud Armor: requests | 0 | 4 | 8 | 82 | 815 |
| **Total, with a Cloud Armor policy** | **43** | **192** | **197** | **449** | **2,403** |
| For each restaurant, without and with | | 36 and 38 | 18 and 20 | 3.60 and 4.49 | 1.58 and 2.40 |

**The same, with WebSocket updates.** The owner chose a WebSocket as the order screen's primary means of live updates on 2026-12-27 (section 13). The table above keeps the earlier design, a poll every 2 seconds, for comparison. The table below changes only what the choice changes. The database is kept at the same size. It does assume fewer backend instances at 1,000 restaurants, from a figure of 500 connections for an instance that has not been measured.

| Subject | Assumption with WebSocket updates |
|---|---|
| Live updates | One WebSocket for each device while it is open, carrying a short notice for each change |
| Confirmed refresh | A state read every 20 seconds for each device, as its heartbeat: 97,200 a month for a restaurant, where polling made 972,000 |
| Reads after a notice | One for each device for each change of an order, with four changes assumed for an order: about 5,400 a month |
| Reconnection and recovery | A new connection and a state read at least once an hour for each device, because a connection is closed after 60 minutes: about 1,080 a month |
| Temporary fallback polling | 2% of the time a device is open, at the 2-second interval: about 19,400 a month |
| Requests | About 238,000 a month for a restaurant in all, where polling made about 1,087,000 |
| Backend capacity | One always-on instance for each 500 open connections, never fewer than two from 100 restaurants, and one spare at 1,000, which makes four. To be measured. No further instance is assumed to be kept running by connections left open on it |
| Database | The same sizes as above. A smaller one is likely and is not assumed |
| Distributing events | PostgreSQL's own notifications, at no added cost. A managed Redis, if it were ever required, is about $36 a month for the smallest instance, before its network path |

| With WebSocket updates | 10 restaurants | 100 restaurants | 1,000 restaurants |
|---|---|---|---|
| Capacity: Cloud Run | 47 | 100 | 205 |
| Capacity: everything else, as above | 132 | 239 | 978 |
| By use: load balancer, egress, Hosting, logs | 0 | 9 | 184 |
| **Total, without a Cloud Armor policy** | **180** | **349** | **1,367** |
| Cloud Armor: a policy, three rules and requests | 10 | 26 | 187 |
| **Total, with a Cloud Armor policy** | **190** | **375** | **1,554** |
| With polling, from the table above, without and with | 181 and 197 | 360 and 449 | 1,580 and 2,403 |

**What the comparison shows, and what it does not.**

- **At 10 and at 100 restaurants the two cost the same,** within the error of the assumptions. Capacity is paid for whatever the traffic, and it does not change.
- **At 1,000 restaurants the estimate is about $210 a month lower without a Cloud Armor policy.** Half of that is four instances in place of six, which rests on the unmeasured figure above, and the rest is less traffic leaving. **With a policy it is about $850 lower,** most of it because a policy is charged for each request and a WebSocket is examined once, when it is opened. **Verified:** "Cloud Armor doesn't evaluate any messages after the first request."
- **A WebSocket does not make the backend cheaper by itself.** **Verified:** "A Cloud Run instance that has any open WebSocket connection is considered active", so an instance with a screen connected is billed for all of that time. Production already keeps an instance always on, so this changes nothing there. Development, which is billed by request, would be billed for as long as a screen stays connected to it.
- **These need a benchmark that resembles production before they are relied on:** how many open connections one instance holds; the database's size once polling has gone; how often devices fall back to polling on a real restaurant's network; the size of a state answer; and the burst of reconnections after a release.

**What this says.**

- **The planning baseline would move from about $196 a month to about $215,** when the owner accepts it: production at $180 and development at $35. The whole difference is a load balancer for the development environment, which it needs in order to be built as production is. Production's own figure does not change, because ADR-0004 already counted its load balancer. With a Cloud Armor policy in both, it is about $235.
- **Firebase Hosting costs nothing until about 30 restaurants,** on these assumptions.
- **With polling, the order screen is nine in every ten requests.** It sets the size of the backend, most of the egress, and nearly all of Cloud Armor's request charge, which reaches about $815 a month at 1,000 restaurants. The WebSocket decision removes most of those requests. What remains is the heartbeat read and the fallback.
- **Nearly all of the cost at a small size is capacity that is paid for whatever the traffic.** At 1,000 restaurants capacity is still four fifths of the total without a Cloud Armor policy, and about half with one. The cost for each restaurant falls from about $18 at ten to under $2.50 at a thousand.
- **Not included:** the voice and telephony providers, text messages, Helcim, GitHub, the sign-in service, which is free at this size, Helcim credentials in Secret Manager from M3 at about $0.12 a restaurant, restore drills, and the founder's time.

## 13. Real-time updates for the order screen

Decided by the owner on 2026-12-27. A WebSocket carrying JSON is the primary means of live updates for the kitchen order screen, from its first implementation in M1-13. No screen is built on polling first with the intention of replacing it. This replaces the part of [ADR-0003](../adr/0003-background-jobs-in-postgresql-and-short-polling.md) that made short polling the screen's primary, and keeps the rest of it. It is a target, subject to the feasibility checks of M1-20. If one finds a genuine blocker, it goes back to the owner before anything changes. M1-13 builds it locally and does not wait for the prototype. Releasing the WebSocket-based order screen to production does: it needs the prototype's checks to have succeeded (owner, 2026-12-27).

### What travels how

| REST and JSON | WebSocket and JSON | Polling |
|---|---|---|
| Restaurant information. The menu. Pricing and tax. Creating a quote. Placing an order. Acknowledging, cancelling and completing an order. The order screen's state when it first loads. Recovery and synchronization after a disconnection | Notice of a new order. A live change of an order's status. Notice of a cancellation. Keeping several kitchen screens and staff tablets in step. Other operational events, each when a requirement justifies it | A temporary fallback, when a WebSocket cannot be held and ordinary requests still work. It is the same state read, on a timer |

The state read is the one the interface design already has, `GET /api/v1/screen/state`: it returns everything, with a counter that only rises. The WebSocket does not replace it. It tells a screen that the counter has moved, so that the screen reads sooner than a timer would.

### Rules

- **PostgreSQL is the authority.** Whether an order is accepted, acknowledged, cancelled or complete is what the database holds. A WebSocket message never decides it, and no rule depends on a message having arrived.
- **Committed first.** A notice is raised by the transaction that makes the change, and is delivered only when that transaction commits. **Verified:** PostgreSQL's "notify events are not delivered until and unless the transaction is committed."
- **A notice is a hint, and the state is read.** A notice names the location's new counter. A screen that holds a lower counter reads the state. So a notice that arrives twice, late or out of order does no harm, and one that never arrives is made good by the next read.
- **The transport holds no business rule.** The module that accepts an order raises the notice. The WebSocket layer only carries it. Acknowledgement, alerts and escalation stay where they are, worked out from the data.

### Reliability

| Requirement | Design |
|---|---|
| A committed order is never lost to a disconnection | The order is in PostgreSQL before any notice exists. Every connection, and every reconnection, begins with a state read |
| Missed orders and status changes are recovered | The same read. It returns every active order, whatever was missed |
| Duplicate and out-of-order events | The counter. The interface design's existing rules for applying a state answer stay as they are |
| Connecting while orders arrive | The screen listens first and reads second: it reads only after the backend has confirmed that the connection is receiving notices, so that an order accepted between the two is in the read or in a notice. A screen that holds a lower counter than one it has been told of keeps reading until it does not. The same order holds between an instance and PostgreSQL: an instance listens before it accepts any connection, and checks the counters at once whenever its listener has reconnected. **Verified:** PostgreSQL prescribes listening first, then reading, then relying on notifications |
| Reconnection | Automatic, with a delay that doubles to a ceiling and a random part, so that screens do not all return at the same moment after a release |
| Connection health | Each side expects to hear from the other within a set time, and closes a connection that has gone quiet |
| What staff see | "Disconnected" and "reconnecting" are shown on the screen, as the failed-poll banner was to be |
| Several devices | Each has its own connection and reads the same state, so all converge on the same counter |
| A backend restart or a release | Connections close and screens reconnect, to any instance. Nothing is held only in an instance's memory that a read cannot rebuild |
| Acknowledgement and escalation during a disconnection | Unchanged, and independent of the connection: an unacknowledged order is escalated from the data, and a screen out of contact stops being ready after 60 seconds, as the system architecture already has it |
| Readiness | The device's contact and its confirmed refresh are still reported by its state reads. While the WebSocket is healthy the screen reads on a fixed timer of 20 seconds, a provisional figure, which a read after a notice does not reset, so that a busy location still confirms. After a reconnection it reads twice, because a refresh is confirmed only by a read that reports the counter the backend holds. A read that gets no answer is tried again at once. The 60-second rule is unchanged |
| Changes that come with time | An alert that repeats after a minute, readiness that lapses and a pause that becomes due move no counter and raise no notice. The screen therefore also reads at the next minute mark of its oldest unacknowledged order, and otherwise learns of them at its next timed read, at most 20 seconds late |
| Durable delivery | Not needed as a queue of events. A screen needs the current state, which the read gives. No event table, outbox or broker is added for it |

### Security

| Requirement | Design |
|---|---|
| Secure transport | A secure WebSocket in every deployed environment. Plain only on the loopback address |
| An authenticated connection | The device credential, as a cookie, checked when the connection is opened. The page and the API are the same site, so the browser sends it |
| Origins | The backend checks the request's origin against the exact allowlist when the connection is opened, and refuses one that names no origin. A browser does not apply its cross-origin rules to a WebSocket, so this check is the backend's own and does not rest on those rules or on a firewall. A browser cannot add the header `X-LS-Request` to a WebSocket, so opening one is protected by this check and by `SameSite`, two of the four layers |
| Authorization and isolation | A connection is bound, on the server, to the one location its credential names. A client never chooses what it hears |
| Expiry and revocation | A revoked device's next request is refused at once. Its open connection is closed at the next check, which runs at a set interval, so that it does not keep listening |
| Limits | A ceiling on connections for a device, for a location, for an address and for an instance. A ceiling on a message's size. A limit on how often a connection may be opened |
| Malformed messages | A screen has almost nothing to send. Anything unexpected closes the connection, and is never interpreted |
| Sensitive data | A notice carries the location's new counter and, at most, the kind of change. Order details travel only in the authenticated state read. A notice here is not the `notices` list of the interface design, which is a different thing |
| Addresses and logs | No credential, and nothing personal, is ever in a WebSocket's address. Nothing sent on it is logged |

### On Cloud Run, behind the load balancer

| Subject | Verified, 2026-12-27 | Consequence |
|---|---|---|
| Support | "Cloud Run supports WebSockets and other streaming services without additional configuration", with HTTP/2 end to end off. The load balancer proxies them | Nothing further to provision |
| How long a connection lasts | "WebSockets requests are treated as long-running HTTP requests". The request limit is 5 minutes by default and 60 minutes at most, and then "the client will be disconnected". Behind a serverless NEG the load balancer's limit is also 60 minutes, and it closes any WebSocket after 24 hours | The service's request limit is set to 60 minutes. Every screen reconnects at least hourly. "Clients must handle reconnects" |
| Which instance | Affinity is "best effort, so WebSockets requests could still potentially end up at different instances" | No screen may depend on reaching the instance it had |
| Several instances | "You need an external data storage system, such as a database or a message queue." Polling a database is named as one way | See below |
| Concurrency | Up to 1,000 concurrent connections for an instance | The service's setting is raised for it. How many one instance holds in practice is measured |
| Billing | An instance with an open WebSocket "is considered active" | No change for an always-on instance |
| A release | "All requests being processed will continue to completion." A stopping instance has 10 seconds after its signal | The backend closes its connections when it is told to stop, and screens reconnect |
| Cloud Armor | It "doesn't evaluate any messages after the first request" | A policy can refuse a connection, and cannot limit what is sent on one. The backend's own limits do that |
| The database | 100 connections by default at the production size | A WebSocket holds no database connection. One connection for each instance listens for notices, beside the pool of ten |
| PostgreSQL's notification queue | It is "quite large (8GB in a standard installation)", and when it is full "transactions calling NOTIFY will fail at commit" | This is the one way a notice could stop an order. The queue fills only behind a listener that sits inside an open transaction, so a listening connection never holds one, and the queue's use is watched. Cloud SQL's managed connection pooling in transaction mode does not support listening, and adopting it would reopen this choice |

Not stated, and so to be proved in M1-20: how an open WebSocket is cut at 60 minutes, and what the screen then sees; what happens to open connections on the old revision after a release; whether a request log entry is written for each connection; that Cloud SQL carries PostgreSQL's notifications through the connection Cloud Run uses; and how a rate rule counts a connection.

### Distributing a change to every instance

A screen may be connected to one instance while its order is accepted by another.

| Option | Assessment |
|---|---|
| Each instance tells only its own connections | Correct only with one instance. Rejected |
| PostgreSQL's own notifications | **Preferred.** One listening connection for each instance, with no new service. A notice is delivered at commit, which is the rule above. **Verified:** a listener that was disconnected misses what was sent meanwhile, and the driver's listener reconnects by itself and does not return what it missed. That is acceptable only because a notice is a hint: each instance also checks the counters on a timer, so a missed notice costs seconds, not an order |
| Each instance asks the database on a timer | The fallback beneath the preferred option, and enough by itself if notifications prove unreliable on Cloud SQL. One query for an instance, not one for a device |
| Managed Redis, publish and subscribe | Google's own recommendation, and proven. It is a second data service to run, secure and pay for, which `AGENTS.md` does not allow without a demonstrated need. Not adopted. Reconsidered only if M1-20 or measurement shows the options above fail |
| Google Pub/Sub, Firestore | The same objection, with a poorer fit for a service that holds connections. Not adopted |

No infrastructure is added. One library is: the web framework's WebSocket feature, which the owner approves at M1-13's review. The driver's listener is already part of the approved database library.

```mermaid
sequenceDiagram
    participant C as Customer's checkout
    participant A as Rust API, any instance
    participant P as PostgreSQL
    participant B as Rust API, the screen's instance
    participant S as Order screen
    S->>B: Open a WebSocket: cookie and origin checked
    S->>B: GET /api/v1/screen/state
    B-->>S: Everything, counter 41
    C->>A: Confirm the order
    A->>P: Accept the order and raise a notice, in one transaction
    P-->>A: Committed
    A-->>C: Accepted
    P-->>B: Notice: this location, counter 42
    B-->>S: Changed: counter 42
    S->>B: GET /api/v1/screen/state
    B-->>S: Everything, counter 42, the new order alerting
    Note over S,B: The connection is lost
    S->>B: Reconnect, after a delay with a random part
    S->>B: GET /api/v1/screen/state
    B-->>S: Everything, whatever was missed
    Note over S,B: If no WebSocket can be held, the same read runs on a timer
```

## 14. Sources

Read on 2026-12-27. Firebase Hosting: [configuration](https://firebase.google.com/docs/hosting/full-config), [Cloud Run](https://firebase.google.com/docs/hosting/cloud-run), [cache behaviour](https://firebase.google.com/docs/hosting/manage-cache), [releases and rollback](https://firebase.google.com/docs/hosting/manage-hosting-resources), [multiple sites](https://firebase.google.com/docs/hosting/multisites), [quotas and pricing](https://firebase.google.com/docs/hosting/usage-quotas-pricing), [existing Google Cloud projects](https://firebase.google.com/docs/projects/use-firebase-with-existing-cloud-project), [the command line in CI](https://firebase.google.com/docs/cli). Google Cloud: [Cloud Run ingress](https://docs.cloud.google.com/run/docs/securing/ingress), [rollbacks and traffic](https://docs.cloud.google.com/run/docs/rollouts-rollbacks-traffic-migration), [container contract](https://docs.cloud.google.com/run/docs/container-contract), [load balancer and `X-Forwarded-For`](https://docs.cloud.google.com/load-balancing/docs/https), [serverless backends](https://docs.cloud.google.com/load-balancing/docs/negs/serverless-neg-concepts), [load balancer with Cloud Run](https://docs.cloud.google.com/load-balancing/docs/https/setting-up-https-serverless), [URL maps](https://docs.cloud.google.com/load-balancing/docs/url-map-concepts), [Cloud Armor](https://docs.cloud.google.com/armor/docs/integrating-cloud-armor), [Cloud Armor rate limiting](https://docs.cloud.google.com/armor/docs/rate-limiting-overview). WebSockets: [Cloud Run](https://docs.cloud.google.com/run/docs/triggering/websockets), [request timeout](https://docs.cloud.google.com/run/docs/configuring/request-timeout), [concurrency](https://docs.cloud.google.com/run/docs/about-concurrency), [session affinity](https://docs.cloud.google.com/run/docs/configuring/session-affinity), [Cloud Armor policies](https://docs.cloud.google.com/armor/docs/security-policy-overview), [PostgreSQL NOTIFY](https://www.postgresql.org/docs/current/sql-notify.html) and [LISTEN](https://www.postgresql.org/docs/current/sql-listen.html), [Cloud SQL flags](https://docs.cloud.google.com/sql/docs/postgres/flags), [the driver's listener](https://docs.rs/sqlx/latest/sqlx/postgres/struct.PgListener.html), [Vite's server options](https://vite.dev/config/server-options), [Memorystore pricing](https://cloud.google.com/memorystore/docs/redis/pricing). Prices: [Cloud Run](https://cloud.google.com/run/pricing), [Cloud SQL](https://cloud.google.com/sql/pricing), [load balancing and network](https://cloud.google.com/vpc/network-pricing), [Cloud Armor](https://cloud.google.com/armor/pricing), [Firebase](https://firebase.google.com/pricing), [Artifact Registry](https://cloud.google.com/artifact-registry/pricing), [Secret Manager](https://cloud.google.com/secret-manager/pricing), [Cloud Scheduler](https://cloud.google.com/scheduler/pricing), [logging and monitoring](https://cloud.google.com/stackdriver/pricing).
