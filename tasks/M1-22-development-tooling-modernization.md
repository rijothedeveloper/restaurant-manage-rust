# M1-22: Development tooling reliability and onboarding

Status: Approved by the owner on 2026-12-30, as rewritten and independently rechecked that day, and authorized for implementation by Codex within this scope. It was Draft until then. **Rewritten on 2026-12-30,** after three experiments by Codex, the pre-implementation review of that day and the owner's decisions on it, which are recorded below. The task was created on 2026-12-28 as "Development tooling modernization", to replace `dev/local.sh` with Cargo xtask. The owner withdrew that rewrite. "History", at the end, says what was superseded, and the plan's section 13 holds the record. The file keeps its first name, so that references to it resolve.

| | |
|---|---|
| Depends on | M1-23, completed and merged. It builds on M1-19, M1-25 and M1-26, completed and merged |
| Followed by | M1-07, by the owner's sequence. M1-07 uses the tooling as this task leaves it |
| Owner's decisions | Decided on 2026-12-30 and recorded below. None is open |
| Checkpoint | None of the plan's |
| Branch | `task/M1-22-development-tooling-modernization`. Not created |
| Estimate | Accepted by the owner on 2026-12-30, as planning figures: founder 7 hours, between 5 and 10. Codex 10 to 15 hours of working time, which includes its feasibility checks and the final verification. Review about 4 hours |

## Objective

A reliable, maintainable development environment on macOS, for the rest of M1.

A developer who types a command learns plainly what is missing and what to do next. Two checkouts on one computer cannot quietly share one database. The protections of the settings file have tests. A server left behind can be found and stopped safely. Nothing a developer types today changes, and no application code, route, contract, migration or deployment changes.

## References

- [Development and deployment architecture](../docs/infrastructure/development-and-deployment.md), section 2
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 5, "Tools and commands"; section 8, "Deferred verification"; and section 13, "M1-22 narrowed, reviewed and rewritten on 2026-12-30"
- [Security and operations](../docs/security/security-and-operations.md): secrets live in local untracked files, and are never logged
- [M1-19](M1-19-independent-local-development.md), "Supervision"; [M1-25](M1-25-trusted-local-https-and-development-domains.md), its certificate rules; [M1-26](M1-26-local-database-destination-safety.md), its settings rules; [M1-06](M1-06-ordering-session-cart-details.md), "The link key, and the settings file"
- The merged code: `dev/local.sh`, the `Makefile`, `dev/compose.yaml`, `backend/tests/tooling.rs`, `backend/tests/tooling/link_key.rs`, `backend/tests/support/`
- Codex's experiment report of 2026-12-30, against `main` at `7b27addf6c80fc5751aa7667757cd9d70e96a889`. It is kept outside the repository, with the verification records. It is supplied evidence: nobody has reproduced it

## The owner's decisions

Decided on 2026-12-30.

| # | Decision |
|---|---|
| 1 | **The architecture stays:** a native Rust backend, native React and Vite, PostgreSQL through Docker Compose, the `Makefile` and `dev/local.sh`, mkcert and the existing local HTTPS with its two host names, the backend's own CORS and cookie isolation, and `psql`, `pg_dump`, dbmate and SQLx CLI on the developer's computer. No Cargo xtask, Caddy, container for an application, Node launcher, added dependency or replacement of the supervisor, unless a genuine technical requirement is demonstrated and separately approved |
| 2 | **macOS on Apple Silicon is the platform.** Full Linux development support is deferred until CI/CD preparation and GCP deployment readiness. The application, its production build and its migrations stay portable throughout. Linux developer onboarding is reassessed if another developer needs it. This supersedes the earlier requirement that this task deliver Linux tooling compatibility |
| 3 | **The title** is "Development tooling reliability and onboarding". The file keeps its name |
| 4 | **No `make setup`,** as a command or as an alias. `make doctor` gives the next step |
| 5 | **Evidence is reused where the workflow's rule permits it, and the rule is not narrowed.** "Evidence and its reuse", below, resolves the conflict the review found |
| 6 | **`make db-up` and `make db-down` are protected** against another checkout's Compose project. The limits are documented, and the recovery never deletes a database volume |
| 7 | **Linux drift is accepted until CI preparation.** Nothing is built to detect it before then |
| 8 | **The settings file's comment rule stays as it is** (M1-26's finding O2) |
| 9 | **The Linux CI checkpoint is recorded in the plan and in M1-21,** with the deferred findings and the verification it requires |
| 10 | **Onboarding on a fresh Mac is shown with a disposable home folder,** and that limit is recorded |
| 11 | **Supervision:** check F1 comes first, and any correction rests on what it shows. Ctrl+C, termination, a failed child, the five-second clean-up and the protection of unrelated processes are kept. A script that is killed outright is a separate case, with safe guidance for recovery. If a substantial redesign of supervision proves necessary, the work stops and the evidence and the options go to the owner |
| 12 | **Four small improvements are included** where they fit: the recovery message for an interrupted certificate renewal, further assertions that a credential is removed, the safety of the tests' clean-up, and automated coverage of the shell's certificate checks. None becomes a wider refactoring |
| 13 | **This task is completed before M1-07,** and leaves the tooling ready for M1-07's local scheduler stand-in |
| 14 | **No time limit is set.** The task builds what the project needs at this stage, and nothing speculative |
| 15 | **Approved on 2026-12-30,** with its 24 acceptance criteria, 10 failure scenarios, 6 feasibility checks and 13 deliberate faults, the estimate, the resolution of evidence reuse with `AGENTS.md` unchanged, the reduced supervision set on the final candidate, and both of the owner's observations of a closed Terminal window |
| 16 | **For check F2, reading the existing development container's label is authorized, strictly read-only.** If that container belongs to another checkout, the work stops and the finding is reported. The existing container, its database and its volume are not stopped, removed, recreated or changed without the owner's separate authorization |

