# M1-19: Independent local development

Status: Approved by the owner on 2026-12-27. Authorized for implementation by Codex, within this scope, after the feasibility checks. Created on 2026-12-27 by the owner's direction, with ADR-0006. Independently reviewed on 2026-12-27, against M1-04 as merged, and rewritten with the owner's decisions of that day.

| | |
|---|---|
| Depends on | M1-04, completed and merged. Nothing else. A number names a task and does not place it: by the owner's sequence of 2026-12-27 this one runs next, before M1-05 |
| Owner's decisions | Decided on 2026-12-27: the three commands, the two addresses and that `make run` and `make check` are preserved ([ADR-0006](../docs/adr/0006-independently-deployable-frontend-and-backend.md), decision 8), and the decisions below, made after the independent review. It replaces the deferral of `make dev` of 2026-12-24 |
| Checkpoint | None |
| Branch | `task/M1-19-independent-local-development` |
| Estimate | Founder 3 hours. Codex 4 to 6 hours of working time. Review about 2 hours. Codex's and the review's time are not founder hours and are not added |

## Objective

Let the frontend and the backend be run and changed independently on the founder's computer: the React application through Vite's development server, with hot module replacement, and the Rust backend by itself as an API, with PostgreSQL in Docker as now. A frontend change must not need the backend restarted, and a backend change must not need the frontend built.

## References

- [Development and deployment architecture](../docs/infrastructure/development-and-deployment.md), section 2, and section 13 for the WebSocket the proxy will later carry
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 5, the commands; section 13, "Architecture changed on 2026-12-27"
- The merged code: `dev/local.sh`, `Makefile`, `frontend/vite.config.js`, `frontend/package.json`, `backend/src/config.rs` for the setting `FRONTEND_DIR`

## The owner's decisions

Decided on 2026-12-27, after the independent review. The plan's section 13 records the review. The owner approved this task the same day, with decisions 1 to 11, the 28 acceptance criteria, the 9 failure scenarios, the 8 feasibility checks and the first 8 demonstrations below. Decision 12 and the ninth demonstration were added by the owner after Codex's feasibility checks, all eight of which succeeded. The task stays Approved.

| # | Subject | Decision |
|---|---|---|
| 1 | `make dev-backend` | The backend runs as an API only. `/health` and every API route answer as they do today. A request for a page or for a file under `/assets/` is 404. An older `frontend/dist` is never served. Neither Node.js, npm nor a frontend build is needed. It is done with the existing setting, `FRONTEND_DIR`. If it could be done only by changing Rust code, Codex stops and the smallest change comes back to the owner before any file is added to this task |
| 2 | `make dev-frontend` | Vite starts by itself. It needs no backend, no Docker, no PostgreSQL and no local settings file. It inherits no database credential or connection string. That is tested with made-up values, and a real credential is never printed |
| 3 | Errors | The servers' existing messages are kept as they are. When a process fails, its own message stays on the screen and the command says which process ended. No separate check of whether a port is free is added. Neither server's messages are erased. The Node version message names the command that was run |
| 4 | `make dev` | If either process fails to start or ends unexpectedly, the other is stopped and the command exits with a failure. Ctrl+C and a termination signal are handled. Every process the command started, and their descendants, are stopped. No other process is touched, and a process that already held a port is left running. It is proved over at least three cycles. Stopping is complete within 5 seconds, a limit that covers every process the command started and all their descendants |
| 5 | Tooling | POSIX `sh` stays the target. Codex chooses the technique. If dependable supervision needs another tool or a feature outside POSIX, the finding comes back to the owner. More widely: if dependable supervision, or running `make check` beside `make dev`, needs a change of design, Codex reports the evidence and the alternatives before going further. The stop conditions of V5 and V8 are not passed |
| 6 | Platform | macOS is the required verification platform for this task. Nothing is described as verified until Codex's runtime verification has been completed and reported. Nothing is written that is known not to be portable. Verification on Linux's `dash` is pending, to be done before the checks workflow is adopted or anyone uses the commands on Linux, and no Linux compatibility is claimed |
| 7 | Addresses and the Vite settings | The frontend on `127.0.0.1:5173` and the backend on `127.0.0.1:8080`, with the requirements under "The Vite settings". Port 8080 is fixed for these three development commands only. `make run`, the tests and a later deployment keep their configurable port |
| 8 | WebSockets | The proxy must be able to carry a later application WebSocket, without disturbing hot module replacement. That is proved with a disposable listener, with no production endpoint and no new package. No WebSocket dependency is authorized for this task |
| 9 | Tests | The 92 backend and 30 frontend tests are a minimum, not a ceiling. Further automated tests are allowed where they mean something |
| 10 | Estimate | Founder 3 hours, Codex 4 to 6, review about 2 |
| 11 | Latitude | Acceptance criteria, safety boundaries and stop conditions are fixed. The script's technique, the form of each demonstration and how tests are organised are Codex's to choose, and each equivalent technique is reported |
| 12 | Vite's own cross-origin headers | Added after the feasibility checks. Codex showed that Vite 8.4.6 answers a request from a loopback origin with a cross-origin header of its own by default: a request with `Origin: http://localhost:4000` through the development server received `Access-Control-Allow-Origin`, where the backend's own answer has none. The development server is therefore set with `cors: false`, explicitly, so that it adds no cross-origin response header. Criterion 20 is kept as it is and is not weakened. Nothing is stripped from an answer by code of ours, no WebSocket origin is rewritten, no Rust code changes, no package is added, and the cross-origin rules for production are untouched |

