# LogicShades

A multi-tenant restaurant management and business automation platform for independent US restaurants. Restaurants can adopt individual capabilities, such as AI phone and messaging ordering, direct online ordering or a kitchen display, without replacing their existing POS.

## Status

**Phase 1 — Product Discovery and Business Requirements is complete.** Parts 1A, 1C, 1D, 1E and 1F are closed, and part 1B (customer validation) is deferred to run alongside development. **Phase 2 — Technical Architecture: part 2A (system architecture) is closed.** The owner approved its decisions on 2026-12-20, except sign-in for owners and administrators, which part 2D decided provisionally. Part 2B (domain and data design) is closed. Part 2C (interfaces and API design) is closed. Part 2D (security and operations) is closed. Part 2E (the M1 implementation plan) is final: the owner approved the plan on 2026-12-21. Phase 0 — engineering environment and project governance — is complete and accepted by the owner. **M1 implementation has started.** The first task, M1-01 (backend foundation and local development), is completed and was accepted by the owner on 2026-12-21: a Rust service in `backend/` that starts locally and reports its own health, with its local database setup in `dev/`. The second task, M1-02 (restaurant isolation), is completed and was accepted by the owner on 2026-12-22: the first four tables, with row-level security that keeps one restaurant's data out of another's, and the tests that prove it. The third, M1-18 (HTTP foundation and reliability), is completed and was accepted by the owner on 2026-12-24: one table of error answers, a log line for every failure, and a request limiter for the public pages. The fourth, M1-03 (menu, hours and the public menu), is completed and was accepted by the owner on 2026-12-24: a restaurant's menu and opening hours in six more tables, and the first two business routes, which show a restaurant's public profile and its menu. The fifth, M1-04 (frontend shell and the menu page), is completed and was accepted by the owner on 2026-12-26: the first frontend, in `frontend/`, and the page a customer sees, with the restaurant's hours and menu. The sixth, M1-19 (independent local development), is completed and was accepted by the owner on 2026-12-28: the page and the backend can be run and changed independently on a developer's computer, with the page calling the backend directly under the backend's own cross-origin allowlist. The seventh, M1-05 (pricing and tax), is completed and was accepted by the owner on 2026-12-28: one calculation, in whole cents, of what a cart costs and the tax on it, which every way of ordering will use. It was merged into `main` that day. The eighth, M1-25 (trusted local HTTPS and development domains), is completed, was accepted by the owner on 2026-12-29 and was merged into `main` that day: the page and the API are served locally over HTTPS that a browser trusts, at two host names, so that a session cookie behaves locally as it will in production. It needs the one-time setup of a developer's computer that "Local HTTPS: one-time setup" describes. Nothing can be ordered yet. M1-06, ordering sessions and request security, was approved by the owner on 2026-12-28. It was paused when its first check showed that Safari does not accept the session cookie over local HTTP, which is why the owner added M1-25 to run before it. The owner lifted the pause on 2026-12-29, once M1-25 was merged, and M1-06 followed M1-26. The ninth completed task, M1-26 (local database destination safety), was accepted by the owner on 2026-12-29: a development command now reads its settings as data and reaches only the local database it was meant for, as "Local database settings" describes. M1-26 was merged into `main` that day. The tenth completed task, M1-06 (ordering sessions and request security), was accepted by the owner on 2026-12-29 and merged into `main` that day: the backend starts, resumes and reads an anonymous ordering session, held in a cookie that a page's script cannot read, and refuses a changing request that does not come from a trusted origin. The eleventh completed task, M1-23 (cart management and customer details), was accepted by the owner on 2026-12-30: a session holds a cart that the backend prices into a quote, with every amount calculated by the backend, and the customer's pickup name, contact number, allergy answer and choice about texts. No page starts a session or sends a cart yet, and nothing can be ordered yet. The twelfth completed task, M1-22 (development tooling reliability and onboarding), was accepted by the owner on 2026-12-30: `make doctor` reports what the development commands need and changes nothing, a missing tool is named before a command does anything, and a second checkout can no longer start or stop the first one's database, as "Checking your setup" and "More than one checkout" describe. The thirteenth completed task, M1-07 (durable jobs), was accepted by the owner on 2026-12-31: the backend can finish work that a request started and could not complete, across a restart, with a job table in PostgreSQL, a runner inside the backend and a scheduled call that drives it. No real kind of job is built yet. The fourteenth completed task, M1-08 (confirmation and acceptance), was accepted by the owner on 2026-12-31: the backend turns a quote that a customer confirmed into exactly one order, with the day's next order number, or records why not, through `POST /api/v1/o/{code}/session/confirmation`. No page confirms an order yet. The fifteenth completed task, M1-09 (completing a confirmation), was accepted by the owner on 2027-01-01: a confirmation is recorded before it is decided, a job completes it if the request that carried it stops, a confirmation that takes longer than its response budget is answered `processing`, and after 120 seconds it is never an order but a recorded `expired`. On 2027-01-01 the owner split M1-10 in two, which added M1-27, order tracking and what the ordering page needs, and M1-27 was completed that day: a private link now reads one order's status through `GET /api/v1/o/{code}/tracking`, with nothing personal in the answer, and the session's answers carry what the ordering page needs to rebuild a cart and to recognise a confirmation that is still being decided. The other eleven task specifications are drafts. Four tasks were added on 2026-12-28: M1-22, M1-23, M1-24 and M1-25. The owner split M1-06 into two tasks: M1-06, ordering sessions and request security, and M1-23, cart management and customer details. And the owner added M1-24, customer data retention and deletion, which must be complete before any real customer's data is processed. See [HANDOFF.md](HANDOFF.md) for the current state and the next authorized activity.

