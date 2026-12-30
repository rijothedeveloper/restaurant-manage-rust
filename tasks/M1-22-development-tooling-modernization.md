# M1-22: Development tooling modernization

Status: Draft. Not authorized for implementation. Created on 2026-12-28, by the owner's decision to replace `dev/local.sh` with Cargo xtask. Independently reviewed that day, and corrected. The owner then accepted its architecture, its place in the sequence and its planning estimates, settled decisions D1 to D9, and added five requirements. That acceptance is not approval for implementation. Its formal pre-implementation review runs after M1-06 is merged. **Amended on 2026-12-28, when the owner split M1-06:** the task now follows M1-23, its review runs after M1-23 is merged, and it carries the settings-file rule the owner decided for M1-06's link key. **On 2026-12-29, when M1-25 closed, the owner recorded subjects for an architecture reassessment at that review,** with some smaller points: "For the pre-implementation review", near the end, lists them. Nothing is approved or changed by it. **Later that day the owner had the architecture reassessed early, and decided to keep the local architecture as M1-25 built it.** The same section has the decisions. Cargo xtask, the two crates, unsafe code and the Node launcher are no longer assumed, and the scope is settled at the formal review.

| | |
|---|---|
| Depends on | M1-06 and M1-23, completed. By the owner's sequence of 2026-12-28, as revised that day when M1-06 was split, it runs after M1-23 and before M1-07. It builds on M1-19, completed and merged, and from 2026-12-28 on M1-25, trusted local HTTPS, which runs before M1-06 |
| Owner's decisions | Decided on 2026-12-28 and recorded below. None is open |
| Checkpoint | None of the plan's. Two stage checks inside the task, under D6 |
| Branch | `task/M1-22-development-tooling-modernization`. Not created |
| Estimate | Accepted by the owner on 2026-12-28, for planning: founder 10 hours, between 8 and 16. Codex 16 to 24 hours of working time, which includes its runtime verification. Review about 5 hours. Codex's and the review's time are not founder hours and are not added |

## Objective

Replace the shell script behind the development commands with a small Rust program, so that the commands are typed and tested, behave the same whichever shell a computer has, and can carry the scheduler's local stand-in that M1-07 adds.

Nothing a developer types changes. Every `make` command stays, with the behaviour, the messages and the guarantees it has today. No application code, route, contract, migration or deployment changes.

## References

- [Development and deployment architecture](../docs/infrastructure/development-and-deployment.md), section 2
- [ADR-0006](../docs/adr/0006-independently-deployable-frontend-and-backend.md), decisions 5 and 8
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 5, "Tools and commands", and section 13, "M1-22 added on 2026-12-28"
- `tasks/M1-19-independent-local-development.md`: its criteria 18 to 36, "Supervision" and "Completion"
- [Security and operations](../docs/security/security-and-operations.md): secrets live in local untracked files, and are never logged
- The merged code: `dev/local.sh`, the `Makefile`, `dev/compose.yaml`, `dev/roles.sql`, `dev/privileges.sql`, `backend/tests/support/copy.rs`, `frontend/vite.config.js`, `frontend/eslint.config.js`, `frontend/.npmrc`, `rust-toolchain.toml`, `.env.example`

## The owner's decisions

Decided on 2026-12-28.

| # | Decision |
|---|---|
| 1 | `dev/local.sh` is replaced by Cargo xtask. The intended outcome is that the script is removed |
| 2 | Every public `make` command is kept, and the `Makefile` becomes a thin entry point. The commands can also be invoked directly |
| 3 | The task runs after M1-06 and before M1-07. M1-07 uses the new tooling and does not bring the script back. **From the split of M1-06 on 2026-12-28, it runs after M1-23** |
| 4 | `make dev-frontend` stays usable with the frontend's own toolchain. It needs no Rust, Cargo, PostgreSQL, Docker, backend, settings file or database credential. `make dev-backend` needs nothing of Node |
| 5 | Every guarantee of M1-19 that applies still holds |
| 6 | No command runner is installed globally. The tooling starts with the Rust toolchain the repository already pins |
| 7 | Development tooling is separate from business logic. The backend does not depend on it, and nothing of it is in a production artifact |
| 8 | A missing tool and an invalid setting are handled with a plain message |
| 9 | Latitude, as for earlier tasks. The acceptance criteria, the scope, the approved dependencies, the feasibility checks and the stop conditions are fixed. Rust names, the organisation of the modules and equivalent test techniques are Codex's to choose, and each is reported |

## Decided after the Draft

Decided by the owner on 2026-12-28, on the Draft's recommendations, with D6 refined and D9 decided the other way.

| # | Decision | What it means here |
|---|---|---|
| D1 | The tool is an independent Cargo package, with its own manifest, lock file and build directory | It is not a workspace member. The backend's lock file, build directory and query metadata stay where they are. `cargo xtask` works only from the repository root, as the convention's own documentation says of a package outside a workspace |
| D2 | `signal-hook` and `libc` are approved as development-only dependencies, on condition that check V13 confirms their versions, licences, maintenance, compatibility and the crates they bring | Nothing else may be added. If V13 fails its condition, the work stops and the owner decides |
| D3 | The settings file is read as data and never executed | One `NAME=value` on a line. The name is capital letters, digits and underscores, and does not begin with a digit. The value is the rest of the line, taken literally, and may be empty. Blank lines and lines beginning with `#` are allowed. Every file the repository has generated reads exactly as before. A form that is not supported is refused with a message that gives the line number and what is wrong with its form, and never the line's content: a name given twice, a space or a tab anywhere on the line, a carriage return, and a value holding a quotation mark, an apostrophe, a dollar sign, a backtick or a backslash |
| D4 | `make dev-frontend` is served by a small launcher in `frontend/`, written with Node's standard library only | The `Makefile` starts it directly, behind one guard line: today's whole Node check, with its message. The guard is the only shell that remains |
| D5 | Rust is a prerequisite for the database commands | `make db-up`, `make db-down` and `make migrate` need the pinned toolchain, and the first use compiles the tool |
| D6 | One task, with two internal stages | Each stage ends at a verification checkpoint that passes. This task calls them stage checks A and B, so that they are not taken for the plan's checkpoints A to F, which are the owner's. There is one task branch, one implementation review at the end, one runtime acceptance and one closing pull request. Nothing about it needs a change to the review, verification or closing procedures |
| D7 | Linux is verified in a disposable container on the founder's computer | The report says exactly what was run there. A native Linux run is still required before the checks workflow is adopted, and the owner authorizes it separately |
| D8 | Frontend processes are strictly isolated: the package install, the launcher and Vite | It covers every frontend process the commands start: the install, lint, type check, tests and build under `make check` and `make run`, and the install, the launcher and Vite under `make dev` and `make dev-frontend`. None of them is given a value from the settings file, or any of the three database addresses. Vite receives the path and the home directory and nothing else |
| D9 | All three database addresses are validated, each for its role | See "The database addresses". Database administration stays on the local server whatever the file or the environment says |

**Further requirements, from the owner on 2026-12-28.**