## Scope

### The three commands

| Command | What it does |
|---|---|
| `make dev-frontend` | Checks the Node version. Installs the frontend's packages from the lock file when they are missing or older than it, as `make run` does. Starts Vite's development server on `http://127.0.0.1:5173`. It reads no local settings file and passes none of its values on |
| `make dev-backend` | Starts the backend on `http://127.0.0.1:8080`, as an API only, with `FRONTEND_DIR` set by the command to a location that can hold no files. It needs the local settings file and the database setup that `make run` needs, and nothing of Node or npm |
| `make dev` | Does everything each of the two does before starting, then starts both, and supervises them as "Supervision" says |

- The backend listens on 8080 under these commands whatever `PORT` holds in the caller's environment, because the proxy names that port. That holds for these three commands only: `make run`, the tests and the setting itself are unchanged.
- The page keeps addressing the API by relative `/api/` addresses. No backend address is written into the frontend's source, and none reaches the built files.
- `make run`, `make check`, `make db-up`, `make db-down`, `make migrate`, `make prepare`, `make seed` and the script's internal actions for test databases are unchanged, in behaviour and in every message.

### The Vite settings

**Set:** the host `127.0.0.1`, because the default may listen elsewhere; the port 5173; strict port, so that a taken port is a failure; one proxy rule that matches a path beginning with `/api/`, sends it to `http://127.0.0.1:8080`, and also carries a WebSocket; and `cors: false`, so that the development server adds no cross-origin response header of its own (decision 12).

**Not set:** anything that rewrites a proxied path, changes its origin or host, or rewrites a WebSocket's origin; any cross-origin setting other than `cors: false`; anything that removes or changes a header of an answer; any list of allowed hosts; and any change to Vite's own socket for hot module replacement. The request's `Origin` reaches the backend untouched, because M1-06's check will read it.

The rule is narrow on purpose: `/api/v1/...` is proxied, and `/apix`, `/api` and `/health` are not. No WebSocket endpoint, protocol or client is built here.

### Supervision, for `make dev`

- **Before anything starts:** the Node check, the local settings check and the package install all finish. A failure there starts nothing.
- **Starting:** both are started. Neither waits for the other: the page's own "Try again" covers the time the backend takes to compile.
- **A failure to start, or an unexpected end, of either:** the other is stopped, the command exits with a failure, and one line says which process ended. The failed process's own message is still on the screen above it.
- **Ctrl+C, or a termination signal to the command:** both are stopped.
- **Stopping** is complete within 5 seconds of the signal or of the failure: nothing the command started is still running, and nothing listens on 5173 or 8080 that the command started.
- **Only its own processes.** The command signals the processes it started and their descendants, and nothing else. A process that already held port 5173 or 8080 is still running, and still listening, after the command has failed.
- **No port is tested beforehand.** A taken port is reported by the server that could not have it.