## Technology direction

One Rust (Axum, SQLx) modular monolith for all business logic, one PostgreSQL database with Dbmate migrations, and one React and TypeScript codebase, on Google Cloud (Cloud Run, Cloud SQL) managed with Terraform. The frontend and the backend are released independently: the approved target, of 2026-12-27, is Firebase Hosting for the frontend, and Cloud Run for the backend's API on a host name of its own, behind a load balancer, with infrastructure in Terraform and the order screen's live updates over a WebSocket ([ADR-0006](docs/adr/0006-independently-deployable-frontend-and-backend.md)). Nothing is deployed yet. Locally the page and the backend run either independently, for development, or as one built site, as described below, and [development-and-deployment.md](docs/infrastructure/development-and-deployment.md) says what is built, what is the target and what is still open. No separately deployed Python service is planned for the MVP milestones. The confirmed direction is in [AGENTS.md](AGENTS.md), and the decisions are in `docs/adr/`.

## Running locally

The backend runs on your own computer only. It needs these tools:

- Docker with Compose, running. Compose 5.5.1 is the lowest version verified, and `make doctor` warns about a lower one.
- Rust 1.100.0, which `rust-toolchain.toml` selects, with rustfmt and Clippy. With rustup, use rustup 1.28.1 or later.
- dbmate 2.39.0 and sqlx-cli 0.9.1 (`cargo install sqlx-cli --version 0.9.1 --locked --no-default-features --features postgres`).
- Node 26, with npm, for the frontend.
- The PostgreSQL 18 client programs, `psql` and `pg_dump`.
- `make`.
- mkcert 1.4.4, for the local HTTPS certificates. It is used once, by `make certs`, and never by `make check`.

**Run `make doctor` first, and again after any change to your setup.** It says what is missing and what to do next, and changes nothing: see "Checking your setup", below.

**Before the first `make dev` or `make run` on a computer, do "Local HTTPS: one-time setup", below.** `make check` and the database commands need none of it.

From the repository root:

```sh
make doctor     # report what the development commands need, and change nothing
make db-up      # start PostgreSQL 18 in Docker and create the local roles and database
make migrate    # apply migrations and rewrite db/schema.sql
make prepare    # rewrite the stored query metadata in backend/.sqlx
make seed       # load the three demonstration restaurants, with their menus and hours
make check      # formatting, Clippy, the query check, every test, the schema comparison, and the frontend's checks
make certs      # make or renew the two local HTTPS certificates, after the one-time setup
make run        # build the frontend, then serve it and the API at https://api.logicshades.test:8080
make dev        # for development: the page at https://order.logicshades.test:5173 and the API at https://api.logicshades.test:8080, together
```

`make prepare` is needed only after a checked query or the schema changes, and `make seed` only once: a second run changes nothing and says so. `make check` verifies and never rewrites a file.

With `make run` going, in a second terminal or in a browser:

```sh
curl -i https://api.logicshades.test:8080/health
```

A healthy backend answers 200 with `{"status":"ok"}`. Any other path, such as `/healthz`, answers 404. To see it report an outage, leave the backend running, run `make db-down`, and ask again: it answers 503 after two seconds. Run `make db-up` and it answers 200 again without a restart. Stop the backend with Ctrl+C.

After `make seed`, a restaurant's public profile and menu can be read with its public code. The seed's codes are `all-hours`, `night-owl` and `closed-cafe`:

```sh
curl -i https://api.logicshades.test:8080/api/v1/o/all-hours
curl -i https://api.logicshades.test:8080/api/v1/o/all-hours/menu
```

The first answers with the restaurant's name, its location, its weekly hours and whether it can take an order now. The second answers with the menu, by category, with every price as cents and as display text. An unknown code answers 404. Both routes share one request limit of 120 a minute for an address, and answer 429 past it.

The same restaurants have a page. With `make run` going, open one in a browser:

```
https://api.logicshades.test:8080/o/all-hours
https://api.logicshades.test:8080/o/night-owl
https://api.logicshades.test:8080/o/closed-cafe
```

The page shows the restaurant, whether it is taking orders, today's hours with the week's hours behind "View all hours", and the menu. Nothing can be ordered from it yet. A code no restaurant has shows a not-found page. `make run` builds the page each time it starts, into `frontend/dist/`, which is not committed.

Since M1-27 the backend also serves the same page at `/o/{code}/order`, the address a private link uses, and answers a link's read at `GET /api/v1/o/{code}/tracking`, with the link in the header `X-LS-Link`. The page that uses them is M1-10's, and is not built yet.

**For development, run the page and the backend independently.** `make dev` starts both, and Ctrl+C stops both. In two terminals, `make dev-frontend` and `make dev-backend` start one each. Open the page on the development server:

```
https://order.logicshades.test:5173/o/all-hours
```

A change to a frontend file appears in the browser at once, with no build and no backend restart. The page calls the backend directly, at `https://api.logicshades.test:8080`, and the backend lets exactly the origin `https://order.logicshades.test:5173` read its answers. So use those two names. The loopback address and `localhost` are refused by the browser, because each certificate names one host only, and that is intended: never continue past a certificate warning. Here the backend is an API only: a page or a file on port 8080 answers 404. `make dev-frontend` needs Node 26 and the page's certificate: no database, no Docker and no `.env`. These commands are verified on macOS only.

Both servers still listen on the loopback address only, and the automated tests still use plain HTTP there, so `make check` needs no certificate. The program that is shipped holds no TLS code: locally a small development-only program ends TLS in front of the same service.