| # | Requirement |
|---|---|
| R1 | **Database safety.** A PostgreSQL client variable inherited from the caller must not be able to redirect a connection. `PGHOSTADDR`, `PGHOST`, `PGPORT`, `PGSERVICE` and `PGSERVICEFILE` are named. Overrides that are authorized today are kept where they are safe. Disposable tests prove that administration cannot reach a database it was not meant for. No real external database is ever used for them |
| R2 | **Cargo and the tests' helper.** The tool is shown to work from the repository root and from the backend's integration tests. The four internal actions are shown under the tests' own concurrency. Starting Cargo from inside the tool cannot deadlock. The tool is not compiled again for each test database. Paths with spaces and a clean checkout both work |
| R3 | **Rust safety.** Safe Rust wherever practical. Unsafe code is as small as it can be, kept in one place, and every unsafe block states the conditions that make it sound. Process-group ownership, signal handling and clean-up are reviewed independently. A safe wrapper is compared, and preferred if it lowers the risk without adding dependencies for their own sake |
| R4 | **Maintainability.** A thin `Makefile`. A small tool with one purpose. No abstraction that the work does not need. Frontend and backend stay independent. No development tooling in a production artifact. The tool has automated tests, and its formatting, lint and tests run in the gate |
| R5 | **Regression protection.** Every applicable guarantee of M1-19 and the whole command interface are kept. The baseline is what `main` holds after M1-05, M1-06 and M1-23. `dev/local.sh` is removed only after equivalence has been shown |
| R6 | **Trusted local HTTPS, added on 2026-12-28.** Everything [M1-25](M1-25-trusted-local-https-and-development-domains.md) gives the script is kept by the tool, and is part of the matrix its first step corrects: the three checks before a serving command starts, which are a key's permissions, a certificate's expiry and a name's addresses; `make certs`; the certificate settings given to the backend and to Vite; and the development program that ends TLS locally, in place of the shipped one, for the three serving commands. The tool automates the checks before starting, which M1-25 shows by hand. The tool never reads the certificate authority's key, never changes the system trust store or the hosts file, and never turns a certificate check off. The frontend's launcher makes the frontend's own checks with no Rust. How the tool reads a certificate's expiry is decided at this task's review |

## What `dev/local.sh` does today

Read from the script as merged at `a3df048`, 216 lines, and the four-line `Makefile`. Step 1 of the work reads it again at the commit the task starts from, because M1-05, M1-06 and M1-23 are merged first. M1-06 changes the script: `make db-up` adds a missing link key to an existing settings file, and `make run` removes a hand-set allowlist. Both are in the matrix the step corrects.

**Common to every command.** It moves to the repository root. It puts Homebrew's PostgreSQL 18 client programs first on the path when they are installed.

**The settings.** `.env` is created only by `make db-up`, only when it does not exist, readable by its owner alone, and never over an existing file. It holds `APP_ENV`, `PGPORT` and three database addresses, each with its own generated password. A developer may add other settings, as `.env.example` lists. Every command but `make dev-frontend` stops with the `make db-up` message when the file is missing. The script then executes the file as shell and exports everything in it.

**The environment rule.** A child receives the caller's environment, with the file's values laid over it, less whatever its command removes. A value in the file replaces the caller's value of the same name. Everything else of the caller's passes through: `DOCKER_HOST`, `COMPOSE_PROJECT_NAME`, `PORT`, `LOG_LEVEL` and the rest. The one exception is Vite under the development commands, which gets the path and the home directory only.

**The setup address.** It is accepted only in the exact form the script generated: the `postgres` user, the loopback address, the file's own port, the `postgres` database. Database administration then names the loopback address and the file's port. The migration and application addresses are not checked by the script.

**A gap in the script, which this task closes.** The script names a host and a port for administration, and leaves every other PostgreSQL client variable of the caller's in place. PostgreSQL's documentation says that when a host and a host address are both set, the address is where the client connects, and that a parameter a program did not give is taken from the environment. So an inherited `PGHOSTADDR`, or a service named by `PGSERVICE`, can send an administrative statement to another server. The backend's database library reads the same variables for whatever its address leaves out.

### Migration matrix

"Caller's environment" means whatever the person's shell exported. "The three" are `SETUP_DATABASE_URL`, `MIGRATION_DATABASE_URL` and `DATABASE_URL`. The "Environment" column lists what a command changes in the rule above.

| Command | Behaviour today | Environment | Needs | Side effects | On failure | Security | Replacement | Shown by |
|---|---|---|---|---|---|---|---|---|
| `make db-up` | Writes `.env` if absent. Starts the container and waits until it is healthy. Creates the three roles and the working database if absent. Applies the database-level privileges | Reads `PGPORT` from the caller, default 5432, digits only, when it writes the file | Docker with Compose, `psql` | A container, a volume and a network, kept. `.env` | The step's own message. Role setup prints only "Role setup failed". A `PGPORT` that is not digits fails with no message | Passwords from the system's random source. They reach `psql` and Docker in the environment, never in an argument. The role script's errors are hidden, because they could repeat a password | `cargo xtask db-up` | V8, criteria 10 to 13 |
| `make db-down` | Stops the container | The rule | Docker | The container is stopped. The volume and its data are kept | Docker's message | Never removes a volume | `cargo xtask db-down` | V8, criterion 12 |
| `make migrate` | Applies migrations to the working database in strict mode and rewrites `db/schema.sql`. With no migration file it says so, on the output stream, and succeeds | The migration address is named to dbmate and never passed as an argument | dbmate, `pg_dump` | The working database, `db/schema.sql` | dbmate's message | As above | `cargo xtask migrate` | V8, criterion 14 |
| `make prepare` | Rewrites the query metadata, for every target | The setup and migration addresses are removed | Cargo, `sqlx-cli` | `backend/.sqlx/` | The tool's message | The build never holds the setup or migration credential | `cargo xtask prepare` | V8, criterion 15 |
| `make seed` | Loads the demonstration data. A second run changes nothing | The setup and application addresses are removed | Cargo | Rows in the working database | The program's message | The seed never holds the setup or application credential | `cargo xtask seed` | V8, criterion 16 |
| `make check` | The Node check. A probe of the database, with the `make db-up` message when it does not answer. Then: remove test databases left behind, rebuild the template database, migrate it without writing the snapshot, formatting, lint with warnings as errors, the query check, the backend tests, the snapshot comparison, and in `frontend/` a clean install, lint, type check, tests and build | The template's addresses replace the working ones. The setup address is removed before anything is compiled or tested. The three and `FRONTEND_DIR` are removed before the frontend steps | Everything | The template and test databases, the build directories, `frontend/node_modules`, `frontend/dist`. Never the working database, the snapshot or the metadata | The first failing step stops the command with that step's status. Temporary files are removed | The tests hold no setup credential | `cargo xtask check`, which also checks the tool itself | V7, V8, V12, criteria 17 to 22 |
| `make run` | Installs the frontend's packages when needed, builds the frontend, and runs the backend, which serves the built page | The three and `FRONTEND_DIR` are removed for the frontend steps. The backend loses the setup and migration addresses, and keeps the caller's `PORT`, `FRONTEND_DIR` and other settings | Node, Cargo | `frontend/dist`, `frontend/node_modules` | The step's own message | No allowlist is set. A hand-set one is M1-19's deferred finding O2 | `cargo xtask run` | Criteria 23, 24 |
| `make dev-backend` | Runs the backend as an API only | Sets the allowlist to `http://127.0.0.1:5173`, the port to 8080 and `FRONTEND_DIR` to a place that holds no file, whatever the caller or the file set. The setup and migration addresses are removed | Cargo | None beyond the build | The backend's own message | As M1-19 | `cargo xtask dev-backend` | V4, criterion 28 |
| `make dev-frontend` | The Node check. Installs packages when missing or older than the lock file. Starts Vite | Reads no settings file. The three are removed for the install. Vite is given only the path and the home directory | Node with npm | `frontend/node_modules` | The Node message, or npm's or Vite's own | No credential reaches npm or Vite | The launcher in `frontend/`, started by the `Makefile` | V3, V9, criteria 25 to 27 |
| `make dev` | The Node check, the settings check, the install, then both servers, supervised | As the two above | Both | As the two above | "Backend ended." or "Frontend ended.", and a failing status | Only its own process groups are signalled. No port is probed | `cargo xtask dev` | V5, V6, criteria 29 to 37 |
| `copy`, `drop`, `disable`, `enable` with a database name | Internal. Called by the integration tests, through `backend/tests/support/copy.rs`, once or more for every test that needs a database | Reads the settings itself. The tests' own environment holds no setup credential | `psql` | Creates, removes, closes or reopens one test database | A failing status. `disable` prints one line on the output stream for each session it ended, and the tests check those lines | The name must match `ls_test_` and 32 hexadecimal digits, or nothing is done | The same four actions in the tool, with the same check and the same output | V8, criteria 19, 20, 44 |
| Anything else | A failing status and no message | | | | | | The same, with a one-line usage message added | Criterion 9 |