### Messages

- The Node check is the one `make check` makes. Its message names the command that was run. `make check`'s own message does not change by a byte.
- With no local settings file, `make dev-backend` and `make dev` give the existing message that says to run `make db-up`, and start nothing.
- The backend's message when it cannot listen is its existing one. Vite's is Vite's own.
- Neither server clears the terminal or erases the other's output.

## Files this task may change

| File | Change |
|---|---|
| `dev/local.sh` | The three commands. Nothing in an existing command changes |
| `Makefile` | Their targets |
| `frontend/vite.config.js` | The development server's settings |
| `frontend/package.json` | A script for the development server, only if Codex uses one. No package is added, removed or changed |
| A new file under `frontend/tests/` | Optional. A test of the development server's settings, if Codex judges one meaningful |

Nothing else. In particular: nothing under `backend/`, no other frontend source or test, `frontend/package-lock.json`, no migration, and no workflow. `README.md` is updated by Claude Code from Codex's report.

## Out of scope

- Any change to an existing command or to any of its messages.
- Any application code, and any change to an existing test or assertion.
- A tool that restarts the backend when its source changes, a readiness wait, a prefix on each server's output, and a separate check of a port. Each would be a new tool or a new behaviour, and needs the owner's approval.
- Any package, and any WebSocket endpoint, message, client or dependency. The order screen's WebSocket is M1-13.
- Sending the content policy from the development server. Hot module replacement needs what the policy forbids, and `make run` remains the check of the built page.
- Anything about a deployed environment, and any claim about Linux.

## Database changes

None.

## Interface

None. The API's paths and contracts are unchanged.

## Acceptance criteria

**The frontend by itself**

1. With no local settings file, Docker stopped and no backend running, `make dev-frontend` starts the development server on `127.0.0.1:5173` and serves the page. It starts nothing else.
2. A change to a frontend source file appears in the browser without the backend restarting, without a build and without a manual reload. A change to a component keeps the page's state where React Fast Refresh keeps it.
3. The development server's environment holds none of `SETUP_DATABASE_URL`, `MIGRATION_DATABASE_URL` and `DATABASE_URL`, and nothing else from the local settings file, under `make dev-frontend` and under `make dev`. It is shown with made-up values in a disposable settings file. No real value is printed anywhere in the report.
4. The frontend's lint, type check, tests and build still run by themselves from `frontend/`, with no backend and no database.

**The backend by itself**

5. `make dev-backend` starts the backend on `127.0.0.1:8080` without running `node` or `npm`, with Node absent from the path.
6. Under it, `/health` and the API routes answer as under `make run`. A request for `/o/all-hours`, and for a file under `/assets/`, is 404. That holds with no `frontend/dist`, and with a `frontend/dist` left by an earlier `make run`.
7. A change to backend code needs only the backend restarted. No frontend install or build runs.

**Both together**

8. `make dev` starts both. `http://127.0.0.1:5173/o/all-hours` shows the seeded restaurant, with its profile and menu read through the proxy by relative addresses.
9. Neither server accepts a connection on an address other than the loopback address.
10. After Ctrl+C, and after a termination signal to the command, nothing the command started is running and nothing listens on 5173 or 8080, within 5 seconds. Shown for both, with the process list and the listening ports.
11. If the frontend fails to start, or the backend does, the other is stopped within 5 seconds, the command exits with a failure, the failed server's own message is on the screen, and one line names which ended.
12. If either process is ended from outside while both run, the same happens.
13. With another process already holding 5173, and separately 8080, the command fails as criterion 11 says, and that other process is still running and still listening afterwards.
14. Three cycles in a row of starting `make dev`, loading the page and stopping it each leave nothing behind, and the third starts as cleanly as the first.
15. Neither server's messages are erased from the terminal by the other.