| Command | What it does |
|---|---|
| `make doctor` | Reports the tools, the settings file, the database's project, the certificates, the two host names and the two ports, one line each, and ends with the next step. It changes nothing |
| `make db-up` | Starts the local database. The first run also writes `.env` with generated local passwords. It refuses a database that belongs to another checkout |
| `make db-down` | Stops the local database and keeps its data. It refuses a database that belongs to another checkout |
| `make migrate` | Applies migrations to the local database, and regenerates the schema snapshot `db/schema.sql` |
| `make prepare` | Regenerates the query metadata in `backend/.sqlx/` from the migrated local database. It is the only command that writes it. Commit the result with the change that needed it |
| `make seed` | Loads three demonstration restaurants and their four locations, with their menus and weekly hours, as the migration role. One of the three has no hours, to show a restaurant that is closed. It can be repeated |
| `make check` | Runs every check, on a freshly migrated template database. It is the gate a task must pass. It never writes the snapshot or the metadata, and fails when either is out of date. It then installs the frontend's packages from the lock file with `npm ci`, and lints, type-checks, tests and builds the frontend. It needs Node 26, and says so when it is missing |
| `make certs` | Makes or renews the two local certificates, one for each host name, in `~/.config/logicshades/dev-tls/`. It needs the authority that the one-time setup made, and never makes, trusts, replaces or removes an authority itself. If it fails, the certificates in place are kept |
| `make run` | Installs the frontend's packages when they are not installed, builds the frontend, and serves the page and the API over HTTPS at `https://api.logicshades.test:8080`. It checks the API's certificate and name first |
| `make dev` | Starts the development server for the page and the backend as an API, and supervises them: if either stops, the other is stopped and the command says which ended. It needs what both of the next two need |
| `make dev-frontend` | Installs the frontend's packages when they are missing or older than the lock file, and starts Vite's development server at `https://order.logicshades.test:5173`, listening on `127.0.0.1`. It checks the page's certificate and name first. It reads no `.env` and passes no database setting on |
| `make dev-backend` | Serves the API only at `https://api.logicshades.test:8080`, listening on `127.0.0.1`, allowing the origin `https://order.logicshades.test:5173`. It checks the API's certificate and name first. It needs `.env` and the database, and nothing of Node |

**Run one `make` command at a time in a folder.** A build that starts while `make prepare` is rewriting the query metadata fails for lack of it. The one exception is `make check`, which may run while `make dev` is running.

### Checking your setup

`make doctor` reports what the development commands need, one line for each check. Each line begins `passed`, `warning`, `failed` or `not checked`, and the last line begins `Next:` and gives the first thing to do, or says that nothing is needed. The command fails when any check failed.

With an accepted `.env` that holds no `TICK_SECRET`, the Settings line is a warning, "no TICK_SECRET", and the next step is `make db-up`.

It checks Docker and Compose, Rust and Cargo, SQLx CLI, Node and npm, `psql` and `pg_dump`, dbmate, mkcert, OpenSSL, the settings file, the database's Compose project, the local authority, the two certificates, the two host names, and ports 5173 and 8080.

**It changes nothing.** It installs nothing, writes no file, starts no container, opens no database connection, never runs mkcert, never reads the authority's key, prints no value from `.env`, and stops no program. The one thing it asks beyond the tools themselves is the system's resolver, for the two host names. It is verified on macOS on Apple Silicon only.

**On a new computer,** install the tools listed above, run `make doctor`, do what its `Next:` line says, and repeat. Once the tools pass and there is no `.env` yet, it says `make db-up`. Then run `make db-up`, `make migrate`, `make seed` and `make check`, in that order. Before the first `make dev` or `make run`, do "Local HTTPS: one-time setup", and run `make doctor` again: it then checks the authority, both certificates and both names.

**When a tool is missing,** a command stops before it changes anything and names the tool: "Missing docker. Run make doctor."

**Rust through rustup.** The doctor never installs a toolchain. A missing one is reported, and installing it is yours to do. For rustup this rests on its `RUSTUP_AUTO_INSTALL` setting, which rustup's documentation gives from version 1.28.1, so use that version or a later one. It was verified with rustup 1.29.3 and with no other.

**If a development server is left running.** `make dev` stops both servers when it is interrupted, when its Terminal window is closed, and when either server ends. Two things can still leave them running: the script being killed outright, and a hang-up that reaches `make` alone while it leads its own session, which closing a Terminal window does not do. `make doctor` then reports the port as held, with the program's number, its command and its folder. When the program's parent is gone and its folder is inside this checkout, it also gives the command that stops it, `kill -TERM` with that number. The doctor never stops a program itself. Look at the number, the command and the folder again just before you run that command.