**Where each child runs.** Docker, `psql` and dbmate at the repository root. Cargo's commands for the backend in `backend/`. npm, Node and Vite in `frontend/`.

### Behaviour nobody wrote down, which must be kept

1. `PGPORT` and `COMPOSE_PROJECT_NAME`, taken from the caller's environment, give a second, isolated database beside the working one. Every runtime verification so far has relied on it.
2. The environment rule above, the directories above, and Homebrew's client programs first on the path.
3. The setup address's exact form, and database administration that always connects to the loopback address and the file's port.
4. The compiler and the tests are never given the setup credential. `make prepare` and `make run` never hold the migration credential, and `make seed` never holds the application credential.
5. `make check` installs the frontend's packages from nothing every time. `make run` and the development commands install only when needed. The script tests "needed" in two slightly different ways, and one rule replaces both: Vite is absent, the record of the last install is absent, or the lock file is newer than that record.
6. Vite is started with Node directly, with no npm script between them.
7. Builds use the committed query metadata, except `make prepare` and the query check, which ask the database.
8. Every Cargo command that resolves dependencies is given `--locked`. The formatting check takes no such option.
9. A signal sent to `make run` or `make dev-backend` stops the backend, and the command's status is the backend's. Today that is so because the script becomes the backend process. M1-07 will keep a process beside the backend, so the outcome is what is kept, and not the means.
10. `make dev` always ends with a failing status, after Ctrl+C included. Once it has begun stopping, further signals are ignored until it has finished.
11. A signal that arrives while the packages are being installed stops the installer too. It runs in a process group of its own.
12. Each message stays on the stream it uses today. Most are on the error stream. "No migrations. Nothing to apply." and `disable`'s lines are on the output stream.
13. The snapshot comparison leaves out the two version lines only where they appear before the snapshot's first `SET` line.

## Scope

### The package

- **A new package, `xtask/`,** following the Cargo xtask convention: a Rust program, built and run by Cargo, that holds the development commands. Under D1 it is independent of `backend/`: its own `Cargo.toml`, its own committed `Cargo.lock`, its own build directory, which Git ignores, and no path or workspace link in either direction.
- **One alias,** in a new `.cargo/config.toml` at the repository root, so that `cargo xtask <command>` runs it. The alias carries `--locked`, and `--quiet` so that Cargo adds no line of its own to a command's output. The file holds the alias and nothing else, so it changes nothing about how the backend is built.
- **The pinned toolchain** in `rust-toolchain.toml` builds it. No other tool is installed.
- **It finds the repository from where it was built,** so it does not depend on the directory it is started in.
- **Its size follows its work.** A handful of modules at most: the settings, the database commands, the gate, and supervision. No task engine, plugin system, configuration language or generic process framework.
- **It starts other programs with an explicit list of arguments, and never through a shell.** No command line is ever assembled from text.

### The commands

| `make` | Runs |
|---|---|
| `db-up`, `db-down`, `migrate`, `prepare`, `seed`, `check`, `run`, `dev`, `dev-backend` | `cargo xtask` with the same name |
| `dev-frontend` | The launcher in `frontend/`, with no Cargo |

Each does what the matrix says it does today, in the same order, with the same messages on the same streams, the same files written and the same failing or passing status.

**The permitted differences,** and there are no others:

1. `make check` also formats, lints and tests the tool itself.
2. An unknown command prints one line of usage.
3. A missing tool gives a plain message that names it, where the shell gives its own error today (decision 8).
4. A `PGPORT` that is not digits gives a plain message, where the script fails silently today (decision 8).
5. A snapshot that differs is reported in the tool's own words, which name `db/schema.sql`, where the script prints the comparison program's.
6. Under D3, a settings file that is not in the stated form is refused.
7. Under D8, no frontend process receives a value from the settings file, under `make check`, `make run`, `make dev` or `make dev-frontend`. Today the file's values other than the three addresses and `FRONTEND_DIR` reach npm under the first three.
8. Under D9, any of the three addresses, or `PGPORT`, that is missing or not in its generated form is refused by name. The script checks only the setup address, and more loosely.
9. Under R1, a process that can open a database connection no longer receives the caller's PostgreSQL client variables.

### The frontend's launcher

- A single file under `frontend/`, using only what Node ships. No package is added, `frontend/package-lock.json` does not change, and the file passes the existing lint with `frontend/eslint.config.js` unchanged.
- It has two steps, which can be run separately: install the packages when needed, and start Vite on `127.0.0.1:5173` with the settings M1-19 fixed. It passes Vite no option that changes those settings.
- `make dev-frontend` runs both. `make dev` runs the install step first, alone, and starts Vite only afterwards, beside the backend. There is one way to start Vite.
- **Strict isolation (D8).** Under `make dev-frontend`, `make` starts the launcher with the caller's environment, and the launcher passes none of the three addresses to anything it starts. Under `make dev`, the tool starts the launcher with the caller's environment less the three addresses, and never a value that came from the settings file. In both, Vite is given the path and the home directory and nothing else.
- Whether the launcher runs Vite inside its own process or as a child is Codex's choice. Either way, stopping the launcher stops Vite.

### Supervision, for `make dev`

Unchanged in what it promises, and now written in Rust.

| Event | What happens |
|---|---|
| Before anything starts | The Node check, the settings check and the package install all finish. A failure there starts nothing, and the failing step's own message is shown |
| A signal during the package install | The installer, which has a process group of its own, is stopped, and nothing else is started |
| Starting | Both servers are started, each in a process group of its own, with no input. Neither waits for the other. Their output goes to the terminal as they write it |
| Either fails to start, fails to compile, or ends for any reason | The other is stopped. One line says which ended: "Backend ended." or "Frontend ended.". The status is a failure |
| Ctrl+C, a termination signal, or the terminal closing | Both are stopped. The status is a failure, as today |
| A signal that arrives while a server is being started | Is acted on as soon as that server's process group is known. Nothing started is left behind |
| A second signal while stopping | Is ignored. Stopping always finishes |
| Stopping | A termination signal to each group the command started, then a kill for whatever is left. It is complete within 5 seconds, for every process the command started and all their descendants |
| A port already held by another program | The server that cannot listen fails with its own message, and the rule for a failed server applies. The other program is never signalled. No port is tested beforehand |
| The tool itself is killed outright | Its children survive. This is so today, and cannot be prevented from inside the tool |

### The database, and what must stay safe

- The container, the volume and the working database are never removed, reset or recreated by any command. `make db-down` stops the container and keeps everything. No existing line of a settings file is ever changed, moved or removed. **One addition is made, by the owner's decision of 2026-12-28 for M1-06:** `make db-up` adds a missing generated `PRIVATE_LINK_KEY` as a new last line, from the system's random source. A key that is present is never replaced, rotated or regenerated, whether it is valid or not: an invalid key, a key on two lines, and a file that others can read each stop the command with a plain message that holds no secret, and change nothing. The exact rules are M1-06's, under "The link key, and the settings file".
- The compose project's isolation, the three roles, the database-level privileges, dbmate's strict mode, the snapshot comparison, the query check, the seed's repeatability, and the test databases' naming and removal are all as they are.
- A password or a database address is never in an argument, a log line, a message or a diagnostic. It travels to a child only in that child's environment.
- Each child's environment follows the rule and the matrix, and is no wider than today's. The frontend's processes get no database setting of any kind.
- A path with a space in it works everywhere. The repository's own path has two.
- A missing tool, a missing settings file and an invalid setting each stop the command with a plain message that names what is wrong and holds no secret.

