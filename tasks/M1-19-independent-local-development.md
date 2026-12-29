# M1-19: Independent local development

Status: Completed. Accepted by the owner on 2026-12-28. It was approved by the owner on 2026-12-27, in this revised form, and implemented by Codex within this scope. "Completion", at the end, records the outcome. The owner first approved an earlier specification on 2026-12-27, paused its implementation, replaced the Vite API proxy with direct calls from the page to the backend, and then approved this revision with decisions A to F and five safeguards. Created on 2026-12-27, with ADR-0006. Independently reviewed twice that day: before the first approval, and again, for security, for the cross-origin design.

| | |
|---|---|
| Depends on | M1-04, completed and merged. M1-18, whose rule for OPTIONS this task amends narrowly. Nothing else. By the owner's sequence of 2026-12-27 it runs next, before M1-05 |
| Owner's decisions | Decided on 2026-12-27. Recorded below: what was kept, what the revised direction changed, decisions A to F, and five safeguards |
| Checkpoint | None |
| Branch | `task/M1-19-independent-local-development` |
| Estimate | Approved by the owner: founder 5 hours. Codex 10 to 14 hours of working time in all, of which about 4 are done and kept. Review about 3 hours. Codex's and the review's time are not founder hours and are not added |

## Objective

Let the frontend and the backend be run and changed independently on the founder's computer, talking to each other exactly as they will when deployed: the page on one origin, calling the backend on another, directly, with the backend deciding which origin may read its answers. A frontend change must not need the backend restarted, and a backend change must not need the frontend built.

## References

- [Development and deployment architecture](../docs/infrastructure/development-and-deployment.md), sections 2 and 5, and section 13 for the WebSocket
- [ADR-0006](../docs/adr/0006-independently-deployable-frontend-and-backend.md), decisions 5 and 8 and their amendment of 2026-12-27
- [Interface design](../docs/api/interface-design.md), section 1, "Errors" and the paragraph on the backend's contracts
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 13
- `tasks/M1-18-http-foundation-and-reliability.md`: the error table, the rule for a method a path does not take, the limiter and the request log
- The merged code: `backend/src/http.rs`, `backend/src/http/limit.rs`, `backend/src/config.rs`, `frontend/src/api.ts`, `frontend/src/App.tsx`, `frontend/index.html`, `dev/local.sh`

## The owner's decisions

**Kept from the first approval:** the three commands; `make run` and `make check` preserved; the frontend on `127.0.0.1:5173` and the backend on `127.0.0.1:8080`, fixed for these commands only; the backend as an API only under `make dev-backend`; the frontend starting with no backend, Docker, database or settings file, and inheriting no credential; the servers' own error messages, with the command saying which process ended; supervision under `make dev`, stopping within 5 seconds, touching no other process; POSIX `sh`; macOS as the required verification platform, with Linux pending; `cors: false` for the Vite development server; the tests as a minimum; the latitude given to Codex.

**Changed by the owner on 2026-12-27:**

| # | Subject | Decision |
|---|---|---|
| 13 | How the page reaches the API | Directly. The page on `http://127.0.0.1:5173` calls the backend on `http://127.0.0.1:8080`, as the page on the web host will call the API host when deployed. There is no Vite proxy for the API, and none for an application WebSocket. Vite keeps its own socket for hot module replacement |
| 14 | Who decides cross-origin access | The Rust backend, and only it. Locally it allows exactly `http://127.0.0.1:5173`. It never trusts another name for the loopback address, another port, a wildcard or whatever origin a request names |
| 15 | The frontend's API origin | One place in the frontend resolves it. No backend address is scattered through components. One build serves every environment, and its configuration is read when the page starts, checked before it is used, and holds no secret |
| 16 | M1-18's rule for OPTIONS | A narrow exception for a browser's legitimate preliminary request. Everything else about a method a path does not take is unchanged |
| 17 | The Vite development server | It grants no other origin anything: `cors: false` stays. Its policy and the backend's are separate things |
| 18 | WebSockets | A later application WebSocket connects directly to the backend. The proxy check is replaced by a direct-connection check, with nothing of M1-13 built |
| 19 | The build | It no longer has to be byte for byte the build of `main`, because the frontend's source changes on purpose. It must be the same every time for the same source and tools |

**Approved by the owner on 2026-12-27, with the revised specification.**

| | Decision |
|---|---|
| A | The backend's allowlist is one setting, `CORS_ALLOWED_ORIGINS`: exact origins, separated by commas, empty by default. With it empty the backend behaves exactly as today, which is what `make run` and every existing test use. The development commands turn it on, explicitly |
| B | The frontend has one runtime configuration, read when the page starts, so that one build is promoted through every environment unchanged. It is data and never script: a small JSON file, `/assets/config.json`, which holds the API's origin or says "the page's own origin". The build ships it saying "own origin". The development server serves another saying `http://127.0.0.1:8080`. A deployed environment replaces that one file. It holds no secret, it is strictly checked before use, and the page's content policy stays exactly as it is |
| C | No request header beyond those a browser always allows is approved in this task, and no credentials across origins. No header is introduced only to make a browser send a preliminary request |
| D | A permitted preliminary request is answered 204, with `Access-Control-Max-Age: 600` |
| E | The cross-origin behaviour is a small, narrow layer of our own in `http`. The `cors` feature of `tower-http` is not enabled, and no dependency is added. It was evaluated from its source for version 0.7.1: it answers every OPTIONS request itself, with 200, and never calls the application, which this contract forbids |
| F | In the `local` environment an allowlist entry must be `http://127.0.0.1` with an explicit, valid port, in the form a browser writes. Nothing else can be listed. The development commands list exactly `http://127.0.0.1:5173` |