### More than one checkout

**One checkout owns a local database.** The database's Docker Compose project is named `logicshades-local`, and it belongs to the checkout that first started it. In any other checkout, `make db-up` and `make db-down` refuse before they write a file or touch a container, and say which folder the project belongs to.

**To give a second checkout a database of its own,** set a project name and an unused port before its first `make db-up`, and keep the project name set for every later `make db-up`, `make db-down` and `make doctor` there:

```sh
export COMPOSE_PROJECT_NAME=logicshades-second
export PGPORT=5433
make db-up
```

Never copy `.env` from one checkout to another: it holds the passwords of one database. The check is made before the command acts and is not a lock, so do not start two database commands at the same moment.

**If you moved or renamed a checkout,** its own database now looks like another checkout's, and `make doctor` says so. The data is in the Docker volume, and stays there. Stop the old container, remove that stopped container only, keep the volume and `.env`, and run `make db-up`:

```sh
docker ps -a --filter label=com.docker.compose.project=logicshades-local   # the one container to stop
docker stop logicshades-local-postgres-1
docker rm logicshades-local-postgres-1      # the container only: never add -v, and never remove the volume
make db-up
```

### Local database settings

**Keep `.env` with its database.** `.env` is private, is never committed, and holds the passwords of the local database that `make db-up` created. If `.env` is deleted while that database's Docker volume still exists, a new `.env` gets new passwords that the old database does not accept, and `make db-up` stops with "Role setup failed".

The development commands read `.env` as data. Write one `NAME=value` per line. Blank lines and comments beginning with `#` are allowed. Do not use spaces, tabs or carriage returns anywhere. Values are literal and may be empty unless the setting requires a value. Do not quote them or include double quotes, apostrophes, dollar signs, backticks or backslashes.

The four required names are `PGPORT`, `SETUP_DATABASE_URL`, `MIGRATION_DATABASE_URL` and `DATABASE_URL`. The other accepted names are `APP_ENV`, `PORT`, `DB_POOL_MAX`, `DB_ACQUIRE_TIMEOUT_MS`, `HEALTH_TIMEOUT_MS`, `LOG_LEVEL`, `PUBLIC_RATE_LIMIT_REQUESTS`, `PUBLIC_RATE_LIMIT_WINDOW_MS`, `RATE_LIMIT_MAX_ADDRESSES`, `FRONTEND_DIR`, `CORS_ALLOWED_ORIGINS`, `SESSION_IDLE_SECONDS`, `SESSION_MAX_SECONDS`, `SESSION_RATE_LIMIT_REQUESTS`, `SESSION_RATE_LIMIT_WINDOW_MS`, `REQUEST_BODY_MAX_BYTES`, `PRIVATE_LINK_KEY`, `TICK_SECRET`, `CART_MAX_LINES`, `CART_LINE_MAX_QUANTITY`, `CONFIRMATION_ADDRESS_LIMIT`, `CONFIRMATION_NUMBER_LIMIT`, `CONFIRMATION_LIMIT_WINDOW_MS` and `CONFIRMATION_RESPONSE_BUDGET_MS`.

**The three `CONFIRMATION_` names limit how many confirmations are decided.** `CONFIRMATION_ADDRESS_LIMIT` is the most for one address, 10 by default, and `CONFIRMATION_NUMBER_LIMIT` the most for one contact number at one location, 5 by default, each within `CONFIRMATION_LIMIT_WINDOW_MS`, which is 600000, ten minutes. A confirmation past either is answered 429. A repeat of a confirmation that was already decided is never counted. Leave them out to take the defaults.

**`CONFIRMATION_RESPONSE_BUDGET_MS` is how long a confirmation request may take,** from its arrival, with every wait for a connection and for a lock inside it. It is 3000 by default, and a value must be from 100 to 60000. Past it, a confirmation that is already recorded is answered `processing`, and the same request is sent again after two seconds. One that is not yet recorded is answered 503, and can be sent again. Leave it out to take the default.