### The database addresses

Decision D9. Whenever the settings file is read, which is every command but `make dev-frontend`, all three addresses must be exactly what `make db-up` writes:

| Address | Role | Must be |
|---|---|---|
| `SETUP_DATABASE_URL` | Creates roles and databases. Used by the tool alone | `postgres://postgres:<password>@127.0.0.1:<port>/postgres?sslmode=disable` |
| `MIGRATION_DATABASE_URL` | Migrations and the seed | `postgres://ls_migrate:<password>@127.0.0.1:<port>/logicshades_dev?sslmode=disable` |
| `DATABASE_URL` | The application, the query tool and the tests | `postgres://ls_app:<password>@127.0.0.1:<port>/logicshades_dev?sslmode=disable` |

- `<port>` is the file's own `PGPORT`, a whole number from 1 to 65535. `<password>` is one or more characters, none of them `@`, `:` or `/`.
- A file that lacks one of the three, or holds one in another form, stops the command with a message that names the setting and never its value.
- For the gate, the tool forms the template database's two addresses itself, from the validated parts. It never edits an address as text.

### Where a connection may go

Requirement R1.

- **Administration is local, always.** Every administrative connection is given its host, its address, its port, its user and its database as connection parameters: the loopback address and the settings file's port. None of these is ever taken from an address in the file, and none is passed through the environment.
- **No inherited client variable reaches a database client.** Every process that can open a database connection is started with no PostgreSQL client variable but one the tool set for it. That covers `psql`, dbmate and the dump program it starts, Cargo's commands for the backend, the query tool, the seed, the backend and its tests. Every name that begins with `PG` is removed for them, whether it came from the caller or from the settings file. The exceptions are two: `PGPASSWORD`, where the tool sets it for `psql`; and `PGPORT` for Docker Compose, which opens no connection and whose file needs it.
- **No service file applies.** No connection names a service, and the variables that select one are removed.
- **dbmate reads no settings file of its own.** By default it loads `.env` from the directory it runs in, which would put the file's names back. It is told not to, and takes its settings from the tool alone. Check V15 confirms how.
- **What is kept, because it is safe.** The caller's `PGPORT` still chooses the port when `make db-up` writes a new settings file. `COMPOSE_PROJECT_NAME` still chooses the compose project. `PORT`, `LOG_LEVEL`, `FRONTEND_DIR` and the backend's other settings still reach the backend as today.
- **Proved with stand-ins.** The tests use a listener, or a second disposable container, on another loopback port. Nothing outside the computer is ever contacted.

### Unsafe code

Requirement R3.

- The tool is safe Rust, except for the system calls that supervision needs and the standard library does not offer.
- Unsafe code is denied across the package and allowed in one small module only. Every unsafe block there has a written note of the conditions that make it sound, and the lint that requires such a note is on, with warnings as errors.
- **The condition that matters most is ownership.** A number that belonged to a child which has ended and been collected may by then belong to another program. So a process group is signalled only before the tool has collected its leader, and the leader is collected after the last signal to its group. Learning that a server has ended must therefore not collect it. The note for the signalling call states how the tool keeps to this.
- Check V13 compares the approved pair with one safe wrapper for the same call. If the wrapper would leave the tool with no unsafe code at a small cost in crates, Codex reports it and the owner decides before any code is written. Without that decision the approved pair stands.
- The implementation review examines process-group ownership, signal handling and clean-up by name, and gives each its own conclusion.

### The tests' helper

The integration tests keep their four internal actions. They start the built tool directly, at a path the gate gives them in one variable that holds no secret, and never through Cargo: a Cargo start for each test database would compile-check the tool again for every test, and queue the tests on Cargo's lock. The tests run many at a time, so the four actions must be correct when several run at once. The gate is itself a program that Cargo started, and it starts Cargo for the backend's tests: no step may wait on a lock that a step above it holds. The tests' own environment still holds no setup credential. An equivalent arrangement is Codex's to choose, within criteria 19, 20 and 44.

### Platforms

- **macOS and Linux.** Windows is out of scope.
- The tool uses no Bash feature, no shell, and no option that only GNU's or only BSD's programs take.
- **Linux is claimed only where it was run.** Under D7 that is a disposable container on the founder's computer, started with an init process so that a left-behind process is seen as one. A real runner stays pending, and so does the checks workflow, which this task does not touch.
- The gate is one command, `cargo xtask check`, so a later workflow calls what a developer calls.

### How the work is ordered

One task, in two internal stages (D6). A stage check is the stage's passing verification checkpoint: Codex's own record that the gate passes and that the commands moved so far match the reference. It is evidence in Codex's report. It is not a separate review, acceptance or pull request: the implementation review, the runtime verification and the closing pull request each happen once, for the whole task.

1. Read the script again at the starting commit and correct the matrix if M1-05, M1-06 or M1-23 changed it. Record what every command does today, in a disposable copy with its own database, as the reference for comparison: output by stream, status, files written, and the names of the variables each child receives.
2. Add the package and the alias. Nothing uses them yet.
3. **Stage A.** Move the database commands, then migration, preparation and seed, then the gate and `make run`, and the tests' helper. The `Makefile` sends those commands to the tool. The three development commands still use the script. **Stage check A:** `make check` passes, and each moved command matches the reference.
4. **Stage B.** Add the launcher and supervision. Move the three development commands. **Stage check B:** `make check` passes, and every command matches the reference. Only then is `dev/local.sh` removed, with every remaining reference to it outside completed tasks' records.
5. Verify from a clean checkout, with no tool compiled beforehand.

**Stop and report,** leaving the script in place, if: a command cannot be made equivalent within the permitted differences; supervision cannot meet the five seconds on a platform; a third crate would be needed; V13's condition on the two crates is not met; the backend's manifest, lock file or query metadata would have to change; or an existing test or assertion would have to change beyond the one function named below.

**Rolling back** is a revert of this task's commits. Nothing it does changes a database, a migration or a settings file's contents, so a revert restores the script and every command as it was. That holds until M1-07 builds on the tool. After that, going back to the script would mean writing M1-07's local stand-in again.

## Files this task may change

| File | Change |
|---|---|
| `xtask/`, with its `Cargo.toml`, `Cargo.lock`, sources and tests | New. The tool |
| `.cargo/config.toml` | New. The one alias |
| `.gitignore` | One line, for the tool's build directory |
| `Makefile` | The thin entry point, with the one guard line |
| A launcher file under `frontend/`, outside `src/` | New. Decision D4 |
| A test file for the launcher under `frontend/tests/`, if Codex tests it there | New |
| `backend/tests/support/copy.rs` | Only the function that starts the helper. Its checks of the result do not change |
| `dev/local.sh` | Removed, after stage check B |
| SQL files under `dev/` | New files only, and only for statements the script holds inline today. `roles.sql`, `privileges.sql` and `compose.yaml` do not change |

Nothing else. In particular: no file under `backend/src/`, no other test or support file, `backend/Cargo.toml`, `backend/Cargo.lock`, `backend/.sqlx/`, `db/`, `frontend/package.json`, `frontend/package-lock.json`, `frontend/vite.config.js`, `frontend/eslint.config.js`, `frontend/src/`, `.env.example`, and no workflow. `README.md` and the design documents are updated by Claude Code from Codex's report.

## Out of scope

- Any change to routing, the cross-origin policy, authentication, an API contract, a migration, the schema or the deployment design.
- The scheduler's local stand-in, background workers and anything else of M1-07.
- Process Compose, Just, or any other runner. See "Alternatives".
- Activating, changing, committing or running the checks workflow.
- Windows.
- A restart of the backend when its source changes, a readiness wait, and any test of a port beforehand, as in M1-19.