**Safeguards the owner added with the approval.**

| # | Safeguard |
|---|---|
| 1 | `Vary: Origin` is on every answer that depends on the request's `Origin`. It is added to whatever `Vary` an answer already has, and never replaces it |
| 2 | The frontend's runtime configuration is data that is parsed, never code that is run, with a strict check of the origin and no secret. The existing content policy is preserved |
| 3 | A permitted preliminary request is demonstrated with an HTTP client, under the approved contract. A real browser shows three things: an allowed direct GET, an origin that is refused, and a preliminary request that is refused. No request header is added only to obtain a permitted preliminary request from a browser |
| 4 | Whether a browser accepts a secure cookie from `http://127.0.0.1` is deferred to M1-06, where it is a required feasibility check before any credentialed browser communication is built |
| 5 | M1-06 must keep three things apart in its own text: what this policy lets an origin read; the server's refusal of a forged request; and authorization |

## Scope

### The three commands

| Command | What it does |
|---|---|
| `make dev-frontend` | Checks the Node version. Installs the frontend's packages from the lock file when they are missing or older than it. Starts Vite's development server on `http://127.0.0.1:5173`. It reads no local settings file and passes none of its values on |
| `make dev-backend` | Starts the backend on `http://127.0.0.1:8080`, as an API only, with `FRONTEND_DIR` set to a location that can hold no files and with the allowlist set to exactly `http://127.0.0.1:5173`. It needs the local settings file and the database setup that `make run` needs, and nothing of Node or npm |
| `make dev` | Does everything each of the two does before starting, then starts both, and supervises them as "Supervision" says |

`make run`, `make check`, the database commands and the script's internal actions for test databases are unchanged, in behaviour and in every message. `make run` sets no allowlist: the built page and the API share one origin there, as they do today.

### The Vite settings

**Set:** the host `127.0.0.1`; the port 5173; strict port; `cors: false`; no clearing of the terminal; and whatever serves the development configuration file of decision B.

**Not set:** any proxy; any other cross-origin setting; anything that changes a header of an answer; any list of allowed hosts; any change to Vite's own socket for hot module replacement.

### The frontend's API origin

- **One function, in `frontend/src/api.ts`,** gives the API's origin. Every request the page makes is built from it. No component names a backend address.
- **The configuration** is a single value: the API's origin, or "the page's own origin". It is a JSON file, read as data by the page's entry before the application is shown. It is parsed and checked. It is never run, and nothing in it is ever treated as code or markup.
- **Checked before use.** An origin is accepted only exactly as a browser writes one: a scheme and a host, with a port if it has one, and no path, query, fragment or credentials. `https` is accepted for any host. `http` is accepted only for `127.0.0.1`. Anything else is invalid.
- **"The page's own origin" means relative addresses,** exactly as the page sends them today.
- **Missing or invalid configuration fails predictably:** the page shows its existing "cannot reach" state, sends no request to any API, and says nothing else.
- **No secret** is ever in it. It is public.
- **The application's own requests are unchanged.** The configuration is read once by the page's entry, before the application. The application then sends its two requests in the order it does today, so the existing tests, which exercise the application, stand with no assertion changed. Under `make run` the page therefore makes one more request than before, for the configuration file, to its own origin.
- **The content policy is unchanged.** The file is on the page's own origin, which the policy already allows, and no script is added to the page.
- **`make run` is unchanged for a customer:** the built page uses its own origin, and loads with no console message, as M1-04 accepted.

### The backend's cross-origin contract

It applies only when the allowlist is not empty, and only to addresses that begin with `/api/`. `/health`, the pages and their files are outside it.

**The allowlist.** Exact origins, compared as text with the request's `Origin`, with no pattern and no wildcard. An entry must be an origin exactly as a browser writes one: a lowercase scheme and host, a port unless it is the scheme's own, and nothing after it, not even a slash. Entries are not trimmed, and an empty entry is invalid. At start an entry that is not in that form, or is `*` or `null`, stops the program, as an invalid setting does today. A request that carries more than one `Origin` is not on the allowlist. In the `local` environment an entry must also be `http://127.0.0.1` with an explicit port from 1 to 65535: no other scheme, no other name for the loopback address, and no entry without a port. The setting is passed by the development commands only. It is not read from, or suggested for, the local settings file. The application still starts only as `local`, and nothing here adds another environment.

**An ordinary request.**