**The local database must set no `transaction_timeout`.** The backend gives each confirmation's transactions a time limit of their own, and PostgreSQL enforces such a limit only when none was already in force. If the server, the database or the application's role sets a `transaction_timeout` other than zero, every confirmation is answered 503, no order is accepted, and the log shows a failure of the kind `unavailable` with the detail `timeout_setting`. The database that `make db-up` creates sets none. After removing such a setting, restart the backend, because a connection opened while it was in force is still refused once.

**`PRIVATE_LINK_KEY` signs the private link of an order.** It is exactly 64 lower-case hexadecimal characters, and the backend does not start without it. `make db-up` writes one into a new `.env`, and adds one line to an existing `.env` that has none. It never replaces a key: changing the key ends every link already given out. Leave the name out of the file to have a key added. An empty `PRIVATE_LINK_KEY=` line is refused.

**`TICK_SECRET` lets the development program stand in for the scheduler.** The backend runs background jobs only while it holds a scheduled call made in the last five minutes. In the planned deployment a scheduler makes that call once a minute. Locally the program that `make run`, `make dev-backend` and `make dev` start makes it itself, at its start and then every minute, with this secret. It is exactly 64 lower-case hexadecimal characters. `make db-up` writes one into a new `.env`, after the link key, and adds one line to an existing `.env` that has none. It never replaces one. Without it the backend starts and runs no background job, and `make doctor` says so. An empty or malformed `TICK_SECRET` line is refused by every command, and stops the backend's start.

If a command refuses the file, correct it privately and retry. Never delete the database volume to fix a settings error.

- If inherited PG variables cannot be cleared, run from a clean shell without custom PostgreSQL environment entries.
- Remove unknown names. Keep only one entry for each name. Correct the reported line using the form above and save with Unix line endings.
- For "Invalid PRIVATE_LINK_KEY", restore the original key. To have a new one made, remove the line and run `make db-up`.
- For "Invalid TICK_SECRET", remove the line and run `make db-up`, which adds a new one. Nothing stored depends on its value.
- For "Others can read .env", make the file readable by its owner alone, with `chmod 600 .env` and no access-control entry that grants reading, and retry. A key is not added to a file that others can read.
- For a missing or invalid port, restore the database's original port, decimal 1 through 65535 without a leading zero. On first creation only, `make db-up` uses the caller's `PGPORT` or defaults to 5432 when unset or empty.
- Restore missing or invalid addresses from the original private settings for this database. Each uses the `postgres` scheme, the original 48 lowercase hexadecimal password characters for its role, host `127.0.0.1`, the file's port and exactly `?sslmode=disable`. Setup uses role and database `postgres`. Migration and application use `ls_migrate` and `ls_app` respectively on `logicshades_dev`. If the original credentials are lost, stop and arrange recovery before changing anything.

### Local HTTPS: one-time setup

The page and the API are served locally over HTTPS that the browser trusts, at two host names: `order.logicshades.test` for the page and `api.logicshades.test` for the API. That is what makes a browser treat a session cookie locally as it will in production. It needs four steps, once, on each computer. They are written for macOS.

**Each developer makes an authority of their own.** Nothing in these steps is copied from another person or from the repository: no authority, no key and no certificate. Never commit any of them, and never send the authority's key to anyone.

**No `make` command does steps 1 to 3.** They change the computer, so a person does them, deliberately.

1. **Install mkcert.**

   ```sh
   brew install mkcert
   mkcert -version        # v1.4.4
   ```

2. **Make your authority, in its own folder, and trust it.** The folder is for this project alone. The command asks for your macOS password, because it adds the authority to the system's trust store.

   ```sh
   mkdir -p -m 700 "$HOME/.config/logicshades"
   mkdir -m 700 "$HOME/.config/logicshades/mkcert"
   CAROOT="$HOME/.config/logicshades/mkcert" TRUST_STORES=system mkcert -install
   ls "$HOME/.config/logicshades/mkcert"        # rootCA-key.pem  rootCA.pem
   ```

   Always give `CAROOT` as above. A bare `mkcert` command would quietly make a second authority in mkcert's own default folder. `TRUST_STORES=system` keeps mkcert from touching Firefox's or Java's stores.