## Alternatives

Cargo xtask is the owner's choice. This records what each alternative would and would not give, and what the choice needs beside it.

| Option | What it offers | Why it is not the answer here |
|---|---|---|
| The POSIX shell script, as today | No build step, nothing to install | Supervision depends on the shell's job control, which differs between shells and without a terminal, and is the reason Linux is unverified. The settings file is executed. Little of it can be unit-tested |
| Cargo xtask | Rust, which the project already needs. Types, tests, one behaviour on both platforms, and the same gate for a later workflow | It cannot serve `make dev-frontend`, which must not need Rust: hence the launcher. The database commands gain a Rust requirement and a first compile. Outside a workspace it runs only from the repository root |
| Just | Readable recipes | Another program for every developer and runner to install, and its recipes are still shell |
| Process Compose | Starts and supervises several processes from a file | Another installed program. M1's background work runs inside the backend (ADR-0003), so there is no second long-lived process to supervise beyond the two this task already handles. It is worth reconsidering if a later milestone adds a separately run worker, and only with the owner's approval |
| Docker Compose for everything | One command for all processes | It is already used for PostgreSQL alone. Running Vite and Cargo in containers changes the development experience, slows file watching on macOS, and contradicts the loopback design of M1-19 |

**Crates considered for D2.**

| Need | Recommended | Considered | Why |
|---|---|---|---|
| Receiving Ctrl+C, a termination signal and a hang-up | `signal-hook` | `ctrlc` with its termination feature; `nix`; a handler written by hand on `libc` | `signal-hook` sets a flag from a handler that is safe to run, and covers the three signals. `ctrlc` runs a callback on a thread and brings `nix` with it. A hand-written handler is unsafe code the project would own |
| Signalling a process group | `libc` | `nix`; `rustix`; running the system's `kill` program | One call. `libc` is already what `signal-hook` uses. `nix` and `rustix` are larger than the need. A `kill` child process works but adds a process and a failure path at exactly the moment of stopping |
| Reading arguments, the settings, random bytes, temporary directories, comparing files | The standard library | `clap`, `dotenvy`, `rand`, `tempfile` | Ten commands, a short settings file, 24 random bytes and one temporary directory need no crate |

## Acceptance criteria

**Isolation of the tool**

1. `xtask/` builds and passes its own formatting, lint with warnings as errors, and tests, with `--locked`, from a clean checkout with no build directory.
2. `backend/Cargo.toml`, `backend/Cargo.lock` and `backend/.sqlx/` are byte for byte what they were, and the backend's dependency tree is unchanged. The backend builds and runs with `xtask/` and `.cargo/` absent.
3. The tool depends on the approved crates and nothing else, and no approved crate appears in the backend's tree because of this task.
4. Nothing of the tool is in the built frontend, and nothing of the frontend's packages is needed to build the tool or the backend.
5. No shell is started by the tool, and no command line is built from text. The one shell line in the repository's tooling is the guard in the `Makefile`.

**The commands**

6. Every public command of the matrix is available through `make`, and all but `dev-frontend` through `cargo xtask` from the repository root.
7. For each command, in a disposable copy with its own database: the files written, the status, and each message with its stream equal the reference recorded from the script. The only differences are the nine permitted ones, and the report lists each where it occurs.
8. For each command, the names of the variables each child receives equal the reference, less the names D8 and R1 remove. Shown with made-up values in the caller's environment and in a settings file, including a name in both. No real value is printed.
9. An unknown command fails with one line of usage.

**The database**

10. `make db-up` with no settings file writes one, readable by its owner alone, in the form the script writes at the starting commit, the link key included. With a file present, every byte it held is unchanged afterwards. A missing link key is added as one new last line, and a second run adds nothing. A valid key is left alone. An invalid key, a key on two lines, and a file that others can read each stop the command and change nothing.
11. `make db-up` twice in a row succeeds and changes nothing the second time.
12. No command removes a container, a volume or the working database. After every command of the matrix has been run against an isolated project, the developer's own project, volume and data are untouched.
13. A setup address that is not in the generated form stops every command but `make dev-frontend`, with the existing message.
14. `make migrate` applied twice changes nothing the second time, and with no migration file it succeeds with the existing message.
15. `make prepare` leaves `backend/.sqlx/` byte for byte unchanged on unchanged source.
16. `make seed` twice reports the second run as unchanged.

**The gate**

17. `make check` runs every step of the matrix, in order, and the tool's own checks. With the database stopped it gives the `make db-up` message and runs nothing. A failure of any single step fails the command with a failing status, and no later step hides it.
18. With a query whose metadata is stale, with a snapshot that differs from the migrations, and with a frontend lint error, `make check` fails each time at that step.
19. The integration tests still reach the four internal actions, with the name check and `disable`'s output unchanged, and their own environment still holds no setup credential.
20. The backend tests' elapsed time in the gate is within a quarter of its time before this task, measured on the same machine.
21. `make check` leaves `db/schema.sql` and `backend/.sqlx/` unchanged, leaves no test database behind after a pass, and removes those left by a run that was killed.
22. Every backend and frontend test that passes on `main` when the task starts is present by name and passes, with no assertion changed. The count is whatever `main` holds then: 112 and 59 after M1-05, 118 and 60 after M1-25, 127 and 60 after M1-26, 147 and 60 after M1-06, and more after M1-23. The feasibility report records it.

**The built site**

23. `make run` builds the frontend and serves it on one origin, with the three seeded pages loading with no console message and both security headers at their exact values, as M1-04 and M1-19 accepted. A signal to `make run` stops the backend.
24. Two builds of the frontend from a clean install give the same file names and checksums, with neither `5173` nor `8080` in them.

**The frontend alone**

25. With no Rust or Cargo on the path, no settings file, no Docker command, no reachable Docker or database, and no backend, `make dev-frontend` starts and serves the page, which shows "cannot reach". When the backend is then started, "Try again" shows the restaurant.
26. No frontend process holds any of the three addresses, or anything else from the settings file: the install step and Vite under `make dev-frontend`; the launcher, the install step and Vite under `make dev`; and the install, lint, type check, tests and build under `make run` and `make check`. Vite holds the path and the home directory only.
27. With Node missing, or of another major version, `make dev-frontend`, `make dev` and `make check` give the existing message naming that command, and start nothing.

**The backend alone**

28. With Node absent from the path, and with and without an older built page, `make dev-backend` starts the API on `127.0.0.1:8080`. `/health` and the API routes answer, and a page and a file are 404. A signal to `make dev-backend` stops the backend.

**Supervision**

29. With `make dev` running, a real browser at `http://127.0.0.1:5173/o/all-hours` shows the restaurant, with its two reads going to port 8080, and a source change appears without a reload.
30. After Ctrl+C, and after a termination signal, nothing the command started is running and nothing listens on 5173 or 8080, within 5 seconds.
31. If either server fails to start, fails to compile, or is ended from outside, the other is stopped within 5 seconds, the command fails, the failed server's own message is on the screen, and one line names which ended.
32. A child that ignores a termination signal, and a child that started a child of its own, are both gone within 5 seconds.
33. With another program holding 5173, and separately 8080, the command fails as criterion 31 says, and that program is still running and listening.
34. An interrupt, and separately a termination signal sent to the tool alone, each sent during the package install and during start-up, leave nothing behind. A second signal sent while stopping changes nothing.
35. Ten cycles in a row of starting, loading the page and stopping each leave nothing behind.
36. `make check` run while `make dev` is active passes, and afterwards the page still renders, an edit still appears, and both servers are the same processes as before.
37. Both servers listen on the loopback address only, and the Vite server grants no origin anything.

**The script's removal**

38. `dev/local.sh` is gone, and nothing in the repository starts it or names it, outside the records of completed tasks and reviews.
39. From a clean checkout with no compiled tool, `make db-up`, `make migrate`, `make seed` and `make check` pass, and `make dev` and `make run` serve the page.