| The request's `Origin` | The answer |
|---|---|
| On the allowlist | Exactly what it would have been, with `Access-Control-Allow-Origin` naming that origin, and `Vary: Origin`. This holds for every answer under `/api/`: every status, 404, 429, 500 and 503 included, the 404 of an address that is not a route, and a refused OPTIONS request. So the page can always read the backend's own error |
| Not on the allowlist, `null`, or not an origin | Exactly what it would have been, with `Vary: Origin` and no `Access-Control-` header. The browser then refuses to let the page read it |
| Absent, as from `curl`, a provider, an uptime check or a page on the same origin | Exactly what it is today, with `Vary: Origin` and no `Access-Control-` header |

**A preliminary request** is an OPTIONS request that names an `Origin` and an `Access-Control-Request-Method`. It is **permitted** only when all of these hold: the origin is on the allowlist; the address is a registered API route; the method it asks for is one that route takes and is approved; and every header it asks for is approved.

| | Approved in this task |
|---|---|
| Methods | GET |
| Request headers | None (decision C) |
| Credentials | Never. `Access-Control-Allow-Credentials` is not sent. M1-06 decides it for the session's addresses |
| Headers the page may read | None beyond what a browser always allows. The page reads the request identifier from the error's body |

A permitted preliminary request is answered 204 with no body, with `Access-Control-Allow-Origin` naming the origin, `Access-Control-Allow-Methods` naming only what is approved, `Access-Control-Allow-Headers` naming only what is approved and left out while nothing is, `Access-Control-Max-Age: 600`, and `Vary` naming `Origin` and the two request headers.

**Every other OPTIONS request is refused as it is today:** 404 with `not_found` in the one error shape. That covers an origin not on the allowlist, a method or a header that is not approved, an address that is not a route, an OPTIONS request with no `Access-Control-Request-Method`, and one with no `Origin`. A refused OPTIONS request never carries `Access-Control-Allow-Methods`, `Access-Control-Allow-Headers` or `Access-Control-Max-Age`. Like any other answer under `/api/`, it carries `Vary: Origin`, and `Access-Control-Allow-Origin` only when its origin is on the allowlist. A browser treats any answer that is not a success as a refusal, so nothing is granted by it.

**`Vary`.** `Origin` is added to the `Vary` an answer already has, as one more name. An existing value is never replaced or lost, and `Origin` is never listed twice.

**What never happens.** No answer carries `Access-Control-Allow-Origin: *`. No answer names an origin that is not on the allowlist. No answer carries an `Allow` header. No route gains a method.

**With the rest of M1-18.**

- **The request log:** every request still has exactly one `request` line, with its route's pattern. A permitted preliminary request is logged like any other, with status 204.
- **The limiter:** every request to a limited address is still counted, whatever its method, a preliminary request included. Past the limit the answer is 429, and for an allowed origin it carries the cross-origin header, so the page reads it as 429.
- **The error shape:** unchanged. A status with no row is still 500, with its one failure line.
- **Where it sits.** Two parts, and placing them is the whole of the change to M1-18's layers. The headers are added outside the request layer, because the errors it shapes, the limiter's 429 and the 404 of an unknown address are all made inside it. A permitted preliminary request is answered inside the limited group, so that it is counted and has its request line with its route's pattern.
- **Nothing is bypassed.** The cross-origin headers are added to an answer. They never decide whether a request is processed. Authentication, authorization, the restaurant's isolation, the forged-request checks of M1-06 and the limiter do not depend on them.

### Supervision, for `make dev`

Unchanged from the first approval.

- **Before anything starts:** the Node check, the local settings check and the package install all finish. A failure there starts nothing.
- **Starting:** both are started. Neither waits for the other.
- **A failure to start, or an unexpected end, of either:** the other is stopped, the command exits with a failure, and one line says which process ended.
- **Ctrl+C, or a termination signal:** both are stopped.
- **Stopping** is complete within 5 seconds, for every process the command started and all their descendants.
- **Only its own processes.** A process that already held port 5173 or 8080 is still running, and still listening, after the command has failed.
- **No port is tested beforehand.**

### Messages

Unchanged from the first approval: the Node message names the command that was run, and `make check`'s own does not change by a byte; with no local settings file the backend commands give the existing `make db-up` message; each server's own message is kept; nothing is erased.

## Files this task may change

| File | Change | Why it is needed |
|---|---|---|
| `dev/local.sh` | The three commands | As first approved. One line more: the allowlist for the development backend |
| `Makefile` | Their targets | As first approved |
| `frontend/vite.config.js` | The development server's settings, with no proxy | As first approved, less the proxy |
| `frontend/tests/dev-server.test.js` | New. The test of those settings | Codex's own, kept and revised |
| `frontend/src/api.ts` | The one function that gives the API's origin, the check of the configuration, and its use in every request | Decision 15 |
| `frontend/src/App.tsx` | Builds its two addresses from that function | The addresses are written there today |
| `frontend/src/main.tsx` | Reads and checks the configuration before the application is shown, and shows the failure state when it is missing or invalid | Decision B. `frontend/index.html` does not change |
| Two small JSON files under `frontend/`, outside `src/` | New. The configuration for the build, and the one the development server serves | Decision B |
| A new test file under `frontend/tests/`, and a set-up file only if one is needed | New. The function, the check, and the failure state | The existing tests are not edited |
| `backend/src/config.rs` | The allowlist setting, with its validation and its unit tests | Decision 14 |
| `backend/src/http.rs`, and a new file `backend/src/http/cors.rs` if Codex wants one | The cross-origin layer and its place among the others | The contract above |
| `backend/tests/foundation/cors.rs` | New. The contract's tests | They need the program started as the other foundation tests start it |
| `backend/tests/foundation.rs` | One declaration of the new test module | As M1-04 did for its file |
| `backend/tests/support/mod.rs` | Only if a new helper is needed to start the program with the allowlist. Nothing existing changes | |