## What the experiments showed

Supplied by Codex, in its report. Each row is why something is, or is not, in this task.

| Result | Consequence here |
|---|---|
| On macOS, `make check` passed with all 229 tests. `make dev` stopped cleanly in 135 of 138 cases, the 60 repeated cycles among them. In all 48 trials with a port already held, on both systems, the other program was left running | No rewrite of supervision |
| The three cases that were not clean were all the same one: the harness closed a pseudo-terminal, and both servers were still running five seconds later. In the record, `make` and the script are both still alive, so the script's handler never ran | Check F1, before any change |
| After the script itself was killed, both servers survived, each in a group of its own, each still holding its port | `make doctor` reports them. Nothing is signalled automatically |
| `psql` on the computer was faster than `psql` through the container in all eight comparisons, the container route failed four tooling tests in every run, and it added no protection of the database's destination | The tools on the computer stay |
| A missing Docker, dbmate or Cargo gives the shell's own error. A missing `psql` gives "Role setup failed". A missing settings file says that PostgreSQL is not running | Plain messages, and `make doctor` |
| Most settings-file rules of `make db-up` were shown by hand only: one committed test covers the access-control refusal and one append | Committed tests |
| On Ubuntu, 226 of 229 tests passed after one step by hand. `make db-up` stops on GNU `stat`, two tooling tests fail under `dash`, and one test is compiled for macOS only. `make dev` under `dash` stopped cleanly in 45 of 138 cases | Deferred, under "Deferred, with its checkpoints" |
| A missing SQLx CLI gives Cargo's own error, which names the missing command | It keeps that message, and the doctor names the tool |

## Scope

### `make doctor`

A new command, `make doctor`, that reports the state of the development environment and changes nothing.

- **One run reports everything.** It does not stop at the first problem, and it needs no settings file.
- **One line for each thing checked,** in one of four states: passed, a warning, failed, or not checked. "Not checked" is for a check that depends on one that failed, such as Compose's version when Docker is missing. A row of the table that names two tools gives two lines, and each certificate, each name and each port has a line of its own. The last line begins `Next:` and gives the one command or step to take first, or says that nothing is needed when every check passed. The report is on the output stream. The status is a failure when any check failed, and success otherwise. The exact words are Codex's to choose, and the tests fix them.
- **What it checks, in the order a first setup follows:**

  | Check | Passed when | Otherwise |
  |---|---|---|
  | Docker | The command is present, the daemon answers, and Compose is present | Failed |
  | Compose's version | It is at or above the floor that check F5 establishes | Failed when F5 found a documented floor, because below it Compose reads a settings file of its own, against M1-26. A warning when the floor is only the lowest version verified |
  | Rust | The toolchain that `rust-toolchain.toml` names is installed, with Cargo | Failed |
  | SQLx CLI | Present. Its version is the documented one | Failed when missing. A warning for another version |
  | Node and npm | Node's major version is 26, by the existing check, and npm is present | Failed |
  | `psql` and `pg_dump` | Both present, each of major version 18 | Failed |
  | dbmate | Present. Its version is the documented one | Failed when missing. A warning for another version |
  | mkcert and OpenSSL | mkcert is on the path. `/usr/bin/openssl` exists | Failed |
  | The settings file | Present, and accepted by the existing reader | Failed when the reader refuses it, with the reader's own message, which holds no value. A warning when its mode or an access-control entry lets another read it, by the test `make db-up` makes before it adds a key. When the file is absent: `Next: make db-up` |
  | The Compose project | No container yet, or its container belongs to this checkout. Whether it is running and healthy is reported | Failed when it belongs to another checkout, with the remedy of "Two checkouts" |
  | The local authority | Its folder and its public certificate are present. Whether the signing key is present or away is reported, by a file test only | Failed when the folder or the certificate is missing |
  | Each certificate | The existing checks of the file, the key's mode, the name, the expiry and the match all pass | Failed, with the existing message |
  | Each of the two names | It resolves to the loopback address only, by the existing check | Failed |
  | Ports 5173 and 8080 | Free, or held by a process that is reported with its number, its command and its working folder | A warning when a port is held. "Left-behind servers", below, says what is printed |