**Database destinations**

40. Each of the three addresses is refused, on every command but `make dev-frontend`, when its user, its host, its port, its database or its form is not the generated one, and when it is missing. So is a `PGPORT` that is missing or out of range. The message names the setting and never its value. A settings file outside D3's form is refused with its line number and never its content. Every settings file that `make db-up` has written is accepted.
41. With `PGHOSTADDR`, `PGHOST`, `PGPORT`, and `PGSERVICE` with `PGSERVICEFILE`, each set in the caller's environment to point at a stand-in listener, every command that touches a database either reaches the intended local server or stops. The stand-in is on another loopback address at the same port, or on another port, whichever the variable can express. It receives no connection, from administration, from dbmate and its dump, from the query tool, from the seed, from the backend or from the tests. With `PGDATABASE` and `PGUSER` set, the user and the database that the local server reports are the intended ones. The same holds with those names in the settings file.
42. An administrative connection is given its host, address, port, user and database as connection parameters, never through the environment, and no process that can open a database connection receives a name beginning with `PG` that the tool did not set. dbmate reads no settings file of its own.

**The tests' helper and Cargo**

43. `cargo xtask` runs from the repository root, and the integration tests reach the helper from `backend/`, in a path with spaces and from a clean checkout.
44. The four internal actions are correct when many tests run at once: across ten runs of the backend's tests at their usual concurrency, no action fails, no test database is left behind, and no two tests are given the same database. The tool is not compiled or checked by Cargo for each action. No step of the gate waits on a lock held by a step above it.

**Unsafe code**

45. Unsafe code appears in at most one module of the tool and nowhere else in the package. Every unsafe block has its written note, and the gate fails when a block has none or when unsafe code is added elsewhere. No signal is sent to a process group after its leader has been collected.

**Stages**

46. Stage checks A and B are each recorded in the report with the gate's output and the comparison with the reference, and the script was removed only after stage check B.

**Platforms**

47. Everything above holds on macOS.
48. Under D7, in a Linux container: criterion 1, the tool's supervision tests, criteria 30 to 34 with stand-in servers, criterion 45, and the launcher's criteria 26 and 27. The report says which criteria were not run on Linux, and why, and that a native Linux run is still required before the checks workflow is adopted.

## Failure scenarios

1. **A step of the gate fails and the gate reports success.** Criterion 17.
2. **A server ends and the other is left running,** or the command reports success. Criterion 31.
3. **A process is left behind** after an interrupt, a signal, a failed install, a failed start or a failed compile. Criteria 30 to 35.
4. **A program that happens to hold a port is stopped.** Criterion 33.
5. **A database credential reaches npm, Vite, a test program, a log or an argument.** Criteria 8, 19 and 26.
6. **The working database, its volume or an existing settings file is altered.** Criteria 10 and 12.
7. **The settings file is malformed, missing or names another server.** A plain message, no secret, nothing started, and nothing administered anywhere but the local server. Criteria 13, 25 and 40, and fault 15.
8. **A tool is missing:** Docker, `psql`, dbmate, `sqlx-cli`, Node or Cargo. A plain message naming it.
9. **The repository is in a path with spaces.** Criterion 39 is run in one.
10. **Frontend work needs Rust, or backend work needs Node.** Criteria 25 and 28.
11. **The tool is rebuilt while it is running,** by `make check` beside `make dev`. Criterion 36.
12. **A variable left in the developer's shell points a database client somewhere else.** Nothing reaches it. Criteria 41 and 42.
13. **Two tests ask for a database at the same moment,** or the gate waits on itself. Criterion 44.

## Feasibility checks

Codex runs these before implementing, in disposable copies with their own database, and removes them afterwards. A check that meets its stop condition stops the work and is reported. V5 and V6 are run together, as are V1, V2 and V13. No check contacts anything outside the computer.

| # | Assumption | Minimum experiment | Expected | Evidence | Stop if |
|---|---|---|---|---|---|
| V1 | An independent package and one alias leave the backend alone | An empty tool and the alias. Run `cargo xtask` from the root and from `backend/`. Build the backend before and after | It runs from the root, with no line added by Cargo. The backend's build is not repeated, and its lock file and tree are unchanged | The commands' output, and checksums of the backend's manifest, lock file and metadata | The backend is rebuilt or its files change. A failure from `backend/` is expected, and is recorded |
| V2 | The backend needs nothing of the tool | Build and run the backend in a copy with `xtask/` and `.cargo/` removed | It builds and answers `/health` | The output | It does not build |
| V3 | A Node launcher can start Vite with no Rust, and passes the lint as it is | A copy with no Cargo on the path, no settings file, no Docker command, an unusable Docker address and outbound connections refused. Then the frontend's lint | The page loads and shows "cannot reach". The lint passes with its configuration unchanged | The process list, the page, the path used and the lint's output | Rust, a database or a settings file is needed, or the lint's configuration would have to change |
| V4 | The backend command needs nothing of Node | Run it with Node absent from the path, with and without an older built page | The API answers. A page and a file are 404 | The answers | Node is needed |
| V5 | Supervision with process groups meets five seconds on macOS and, under D7, in a Linux container, and never signals a group it no longer owns | A prototype that starts two stand-in children, one of which ignores a termination signal and one of which starts a child. Include a leader killed from outside whose child survives it | Everything is gone within 5 seconds after an interrupt, a termination signal and a child's failure, the surviving child included. No group is signalled after its leader is collected | Timings and process lists, ten runs each, and the order of collecting and signalling | A process survives, five seconds is exceeded, or the ownership rule cannot be kept with the approved crates |
| V6 | A signal sent to `make` reaches the tool, and Cargo does not stay between them | Send an interrupt to the foreground group, and a termination signal to `make` alone. List the processes while it runs | The tool is `make`'s direct child, and both signals stop everything | The process list and the timings | Cargo remains as a parent and does not pass the signal on. The named fallback is then tried: the `Makefile` builds the tool and starts its program directly. If that also fails, stop |
| V7 | The gate can run beside the development servers | With the prototype of `make dev` running, run the gate, including a clean install of the frontend's packages and a rebuild of the tool | The gate passes. Neither server is restarted, and the page still loads | Process identifiers before and after, and the gate's output | The gate waits on a lock that the running tool holds, a server dies, or the tool cannot be rebuilt while it runs |
| V8 | The database commands can be driven without a shell, and the helper holds under the tests' concurrency | The tool's `db-up`, `migrate`, `prepare`, `seed` and the four internal actions, against an isolated project. Run the backend's tests ten times at their usual concurrency, from `backend/`, with the helper started directly. Time them with the script and with the helper. Watch for Cargo being started for an action, and for any step waiting on a lock | The same roles, privileges, snapshot, metadata and seed result. No failed action and no database left behind. Cargo is not started for an action. The tests' time is within a quarter | Checksums, catalogue queries, the process list and timings | A result differs, an action fails under concurrency, a step waits on a lock held above it, or the tests slow by more |
| V9 | Each child's environment can be set exactly | Made-up values for the three addresses and a marker, in the caller's environment and in a settings file. Record the names each child of each command sees, with the script and with the prototype | The script's names, less those D8 and R1 remove | The recorded names, never values | A child sees a name the script does not give it |
| V10 | Paths with spaces work | Run V1, V3, V7 and V8 in a directory whose path has spaces | The same results | The outputs | Any command fails on the path |
| V11 | A clean checkout needs nothing built beforehand | An export of the commit, with no build directory. Run `make db-up`, then `make check` | The tool is compiled on first use, and both pass | The output and the time the first compile takes | A step needs something built or installed that the README does not list |
| V12 | Status, messages and their streams pass through `make` and Cargo unchanged | Make each of these fail in turn: the settings check, the Node check, the database probe, a migration, the lint, a test, the frontend build | The same status, message and stream as the script gives, with nothing added by Cargo | A table of status, message and stream, old beside new | A failure is reported as success, or a message is lost, altered or moved to the other stream |
| V13 | The two crates are sound choices, which is the condition on D2 | Resolve them with the pinned toolchain on macOS and in the Linux container. List every crate they bring, with its version and licence, and the last release date of each of the two. Resolve one safe wrapper for signalling a group as well, and list the same for it, with whether the tool would then hold no unsafe code | A short list under permissive licences, building on both systems, with a committed lock file that `--locked` accepts. The comparison with the wrapper is reported for the owner | The two lists | A third direct dependency is needed, a licence is not permissive, either crate is unmaintained, or either does not build on a target system |
| V14 | A Linux container shows what D7 says it shows | Under D7 only. Write down which criteria it can run and which need a real runner, then run the first group, in a container started with an init process | The criteria named in criterion 48 pass. The rest are listed as pending | The container's image, architecture and outputs | A criterion that passes on macOS fails in the container |
| V15 | No inherited client variable can redirect a connection | A stand-in listener on another loopback address at the same port, and one on another port. Set `PGHOSTADDR`, `PGHOST`, `PGPORT`, and `PGSERVICE` with `PGSERVICEFILE`, to point at whichever each can express, one at a time, in the caller's environment and in a settings file. Set `PGDATABASE` and `PGUSER` too. Run each command that touches a database, with the script and with the prototype. Confirm how dbmate is told to read no settings file | With the prototype the listeners receive nothing, each command reaches the local server or stops, and the server reports the intended user and database. What the script does today is recorded beside it | The listeners' logs and the server's report, by variable and by command | A listener receives a connection from the prototype, dbmate cannot be kept from the settings file, or removing the variables breaks a command |