Nothing else. In particular: no migration, nothing under `db/`, no other backend module, no existing test or assertion, no package for the frontend, `frontend/package-lock.json`, `backend/Cargo.toml`, `backend/Cargo.lock`, `.env.example`, and no workflow. `README.md` is updated by Claude Code from Codex's report.

## Out of scope

- Any other environment than `local`, any deployed origin, and any cross-origin rule for production. M1-21 extends the same contract.
- Credentials across origins, cookies, sessions, and the forged-request checks. They are M1-06's.
- Any method but GET, and any request header, until a task that needs one is approved.
- Any WebSocket endpoint, message, client or dependency. That is M1-13.
- Any proxy, any tool that restarts the backend, any readiness wait, and any check of a port beforehand.
- Sending the content policy from the development server.
- Any change to an existing command, message, test or assertion.

## Acceptance criteria

**Direct communication**

1. With `make dev` running, a real browser at `http://127.0.0.1:5173/o/all-hours` shows the seeded restaurant. Its two requests go straight to `http://127.0.0.1:8080`, as the browser's own network record shows, and none goes to port 5173.
2. The development server has no proxy: an address under `/api/` requested from port 5173 is not answered by the backend, and the backend's log shows no request for it.
3. Every address the page requests is built from the one function. No other frontend source names a backend address.

**The backend's cross-origin contract**

4. A request from `http://127.0.0.1:5173` to an API route is answered with `Access-Control-Allow-Origin: http://127.0.0.1:5173` and `Vary: Origin`, and the page reads it. Where an answer already has a `Vary`, `Origin` is added to it and the existing names are still there.
5. The same holds for the backend's errors. In a real browser, with the page on port 5173: an unknown restaurant shows the page's not-found state from the backend's 404; past the request limit the page shows the backend's 429 as an error it can read; with the database stopped it shows the backend's 503 message and reference. None of them appears as "cannot reach".
6. A request from each of these gets no `Access-Control-` header: `http://localhost:5173`; `http://127.0.0.1:5174`; `http://127.0.0.1:51730`; `https://127.0.0.1:5173`; `http://127.0.0.1:5173.example.com`; `http://x127.0.0.1:5173`; `http://127.0.0.1:5173/`; `HTTP://127.0.0.1:5173`; `null`; a value that is not an origin; and two `Origin` values. In a real browser, a page served from another origin cannot read an API answer, and the browser says why.
7. A request with no `Origin` is answered exactly as on `main`, with `Vary: Origin` added and nothing else.
8. A permitted preliminary request is answered 204 as "A preliminary request" says, with each header at its exact value. It is shown by the automated tests and, by hand, with an HTTP client. No header is added to any request in order to make a browser send one.
9. Each of these OPTIONS requests is 404 with `not_found`, and carries none of `Access-Control-Allow-Methods`, `Access-Control-Allow-Headers` and `Access-Control-Max-Age`: an origin not on the allowlist; a method other than GET; a header that is not approved; an address under `/api/` that is not a route; no `Access-Control-Request-Method`; no `Origin`; and OPTIONS on `/health`, on a page and on a file. Those under `/api/` carry `Access-Control-Allow-Origin` only when the origin is on the allowlist. Those outside `/api/` carry no `Access-Control-` header and no added `Vary`.
10. In a real browser, a request from the page that carries a header which is not approved is stopped by the browser before it is sent.
11. No answer anywhere carries `Access-Control-Allow-Origin: *`, an origin that is not on the allowlist, `Access-Control-Allow-Credentials`, or `Allow`.
12. With the allowlist empty, every answer is byte for byte what it is on `main`, OPTIONS included. This is what `make run` and the existing tests use.
13. A setting that holds any of these stops the program at start with the setting's name, as an invalid setting does today: `*`; `null`; an origin with a path or a trailing slash; `http://localhost:5173`; `https://127.0.0.1:5173`; `http://127.0.0.1` with no port; a port of 0 or above 65535; an empty entry; an entry with a space around it.
14. A preliminary request is counted by the limiter, and has exactly one `request` line with its route's pattern.

**The frontend's configuration**

15. One build is used in every case: its files are the same whichever configuration it is later given.
16. With the configuration missing, not JSON, and with each invalid value, the page shows its "cannot reach" state and sends no API request. Invalid values include: an origin with a path; one with credentials; `http` for a host other than `127.0.0.1`; and a value that is not text. Nothing in the file is ever run or written into the page as markup.
17. The configuration holds nothing but the API's origin. The page's content policy is exactly what it is on `main`, and `frontend/index.html` is unchanged.