3. **Point the two names at this computer.** First see that neither is there already, then add one line, then check it.

   ```sh
   grep -n 'logicshades\.test' /etc/hosts        # prints nothing
   sudo sh -c 'printf "127.0.0.1 order.logicshades.test api.logicshades.test\n" >> /etc/hosts'
   dscacheutil -q host -a name order.logicshades.test        # ip_address: 127.0.0.1, and no other address
   dscacheutil -q host -a name api.logicshades.test
   ```

4. **Make the two certificates.**

   ```sh
   make certs
   ```

   It prints the last day of each. They are in `~/.config/logicshades/dev-tls/`, one certificate and one key for each name, and each certificate names its one host and nothing else.

Then start the database as above, and `make dev` or `make run`. Chrome and Safari both trust the authority through the system's store. Firefox is not set up by these steps.

**What the commands insist on.** A serving command refuses to start, with a message that names the fix, unless all of this holds:

- Each certificate and each key is an ordinary file in `~/.config/logicshades/dev-tls/`, and not a symbolic link. A linked file is reported as missing.
- Each key's mode is exactly 600. A key at mode 400 is refused too: `chmod 600` on it, or `make certs`, puts it right.
- Each key belongs to its certificate, and each certificate names its one host and has not expired.
- Each name resolves to `127.0.0.1` and to nothing else.

`make certs` also needs `~/.config/logicshades/dev-tls/` to be a real folder, not a symbolic link, that holds its four files and nothing else. And `make run` always serves on port 8080, whatever `PORT` is set to.

**What the authority's key is.** `rootCA-key.pem` can sign a certificate for any name that this computer's browsers will then accept. Keep it private. The servers never read it: each holds only the key for its own name.

**Keeping the authority's key offline, which is optional.** Once `make certs` has run, nothing needs the authority's key until the next renewal. You may move `rootCA-key.pem` out of `~/.config/logicshades/mkcert/` to storage that is encrypted and not on the computer. Leave `rootCA.pem` where it is.

**Renewing.** A certificate lasts 2 years and 3 months. A serving command warns when either has fewer than 30 days left, and refuses to start once one has expired.

```sh
make certs
```

Put the authority's key back first if you moved it away, and move it away again afterwards. While it is away, `make certs` stops and says so, and the certificates in place keep working. If `make certs` fails, the old certificates are left exactly as they were.

**If a renewal was cut off,** by a power loss for example, first make sure that no other `make certs` is still running. When the certificates' folder is missing and its backup was kept, `make certs` says "Restore the backup from ~/.config/logicshades/dev-tls.renew/old before retrying." Move `~/.config/logicshades/dev-tls.renew/old` back to `~/.config/logicshades/dev-tls`, remove the `dev-tls.renew` folder, which is then empty, and run `make certs` again. In any other cut-off state it says "Check for a running or interrupted make certs." Look in `~/.config/logicshades/dev-tls.renew/`: with the certificates' folder in place, remove the `dev-tls.renew` folder and run `make certs` again.

**If `make certs` says "Move unrelated files out of ~/.config/logicshades/dev-tls/ before renewal."** The folder may hold only its four files, and a hidden file counts. On macOS the usual cause is a `.DS_Store`, which Finder leaves behind when the folder is opened in it. The refusal changed nothing, and `make dev` and `make run` keep working meanwhile. See what is there, remove the stray file, and run `make certs` again:

```sh
ls -A "$HOME/.config/logicshades/dev-tls"        # the four .pem files, and whatever else is there
rm "$HOME/.config/logicshades/dev-tls/.DS_Store"
make certs
```

Move any other file out of the folder in the same way. Looking at the folder from a terminal leaves no `.DS_Store`.

**Undoing the setup,** in this order. The trust must be removed while the authority's certificate still exists.