## Required tests

- **The tool, automated, in the gate, needing no database, Docker or Node:** the settings reader, with each accepted and refused form of D3; the check of each of the three addresses, with each way it can be wrong; the explicit host, address, port, user and database of an administrative connection; the removal of every PostgreSQL client variable from a database client's environment; the test database's name check; the snapshot comparison's two ignored lines, before and after the first `SET` line; the decision to install packages; the names each child receives; and supervision with stand-in children, covering every row of its table that needs no real server, and showing that no signal is sent to a group after its leader is collected.
- **The launcher, automated:** the Node check and the environment it gives Vite.
- **The earlier tests,** unchanged: they are the proof that the gate and the helper still work.
- **With a stand-in listener, recorded,** and never an external database: criterion 41, for each variable and each command.
- **By hand, recorded,** in a disposable copy with its own database: each command against its reference, the two stage checks, the browser checks, the port cases, the cycles, the tests' concurrency, and the clean checkout.

## Verification

`make check`, on a freshly migrated database, then each criterion as it describes. The report gives the commands and their real output, the reference comparison for each command, the result of each feasibility check, each equivalent technique used, the count of tests by program including the tool's, the versions of macOS and of the container's system, and what was not run on Linux.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition, each fault below is shown, in a disposable copy with that one change, to fail a named test or check, beside a passing control. None is committed. Nothing destructive is done to a real resource: a stand-in is used.

1. A failed child is ignored: the command keeps running after a server ends.
2. The frontend is not stopped: a process survives the command.
3. The backend is not stopped: a process survives the command.
4. A child that ignores a termination signal is never killed.
5. The signal goes to a process and not to its group: a grandchild survives.
6. A database address is passed to the install step or to Vite.
7. A failed step of the gate returns success.
8. The frontend's lint, type check, tests or build is skipped without a word.
9. The query check is skipped: stale metadata passes.
10. The snapshot comparison is skipped: a differing snapshot passes.
11. The gate is pointed at the working database: its data changes.
12. The program holding a port is signalled.
13. `make dev-frontend` is sent through Cargo: it fails with no Rust.
14. `make dev-backend` checks for Node: it fails with no Node.
15. The settings file is executed, or read loosely: a line outside D3's form is accepted.
16. A password is placed in an argument: it is visible in the process list.
17. The name check on a test database is removed: another database's name is accepted.
18. The check of the setup address is removed, or database administration takes its host from the address: a stand-in server on another port is reached.
19. An existing line of a settings file is changed by `make db-up`. An existing link key is replaced.
20. The setup credential is left in the environment of the backend's tests.
21. `PGHOSTADDR` is left in the environment of an administrative connection: the tool's test of that environment fails. With the connection's own address also taken away, the stand-in listener is reached.
22. The variables that select a service are left in place, with a service file that names the stand-in: the tool's test of that environment fails. With the connection's own address also taken away, the stand-in is reached.
23. A migration address on another port, and an application address with another user, are accepted.
24. The helper is started through Cargo for each test database: Cargo appears in the process list for an action, which criterion 44 forbids.
25. An unsafe block is added with no note, and unsafe code is added outside its module: the gate fails each time.

## Pending after this task

- **A native Linux run, and the checks workflow.** The run is required before the workflow is adopted, and the owner authorizes it separately.
- **The backend itself.** Its database library reads the same client variables for whatever its address leaves out. This task keeps them from the backend when a development command starts it. Whether the backend should refuse them itself, however it is started, is a question for M1-21, where it is first deployed. It is not built here.
- **M1-07** adds the scheduler's local stand-in to the commands that start the backend: `cargo xtask run`, `cargo xtask dev-backend` and `cargo xtask dev`. It adds the generated secret to the settings the tool writes. An existing settings file gains it as the link key does: as a new last line, with no existing line changed.
- **`README.md`** describes the commands that work. It is updated when this task is merged, and not before.

## For the pre-implementation review

Recorded by the owner on 2026-12-29, when M1-25 closed. **Nothing here is approved or decided.** The task stays Draft, the owner's decisions above stand until the owner changes them, no architecture changes, and the implementation sequence is unchanged. The pre-implementation review takes each point up and puts it to the owner.

**Reassessed early, on 2026-12-29.** By a one-time exception to the review sequence, the owner had the architecture reassessed before M1-06 and M1-23, read-only, by Claude Code with the `architecture-reviewer` and the tools' current documentation. The plan's section 13 holds the record. The formal pre-implementation review still runs after M1-23 is merged. The owner's decisions:

| # | Decision |
|---|---|
| 1 | **The local architecture stays as M1-25 built it:** native React and Vite, a native Rust backend, PostgreSQL through Docker Compose, a dedicated mkcert authority for each developer, separate HTTPS host names, direct calls from the browser to the API, and the backend's own CORS and cookie isolation. Caddy is not introduced, and the frontend and the backend are not put in containers |
| 2 | **Docker Compose for the applications, and Caddy, are evaluated alternatives, and not adopted.** The reasons are below. The proxy question is looked at again in M1-21's review, if the design for the caller's address behind the load balancer justifies it |
| 3 | **Three disposable experiments by Codex come after M1-23 is merged and before the formal review,** and are not run until the owner says so: the existing supervision under Linux with `dash`; the database commands and the complete gate on Linux; and PostgreSQL administration and its tools run through a container. Each uses disposable resources and never touches the existing development database. An experiment on a proxy is deferred unless a proxy is reconsidered |
| 4 | **The scope is reassessed at the formal review, with the experiments' results.** Cargo xtask, `signal-hook`, `libc`, unsafe Rust and a Node launcher are not assumed to be necessary. The smallest maintainable solution that keeps the existing guarantees is preferred. So decisions 1, D1, D2 and D4 above, and requirement R3, are open again at that review. The text above is left as it was written |
| 5 | **The review keeps these requirements:** a read-only `make doctor`; a guided `make setup` that makes no privileged change; onboarding on a fresh computer; Linux and CI compatibility; reproducible tool versions; independent start of the frontend and the backend; protection of the database's destination; the existing guarantees of certificate management; and automated regression tests for the development tooling |
| 6 | **The sequence is unchanged,** and the task stays Draft |
| 7 | **The database's destination is taken up earlier,** before M1-06, in a separate task: [M1-26](M1-26-local-database-destination-safety.md), which was completed on 2026-12-29. It removes inherited PostgreSQL variables, checks the port and the three addresses, reads the settings file as data in the form of decision D3 with a list of accepted names, and keeps dbmate, sqlx-cli and Docker Compose from loading a `.env` file of their own. This task inherits all of that as built. What stays here: the tooling's shape, Linux, `make setup` and `make doctor`, administration through the container, and a guard against two checkouts sharing one Compose project |