**The frontend and the backend by themselves**

18. With no local settings file, Docker stopped and no backend running, `make dev-frontend` starts and serves the page, which shows its "cannot reach" state. When the backend is then started, "Try again" shows the restaurant, with no restart of the development server.
19. The development server's environment holds none of `SETUP_DATABASE_URL`, `MIGRATION_DATABASE_URL` and `DATABASE_URL`, and nothing else from the local settings file. The step that installs the frontend's packages holds none of the three either, under `make dev-frontend` and under `make dev`. Shown with made-up values. No real value is printed.
20. A change to a frontend source file appears in the browser without the backend restarting, without a build and without a manual reload.
21. `make dev-backend` starts the backend on `127.0.0.1:8080` with Node absent from the path. `/health` and the API routes answer. A page and a file under `/assets/` are 404, with and without an older `frontend/dist`.
22. The backend is restarted while the page is open: the page shows "cannot reach" while it is down and recovers with "Try again".
23. Neither server accepts a connection on an address other than the loopback address.

**The Vite development server**

24. It adds no `Access-Control-` header to any answer of its own, for a request that carries `Origin: http://localhost:4000` or any other origin.
25. The frontend's lint, type check, tests and build still run by themselves from `frontend/`.

**Supervision**

26. After Ctrl+C, and after a termination signal, nothing the command started is running and nothing listens on 5173 or 8080, within 5 seconds.
27. If either process fails to start, or is ended from outside, the other is stopped within 5 seconds, the command exits with a failure, the failed server's own message is on the screen, and one line names which ended.
28. With another process already holding 5173, and separately 8080, the command fails as criterion 27 says, and that other process is still running and listening afterwards.
29. Three cycles in a row of starting, loading the page and stopping each leave nothing behind.
30. `make check` run while `make dev` is active passes, and afterwards the page still renders, an edit still appears, the page still reads the API, and both processes are still running.

**Messages**

31. With Node missing or of another major version, `make dev-frontend` and `make dev` give the Node message naming that command, and start nothing. `make dev-backend` starts.
32. With no local settings file, `make dev-backend` and `make dev` give the existing `make db-up` message, and start nothing.

**Nothing else changed**

33. `make run` behaves as before: the built page is served by the backend on one origin, loads the three seeded restaurants with no console message, and carries the content policy and the no-framing header at their exact values. `make check` and the database commands behave as before, with every message unchanged.
34. All 92 backend tests and all 30 frontend tests that pass on `main` are present by name and pass, with no assertion changed. What this task adds is in addition.
35. Two builds of this task's source, each from a clean install with the same Node and lock file, give the same file names and the same checksums. The built files contain neither `5173` nor `8080`.
36. `frontend/package-lock.json` is unchanged, and no frontend package is added, removed or changed. No crate is added.

## Failure scenarios

1. **The backend is not running.** The browser cannot connect, and the page shows "cannot reach". Criterion 18.
2. **The backend is restarted.** Criterion 22.
3. **The allowlist is missing from the development backend.** The page's requests are processed, and the browser refuses to let the page read them. The page shows "cannot reach", and the browser's console says a cross-origin rule stopped it. This is the failure the definition of done demonstrates.
4. **The page is opened as `http://localhost:5173`.** That origin is not on the allowlist. The page cannot read the API, and nothing is loosened to make it work.
5. **A cross-origin setting names the wrong origin, a wildcard, or something that is not an origin.** Criteria 6 and 13.
6. **A port is taken, a process dies, the command is interrupted, the database is down or was never set up, the packages are missing, an older built page exists, `make check` runs beside `make dev`.** As first approved: criteria 21 and 26 to 32.
7. **The configuration file is missing or wrong.** Criterion 16.

## Feasibility checks

Codex ran V1 to V8 under the first specification, and all eight succeeded. Their evidence is kept wherever the thing tested did not change. A check that meets its stop condition stops the work and is reported.