**The proxy**

16. Through 5173, `/api/v1/o/all-hours` is the backend's answer, byte for byte, with its `X-Request-Id`. An unknown address under `/api/` is the backend's JSON 404.
17. Through 5173, `/apix`, `/api` and `/health` are not proxied: the backend's log shows no request for them.
18. With the backend stopped, an address under `/api/` through 5173 is answered with an error status and is not HTML. The status is recorded, not prescribed. The page shows its existing "cannot reach" state, and recovers with "Try again" once the backend is running.
19. A WebSocket opened to an address under `/api/` through 5173 reaches whatever listens on 8080: against the backend it is answered as any unknown address is, with a line in the backend's log, and against a disposable listener it is established and carries a message each way. Hot module replacement works throughout. The listener is made for the test with Node's standard library, is kept outside the repository, and is removed.
20. The development server sends no cross-origin header of its own on a proxied answer, and no setting listed under "Not set" is present. It is shown with a request that carries `Origin: http://localhost:4000`: through 5173 the answer has no `Access-Control-` header, on a proxied API address and on a page of the development server's own, exactly as the backend's direct answer has none. The proxy, hot module replacement, React Fast Refresh and the WebSocket of criterion 19 all still work with the setting.

**Messages**

21. With Node missing, and with another major version, `make dev-frontend` and `make dev` give the Node message naming that command, and start nothing. `make dev-backend` starts.
22. With no local settings file, `make dev-backend` and `make dev` give the existing `make db-up` message, and start nothing.
23. With the database stopped and the settings file present, the backend starts and answers 503 where it does today, and the page shows its error state.

**Nothing else changed**

24. `make run` and `make check` behave exactly as before, and so do the database commands. Every message of an existing command is unchanged by a byte, the Node message of `make check` included.
25. All 92 backend tests and all 30 frontend tests that pass on `main` are present by name and pass, with no assertion changed. Any test this task adds is in addition.
26. The built files under `frontend/dist` have the same names and the same checksums as a build of `main`, made with the same Node, the same lock file and a clean install. They contain neither `5173` nor `8080`.
27. `frontend/package-lock.json` is unchanged, and no package is added, removed or changed.
28. `make check` run while `make dev` is active passes, and afterwards the page still renders, a change to a disposable source file still appears, the proxy still works, and both processes are still running. If this cannot be met without widening the task, Codex stops at feasibility check V8 and reports the alternatives. The requirement is not weakened without the owner.

## Failure scenarios

1. **The backend is not running** while the development server is. Criterion 18.
2. **Node is missing or is another major version.** Criterion 21.
3. **A port is taken.** The server that could not have it says so in its own words: the backend's existing message, or Vite's. Under `make dev` the other process is stopped and one line names which ended. The process that held the port is untouched.
4. **`make dev` is interrupted, or told to stop.** Both end. A second `make dev` starts cleanly.
5. **One process dies while the other runs.** Criterion 12. Nothing is left serving half of a pair.
6. **The database is down, or was never set up.** Criteria 22 and 23.
7. **The packages are missing.** `make dev-frontend` installs them from the lock file. With no network and no packages it fails with npm's own message, and starts nothing.
8. **An older built page exists.** `make dev-backend` does not serve it.
9. **`make check` runs in the same checkout while `make dev` is up.** Criterion 28.

## Feasibility checks

Codex runs these before implementing, in disposable copies, and removes them afterwards. A check that meets its stop condition stops the work and is reported.