**Why the alternatives were not adopted.**

| Alternative | What it would give | Why not now |
|---|---|---|
| Caddy in front of both servers, with its own automatic certificates | No mkcert, no `make certs` and no renewal. The backend would receive plain HTTP from something that ended TLS, as it will when deployed. The development-only TLS program, three development crates and Vite's HTTPS setting could go | The steps on a developer's computer do not get fewer: in a container Caddy cannot install trust, so its root is copied out and trusted by hand, and the two names still need the hosts entry. Caddy keeps its authority's signing key for good and uses it to renew a seven-day intermediate, so the key cannot be kept offline, against M1-25's decision D3. A removed data volume means a new root and trusting again. The limiter would see the proxy's address. The shipped program would have to accept an HTTPS origin, which M1-25 made a choice of the program. More than half of M1-25's code and all its browser verification would be redone, and M1-06, which is Approved, builds on M1-25's test helper |
| Caddy fed with mkcert certificates | The same likeness to production, with the key rule kept | One more program to start, supervise and stop, with the certificate tooling kept as it is. To be weighed at M1-21 |
| Docker Compose for the frontend and the backend | One tool to install, and builds on Linux as in production | A published port is bound to every address unless each entry names the loopback address, so the loopback rule would move from tested code to a line of configuration. The backend would have to listen on every address inside its container and reach the database by a service name, which it refuses today. `make dev-frontend` would need Docker, against decision 4 above. Builds and file watching on macOS would be slower, by an estimate that was not measured. The gate, the tests' helper and the generated settings would still need their own code |

**What the reassessment found in today's tooling,** for the formal review: the serving commands and `make certs` work on macOS only, because they call `/usr/bin/stat` in its BSD form and `/usr/bin/dscacheutil`; the gate and the database commands do not reach those lines. The checks workflow, which has never run, installs no Node 26. And this Draft has drifted: it describes a script of 216 lines, which is now 341, the addresses from before M1-25, and no `make certs`.

**Subjects for an architecture reassessment,** as recorded at M1-25's closure. The first is decided above, and the other two stay for the formal review.

| Subject | What the review weighs |
|---|---|
| Docker Compose, Caddy and Cargo xtask, as alternatives for the development tooling | What each would give and cost for local HTTPS, the two host names, certificate handling and supervision, against the choice recorded under "Alternatives". Caddy was not considered there |
| Portability to a fresh computer | M1-25 was verified on the founder's computer only. No second computer and no fresh installation of the system's trust was tried, and Linux is unverified |
| Developer onboarding | What a new developer must install and do by hand before the first command works, and how much of it a tool can check or explain without changing the computer |

**Smaller points for the same review.**

- **From M1-06's closure, on 2026-12-29,** deferred to this task by the owner, with when each returns:

  | Finding | What it is | Returns |
  |---|---|---|
  | O1 | Most of the settings-file rules of `make db-up` have no committed test: a new file's key and mode, the refusal by mode bits, an invalid key, the line break added before the key, and a second run that changes nothing. One test, on macOS only, covers the access-control refusal and one append. The task classes these checks as by hand, and they were made by hand on the final script | M1-22, at its formal review, with the tooling's tests |
  | O2 | The key path of `make db-up` uses macOS's forms of `stat` and `ls`, and every first `make db-up` reaches it. Elsewhere it stops with "Cannot check .env permissions": it fails closed. The access-control check is kept | M1-22, in its second experiment, when the gate first runs on Linux |

- **The settings file's rules, as M1-06 left them, and inherited here:** twenty-one accepted names, the fifteen of M1-26 and M1-06's six. `PRIVATE_LINK_KEY` is exactly 64 lower-case hexadecimal characters. `make db-up` adds a missing one as a single line, to a file it has validated, and never replaces one. It stops for an invalid key, a key given twice, and a file without a key that others can read, by its mode or by an access-control entry. Frontend processes are not given the key.

- **From M1-26's closure, on 2026-12-29,** deferred to this task by the owner, with when each returns:

  | Finding | What it is | Returns |
  |---|---|---|
  | O1 | One assertion of the new tests needs the shell to pass an environment entry named `PG-invalid` through to `awk`. macOS's `sh` does. `dash` is believed to drop it, which would fail that assertion on Linux with the script safe either way. Unverified | M1-22, when the gate first runs on Linux, in its second experiment |
  | O2 | A comment that holds a space is refused, by the rule "a space or a tab anywhere on the line" | The owner keeps the rule for now, and reconsiders it at M1-22's formal review |
  | O3 | Criterion 16 is asserted in part by the automated stand-ins. The runtime verification compared every program's names and values | M1-22, when the tooling's tests are next reworked |
  | O4 | `COMPOSE_DISABLE_ENV_FILE` depends on the Compose version, and no minimum is named. Verified on 5.5.1 | M1-22, with its work on tool versions |
  | O5 | The tests' sandbox: a failure while it is being made leaves a folder of stand-ins, its removal can abort a failing test, and the default-port case writes 5432 into its sandbox | M1-22, with O3 |

- **The settings file's rules, as M1-26 built them, and inherited here:** the fifteen accepted names, a password of exactly 48 hexadecimal characters, and no space anywhere on a line, a comment included. The owner keeps the last for now and reconsiders it at this review.
- **Portability notes from M1-26's review:** its tests start the script with `/bin/sh`, and assert that the fixed folder of PostgreSQL's programs appears twice in the script, so a rewrite of that part changes the test. A leading `~` in a hand-written value is literal, where the old sourcing expanded it.
- **A key at mode 400.** M1-25 requires a key's mode to be exactly 600, so a key that only its owner can read, and nobody can write, is refused. Whether the tool should accept it.
- **`.DS_Store`.** `make certs` refuses to renew while the certificates' folder holds any file but its four, a hidden one included, and Finder leaves a `.DS_Store` in a folder it has opened. Whether that one file can safely be ignored.
- **A read-only `make doctor`,** from finding O4 of M1-25's implementation review: it reports which tools are present, whether the authority exists and is whole, whether the two names resolve to the loopback address, and whether the certificates are valid, and it changes nothing. It is new scope. A command that installed mkcert, trusted an authority or edited the hosts file is not proposed.
- **Linux compatibility and readiness for the checks workflow.** With M1-25's own deferrals: one test case assumes it is not run as root, and AWS-LC's requirements for Linux are read from its documentation and not shown by a build.
- **A renewal cut off between its two renames,** finding O1 of that review: the message should name the folder to restore.
- **Observed at M1-25's closure:** mkcert asks Homebrew for a path each time it starts on macOS, so `make certs` reaches outside its two folders through mkcert, and may be slow or fail to look anything up offline.

## How this task moves

It is Draft. Its formal pre-implementation review runs after M1-23 is merged, against the script and the tests as they then are. After the owner's approval, Codex runs the feasibility checks, implements stage A and then stage B on the branch above, recording a passing stage check for each, and reports once. Claude Code reviews the whole implementation and its evidence, once. The owner accepts. With the owner's authorization the branch is pushed, one pull request is opened and merged into `main`, and the task is closed.