| # | Status | Check now | Expected | Stop if |
|---|---|---|---|---|
| V1 | Replaced | Direct calls: the page on 5173 reads the API on 8080 in a real browser, with the allowlist set | The restaurant is shown, and the network record shows both requests going to 8080 | It works only with a proxy, a wildcard or a reflected origin |
| V2 | To be run again | The backend stopped, then started, with the page open | "Cannot reach", then recovery with "Try again" | The page hangs, or needs the development server restarted |
| V3 | Kept | The listener and strict port | As found: only `127.0.0.1:5173`, and a failure when the port is taken | Removing the proxy changes it |
| V4 | To be run again, with a new meaning | Build this task's source twice from a clean install | The same names and checksums both times | Two builds of the same source differ |
| V5 | Kept | Supervision. Twelve cycles were recorded, the slowest stop 1.703 seconds | One more run of three cycles after the changes, to show nothing regressed | A process is left behind |
| V6 | Replaced | A WebSocket opened by the page on 5173 directly to a disposable listener on 8080, written with Node's standard library and kept outside the repository | Established, with a message each way. The listener sees `Origin: http://127.0.0.1:5173` and refuses a connection that names another origin. Hot module replacement works throughout. The backend itself answers an upgrade request as any unknown address. The listener and the backend cannot both hold port 8080, so the two halves are run one after the other | It needs an endpoint, a package or a change to Vite's own socket |
| V7 | Kept | The backend as an API only | As found, with and without an older build | The allowlist setting changes it |
| V8 | To be run again | `make check` beside `make dev` | As first approved, with the page reading the API directly afterwards | Any of the proofs fails |
| V9 | New | The two parts placed among M1-18's layers as "Where it sits" says, tried against every row of the contract: the header on the limiter's 429, on a shaped 404, 500 and 503 and on the 404 of an unknown address under `/api/`; a permitted preliminary request counted and logged; nothing added outside `/api/`; and every answer unchanged with the allowlist empty | Every row holds, with no crate and no feature added | It needs a change to M1-18's request layer, error table or limiter beyond placing the two parts, or a dependency |
| V10 | New | The frontend's configuration: a JSON file read by the page's entry before the application, with no script added, the content policy unchanged, and no console message under `make run` | The 30 existing tests pass with no assertion changed. `make run` loads cleanly, with one more request to its own origin | An existing assertion would have to change, the content policy would have to change, or `make run` gains a console message |
| V11 | New | Enforcement in a real browser: an allowed direct GET is read; a page on an origin that is not allowed cannot read; a request that needs a preliminary request is refused. A permitted preliminary request is shown with an HTTP client | Each is shown, with the browser's own message for the two refusals | A refusal cannot be shown in a browser |

## Codex's existing work

Codex's changes are uncommitted on the task branch. Nothing here was edited by this revision.

| File | Keep | Change | Remove |
|---|---|---|---|
| `Makefile` | All of it | | |
| `dev/local.sh` | The Node check with the command's name; the install; the isolated start of the development server; the backend as an API only on port 8080; the whole of the supervision | One addition: the development backend is started with the allowlist set to `http://127.0.0.1:5173` | |
| `frontend/vite.config.js` | The host, the port, strict port, `cors: false`, no clearing of the terminal | Add whatever serves the development server's JSON configuration | The `proxy` block |
| `frontend/tests/dev-server.test.js` | The test's shape, and its comparison of the whole of the server's settings, so that a setting nobody approved fails it | The expected settings, which no longer hold a proxy | The proxy's expectation |

Everything in "Files this task may change" beyond these four is new work.

## Required tests

- **Backend, automated,** against the program as the foundation tests start it: every row of the contract, each with its control. An allowed origin beside one that is not. A permitted preliminary request beside each refused one. The allowlist empty beside the allowlist set. From an allowed origin, on the API's own routes: the limiter's 429, the unknown restaurant's 404, the 404 of an address under `/api/` that is not a route, which is made elsewhere in the program, the outage's 503 and a 500. Each named near-miss of criterion 6. The setting's validation.
- **Frontend, automated:** the function and its check, with each valid and invalid value; the failure state; and that the page's requests are built from it.
- **A real browser,** recorded: criteria 1, 5, 6, 10, 18, 20 and 22. Three are required by the owner by name: an allowed direct GET, an origin that is refused, and a preliminary request that is refused. An HTTP client shows what the backend sends, a permitted preliminary request included. Only a browser shows that the rule is enforced.
- **By hand,** recorded: supervision, the messages, and the listening addresses, as first approved.

## Verification

`make check`, on a freshly migrated database, then each criterion as it describes. The report gives the commands and their real output, the browser and its version, the result of each feasibility check with its status above, each equivalent technique used, the count of tests by program, and the version of macOS and of its `sh`. It states plainly that Linux was not verified.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition, each fault below is shown, in a disposable copy with that one change, to break a named criterion. None is committed.

1. The cross-origin layer removed from the backend: the page on 5173 cannot read the API (criteria 1 and 4).
2. The allowlist made a wildcard: the test for criterion 11 fails.
3. The request's own origin sent back, whatever it is: the near-miss origins of criterion 6 are allowed.
4. The allowlist set to `http://127.0.0.1:5174`: the page on `127.0.0.1:5173` cannot read the API (criterion 4).
5. Every OPTIONS request answered as a preliminary request: an ordinary OPTIONS is no longer 404 (criterion 9).
6. The preliminary request answered before the limiter: it is not counted (criterion 14).
7. The cross-origin header left off errors: the page shows "cannot reach" for a 503 (criterion 5).
8. `cors: false` removed from the Vite settings: Vite 8.4.6 answers `Origin: http://localhost:4000` with a permission of its own (criterion 24).
9. A proxy added back: a request under `/api/` on port 5173 reaches the backend (criterion 2).
10. The configuration's check removed: an invalid value is used (criterion 16).
11. The host set to every address: a second listening address appears (criterion 23).
12. Strict port turned off: the server moves to another port (criterion 28).
13. The cleanup removed: a process is left after the command stops (criterion 26).
14. The credentials passed on: a made-up value appears in the development server's environment (criterion 19).
15. `FRONTEND_DIR` left at its default: an older built page is served on 8080 (criterion 21).

## Pending after this task