- **What it never does.** It writes, creates or changes no file: not `.env`, not `node_modules`, not a build directory, not a cache. It starts no container, server, build or installation. It never runs mkcert, which asks Homebrew for a path each time it starts. It never opens the authority's signing key. It never uses `sudo`, and never touches the trust store or the hosts file. It contacts nothing outside the computer, except that the names check asks the system's resolver, as the serving commands do. It opens no database connection and uses no credential. Its calls to Docker carry no inherited name that begins with `PG`. It prints no value from the settings file. It signals no process. It turns no existing check off.
- **Versions.** The expected versions are one short list in the script, beside the checks. The Rust version is read from `rust-toolchain.toml`, and Node's major from the existing check. No version manager, package list or new file is added.

### Plain messages for a missing tool

A command that needs Docker, `psql`, dbmate or Cargo, and does not find it, stops before doing anything with one line on the error stream that names the tool and points to `make doctor`. Today the shell prints its own error for three of them, and a missing `psql` is reported as "Role setup failed".

| Command | Checks for |
|---|---|
| `make db-up` | Docker and `psql` |
| `make db-down` | Docker |
| `make migrate` | dbmate |
| `make prepare`, `make seed`, `make run`, `make dev`, `make dev-backend` | Cargo |
| `make check` | `psql`, dbmate and Cargo |
| The four actions on a test database | `psql` |

- **A tool is found by looking for it, and never by running it.**
- **The order.** The existing messages for Node and for a missing settings file come first, as today. The tool is checked next. For a first `make db-up`, with no settings file, it is checked before the file is written.
- "Role setup failed" stays, for a role setup that really failed.
- The existing messages for Node, for mkcert and for a missing settings file are unchanged. SQLx CLI and `pg_dump` keep their tools' own errors, and the doctor names them.
- No other message changes.

### Two checkouts

Today two checkouts on one computer share one Compose project, and so one container, one volume and one port: the project's name is fixed in `dev/compose.yaml`. A second checkout's `make db-up` restarts the first one's database with other settings and then fails, and its `make db-down` stops it.

- **The guard.** Before `make db-up` writes, starts or stops anything, and before `make db-down` stops anything, the script asks Docker for the containers of the resolved project name, in any state. If one exists that Compose did not label with this checkout's own folder, the command stops.
- **The project name** is the caller's `COMPOSE_PROJECT_NAME`, or else the name in `dev/compose.yaml`, which is read only when the caller gives none. An empty value counts as none, which check F2 confirms of Compose. The question to Docker parses no Compose file, so it needs no port and no password, and it carries no inherited name that begins with `PG`.
- **The order.**

  | Command | Order |
  |---|---|
  | `make db-up`, no settings file | The port's check, the tools, the guard, and only then the new file |
  | `make db-up`, a settings file present | The reader, then the key's own check or the refusal of a file others can read, then the guard, and only then a key added |
  | `make db-down` | The reader, then the guard |

- **If Docker does not answer the guard's question,** the command stops with Docker's own message, and nothing is written, started or stopped.
- **This checkout is recognized however it was reached,** through a symbolic link or a differently cased path. Check F2 establishes how.
- **The refusal** is one message on the error stream. It names the project, the folder that owns it, and the remedy: give this checkout its own database by setting `COMPOSE_PROJECT_NAME` and `PGPORT`. Nothing is started or stopped, no settings file is created, and an existing one is byte for byte unchanged.
- **A settings file that is refused is still refused first,** with its existing message and with no call to Docker, as the inherited tests assert. The order above is what makes both rules hold.
- **What is kept.** A caller's `COMPOSE_PROJECT_NAME` and `PGPORT` still give a second, isolated database. Every runtime verification relies on that.
- **Limits, to be documented.**
  - A checkout that was moved or renamed is refused, because its container still names the old folder. The recovery removes the stopped container and keeps the volume: stop the container, remove the container alone, and run `make db-up`. No step deletes a volume, and `make doctor` prints the same steps.
  - A settings file copied by hand into a second checkout is not caught: both then use one database on purpose. Only `make db-up` and `make db-down` are guarded.

### The settings file's protections, tested

No behaviour changes. These rules of `make db-up` gain committed tests, with a stand-in for Docker, so that no database is needed:

| Rule | The test asserts |
|---|---|
| A new settings file | Its mode is 600, and it holds exactly one valid link key |
| A file with no key | The file begins with its earlier bytes and gains exactly one line that holds a valid link key |
| A file whose last line has no line break | The key is added on a line of its own |
| A file its group, or everyone, can read | Refused. The file is unchanged |
| An invalid key, and a key on two lines | Refused. The file is unchanged |
| A second run | The file is byte for byte unchanged |

