# M1-26: Local database destination safety

Status: Completed. Accepted by the owner on 2026-12-29, and merged into `main` that day. "Completion", at the end, records the outcome. What follows is the status as it was written before the closure. Approved by the owner on 2026-12-29, and authorized for implementation by Codex within this scope. Created on 2026-12-29, by the owner's decision after the early reassessment of M1-22: the database's destination in today's development tooling is corrected before M1-06, in a separate and narrow task. It runs immediately before M1-06, which stays Approved and unpaused and begins after this task is merged. Independently reviewed that day, and corrected. The owner then approved it with five decisions and three refinements, which are applied below, and a focused recheck found no blocker, with one Medium and several smaller corrections, which are applied.

| | |
|---|---|
| Depends on | M1-25, completed and merged, for the script as it stands at `main` |
| Followed by | M1-06, which begins from `main` once it holds this task |
| Owner's decisions | The task, its place and its required scope, and then decisions P1 to P5 with three refinements, on 2026-12-29 |
| Checkpoint | None |
| Branch | `task/M1-26-local-database-destination-safety` |
| Estimate | Approved by the owner on 2026-12-29, as planning figures: founder 5 hours, between 4 and 8. Codex 8 to 12 hours of working time, which includes its runtime verification. Review about 3 hours |

## Objective

A database operation that a development command starts reaches the local database it was meant for. A PostgreSQL variable inherited from the caller, anything written in the settings file, and a `.env` file that a database tool or Docker Compose reads on its own account cannot send it anywhere else.

Nothing a developer types changes. No application code, route, contract, migration, schema or dependency changes.

**Trusted, and not defended by this task:** the caller's other environment and `PATH`; the repository's tracked files; a developer's own configuration of Cargo and of the Docker client, `DOCKER_HOST` and `DOCKER_CONTEXT` among them; and what is listening on the loopback port, where the generated password is the only guard. These are the same trust the tooling has today.

## Why this task exists

The reassessment of 2026-12-29 read `dev/local.sh` as merged and found three gaps. PostgreSQL 18's documentation confirms how its client library behaves.

| # | Gap | Where | What can happen |
|---|---|---|---|
| G1 | Administration names a host, a port, a role and a database, and leaves every other PostgreSQL client variable of the caller's in place | `dev/local.sh:177-179` | With a host and a host address both set, the address "gives the server network address". So `PGHOSTADDR` sends every administrative statement to another server. A service named by `PGSERVICE`, in a file named by `PGSERVICEFILE` or found through `PGSYSCONFDIR`, fills any parameter not given on the command line, a host address included. The same variables reach dbmate, the `pg_dump` it starts, sqlx-cli, the seed, the tests and the backend. The backend's database library reads `PGHOSTADDR` as a default, and check V4 establishes whether it takes effect beside an address that names its host |
| G2 | Only the setup address is checked, and by a pattern that lets its password match anything | `dev/local.sh:169-172` | The migration address reaches dbmate, the seed and the tests' fixtures unchecked. The application address reaches sqlx-cli unchecked, and the backend with only its own check of role and host. A settings file from another project, or edited by hand, moves migrations and seed data to wherever it says |
| G3 | The settings file is run as shell, and every name it assigns is exported | `dev/local.sh:165-167` | Whatever the file holds is executed on every command. A line `PGHOSTADDR=…`, `PATH=…` or `RUSTC_WRAPPER=…` is exported to every tool the script starts |

**The confirmed exposure is narrow, and real.** Another server would have to accept the generated local password, and the statements are limited to the three roles, the working database, the template and the disposable test databases. Among them are role creation with the local passwords and `DROP DATABASE … WITH (FORCE)`. A developer with `PGHOSTADDR` or `PGSERVICE` set for other work is the realistic case. Nothing is known to have gone wrong.

**What is sound today, and is kept.** A test database's name passes a check of its characters and then the pattern `ls_test_` with 32 hexadecimal characters. The gate's clean-up is limited by that pattern and by the owning role. The script passes no secret as an argument. `psql` runs with `-X` and `-w`. The Compose volume is only ever started and stopped. The tests never receive the setup address.

## References

