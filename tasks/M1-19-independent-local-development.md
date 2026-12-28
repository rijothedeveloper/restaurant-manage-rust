# M1-19: Independent local development

Status: Draft. Awaiting the owner's approval. Not authorized for implementation. Created on 2026-12-27 by the owner's direction, with ADR-0006.

| | |
|---|---|
| Depends on | M1-04, completed and merged. Nothing else. A number names a task and does not place it: by the owner's sequence of 2026-12-27 this one runs next, before M1-05 |
| Owner's decisions | Decided on 2026-12-27 ([ADR-0006](../docs/adr/0006-independently-deployable-frontend-and-backend.md), decision 8): the three commands, the two addresses, and that `make run` and `make check` are preserved. It replaces the deferral of `make dev` of 2026-12-24 |
| Checkpoint | None |
| Branch | `task/M1-19-independent-local-development` |
| Estimate | Founder 3 hours. Codex 2 to 3 hours of working time. Review about 1 hour. Codex's and the review's time are not founder hours and are not added |

## Objective

Let the frontend and the backend be run and changed independently on the founder's computer: the React application through Vite's development server with hot module replacement, and the Rust API by itself, with PostgreSQL in Docker as now. A frontend change must not need the backend restarted, and a backend change must not need the frontend built.

## References

- [Development and deployment architecture](../docs/infrastructure/development-and-deployment.md), section 2
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 5, the commands; section 13, "Architecture changed on 2026-12-27"
- The merged code: `dev/local.sh`, `Makefile`, `frontend/vite.config.js`, `frontend/package.json`

## Scope

- `make dev-frontend`: starts Vite's development server on `http://127.0.0.1:5173`, with hot module replacement. It proxies requests whose path begins with `/api/` to `http://127.0.0.1:8080`, and proxies nothing else.
- `make dev-backend`: starts the backend on `http://127.0.0.1:8080`, as `make run` does, without installing or building the frontend.
- `make dev`: starts both, and stops both when it is stopped.
- Both servers listen on the loopback address only. The development server uses port 5173 exactly, and fails when it is taken.
- The proxy rule for `/api/` also carries a WebSocket, so that the order screen's live updates, built in M1-13, need no change here. No WebSocket endpoint, protocol or client is built in this task. Vite's own socket for hot module replacement keeps its own path and is not routed through the rule.
- The Node version check that `make check` makes, with its plain message, before `make dev-frontend` and `make dev` start anything. `make dev-frontend` installs the frontend's packages from the lock file when they are missing or older than it, as `make run` does.
- The page keeps addressing the API by relative `/api/` addresses. No backend address is written into the frontend's source, and none reaches the built files.

## Files this task may change

| File | Change |
|---|---|
| `dev/local.sh` | The three commands |
| `Makefile` | Their targets |
| `frontend/vite.config.js` | The development server's address, port and proxy |
| `frontend/package.json` | A script for the development server, only if one is missing. No package is added or changed |

Nothing else. `README.md` is updated by Claude Code from Codex's report.

## Out of scope

- Any change to `make run`, `make check`, `make db-up`, `make migrate`, `make prepare` or `make seed`.
- Any application code, any test of the application, and any change under `backend/`.
- A tool that restarts the backend when its source changes. It would be a new tool and needs the owner's approval.
- Any package. The proxy is part of Vite.
- Any WebSocket endpoint, message or client for the order screen. That is M1-13.
- Sending the content policy from the development server. Hot module replacement needs what the policy forbids, and `make run` remains the check of the built page.
- Anything about a deployed environment.

## Database changes

None.

## Interface

None. The API's paths and contracts are unchanged.

## Acceptance criteria

1. `make dev-frontend` starts the development server on `127.0.0.1:5173` and nothing else. It does not start the backend or the database.
2. `make dev-backend` starts the backend on `127.0.0.1:8080` without running `npm` and without `frontend/dist` existing.
3. `make dev` starts both, and stopping it leaves neither running.
4. Neither server accepts a connection on a non-loopback address.
5. With both running, `http://127.0.0.1:5173/o/all-hours` shows the seeded restaurant, and its profile and menu are read through the proxy by relative addresses.
6. A change to a frontend source file appears in the browser without the backend restarting and without a build.
7. A request for `/health` or any path outside `/api/` is not proxied.
8. The development server fails to start when port 5173 is taken, and does not move to another port.
9. `make run` and `make check` behave exactly as before. All 92 backend tests and 30 frontend tests that pass on `main`, and any added since, are present by name and pass, with no assertion changed.
10. The built files under `frontend/dist` contain neither `5173` nor `8080`, nor any backend address.
11. No package is added, removed or changed, and `frontend/package-lock.json` is unchanged unless a script alone was added.
12. A WebSocket opened to an address under `/api/` through the development server reaches the backend, which answers it as it answers any unknown address today. Hot module replacement still works while it is tried.

## Failure scenarios

1. **The backend is not running** while the development server is: the page shows its existing "cannot reach" state, and recovers with "Try again" when the backend starts.
2. **Node is missing or is another major version:** `make dev-frontend` and `make dev` give the plain message `make check` gives, and start nothing. `make dev-backend` does not need Node.
3. **Port 8080 or 5173 is taken:** the command fails with a message that names the port. Nothing is left running.
4. **`make dev` is interrupted:** both processes end. A second `make dev` starts cleanly.
5. **The database is down:** the backend starts and answers 503 where it does today. The page shows its error state.

## Required tests

- No new automated test of the application is required. The existing suites prove that nothing changed.
- The report shows each acceptance criterion and failure scenario exercised by hand, with the commands and their real output, and a check of the listening addresses.

## Verification

`make check`, then each command by hand as the criteria describe. The report gives the exact commands and their real output.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full.