The access-control case keeps its existing test.

### Certificates and local HTTPS

No rule of M1-25 changes.

- **The shell's certificate checks gain automated tests.** With certificates made by the tests' existing helper, in a disposable home folder: a missing certificate, a missing key, a key whose mode is not 600, a certificate that names another host, an expired certificate, and a key that does not match its certificate are each refused with the existing message, before anything is started.
- **An interrupted renewal names its folder.** When `make certs` finds the remains of a renewal that was cut off between its two renames, the message names the folder to restore, where today it says only to check for a running or interrupted `make certs` (M1-25's finding O1). The renewal itself does not change.

### Starting and stopping

No line of supervision changes unless check F1 shows that one must.

- **Kept, as measured:** an interrupt, a termination signal, a server that ends or fails to start, a second signal while stopping, a child that ignores a termination signal, a child that started a child, and a port already held by another program. Everything the command started is gone within five seconds, and a program that merely holds a port is never signalled.
- **Closing the terminal.** Check F1 decides what this task promises. If a real Terminal window closes cleanly, nothing is changed, and what the experiment showed, a hang-up delivered to `make` alone when `make` leads its own session, is documented as a limit with the recovery below. If a real window leaves a server behind, one small change inside the existing loop is tried once. If that does not hold, or anything larger is needed, the work stops for the owner.

### Left-behind servers

A script that is killed outright cannot stop its servers, and no program can prevent that. The recovery is by hand, and it is safe.

- **`make doctor` finds them.** For each of the two ports it reports the process that holds it: its number, its command, its working folder, and whether its parent has gone.
- **It names what to do, and does nothing.** For a process whose working folder is inside this checkout and whose parent has gone, it prints the one command that stops that one process, by its number. For anything else it says only that another program holds the port.
- **Nothing is recorded and nothing is signalled.** The script keeps no file of process numbers, because a stale number is exactly what could signal an unrelated process.
- The next `make dev` is already safe: the server that cannot listen fails with its own message, and the holder is left alone.

### Ready for M1-07

M1-07 adds a generated secret to the settings file and a once-a-minute call to the backend from the commands that start it.

- **Nothing is generalized for it here.** The key path of `make db-up` is not rewritten into a general mechanism before a second secret exists.
- **What this task gives it:** committed tests on the path it will extend; a doctor to which it adds one check; and supervision of exactly two servers, unchanged. The owner permitted the existing development program as the place for the stand-in, on 2026-12-29, so no third process is needed. M1-07's own review settles it.

## Evidence and its reuse

Decision 5. The workflow's rule, in `AGENTS.md`, is that a demonstration is reused only while every file, tool and method it depends on is unchanged. This task changes `dev/local.sh`, on which every demonstration of supervision depends. The rule is not narrowed to a region of a file, and `AGENTS.md` is not changed.

- **The experiments are design evidence.** They are why this task does not rewrite supervision or move the database's tools. That use is not the reuse of a demonstration.
- **They are not verification evidence for the changed script.** The final verification shows supervision again, once, on the candidate, with a reduced set, by the experiment's harness. It is these rows of the experiment's table: an interrupt to the group, Ctrl+C through a pseudo-terminal, a termination signal to `make` alone and to the script alone, the backend ended, the frontend ended, a signal during the package install and during the compile, a second signal while stopping, a child that ignores a termination signal, a child that started a child, and a port held on 5173 and on 8080. Each is run once without a terminal, and once with a pseudo-terminal where the experiment had both. Then one series of ten cycles of starting and stopping. The experiment's three runs of each row agreed, so one run of each is proportionate. **If check F1 changes supervision, each row is run three times.**
- **Inside this task the rule applies as written.** "Definition of done" names what each demonstration depends on.
- **The owner's observation of a closed Terminal window** is made for check F1, on the script as it is, to decide the design. It is made again on the final candidate, because the script will have changed. Each takes about a minute.

## Files this task may change

| File | Change |
|---|---|
| `dev/local.sh` | The doctor, the guard, the four messages for a missing tool, the renewal message, and a change to supervision only if check F1 requires one |
| `Makefile` | The name `doctor`, added to its two lines |
| `backend/tests/tooling.rs` | New tests, and the three named changes below |
| New files under `backend/tests/tooling/` | New tests |
| `backend/tests/support/` | Additions only, if a new test needs the certificate helper from there |

Nothing else. In particular: no file under `backend/src/` or `backend/examples/`, `backend/Cargo.toml`, `backend/Cargo.lock`, `backend/.sqlx/`, `db/`, `dev/compose.yaml`, `dev/roles.sql`, `dev/privileges.sql`, nothing under `frontend/`, `.env.example`, and no workflow. No dependency, tool or new source file is added. `README.md` and the design documents are updated by Claude Code at closure.

**Inherited tests.** All 229 keep their names and their assertions. Three changes to the tests' own setup are permitted, and no other:

1. The stand-in program in `backend/tests/tooling.rs` gains answers for the new read-only questions to Docker: the containers of a project, the version and the daemon's state. The new branch comes before the stand-in reads the settings file, because a first `make db-up` asks before the file exists, and it asserts that the call carries no name that begins with `PG` and no credential. Its checks of every `compose` call are unchanged.
2. The sandbox's list of stand-in tools may gain entries.
3. The sandbox removes itself when its making fails, and its removal no longer aborts a test that is already failing (M1-26's finding O5, in part).

A new test may give its own sandbox a stand-in of its own, and may substitute a fixed path in its copy of the script, as `backend/tests/tooling/link_key.rs` does. That test depends on the text `check_hosts() {` in the script, which a change for the doctor keeps.

The assertion that the fixed folder of PostgreSQL's programs appears exactly twice in the script stays, so the doctor adds no third mention of it.

## Out of scope

- Any change to routing, the cross-origin policy, authentication, an API contract, a migration, the schema or the deployment design.
- A rewrite of the script or of supervision, in any language. A `make setup`. A file of process numbers. An automatic stop of a left-behind server.
- Linux: see "Deferred, with its checkpoints".
- The scheduler's local stand-in and its secret (M1-07).
- Activating, changing, committing or running the checks workflow.
- A key at mode 400, a `.DS_Store` in the certificates' folder, and a comment that holds a space: each stays as it is, by the classification below.
- A restart of the backend when its source changes, a readiness wait, and any test of a port beforehand, as in M1-19.

## Acceptance criteria

**Nothing existing changes**

1. Every existing command does what it does today, with the same messages on the same streams, the same files written and the same status. The only differences are the ones this task names: the four messages for a missing tool, the guard's refusal, and the renewal message.
2. Every one of the 169 backend and 60 frontend tests that pass on `main`, 229 in all, is present by name and passes, with no assertion changed. The three named changes to the tests' setup are the only changes to an inherited test file beyond additions.
3. `backend/Cargo.toml`, `backend/Cargo.lock`, `backend/.sqlx/`, `db/`, `dev/compose.yaml` and everything under `frontend/` and `backend/src/` are byte for byte unchanged. No dependency is added.
4. Every protection of M1-19, M1-25 and M1-26 holds: their tests pass as they are, and criteria 18 and 20 show what has no test of its own.

**The doctor**

5. `make doctor` prints one line for each check of the table, in its order, and a last line that begins `Next:`. Its status is a failure exactly when a check failed.
6. With no settings file, with an invalid one, with every tool missing, and with no certificate, it still reports every check, and names each thing that is missing.
7. It is read-only. In the gate, with stand-ins: after a run, every file of the sandbox is byte for byte what it was, no file was created, and nothing was started. And once, with the real tools, in a disposable home folder and a disposable copy of the checkout, with checksums and the process list taken before and after: no file changed or was created, no container, server, build or installation was started, mkcert was not run, and nothing outside the computer was contacted but by the names check.
8. It prints no value from the settings file, and opens no database connection.
9. A tool of the wrong major version fails its check, and a version that differs from the documented one gives a warning, each naming what was found and what is expected.
10. A certificate, a key or a name that the existing checks refuse fails its check in the doctor, with the existing message. The doctor and the serving commands use the same checks.

**Messages**

11. With Docker, `psql`, dbmate or Cargo missing, the command that needs it stops before doing anything, with one line that names the tool and points to `make doctor`. A role setup that fails for another reason still says "Role setup failed".

**Two checkouts**

12. With the project's container labelled for another folder, `make db-up` and `make db-down` each stop with the message of "Two checkouts". Nothing is started or stopped. With no settings file, none is created. With one, it is byte for byte unchanged, and no key is added.
13. With no container, and with a container labelled for this checkout, both commands proceed as today. With a caller's `COMPOSE_PROJECT_NAME` and `PGPORT`, a second database is made beside the first, as today.
14. A settings file that is refused is refused before any call to Docker.
15. Shown once with real containers, on disposable project names and ports: a second copy of the checkout is refused, the first copy's container was not restarted, and its data is unchanged. The recovery for a moved checkout works, and its volume and data are kept.

**The settings file**

16. Each row of "The settings file's protections, tested" has a committed test that passes, and that fails when its rule is removed.
17. By a stand-in of the test's own, as `backend/tests/tooling/link_key.rs` does: under `make prepare` the query tool receives neither the setup address nor the migration address; under `make seed` the seed receives neither the setup address nor the application address; and under `make check` and `make run` npm receives none of the three addresses and no link key (M1-26's finding O3). That the compiler and the tests receive no setup address is asserted already, and stays.

**Certificates**

18. Each certificate case of "Certificates and local HTTPS" has a committed test that passes, with the existing message, and nothing is started.
19. An interrupted renewal is reported with the folder to restore. A renewal that is not interrupted behaves as today.

**Starting and stopping**

20. Each case of "Starting and stopping" leaves nothing the command started, and nothing listening on 5173 or 8080, within five seconds, with the status and the message it has today. A program that holds a port is still running and listening afterwards.
21. On the final candidate, the owner closes a real Terminal window with `make dev` running. Five seconds later nothing the command started remains, and nothing listens on 5173 or 8080. The record says whether check F1 led to a change.
22. With the script killed outright, `make doctor` reports each left-behind server with its number, its command and its folder, and prints the command that stops it. The doctor signals nothing: in the gate, with a stand-in for the port's lookup that names a process the test started, that process is still running after the doctor.

**Onboarding**

23. In a disposable home folder, with only the documented tools on the path, following the onboarding steps that Codex's report proposes for the README, and the doctor's `Next:` lines, reaches a passing `make check`. The steps that change the computer, which are the authority's trust and the hosts file, are the developer's own, and are not run by any command.
24. Only macOS on Apple Silicon is claimed. The record states the limits of criterion 23: no second computer and no Linux system was used; Homebrew's tools, Docker Desktop, the trust store and the hosts file are the computer's own, and are not shown from nothing; the local HTTPS steps are not repeated; and the report says where the Rust toolchain and Cargo's programs came from under the disposable home.

## Failure scenarios

1. **A command changes what it did before.** Criteria 1 and 2.
2. **The doctor changes the computer:** it writes a file, starts something, runs mkcert or uses the network. Criterion 7.
3. **The doctor reports a problem as passed,** or stops at the first one. Criteria 5, 6 and 9.
4. **A secret appears in the doctor's output.** Criterion 8.
5. **A second checkout restarts or stops the first one's database.** Criteria 12 and 15.
6. **The guard blocks a database that is this checkout's own,** or the isolated database a verification makes. Criterion 13.
7. **A recovery deletes a database volume.** Criterion 15.
8. **A settings file that others can read gains a key, or an existing key is replaced.** Criterion 16.
9. **A process is left behind, or a program that holds a port is stopped.** Criteria 20 and 22.
10. **A weakened certificate check passes.** Criterion 18.

## Feasibility checks

Codex runs these before implementing, in disposable copies, and removes what it made. F1 and F2 stop the work when their stop condition is met, and are reported. F3 to F6 take the fallback their last column states, and are reported.

| # | Check | Expected | Stop if |
|---|---|---|---|
| F1 | **Closing the terminal.** In the experiment's arrangement, send a hang-up to the script alone, and then to `make` alone. Then run `make dev` under an interactive shell in a pseudo-terminal and close it, three times. Then the owner closes one real Terminal window with `make dev` running, and looks at the two ports five seconds later | The script alone: clean. `make` alone: the servers stay, which confirms the diagnosis. The interactive shell and the real window: clean. For the owner's part Codex gives the one command that lists what listens on the two ports, and the by-hand step that stops what a failed close left, since the doctor does not exist yet | Any of the first three steps gives another result than expected: report it before going on. Or the real window leaves a server. One small change is then tried once: the existing loop notices that its terminal is gone, and stops both. It must hold three times of three, must not block on a terminal that has hung up, and must not stop a run that has no terminal. If it does not hold, or more is needed, stop for the owner |
| F2 | **The label.** On a disposable project name: the label that the installed Compose puts on a container for its project's folder, and its value for `-f dev/compose.yaml`, in a path with spaces, through a symbolic link, and through a differently cased path. Whether Compose treats an empty `COMPOSE_PROJECT_NAME` as none. Then read, and only read, the same label on the existing development container | The label is present and names the checkout's own folder | The label is absent or changes between runs. **Or the existing development container names another folder: report it to the owner and change nothing.** The owner then decides whether to apply the documented recovery to it before the guard is used. Codex never does, and that container is never removed or recreated by this check |
| F3 | **A read-only doctor.** A prototype run in a disposable home folder and a disposable copy, with every file's checksum taken before and after, and the process list and the network watched, including for a name the hosts file does not hold. The same run settles where the Rust toolchain, Cargo's programs and Docker's client configuration come from under a disposable home | Nothing written, nothing started, nothing contacted | Any check cannot be made without writing, starting or contacting something. That check is then reported as "not checked", and the owner is told |
| F4 | **The Rust version.** How to learn whether the pinned toolchain is installed without causing it to be installed | A way that installs nothing | None is found. The doctor then reports only that Cargo is present |
| F5 | **Compose's floor.** The lowest version that honours the setting which keeps Compose from reading a settings file of its own, from Docker's documentation | A stated version | It cannot be established. The floor is then 5.5.1, stated as the lowest version verified |
| F6 | **The holder of a port.** The process number, the command, the working folder and the parent of a process that listens on a loopback port, for one's own processes, without `sudo` | All four are readable | One is not. The doctor then reports what it can, and never guesses |

## Required tests

- **In the gate, needing no Docker, database, browser or terminal:** the doctor's report with everything present and with each thing missing; that it writes nothing; that no settings value is in its output; that it signals nothing; the guard's three cases; the four messages for a missing tool; each row of the settings table; the credential assertions; each certificate case; and the renewal message.
- **The doctor's tests in the gate depend on nothing of the computer:** not the hosts file, not ports 5173 and 8080, which a running `make dev` may hold, not a Docker daemon and not an installed toolchain. The sandbox supplies stand-ins and substitutes the fixed paths, as it does for the folder of PostgreSQL's programs.
- **The earlier tests,** unchanged: they are the proof that every command still works.
- **By hand, recorded, once, in the final verification:** the doctor with the real tools, as criterion 7 has it; the reduced supervision set; the real two-checkout demonstration; the left-behind server found by the doctor; the disposable-home onboarding; and the owner's Terminal window.

## Verification

The steps are those of `AGENTS.md`, "Development workflow".

- **While implementing,** Codex runs the feasibility checks, focused tests as it builds, and `make check` once before it hands off.
- **The final verification, once,** by `$verify-task M1-22`, after Claude Code's static review has passed: on an exact export of the reviewed candidate, in a cleared environment with a disposable database, `make db-up`, `make migrate`, `make prepare` and `make check`; then each demonstration that "Required tests" lists as by hand. Its report gives the candidate's tree, the commands and their real output, the result for each criterion, the count of tests by program against the 169 and 60 inherited, and for every row whether it was run or reused.
- **The gate is not run again** by the review, the acceptance review or the closure. This task completes no plan checkpoint.
- **Nothing here runs or activates the checks workflow.**

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition, each fault below is shown once, in a disposable copy with that one change, to fail a named test or check, beside a passing control. None is committed, and nothing destructive is done to a real resource.

| # | Fault | Caught by criterion |
|---|---|---|
| 1 | The doctor writes a file | 7 |
| 2 | The doctor reports a missing tool as present | 6 |
| 3 | The doctor stops at the first failed check | 5 and 6 |
| 4 | The doctor prints a value from the settings file | 8 |
| 5 | The guard is removed: another checkout's project is started, and stopped | 12 |
| 6 | The guard refuses this checkout's own container | 13 |
| 7 | The refusal of a file that its group can read is removed: a key is appended | 16 |
| 8 | A key that is present is replaced on a second run | 16 |
| 9 | A missing `psql` is again reported as "Role setup failed" | 11 |
| 10 | A credential is left in the environment of the query tool, of the seed, and of the frontend's installer | 17 |
| 11 | A key whose mode is 640 is accepted by the certificate check | 18 |
| 12 | The doctor stops the process that holds a port | 22 |
| 13 | The guard asks Docker before a refused settings file is refused | 14 |

**What each demonstration depends on.**

- **A fault** depends on `dev/local.sh`, on the test file that catches it, and on `backend/tests/tooling.rs`, which holds the sandbox and the stand-in that every tooling test shares. A correction that changes none of a fault's files leaves its record usable. One that changes the script means every fault of the script is shown again.
- **The doctor with the real tools, the reduced supervision set, the two-checkout demonstration and the left-behind server** each depend on `dev/local.sh`, the `Makefile` and `dev/compose.yaml`, and the first also on `backend/examples/development.rs` and `frontend/vite.config.js`. Each is shown on the final candidate.
- **The owner's Terminal window** depends on `dev/local.sh` and the `Makefile`. It is observed on the final candidate.
- **A feasibility check** is made before implementing and is not repeated, unless the tool or the file it examined changes.

## Deferred, with its checkpoints

By the owner's decision of 2026-12-30. None of this is built here, and none of it is dropped.

**Deferred from this task:** full Linux developer onboarding; the development and serving commands on Linux, and their supervision under `dash`; Linux forms of the certificate, hosts and permission checks; a native Linux run; the activation of GitHub Actions; and production container builds and deployment verification. A portable form is welcome here only where it is as simple as the form it replaces.

The two checkpoints below are obligations before a later step. They are not the plan's checkpoints A to F, and neither brings an independent gate of its own.

**The Linux CI checkpoint,** before the checks workflow is adopted. The plan's section 8 holds the list, and M1-21 carries it. What CI needs of the tooling is the gate's path alone: `make db-up`, `make check`, the four actions on a test database, and the tooling tests. The certificates, the hosts file, mkcert, the serving commands and the doctor are not needed there. So Linux developer onboarding is not a prerequisite for deployment.

**The GCP checkpoint,** before the first deployed environment. M1-20, the prototype, verifies the approved architecture, and M1-21 carries the rest: the production image for Linux x86-64, and a graceful stop of the shipped program on a termination signal, which today it makes on an interrupt only.

**The findings deferred to this task, classified.** The completed tasks' records are left as they were written. This table is where each now stands.

| Finding | From | Class | Where it goes |
|---|---|---|---|
| O1, the settings-file rules have no committed test | M1-06 | Required now | Criterion 16 |
| O4, a read-only doctor | M1-25's review | Required now | Criteria 5 to 10 |
| O3, credential removal asserted in part | M1-26 | Worthwhile | Criterion 17 |
| O4, Compose's lowest version | M1-26 | Worthwhile | Check F5, and criterion 9 |
| O5, the tests' sandbox | M1-26 | Worthwhile in part | The third named change to the tests' setup, for the folder left behind and the removal that aborts. The default-port case is no longer justified: it writes inside its own sandbox |
| O1, a renewal cut off between its two renames | M1-25 | Worthwhile | Criterion 19 |
| No automated test of the shell's certificate checks | M1-25 | Worthwhile | Criterion 18 |
| O2, the key path uses macOS's `stat` and `ls` | M1-06 | Deferred | The Linux CI checkpoint |
| O1, a test needs the shell to pass a name that `dash` drops | M1-26 | Deferred | The Linux CI checkpoint |
| O3, a test assumes it is not run as root | M1-25 | Deferred | The Linux CI checkpoint |
| The tests start the script with `/bin/sh` | M1-26's review | Deferred | The Linux CI checkpoint |
| The development commands under `dash` | M1-19 | Deferred | Only if a developer needs Linux. Not CI |
| O2, a comment that holds a space is refused | M1-26 | No longer justified | The rule stays, by decision 8 |
| A key at mode 400 | M1-25's closure | No longer justified | The check stays exact |
| A `.DS_Store` in the certificates' folder | M1-25's closure | No longer justified | The recovery is in the README. It returns if a renewal is ever blocked in practice |
| mkcert asks Homebrew for a path | M1-25's closure | No longer justified as a fix | It is a rule for the doctor, which never runs mkcert |
| Administration through the container | M1-26 | No longer justified | The experiment measured it slower, with four failing tests |

## Pending after this task

- **M1-07** adds the scheduler's local stand-in and its generated secret, in the tooling as this task leaves it. Its own review settles where the stand-in runs. An existing settings file gains the secret as it gains the link key: as a new last line, with no existing line changed.
- **The Linux CI checkpoint and the GCP checkpoint,** above.
- **`README.md`** is updated by Claude Code at closure, from Codex's report: `make doctor`, the onboarding steps, a second database for a second checkout, the recovery for a moved checkout, the recovery for a left-behind server, and the renewal message it quotes.

## How this task moves

It is Approved. It follows the thirteen steps of `AGENTS.md`, "Development workflow": Codex runs the feasibility checks, with the owner's observation for F1, and implements on the branch above; Claude Code reviews statically with its independent reviewer; Codex runs the one final runtime verification; the owner makes the observation of criterion 21 on the final candidate; and Claude Code's acceptance review validates the evidence. One message from the owner accepts the task and authorizes its closure, and the owner merges the pull request by hand.

## History

The earlier text of this file is in Git, at `7b27addf6c80fc5751aa7667757cd9d70e96a889` and before. The plan's section 13 holds the decisions as they were made: "M1-22 added on 2026-12-28", "M1-22 reassessed early", and "M1-22 narrowed, reviewed and rewritten on 2026-12-30".

- **2026-12-28.** The owner decided to replace `dev/local.sh` with Cargo xtask, and the task was written for it: an independent Cargo package, the crates `signal-hook` and `libc`, a Node launcher for `make dev-frontend`, supervision in Rust with a small amount of unsafe code, two internal stages, and verification in a Linux container. It had 48 acceptance criteria, 15 feasibility checks and 25 deliberate faults. Its owner's decisions were numbered 1 to 9 and D1 to D9, with requirements R1 to R6.
- **2026-12-29.** After an early reassessment of the architecture, the owner kept the local architecture as M1-25 built it, reopened the rewrite, and approved three experiments by Codex before the formal review. M1-26 then built the protection of the database's destination and the reading of the settings file as data, which this task had planned as D3, D9 and R1.
- **2026-12-30.** Codex ran the three experiments. The owner narrowed the task to macOS reliability, onboarding and maintainability, and deferred Linux. The pre-implementation review, with the `architecture-reviewer`, returned "changes required before approval". The owner decided its eight points, and this text replaced the earlier one. An independent recheck found it ready with minor clarifications, which were applied, and the owner approved it.
- **Superseded by decisions 1 and 2 above:** the earlier decisions 1, 3, 6 and 7; D1, D2 and D4 to D8; and R2, R3 and R5. **Already built by M1-26, and inherited:** D3, D9 and R1. **Kept, by the script:** the earlier decisions 2, 4, 5 and 8, and R4 and R6.