- [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 13, "M1-25 merged, and M1-22 reassessed early, on 2026-12-29"
- [M1-22](M1-22-development-tooling-modernization.md): its decisions D3 and D9, its requirement R1, "Where a connection may go" and its check V15, which this task takes up in part and early
- `tasks/M1-01-backend-foundation.md`, deferred observation O3, on the backend's own check
- PostgreSQL 18: [environment variables](https://www.postgresql.org/docs/18/libpq-envars.html), [connection parameters](https://www.postgresql.org/docs/18/libpq-connect.html), [the service file](https://www.postgresql.org/docs/18/libpq-pgservice.html)
- The merged code: `dev/local.sh`, `dev/compose.yaml`, `dev/roles.sql`, `dev/privileges.sql`, `backend/tests/support/copy.rs`

## Scope

### 1. PostgreSQL variables from the caller

- Before any database tool or database-consuming program is started, every variable whose name begins with `PG` is removed. That covers the ones that move a connection, `PGHOSTADDR`, `PGHOST`, `PGSERVICE`, `PGSERVICEFILE`, `PGSYSCONFDIR`, `PGDATABASE`, `PGUSER`, `PGPASSFILE`, `PGPASSWORD`, `PGOPTIONS`, `PGTARGETSESSIONATTRS` and `PGLOADBALANCEHOSTS`, and the rest of the family, by one rule that a new variable in a later PostgreSQL cannot escape. `PSQLRC` is removed too.
- **Two values are then given back, each to one program.** `psql` receives the `PGPASSWORD` the script sets for it, as today. Docker Compose receives `PGPORT`, which `dev/compose.yaml` reads and nothing else does. No other program receives a name that begins with `PG`. This is the rule M1-22 already states.
- **The caller's `PGPORT` is used in one place.** When `make db-up` writes a new settings file, it takes the port from the caller's `PGPORT`, as today, with 5432 when it is absent or empty. Once a settings file exists, the file's `PGPORT` is the port and the caller's is not used. That is today's behaviour.
- **`COMPOSE_PROJECT_NAME` is kept.** It reaches Docker Compose from the caller unchanged, so that a verification can run beside the working database, as every closure has done. Only the caller sets it: section 4 keeps a file from doing so.
- The programs this covers: `psql`, dbmate and the `pg_dump` it starts, sqlx-cli, and Cargo when it runs the seed, the tests and the backend.

### 2. The port and the three addresses

- **The port is checked wherever it comes from,** the caller's when a file is written and the file's on every read, before it is used: one to five decimal digits, no leading zero, from 1 to 65535. Nothing else is a port, a second host written after it included.
- Each address is accepted only in its exact form, where `PORT` is the checked port of the settings file and `PASSWORD` is 48 characters, each a digit or one of the lowercase letters `a` to `f`, which is what `make db-up` generates:

| Setting | Exact form |
|---|---|
| `SETUP_DATABASE_URL` | `postgres://postgres:PASSWORD@127.0.0.1:PORT/postgres?sslmode=disable` |
| `MIGRATION_DATABASE_URL` | `postgres://ls_migrate:PASSWORD@127.0.0.1:PORT/logicshades_dev?sslmode=disable` |
| `DATABASE_URL` | `postgres://ls_app:PASSWORD@127.0.0.1:PORT/logicshades_dev?sslmode=disable` |

- Anything else is refused before a tool is started: another host or a second one, a name in place of the address, another port or none, another role, another database, another scheme, a password of another form, a parameter added or changed, and anything after the last character.
- All three are checked on every command that reads the settings file, whichever of them that command uses.
- The gate's two addresses for the template are made from checked values, and differ from them in the database's name alone. The names and the ownership rules of the template and of the test databases are unchanged.
- Administration keeps its fixed host and port on the command line. The check is in addition to it.

### 3. The settings file

- **It is read as data and never executed.** The script reads it a line at a time and sets each name itself. It is not sourced, evaluated or handed to a shell.
- **The form is the one the owner settled for M1-22, as its decision D3,** so that M1-22 inherits it and does not define a second one. One `NAME=value` on a line. Blank lines and lines beginning with `#` are allowed. The value is the rest of the line, taken literally, and may be empty. Refused: a line with no `=`; a name given twice; a space or a tab anywhere on the line; a carriage return; and a value holding a quotation mark, an apostrophe, a dollar sign, a backtick or a backslash.
- **Only known names are accepted.** A name outside the list is refused, because an exported name can run a program as surely as a command can: `PATH`, `RUSTC_WRAPPER` and `PGHOSTADDR` are examples. A name is matched against the list before it is set. The list is the settings the tooling and the backend read today:
  `APP_ENV`, `PGPORT`, `SETUP_DATABASE_URL`, `MIGRATION_DATABASE_URL`, `DATABASE_URL`, `PORT`, `DB_POOL_MAX`, `DB_ACQUIRE_TIMEOUT_MS`, `HEALTH_TIMEOUT_MS`, `LOG_LEVEL`, `PUBLIC_RATE_LIMIT_REQUESTS`, `PUBLIC_RATE_LIMIT_WINDOW_MS`, `RATE_LIMIT_MAX_ADDRESSES`, `FRONTEND_DIR` and `CORS_ALLOWED_ORIGINS`.
- **Required:** `PGPORT` and the three addresses, each present in the file. The caller's `PGPORT` does not stand in for a missing one.
- **A refusal** names the line's number and what is wrong with its form, or the setting's name, and for an unknown name says where the list is. It never prints a value, a line's content or an address.
- **Every settings file the repository has generated reads exactly as before:** the same names with the same values reach the same programs, `PGPORT` excepted as section 1 has it.
- **A later task that adds a setting adds its name to the list, in the same change.** M1-06 adds six, with the link key that `make db-up` writes.

### 4. Tools that load settings themselves

Clearing the script's own environment is not enough, because two of the tools read a `.env` file on their own account, and a file they read could put back what the script removed.

| Tool | Installed version | What it does itself | What this task requires |
|---|---|---|---|
| dbmate | 2.39.0 | Loads `.env` from its working directory, which is the repository's root, so the file it finds is the settings file. It has an `--env-file` option, and none that loads nothing | dbmate is started so that it loads no settings file of its own, at each of its three starts: `make migrate`, the gate's migration of the template, and the gate's schema dump. The technique is chosen by check V3 |
| sqlx-cli | 0.9.1 | Loads `.env` files, and has `--no-dotenv` | Both places that start it pass `--no-dotenv` |
| `psql` | 18.7 | Reads a start-up file, and a service file when a service is named | `-X` stays, and section 1 removes `PSQLRC` and the service variables |
| `pg_dump` | 18.7 | Started by dbmate, with dbmate's environment and the address as an argument | It inherits nothing that dbmate was not given |
| Docker Compose | 5.5.1 | Reads a `.env` file beside the Compose file, which is `dev/.env`, and not the settings file at the repository's root. A `COMPOSE_PROJECT_NAME` there replaces the Compose file's own name when the caller sets none. A `PGPORT` there is used only when the environment has none, and the script always sets it | Compose is started so that it loads no settings file of its own, at both of its starts. The caller's `COMPOSE_PROJECT_NAME` and the settings file's port stay in effect. The technique is confirmed by check V7 |

- The versions are those on the founder's computer on 2026-12-29. Check V1 records them again, and each behaviour is verified on them and not assumed.
- **Compose, as observed on 2026-12-29** by rendering its configuration in a scratch folder, with nothing started: version 5.5.1 behaves as the table says, and both `COMPOSE_DISABLE_ENV_FILE=1` and `--env-file` given an empty file stop it reading `dev/.env`, with the caller's project name and port still in effect. Docker's documentation gives the first as the supported setting, and puts a variable of the shell above one from the file. This is one setting on two commands, and not a change to how Compose is used.
- The database library inside the backend, the seed and the tests reads no `.env` file when it runs. Its query macros read one when the code is compiled, which `--no-dotenv` does not change, and check V4 establishes what that can and cannot move.

### 5. Refusals, and files that exist already

- **A settings file that is not accepted is refused before anything is started or changed:** no database tool, no Cargo, no container, no statement to a database, and no file written. The check of Node's version, which reads no setting, may come first, as today.
- **A refusal can be acted on.** It says what is wrong, gives the line's number or the setting's name, and names the README's section on the settings file. It never prints a value, a line's content, an address or a password.
- **No command changes or removes an existing byte of a settings file, and no command changes a refused file at all.** Nothing is rewritten to repair it. `make db-up` writes a file only when there is none, as today. M1-06's approved addition of one line to an accepted file that lacks its link key is that task's own: it is made only after this task's reader has accepted the file, and changes no existing byte.
- **The README documents the recovery** for a file the checks refuse, for each kind of refusal: an unknown name, a name given twice, a quoted or malformed value, a missing port or address, and an address or a port that is not of the generated form. The recovery never deletes the database's volume, and the README says again that `.env` is kept with its database.
- **Every settings file the repository has generated stays accepted.** Check V6 confirms it for the founder's own file before anything is implemented.
- **The frontend stays independent.** `make dev-frontend` reads no settings file, and no frontend process is given a database setting.

### 6. Automated tests

- One new integration test file in the backend's tests. It needs no new crate and no change to the backend's manifest: the tests' support already makes temporary folders with the standard library.
- **Hermetic tests.** Each copies the script into a temporary folder, with settings made for the test, synthetic passwords that are never a real database's, a port that is never the working one, and stand-ins that record their arguments and their environment and connect to nothing: for `psql`, dbmate, Docker and Cargo, and for `node` and `npm` where a command reaches them.
  - The script puts one fixed folder of PostgreSQL's programs ahead of the path. The test's copy replaces that folder's name, wherever the script has it, with the stand-ins' folder, and the test asserts the number of replacements and that the copy differs from the script in nothing else. The script gains no switch for tests.
- **Real controls on the gate's own local server.** A test database is made and removed through the script, with hostile variables in the caller's environment that point only at loopback addresses. And one test asserts that its own environment holds no name beginning with `PG` and no setup address.
- No test connects to a database outside the computer. None touches `logicshades_dev`, and none makes anything but the gate's own `ls_test_` databases.
- The 178 inherited tests keep their names and their assertions.

## Approved by the owner

On 2026-12-29, with the task. Each was a proposal of the Draft.

| # | Decision | Why |
|---|---|---|
| P1 | The settings file is read as inert data. It is never sourced or executed as shell | It removes execution by construction. The list of names and the check for duplicates already need a loop over the lines, so checking and then sourcing would save about one line and would need every shell character listed |
| P2 | An explicit list of accepted names. An unknown name, a name given twice and a malformed line are refused. A later task extends the list explicitly | An exported name can run a program. A list of refused names would always be one short. The cost is accepted: a new setting needs an edit to the script, its test and the README |
| P3 | A database password is exactly 48 hexadecimal characters, which is what the tool generates | The characters are what keep an address's structure fixed. M1-22's looser form is not a fallback |
| P4 | The estimate: founder 5 hours, between 4 and 8, Codex 8 to 12 hours, and about 3 of review | The independent review judged the first figures low against M1-05 and M1-19 |
| P5 | M1-06 is amended to record that it follows this task and adds its six names to the list | Without it every command would refuse the file as soon as `make db-up` wrote the link key. No business or session-security requirement of M1-06 changes |

**Three refinements, from the owner with the approval,** are applied in the scope and the criteria below: Docker Compose's own loading of a `.env` file; refusals that come before anything is changed, say what to do and never rewrite a file; and the database tools' own loading, verified at their installed versions.

## Files this task may change

| File | Change |
|---|---|
| `dev/local.sh` | The reader, the checks, the removal of inherited variables, and how dbmate, sqlx-cli and Docker Compose are started. About 60 to 85 lines more than today, by the review's estimate |
| `backend/tests/tooling.rs`, new | The tests of section 6 |
| `README.md` | The settings file's accepted form and names, and the recovery from a refusal, where it describes `.env` |

Nothing else, by the owner's decision. In particular not `Makefile`, `dev/compose.yaml`, `dev/roles.sql`, `dev/privileges.sql`, `.env.example`, anything under `backend/src/`, `backend/Cargo.toml`, `backend/Cargo.lock`, `backend/.sqlx/`, `db/`, `frontend/` or `.github/`. If the smallest safe correction needs another file, the work stops and the owner decides. The task's file, the handoff and the plan are updated by Claude Code at closure.

## Out of scope

- Cargo xtask, any rewrite of the tooling, `make setup` and `make doctor`: M1-22.
- Linux portability of the serving commands and of `make certs`: M1-22. This task adds no construct that works on one operating system only.
- Two checkouts that share one Compose project, and any other change to how Docker Compose is used: M1-22.
- Administration through the database's container, and the three approved experiments: M1-22, after M1-23.
- The backend's own check of a host address, which is application code: M1-21, as M1-01's observation O3 and M1-22 record.
- What "Trusted, and not defended" lists.
- Certificates, trust, the hosts file, Caddy, containers for the applications, and anything of production.
- M1-06's requirements. None changes.

## Acceptance criteria

**Variables from the caller**

1. With each of `PGHOSTADDR`, `PGHOST`, `PGSERVICE`, `PGSERVICEFILE`, `PGSYSCONFDIR`, `PGDATABASE`, `PGUSER`, `PGPASSFILE`, `PGPASSWORD`, `PGOPTIONS`, `PGSSLMODE`, `PGTARGETSESSIONATTRS`, `PGLOADBALANCEHOSTS` and `PSQLRC` set by the caller, one at a time and all together, the stand-ins for `psql`, dbmate and Cargo receive no variable whose name begins with `PG`, other than the `PGPASSWORD` the script gives `psql`, and no `PSQLRC`. Shown for administration, for dbmate's three starts, for both starts of sqlx-cli, for the seed and for the tests.
2. On the gate's own server, with `PGHOSTADDR=127.0.0.2` and `PGSERVICE` naming a service that does not exist in the caller's environment, a test database is made, disabled, enabled and removed through the script.
3. A test in the new file finds, in its own environment, no name beginning with `PG` and no setup address.
4. With no settings file, `make db-up` with `PGPORT` set writes that port in the file's four places. With no `PGPORT`, or an empty one, the port is 5432, as today. A value that is not decimal digits, has a leading zero, is 0, is above 65535 or has six digits is refused, and no file is written.
5. With a settings file present, a different `PGPORT` from the caller changes nothing. Docker Compose receives the file's port, and no other stand-in receives `PGPORT`.
6. `COMPOSE_PROJECT_NAME` from the caller reaches Docker Compose unchanged.

**The port and the three addresses**

7. A settings file whose `PGPORT` is `0`, `05432`, `65536`, `543210` or `5432,db.example.net:6432` is refused by name, with the three addresses written to match it.
8. Each address in its exact form is accepted.
9. For each of the three, each of these is refused before any tool is started, with a message that names the setting and prints no value: a host name; `localhost`; another IPv4 address; the IPv6 loopback address; two hosts; a port other than the file's; no port; another role; another database; the `postgresql://` scheme; a password that is empty, of another length, or holds a character outside the form, an `@` among them; `sslmode` absent or of another value; an added `hostaddr`, `host`, `port`, `service`, `options` or `user` parameter; and a character after the form's last.
10. All three are checked on every command that reads the settings file. A fault in the application address stops `make migrate`, which does not use it.
11. In the gate, the two addresses used for the template differ from the checked ones in the database's name alone, and the dbmate stand-in receives exactly those.

**The settings file**

12. Nothing in the file runs. Each of these lines is refused, or its value is taken literally, and a marker the command would create is absent: a command substitution; a backtick; a quoted string; a line with a space before a command; and `PORT=1;>marker`, which holds no space and none of the five refused characters.
13. Each of these is refused with the line's number and the reason: no `=`; a name given twice; a space; a tab; a carriage return; and each of the five refused characters in a value.
14. Each of these names is refused, with a message that says where the list is: `PATH`, `HOME`, `PGHOSTADDR`, `PGSERVICE`, `PGHOST`, `COMPOSE_PROJECT_NAME`, `COMPOSE_DISABLE_ENV_FILE`, `DOCKER_HOST`, `RUSTC_WRAPPER`, `CARGO_HOME`, `TLS_KEY_FILE`, `DYLD_INSERT_LIBRARIES`, a name in lowercase and a name nothing reads. Each of the fifteen listed names is accepted. The test holds the accepted names in one list, so that a later task adds its names there and changes no assertion.
15. A file without `PGPORT`, or without one of the three addresses, is refused by name, whatever the caller's environment holds.
16. A file of the form `make db-up` generates gives each stand-in the same names and values as sourcing it would, `PGPORT` excepted. An empty value, a blank line and a comment line are accepted. A last line with no line ending is read.

**Refusals, and files that exist already**

17. Every refusal says what is wrong, gives the line's number or the setting's name, and names the README's section. None prints a value, a line's content, an address or a password.
18. On every refusal of criteria 7, 9 and 12 to 15, nothing is started and nothing is changed: no stand-in for a database tool, Cargo or Docker is called, and the settings file is byte for byte as it was.
19. No command changes an existing settings file. With a file present, accepted or refused, `make db-up` leaves it byte for byte as it was. The accepted file here, and in any hermetic test of `make db-up` on an existing file, is one that the script's own `make db-up` wrote earlier in that test, so that it holds every line the command would add.
20. `README.md` gives the accepted form, the fifteen names, and the recovery for each kind of refusal, without deleting the database's volume.

**Tools that load settings themselves**

21. The dbmate stand-in receives the technique check V3 chose, at each of its three starts.
22. The Cargo stand-in receives `--no-dotenv` at both places that start sqlx-cli.
23. The `psql` stand-in receives `-X` and `-w`, as today.
24. The Docker stand-in receives the technique check V7 confirmed, at `up` and at `stop`, with the settings file's port and the caller's `COMPOSE_PROJECT_NAME`.

**What exists today, kept**

25. The four actions on a test database accept only `ls_test_` and 32 hexadecimal characters. `postgres`, `logicshades_dev`, `logicshades_template`, a name with an uppercase letter, with 31 or 33 characters, and with a semicolon are each refused before `psql` is started.
26. The script passes no password in any program's arguments.
27. The lines that clear old test databases, rebuild the template and carry out the four actions are unchanged, by comparison with `main`. Docker Compose is still given `up -d --wait` and `stop`, and nothing that removes a container or a volume.

**Regression**

28. With a generated settings file and a disposable database, `make db-up`, `make migrate`, `make seed`, `make prepare`, `make check`, `make run`, `make dev-backend` and `make dev` behave as before. `make check` also passes, and `make dev-backend` also serves from the local database, with the hostile variables of criterion 1 in the caller's environment. With a `.env` planted beside `dev/compose.yaml` in the disposable copy, naming another project and another port, `make db-up` starts the caller's project on the settings file's port.
29. `make dev-frontend` reads no settings file, and Vite still receives the path and the home folder and nothing else.
30. All 118 backend tests and all 60 frontend tests that pass on `main` are present by name and pass, with no assertion changed. The gate's commands, the lint line among them, are unchanged but for the options of criteria 21 and 22.
31. Only the three files under "Files this task may change" are changed. No dependency, migration, schema snapshot or query metadata changes, and the shipped program's dependency tree is identical to `main`'s.

## Failure scenarios

1. **A developer has `PGHOSTADDR` or `PGSERVICE` set for other work.** Every command reaches the local database, and none fails for it.
2. **A settings file copied from another project.** The first command refuses it, by name or by line, starts nothing and changes nothing. The message points to the README.
3. **A settings file edited by hand to add a setting nothing reads, or a quoted value.** Refused with the line's number. The developer corrects the line.
4. **A `.env` file planted beside a tool,** in `backend/`, in a folder above it, or beside `dev/compose.yaml`. It changes no destination, no published port and no Compose project.
5. **An existing settings file that the new checks refuse.** Check V6 finds it before anything is implemented, and the owner decides. No check is loosened without that decision.
6. **dbmate cannot be kept from loading a file.** The work stops at V3 with the alternatives.
7. **A test database's name that is not one of the tests' own.** Refused before `psql`, as today.
8. **The local database is not running.** The messages of today, unchanged.

## Feasibility checks

Codex runs these before implementing. Each is disposable, uses only loopback addresses and a disposable database with its own Compose project, volume and port, and never touches the working database.

| # | Check | Expected | Stop if |
|---|---|---|---|
| V1 | The versions of dbmate, sqlx-cli, `psql`, `pg_dump` and Docker Compose on the computer | Recorded. Those above, or the report says what differs | A version behaves differently from this specification in a way that changes a criterion |
| V2 | The exposure, shown locally: `psql` with the script's own arguments and `PGHOSTADDR=127.0.0.2`; then with a service, in a temporary service file, that sets a host address | The connection goes to the other address and fails there. With the variables removed it reaches the local server | The exposure is not reproduced. The task's premise is then reported to the owner before anything is built |
| V3 | dbmate 2.39.0, run directly in a scratch folder with a hostile `.env` and a disposable database: whether it loads `.env` from its working directory, whether a variable it loads reaches `pg_dump`, whether its driver honours `PGHOSTADDR` and `PGSERVICE`, and how to start it so that it loads nothing: `--env-file` given an empty file, or a working directory that holds none | One technique that loads nothing, with migrations and the schema dump working as before | Neither works, or the dump differs from today's. The owner is then given the alternative: that the only file dbmate reads at the repository's root is the settings file this task has already checked |
| V4 | sqlx-cli 0.9.1, the query macros and the database library: which `.env` files each reads, from which folders, whether `--no-dotenv` stops the tool's own loading, whether a planted `backend/.env` changes where the metadata check connects, and whether `PGHOSTADDR` moves a connection whose address names its host | `--no-dotenv` stops the tool. The macros and the library add no destination that the script's environment does not already fix | A planted file still moves the connection, and no option of the tool prevents it |
| V5 | The reader, in POSIX shell, with `/bin/sh` as macOS has it: a generated file gives exactly the environment that sourcing it gives; a last line with no ending; a carriage return; a tab; the refused forms. The loop reads from the file by redirection and not through a pipe, the hexadecimal characters are listed and not given as a range, and every `PG` name is removed without `eval` | Equal by name and value. No `eval` and no sourcing | It needs a construct that is not POSIX, or cannot refuse a form without executing it |
| V6 | The founder's existing settings file, checked against the accepted form, the names and the exact port and addresses. Only pass or fail, and the name or line at fault, are reported. No value is printed | It passes | It fails. The owner decides between correcting the file and changing a rule |
| V7 | Docker Compose on the computer, with `-f dev/compose.yaml`: which `.env` files it reads; that `COMPOSE_DISABLE_ENV_FILE`, or `--env-file` given an empty file, stops it; and, with a `.env` planted beside the Compose file that names another project and another port, that the caller's `COMPOSE_PROJECT_NAME` and the settings file's port still give the intended project, volume and published port, and the password the script sets still reaches the container. First by rendering the configuration, then with a disposable project | As observed on 2026-12-29: one supported setting that stops the loading, with the project and the port as intended | No supported setting stops it, or the caller's project name or the port is lost. The owner is then given the alternatives, and Compose is not redesigned |

## Required tests

- **Automated, in the gate:** criteria 1, 3 to 19 and 21 to 26 with stand-ins, and criterion 2 on the gate's own server.
- **By hand, recorded, on a disposable database:** criterion 28, and the feasibility checks.
- **By inspection and comparison:** criteria 20, 27 and 29 to 31.

## Verification

`make db-up`, `make migrate`, `make seed`, `make check`, with a disposable database, and then each criterion as it describes. The report gives the commands and their real output with every secret removed, the result of each feasibility check, the tools' versions, each equivalent technique, and the count of tests by program.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition, each fault below is shown, in a disposable copy with that one change, to fail the test or check named beside it, with a passing control. None is committed.

1. The removal of inherited variables taken out. Criterion 1.
2. The caller's port written to a new file unchecked. Criterion 4.
3. `PGPORT` given to every program. Criterion 5.
4. `COMPOSE_PROJECT_NAME` removed. Criterion 6.
5. The file's own port used unchecked. Criterion 7.
6. The host not checked in one address. An added parameter accepted. Criterion 9.
7. The migration address left unchecked. Criteria 9 and 10.
8. The settings file sourced, with every check kept. Criterion 12.
9. Any name accepted. Criterion 14.
10. A name given twice accepted. Criterion 13.
11. dbmate started as today. Criterion 21.
12. `--no-dotenv` removed from one of the two places. Criterion 22.
13. A refusal that prints the line it refuses. Criterion 17.
14. Docker Compose started as today, with no setting against its own `.env`. Criterion 24.
15. The checks moved after the first administrative statement, so that a refusal comes too late. Criterion 18.

## Pending after this task

- **M1-06** begins from `main` once it holds this task. It adds its six settings to the list of accepted names in the script and in this task's test, as its amendment of 2026-12-29 records, and adds its link key to the file `make db-up` writes. Its requirements do not change.
- **M1-07** adds the name of its generated secret in the same way.
- **M1-22** inherits the reader, the names and the checks, and decides at its formal review what remains: the tooling's shape, Linux, `make setup` and `make doctor`, the shared Compose project, and administration through the container. Two things here are stricter than its Draft, and it takes them as built: a password is 48 hexadecimal characters, where its decision D9 allows any character but three; and names outside a list are refused, which its decision D3 does not say.
- **M1-21** decides whether the backend itself refuses a host address, however it is started.

## How this task moves

**The owner approved this task on 2026-12-29.** An independent review of the Draft was made that day and its findings are applied, and a focused recheck of the owner's decisions and refinements followed, found no blocker, and its corrections are applied: the plan's section 13 has both. Codex runs the feasibility checks, implements on the branch above, and reports. Claude Code reviews the changes and the evidence. The owner accepts. With the owner's authorization the branch is pushed, a pull request is opened and merged into `main`, and the task is closed. M1-06 then begins.

## Completion

**Completed, and accepted by the owner, on 2026-12-29,** on the acceptance review's verdict, "ready with minor issues". This section records the outcome. When the task was closed, the text above this section was changed in two places only: the status line and the branch's row.

- **Specification commit:** `55b9d95935bb8bdb7faf695da69672f9e7477a15`, "docs: approve M1-26 local database destination safety before ordering sessions". Beneath it is `c3affe284322ae3bfcef9f36550963eb2130a314`, which records M1-25's merge and the reassessment of M1-22. Both were local on `main`, and are published with this task's branch.
- **Implementation commit:** `d0dfa3039591f1da47c8e0770f890fd682b68751`, "fix(dev): enforce local database destination safety (M1-26)", on the branch `task/M1-26-local-database-destination-safety`. Three paths: `dev/local.sh` and `README.md`, changed, and `backend/tests/tooling.rs`, new. This is the commit that was verified.
- **What was built.**
  - `dev/local.sh` grew from 341 to 404 lines. Before any database tool starts, every inherited name beginning with `PG` is listed by `awk` and unset, with `PSQLRC`, and a name the shell cannot unset stops the command. `read_settings` reads `.env` a line at a time, by redirection, accepts the fifteen names, refuses a name given twice and the forbidden characters, and sets each value itself. The file is never sourced. `check_port` and `check_address` then require the port and the three addresses in their exact form. `PGPORT` is a shell variable that is not exported, and is given to Docker Compose alone. `PGPASSWORD` is given to `psql` alone.
  - dbmate is started with `--env-file /dev/null` at its three starts, sqlx-cli with `--no-dotenv` at both, and Docker Compose with `COMPOSE_DISABLE_ENV_FILE=1` at both.
  - `backend/tests/tooling.rs` holds nine tests. Seven are hermetic: a copy of the script in a temporary folder, synthetic settings, and stand-ins for Docker, `psql`, dbmate, Cargo, Node and npm that check what they are given and connect to nothing. One asserts that the gate's own environment holds no `PG` name. One makes, disables, enables and removes a test database on the gate's server with a hostile address and service in the caller's environment.
  - `README.md` gains "Local database settings": the form, the fifteen names and the recovery from each refusal.
  - No application source, manifest, lock file, migration, schema snapshot, query metadata, frontend file, Compose file or workflow changed.
- **Feasibility checks.** All seven passed before the branch was made. V2 reproduced the exposure locally: `psql` with the script's own arguments went to another loopback address under `PGHOSTADDR`, and under a service. V3 and V4 showed that dbmate's driver and the backend's database library honour the same variables, that dbmate passes what it loads to `pg_dump`, and that `--env-file /dev/null` and `--no-dotenv` stop each tool's own loading. V7 confirmed Compose's behaviour on 5.5.1. V5 was repeated at runtime on the final script.
- **Independent review:** Claude Code's static review with the `architecture-reviewer`, on 2026-12-29. Its verdict was FAIL on one Low finding, R1: for the setup address, the role and the scheme are the same word, so two refusals were tested together and not apart. No defect was found in the script. Codex anchored the two replacements in the test, and the recheck found no required finding. Five optional findings, O1 to O5, are deferred below. The committed files are byte for byte the ones reviewed. The review report is not kept in the repository.
- **Runtime verification by Codex,** on 2026-12-29 from 22:18 to 22:24 UTC, on a copy of the reviewed files with its own database project.
  - All 31 acceptance criteria, the 8 failure scenarios, the 15 deliberate faults and the two regression checks for R1 were shown, each fault and regression with a passing control, a failing mutant and a restored run.
  - `make check` passed twice, each time with 127 backend tests (39 in the library, 6 development, 44 foundation, 13 isolation, 16 menu and 9 tooling) and 60 frontend tests, none failed, ignored, skipped or filtered. The second run had fifteen hostile variables in the caller's environment and a hostile `backend/.env`.
  - All 178 inherited tests are present by name, with no assertion changed. Nine are new.
  - A `.env` planted beside `dev/compose.yaml`, naming another project and port, changed nothing. `make dev-backend` served from the local database under the hostile variables. With the database stopped, the message of today was given, and it recovered.
  - The schema snapshot, the query metadata, the migrations, both dependency graphs and every inherited source and test file are unchanged.
  - **What was fresh, and what was not.** V1 and V5 were run again. For V2, V3, V4 and V7 the exposure itself was shown at feasibility, and the protection at runtime. V6, the founder's own settings file, was shown at feasibility only, against the rules and not the final reader, which is why the owner required it again at closure.
- **Clean checkout by Claude Code, on 2026-12-29:** in an export of the implementation commit, with its own database project, volume, network and port, a cleared environment and a build from nothing.
  - **Inputs.** All 155 exported files were compared with the commit first. The three changed files had the reviewed fingerprints, and the other 152 were those of the commit beneath.
  - **The clean gate.** `make db-up`, `make migrate`, `make seed` twice and `make check` passed, offline, with an empty home folder. The seed wrote 105 rows and then changed nothing. The gate passed with the same 127 backend and 60 frontend tests by name as Codex's.
  - **The hostile gate.** With the same fifteen kinds of hostile variable in the caller's environment, a `.env` planted beside `dev/compose.yaml` naming another project and port, and a `backend/.env` holding another address and a host address, `make db-up`, `make migrate`, `make seed` and `make check` passed again, with the same 187 tests. No second Compose project was made.
  - **Afterwards** the schema snapshot, the twelve query metadata files and every other exported file were byte for byte the same. Only the checkout's own container, volume and network were removed. The containers, volumes and networks that existed before, the hosts file, the certificates' and the authority's folders were unchanged.
- **Check V6 on the committed reader, on 2026-12-29,** as the owner required before publication: read-only, on the founder's existing settings file.
  - **How.** The committed script, with its fingerprint checked, ran in a temporary folder whose path held only stand-ins for every tool. The script's fixed folder of PostgreSQL's programs was replaced by the stand-ins' folder, twice, and nothing else differed. The settings file was reached through a symbolic link, so no copy was made. The action was one that the script refuses by the database's name after the reader has run, so that nothing is started.
  - **Controls first.** A valid synthetic file gave no output and an empty stand-in log. An invalid one gave the fixed refusal. A valid one with a valid name reached the `psql` stand-in, which shows that a tool being started would have been seen.
  - **Result: accepted.** No output, an empty stand-in log, and the file's inode, mode, size and time unchanged. No value was printed, copied or recorded, and no real client, container or application was started.
- **Not repeated in the clean checkout, by the owner's decision,** because the committed inputs are identical to the ones verified: the 15 deliberate faults and the two regression checks for R1.
- **The owner's decisions at acceptance, on 2026-12-29.**
  - **Fault 15 is accepted as an equivalent demonstration:** a stand-in `psql` was placed before the checks, in place of a real statement, and the test of "nothing is started" failed on it.
  - **V6 is required on the committed implementation before publication,** and passed, above.
  - **O1 to O5 are deferred to M1-22,** as the table below has them.
  - **A comment that holds a space stays refused for now.** The rule is reconsidered at M1-22's formal review.
  - **The settings-file rule, confirmed:** this task never changes an existing settings file. M1-06 may add its one line for a missing link key only after the file has passed these checks, keeping every existing byte, and never replaces a key or changes a refused file.
- **The regression baseline for later tasks,** by the owner's decision: 127 backend and 60 frontend tests, 187 in all. Criterion 30 above names the 118 and 60 that this task inherited.
- **Limitations.** Verified on macOS, on the founder's computer, only. Linux stays deferred. The protections hold within "Trusted, and not defended": the caller's other environment and path, tracked files, a developer's own Cargo and Docker configuration, and what listens on the loopback port.
- **Publication.** On 2026-12-29 the owner authorized pushing this branch, with the two documentation commits beneath it, and opening a pull request into `main`. The merge is the owner's separate decision, and had not been made when this was written.
- **Merged on 2026-12-29.** The owner merged pull request 7 into `main` as merge commit `cb9ff030e9e3af845b8f09eff4d749203728967c`, whose parents are `8268fbc1523ca4f58fed42999d0cd7f1edeedd66` and the verified head, `775110c0efae048ba09188960ff4df68a678e8d5`. Its content is that of the verified head: the two trees are the same. No workflow ran and no tag was added. With the owner's authorization the local `main` was brought up to it by fast-forward. This bullet, and the words about the merge in the status line, were added after the merge.

### Deferred, and when each returns

By the owner's decision of 2026-12-29. Each is recorded in the review, and none blocks this task.

| Finding | What it is | Returns |
|---|---|---|
| O1 | One assertion of the new tests needs the shell to pass an environment entry named `PG-invalid` through to `awk`. macOS's `sh` does. `dash` is believed to drop it, which would fail that assertion on Linux with the script safe either way. Unverified | M1-22, when the gate first runs on Linux, in its second experiment |
| O2 | A comment that holds a space is refused, by the rule "a space or a tab anywhere on the line" | The owner keeps the rule for now, and reconsiders it at M1-22's formal review |
| O3 | Criterion 16 is asserted in part by the automated stand-ins. The runtime verification compared every program's names and values | M1-22, when the tooling's tests are next reworked |
| O4 | `COMPOSE_DISABLE_ENV_FILE` depends on the Compose version, and no minimum is named. Verified on 5.5.1 | M1-22, with its work on tool versions |
| O5 | The tests' sandbox: a failure while it is being made leaves a folder of stand-ins, its removal can abort a failing test, and the default-port case writes 5432 into its sandbox | M1-22, with O3 |

### What later tasks rely on

- **A setting is read only if its name is on the list.** A task that adds a setting adds its name in three places, in the same change: the list in `read_settings` in `dev/local.sh`, `NAMES` in `backend/tests/tooling.rs`, and the list in the README. M1-06 adds six, and M1-07 its generated secret.
- **The settings file is data.** A value is literal. No line may hold a space, a tab or a carriage return, a comment included, and no value may hold a quotation mark, an apostrophe, a dollar sign, a backtick or a backslash.
- **A database program receives no name beginning with `PG`,** but the two the script gives. A new tool that uses the database is started after `read_settings`, and is kept from loading a `.env` file of its own.
- **M1-22** inherits the reader, the names, the checks and the tests, and decides the rest.