| # | Check | Expected | Stop if |
|---|---|---|---|
| V1 | The proxy rule's match: request `/apix`, `/api`, `/health` and an unknown address under `/api/v1/` through 5173 | The first three are answered by Vite with no backend request. The fourth is the backend's JSON 404 | The narrow match needs code of our own or a package |
| V2 | With the backend stopped, request an API address through 5173 | An error status, not HTML. The development server keeps running | The page is returned, or the development server exits |
| V3 | The listener and strict port | Only `127.0.0.1:5173` listens. With the port taken, the server exits with a failure and does not move | It listens on another address, or takes another port |
| V4 | Build `main` twice, then build with the new settings, each from a clean install | The same names and checksums all three times. Lint and tests pass with port 5173 occupied by something else | Any difference between the three, which would mean the settings reach the build or the build is not repeatable. Reported with which |
| V5 | Supervision: the process trees of the backend's command and of Vite's; Ctrl+C, a termination signal, and each child ended from outside, three cycles each | The command knows what it started, and every path leaves nothing running and nothing listening, within 5 seconds, in POSIX `sh` on macOS | A path leaves a process behind, or needs a feature outside POSIX or another tool |
| V6 | A WebSocket through the proxy: an upgrade request to an unknown address under `/api/` against the backend, and a full connection against a disposable listener written with Node's standard library | The backend answers 404 and logs the request. The listener's connection is established and carries a message each way. Hot module replacement works while both are tried | It needs a production endpoint, a package, or a change to Vite's own socket |
| V7 | The backend as an API only: start it with `FRONTEND_DIR` set to a location that can hold no files, with no `frontend/dist` and with one | It starts. `/health` and an API route answer. A page and a file under `/assets/` are 404 both times | It needs a change to Rust code. The smallest change is reported, and nothing under `backend/` is touched |
| V8 | `make check` while `make dev` runs in the same checkout. `make check` reinstalls the frontend's packages | `make check` passes. Then the page renders, an edit to a disposable source file appears, the proxy works, both processes are healthy, and the installed packages are complete | Any of these fails. The alternatives are reported: for example that the two must not run together, or that they need separate checkouts. The owner decides |

## Required tests

- **The existing suites,** unchanged, are the proof that nothing else moved.
- **Recorded demonstrations,** by hand, for every criterion and failure scenario: the exact command, its real output, the process list and the listening ports where a criterion names them. A credential is never shown, and criterion 3 uses made-up values only.
- **Automated tests** may be added where they mean something, for example one that reads the development server's settings and asserts the host, the port, strict port, that `cors` is `false`, the proxy's match, and that nothing under "Not set" is present.
- **No automated test of process supervision is required.** The demonstrations are its proof.

## Verification

`make check`, on a freshly migrated database, then each criterion as it describes. The report gives the commands and their real output, the result of each feasibility check, each equivalent technique used, the count of tests by program, and the version of macOS and of its `sh`. It states plainly that Linux was not verified.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition, each fault below is shown, in a disposable copy with that one change, to break a named criterion. None is committed.

1. The proxy rule removed: the page cannot read the API (criterion 8).
2. The rule widened to `/api`: `/apix` reaches the backend (criterion 17).
3. The host set to every address: a second listening address appears (criterion 9).
4. Strict port turned off: the server moves to another port (criterion 13).
5. The WebSocket setting removed from the rule: the disposable listener's connection fails (criterion 19).
6. The cleanup removed: a process is left after the command stops (criterion 10).
7. The credentials passed on: a made-up value appears in the development server's environment (criterion 3).
8. `FRONTEND_DIR` left at its default: an older built page is served on 8080 (criterion 6).
9. `cors: false` removed: with Vite 8.4.6, a request carrying `Origin: http://localhost:4000` is answered through 5173 with `Access-Control-Allow-Origin` (criterion 20).

## Pending after this task

- **Linux.** macOS is the required verification platform for this task. The commands are verified under `dash` before the checks workflow is adopted, or anyone uses them on Linux.
- **M1-07** adds the local stand-in for the scheduler to `make dev-backend` and `make dev`.
- **M1-13** proves the proxy again with the order screen's real WebSocket.

## How this task moves

As the plan's section 11 sets out, and with the owner's existing review, verification and closing procedures. The owner approved this task on 2026-12-27. Codex runs the feasibility checks, implements on the branch above and reports. Claude Code reviews the changes and the evidence. The owner accepts. With the owner's authorization the branch is pushed, a pull request is opened and merged into `main`, and the task is closed.