- **Linux.** macOS is the required verification platform. The commands are verified under `dash` before the checks workflow is adopted, or anyone uses them on Linux.
- **M1-06** adds credentials to the contract for the session's addresses, approves the headers and methods it needs, and settles cookies. It makes a changing request from an origin that is not allowed refused, where this task only leaves it unreadable. It decides which origins a changing request may name when the allowlist is empty, as under `make run`, and what a changing request with no `Origin` gets: an empty allowlist never means the check is skipped. Two ports on one host do not separate cookies: a cookie the backend sets for `127.0.0.1` is also sent to the development server on port 5173. Whether a browser accepts a secure cookie, or a name bound to its host, from `http://127.0.0.1` is not established: the documented exception names `localhost` only, and one browser does not have it. By the owner's decision this is a required feasibility check of M1-06, run before any credentialed browser communication is built. And M1-06 states separately what this policy lets an origin read, how the server refuses a forged request, and how it authorizes: the first is never offered as either of the others.
- **M1-07** adds the local stand-in for the scheduler to `make dev-backend` and `make dev`.
- **M1-13** builds the WebSocket, which connects directly to the backend, with its own check of the origin.
- **M1-21** extends the allowlist to deployed origins, which must be HTTPS, and verifies in a deployed environment what local HTTP cannot show: secure cookies, the secure-transport header, the two hosts as one site, the content policy with the API on another origin, credentials across origins from end to end, and a preliminary request through the load balancer. The configuration file is not named by its content, so it must never be cached as the hashed files are.

## How this task moves

The owner approved this revised specification on 2026-12-27. Codex then resumed, ran the feasibility checks marked to be run again, replaced or new, implemented on the branch above, and reported. Claude Code reviewed the changes and the evidence. The owner accepted the task on 2026-12-28. "Completion" records the outcome and what follows.

## Completion

**Completed, and accepted by the owner, on 2026-12-28.** This section records the outcome. When the task was closed, nothing above it was changed except the status line, the branch row and the paragraph under "How this task moves", each of which had said that Codex was paused.

- **Specification commits:** `d340680c2c0d0c3cfe5aa02c805b2c13a6c19e97`, "docs: approve M1-19 independent local development and align WebSocket architecture references"; `ddf897777414d88c765e73516eeb9aba9affd1f8`, "docs: require disabled Vite CORS for M1-19 local development"; and `ca50eebee41e3a7e22104c2da1fc35928b9b1d3a`, "docs: approve direct React-to-Rust communication and backend CORS for M1-19". The first two were committed on `main` locally. Beneath them are `a48cc79d920ebb5e8cfdb7c3f9334d9f4571f1bd`, the approval of M1-05, and `f04e8a00016273f602dcd0367747e9b88016e41c`, the architecture of 2026-12-27. All five are documentation, and the owner authorized publishing them with this task's branch.
- **Implementation commit:** `47c46455b97214b5ff5a69b1ca0bf3a71b8a323a`, "feat: add independent local development with direct API calls and backend CORS (M1-19)", on the branch `task/M1-19-independent-local-development`. Fifteen paths: 6 new files and 9 changed files. This is the commit that was verified.
- **What was built.** `dev/local.sh` and the `Makefile` hold the three commands. `frontend/vite.config.js` fixes the host, the port, strict port and `cors: false`, with no proxy, and serves `frontend/development/` in development and `frontend/public/` in the build. `apiOrigin` in `frontend/src/api.ts` checks the configuration, `frontend/src/main.tsx` reads `/assets/config.json` before the application, and `frontend/src/App.tsx` builds its two addresses from the result. `backend/src/config.rs` holds the setting `CORS_ALLOWED_ORIGINS`. `backend/src/http/cors.rs` holds the two parts of the cross-origin layer, which `backend/src/http.rs` places as "Where it sits" says, and only when the allowlist is not empty. No crate, crate feature, frontend package or lock file changed, and there is no migration.
- **Independent review:** Claude Code's static review with the `architecture-reviewer`, on 2026-12-27, found no required finding and three optional ones. O1, a test that asked for a missing file where the criterion names a file, was corrected by Codex in `backend/tests/foundation/cors.rs`, and a recheck closed it. O2 and O3 are deferred and are listed below. The committed files are byte for byte the ones reviewed. The review report is not kept in the repository.
- **Runtime verification by Codex,** on 2026-12-28 from 07:33 to 07:43 UTC: on a copy of the reviewed files, 84 build inputs, with its own database, on macOS 27.3 with `sh` as bash 3.2.57 and Chrome 157. All 36 acceptance criteria, the 7 failure scenarios, the 11 feasibility checks and the 15 deliberate faults passed. `make check` passed twice, each time with 98 backend tests (29 in the library, 44 in the foundation tests, 13 in the isolation tests and 12 in the menu tests) and 59 frontend tests in four files, none failed, ignored or skipped. All 122 tests inherited from the earlier tasks passed by name. Stopping took at most 1.28 seconds after an interrupt or a termination signal, and at most 2.194 seconds when a port was already held. Three steps failed first and were faults of the verification harness, not of the candidate: a Python error after the first fault, a disposable WebSocket listener with no answer for ordinary requests, and a comparison with `main` that read two copies of a fixture with different file times. Linux was not verified. The report is kept outside the repository.
- **Criterion 18,** by the owner's decision of 2026-12-28: the criterion's words are "Docker stopped". Codex instead ran `make dev-frontend` with no settings file, no Docker command and an unusable Docker address, inside a sandbox that refused every outbound connection, and showed that Docker and the database answered outside the sandbox and were refused inside it. The owner accepted this as equivalent to stopping Docker.
- **Clean checkout by Claude Code, 2026-12-28:** in an export of the implementation commit, with its own database, volume and port and a build from nothing. Its 84 build inputs were compared first: the fifteen changed files had the reviewed fingerprints, and the other 69 were those of the commit beneath. `make db-up`, `make migrate`, `make seed` and `make check` then passed, with the same 98 backend and 59 frontend tests by name as Codex's gate. `npm ci` installed 178 packages. The seed wrote 105 rows. The schema snapshot and the twelve query metadata files were byte for byte the same afterwards. The built files had the names Codex's builds gave, and held neither `5173` nor `8080`.
  - **Through `make dev`:** both servers listened on `127.0.0.1` only, each in its own process group. In a browser, `http://127.0.0.1:5173/o/all-hours` showed the restaurant, with the configuration read from port 5173 and the profile and the menu from port 8080. The same page opened as `http://localhost:5173` showed "cannot reach", and the browser said that the cross-origin rule had stopped both reads. A read from the page with a header that is not approved was refused. With an HTTP client: the allowed origin was named on a 200 and on a 404 under `/api/`; `http://localhost:5173`, port 5174 and no origin got `Vary: Origin` and nothing else; a permitted preliminary request was 204 with each header at its exact value; one with a header, one for POST and one from another origin were 404; `/health` carried nothing; and a page and a file were 404. An interrupt, sent as Ctrl+C sends it, left no process and no listener after 1.12 seconds.
  - **Through `make run`:** the three seeded pages loaded with an empty console, the page made its one extra request for the configuration on its own origin, both security headers were at their exact values, and no answer carried a cross-origin header.
  - **Afterwards** only the checkout's own container, volume and network were removed, and the containers, volumes and networks that existed before were unchanged.