```sh
CAROOT="$HOME/.config/logicshades/mkcert" TRUST_STORES=system mkcert -uninstall   # removes the trust, and keeps the files
rm -rf "$HOME/.config/logicshades/dev-tls"      # the two certificates and their keys
rm -rf "$HOME/.config/logicshades/mkcert"       # the authority and its key, for good
brew uninstall mkcert
```

Then remove the one line that names `order.logicshades.test` and `api.logicshades.test` from `/etc/hosts`, with an editor run as an administrator. After this, both browsers refuse the two addresses, which is the proof that the trust is gone.

**On another computer, or for another developer,** repeat the four steps there. Nothing is carried over.

## Who does what

- **Founder** — business decisions, priorities, scope and release approval.
- **Claude Code** — requirements, architecture, task specifications and independent review.
- **OpenAI Codex** — implementation, testing and fixing review findings.

## Where things are

| File | Purpose |
|---|---|
| [AGENTS.md](AGENTS.md) | Shared engineering rules for Claude Code and Codex |
| [CLAUDE.md](CLAUDE.md) | Claude-specific instructions (imports AGENTS.md) |
| [HANDOFF.md](HANDOFF.md) | Current phase, decisions, open questions, next step |
| `docs/product/` | Product discovery: vision, customers, capabilities and requirements, user journeys, commercial model, MVP scope and delivery plan |
| `docs/architecture/` | Technical architecture: [system-architecture.md](docs/architecture/system-architecture.md) |
| `docs/adr/` | Architecture decision records, ADR-0001 to ADR-0006 |
| `docs/infrastructure/` | How the two applications are run, hosted and released: [development-and-deployment.md](docs/infrastructure/development-and-deployment.md) |
| `docs/database/` | Domain and logical data design: [domain-and-data-design.md](docs/database/domain-and-data-design.md) |
| `docs/api/` | Interface design: [interface-design.md](docs/api/interface-design.md) |
| `docs/security/` | Security and operations: [security-and-operations.md](docs/security/security-and-operations.md) |
| `docs/planning/` | The M1 implementation plan: [m1-implementation-plan.md](docs/planning/m1-implementation-plan.md) |
| `backend/` | The Rust backend: one package, with its tests |
| `frontend/` | The frontend: one Vite, React and TypeScript project, with its tests. Its packages and its build output are not committed |
| `db/` | The dbmate migrations, and the generated schema snapshot |
| `dev/` | Local development: the database container, the roles, the seed data and the script behind the `make` commands |
| `Makefile` | The local commands: `db-up`, `db-down`, `migrate`, `prepare`, `seed`, `run`, `check` |
| `tasks/` | Task specifications for Codex, one file each. M1-01, M1-02, M1-18, M1-03, M1-04, M1-19, M1-05, M1-25, M1-26, M1-06, M1-23, M1-22, M1-07, M1-08, M1-09 and M1-27 are completed. The rest are drafts awaiting approval, including M1-20 and M1-21, added on 2026-12-27, and M1-22 and M1-24, added on 2026-12-28 |
| `reviews/` | Requirements review records |
| `.claude/agents/` | Claude Code subagents |
| `.claude/skills/` | Claude Code skills |

## Claude Code skills

Type the command in a Claude Code session opened in this folder. All five run only when you invoke them.

| Command | Use it to |
|---|---|
| `/product-discovery` | Run structured product discovery with the founder |
| `/requirements-review` | Review requirements for gaps, conflicts and excess scope |
| `/architecture-review` | Challenge an architecture or technical design |
| `/create-adr` | Record a significant architectural decision |
| `/handoff` | Summarize the project state in the conversation. `/handoff update` also updates HANDOFF.md |

## Claude Code subagents

Both are read-only (Read, Grep, Glob) and are normally run by the review skills.

| Subagent | Role |
|---|---|
| `requirements-analyst` | Independent review of requirements and business workflows |
| `architecture-reviewer` | Independent challenge of technical designs |