- **The 15 deliberate faults were not repeated in the clean checkout,** by the owner's decision, because the committed inputs are identical to the ones Codex ran them on.
- **The regression baseline for later tasks,** by the owner's decision: 98 backend and 59 frontend tests, 157 in all. Criterion 34 above names the 92 and 30 that this task inherited.
- **Closure commit and merge,** recorded on 2026-12-28 after the merge: `35a17ab6d87baab40797a120ef95f87102405339`, "docs: close M1-19, record owner acceptance and verification". With the owner's authorization the branch was pushed, with the five documentation commits beneath it, and pull request 4 was opened into `main`. The owner merged it on 2026-12-28 as merge commit `a3df0485cfa4eed2e4008f8bbec39d14ad4b92ef`, which keeps the seven commits. The merge commit's content is identical to the closure commit's. No workflow ran and no tag was added.

### Deferred, and when each returns

| Item | What it is | Returns |
|---|---|---|
| O2 | A `CORS_ALLOWED_ORIGINS` that a developer exports, or adds to the local settings file by hand, reaches `make run`. Nothing the repository generates sets it, the value is still validated, and `make check` is not affected, because the tests start the program from a cleared environment | M1-06, which decides what an empty allowlist means for a changing request, and with it whether `make run` clears the setting |
| O3 | The preliminary-request layer covers every route of the ordering router and approves GET without asking which methods the matched route takes. Both routes take GET today | M1-06, before it approves any method or header, and M1-08, before the first route that does not take GET. The check: a preliminary request for GET to a route that takes only POST is 404 |
| Linux and `dash` | The three commands are verified on macOS only. Supervision relies on the shell's job control to give each server its own process group | Before the checks workflow is adopted, or anyone uses the commands on Linux. Job control without a terminal is the first thing to try |

"Pending after this task", above, still holds for M1-06, M1-07, M1-13 and M1-21.

**Recorded on 2026-12-28, after the owner split M1-06.** O2 and O3 are specified in [M1-06](M1-06-ordering-session-cart-details.md) as rewritten that day, which the owner approved later that day: `make run` removes a hand-set allowlist, and a preliminary request is permitted only for the method its route takes. [M1-23](M1-23-cart-management-and-customer-details.md) adds its two PUT routes under the same rule. Neither finding is closed until M1-06 is built and accepted.

**Recorded on 2026-12-28, after M1-06's first feasibility check.** What this task built stands, and is what runs today. Its point 4 above deferred to M1-06 whether a browser accepts a secure cookie from `http://127.0.0.1`. The answer is that Safari does not, and Chrome sends it to both ports. The owner then decided on trusted local HTTPS with separate host names, in [M1-25](M1-25-trusted-local-https-and-development-domains.md), which the owner approved that day. When it is built, the local addresses become `https://order.logicshades.test:5173` and `https://api.logicshades.test:8080`, and the allowlist's local rule follows. Every other guarantee of this task is kept by it.
