# M1-02: Restaurant isolation

Status: Completed. Accepted by the owner on 2026-12-22. It was approved by the owner on 2026-12-21 and implemented by Codex within this scope. "Completion", at the end, records the outcome.

| | |
|---|---|
| Depends on | M1-01 |
| Owner's decisions | P-1 approved, recorded in the plan's section 12. The owner's seven decisions and seven final clarifications of 2026-12-21 for this task are applied below and recorded in the plan's section 13 |
| Checkpoint | None |
| Estimate | Founder 12 hours. Codex about 4 hours of working time. Review about 1 hour, more for a correction round. The founder's hours already include approving the task and reading the review. Codex's and the review's time are not founder hours and are not added |

## Objective

Make it impossible for one restaurant's data to be read or changed in another restaurant's context, and prove it on real PostgreSQL before any business feature exists. This is the approved isolation design, built and tested as the first development step.

## References

- [data design](../docs/database/domain-and-data-design.md): section 1 for the four tables; section 2 "Identifiers", "Keys and references", "Time" and "Naming"; all of section 3, including "Location scope" (D-8), "Justified exemptions" and "Required isolation tests"
- `docs/adr/0002-restaurant-isolation-with-row-level-security.md`
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): section 2 for the second-location guard and the public code; section 5 for the commands; section 9 "Test support"
- `AGENTS.md`: "Security and tenant isolation"
- [M1-01](M1-01-backend-foundation.md), which this task builds on, and the files it created under `backend/` and `dev/`

## Scope

**Migrations**

- Migrations for `restaurant`, `location`, `owner_account` and `admin_account`, with only the fields M1 uses. These are the first migration files, so this task creates `db/migrations/` and `db/schema.sql`, and commits the first query metadata in `backend/.sqlx/`.
- The first migration also gives the application's role the right to read dbmate's own table, and nothing more on it. M1-01's health path needs that from the first real migration on.

**The restaurant set for a transaction**

- One setting, `app.restaurant_id`, holds the restaurant for the current transaction. It is set with the transaction-local form only, with the value passed as a bound value and never written into the statement's text. A session-wide setting is never used.
- One small database function reads it. Every policy reads the restaurant through that function and in no other way.
  - It is declared stable, never immutable, because its result depends on a setting.
  - It runs with the caller's rights, is owned by the migration role, and refers to nothing by an unqualified name.
  - Its outcomes are those of the data design: never set, or empty, means no restaurant; a value that is not a valid identifier is an error; a valid identifier is that restaurant.

**Row-level security**

- Enabled on `restaurant`, `location` and `owner_account`, each in the same migration file as its table.
- Each has the one standard policy, written for the application's role, covering every kind of statement, with the same condition for reading and for writing: the row's `restaurant_id` equals the restaurant set for the transaction. `restaurant` is the tenant itself, so its policy compares its own `id`.
- Policies are not forced on the table owner (D-7).
- **`admin_account` is the one justified exemption in this task.** It holds no restaurant's data and has no row-level security. dbmate's own table is the other table without it.

**What the application's role may do** (the owner's decision 1)

| On | The application's role is granted |
|---|---|
| `restaurant` | Reading |
| `location` | Reading |
| `owner_account` | Nothing, until an approved task needs it |
| `admin_account` | Nothing, until an approved task needs it |
| dbmate's table | Reading |
| The function that reads the restaurant | Execution |
| The two lookup functions | Execution |

- It is granted nothing else, and it is a member of no role.
- **The rule for every later task:** a migration grants the application's role only the reading, inserting, updating and deleting that the task needs, table by table. It never grants everything at once, and never truncation, references or triggers, because row-level security does not govern them.

**The resolver role and the two lookup functions**

- Two functions: location by public code, and list active locations. Each is a security-definer function owned by the resolver role, so that it runs with the resolver's rights.
- Each has a fixed search path that names only the system catalogue and the application's own schema.
- Execution is removed from everyone and granted to the application's role alone, in the same migration that creates the function.
- The resolver's read-only policy, for the resolver role and for reading only, on `restaurant` and `location`. **Not on `owner_account`:** that policy and its grants arrive in M2 with the sign-in lookup (the owner's decision 6).
- The resolver is granted reading on exactly these columns, and nothing else in the database:

  | Table | Columns |
  |---|---|
  | `location` | Identifier, restaurant, public code, status |
  | `restaurant` | Identifier, status |

- **How a function comes to be owned by the resolver** (the owner's decision 2). PostgreSQL lets a role give a function to another role only when it can act as that role, and when the new owner may create in the function's schema.
  - `dev/roles.sql` makes the migration role a member of the resolver role, with the option to act as it turned on, and with inheritance and administration turned off. `make db-up` applies it every time, so a local database made by M1-01 receives it too. The application's role is never given this membership.
  - A migration that creates such a function gives the resolver the right to create in the schema, creates the function, makes the resolver its owner, and takes the right away again, all inside that migration's one transaction.
  - Afterwards the resolver may use the schema, as every role may, and may not create in it.
  - The resolver still cannot sign in, cannot bypass row security and cannot write anything.

**The second-location guard** (D-8, the owner's decision 4)

- A partial unique index allows at most one location with the status `active` for a restaurant. Removing the index later changes no data, so several active locations stay possible when location isolation exists.

**In the backend**

- In `db`: the one way to open a transaction for a restaurant. Its first statement sets the restaurant as above. Typed wrappers for the two lookup functions. Nothing else in the application can obtain a connection.
- The opener's form for a device also carries that device's location, as a value the caller can read. It sets nothing further in the database. Until location policies exist (D-8) the database does not enforce the location, so every query made for a device will name it. No device and no location-owned table exists yet, so the proof of that is in M1-03 and M1-11, not here.
- **No way to reach the pool without a restaurant exists in a normal build.** A test that must observe a pooled connection with nothing set, or otherwise needs the private pool, lives inside the `db` module and is compiled only for tests (`#[cfg(test)]`). Nothing it uses to do so is compiled into a normal or release build: not a function hidden from the documentation, and not anything behind a Cargo feature.
  - These tests still go through the real function that opens a restaurant's transaction, and through the real pool and its real connections to a copied test database. They do not rebuild the opener's steps by hand.
  - The code that copies and removes a test database is shared between these tests and the tests in `backend/tests/`. It stays test-only.
- Module `restaurants`: the types for a restaurant and a location, and reading them inside a restaurant's transaction. It holds no function that nothing in this task calls.
- **Module `audit` is not created in this task.** It owns `owner_account` and `admin_account`, and the application's role has no access to either yet, so it would hold nothing. It arrives with the first task that reads or writes them.

**The seed and the standard test data** (one source for both)

- The three demonstration restaurants of the plan's section 9 are SQL files under `dev/`, with fixed identifiers. No file format is added that would need a new dependency.
- `cargo run --example seed`, run by `make seed`, executes them. It connects as the migration role, because in M1 a restaurant is entered by hand and no request creates one. Its statements are not checked queries.
- **Repeatable.** Each row is inserted, or brought to the file's values if it exists, by its fixed identifier. A second `make seed` changes nothing and says so. It never changes a public code.
- The test helper loads the same files into a test's own database. A test may add rows of its own.

**Changes to M1-01's files, which this task is allowed to make**

- `dev/roles.sql`: the membership above.
- `dev/local.sh` and `Makefile`: the `seed` and `prepare` commands, and the snapshot comparison in `make check`. `make migrate` and `make check` share one function in `dev/local.sh` that applies migrations. Nothing that writes the snapshot or the query metadata is added to it on `make check`'s path.
- `backend/tests/foundation.rs` and `backend/tests/support/`: the health tests are adapted, as "The existing health tests" below requires.
- `backend/Cargo.toml`: `chrono`, if a field of these tables needs it. It is the dependency the plan assigns to this task.
- `backend/src/http.rs`: how the logger's filter is applied, and nothing else. Added to this list by the owner on 2026-12-22, when the task was closed. "Completion" explains why.

## Out of scope

- The owner-account lookup by sign-in identity, and the resolver's policy and grants on `owner_account`. They are M2.
- Any access by the application's role to `owner_account` or `admin_account`.
- The lookup by number called (M1-15) and find due jobs (M1-07).
- Any HTTP route. Any sign-in. Any field marked as arriving in M2 or M3.
- Row-level policies by location. D-8 defers them, and the guard stands in their place. No multi-location behaviour of any kind.
- Repeating these tests on Cloud SQL. That needs a cloud database.
- Any new dependency other than `chrono`, any new infrastructure, and any view.

## Database changes

Every table follows section 2 of the data design: a version 7 UUID primary key generated by the database; `created_at`, and `updated_at` where rows change; a fixed set of values as text with a check constraint. Nothing cascades.

| Table | Fields in M1 | Rules |
|---|---|---|
| `restaurant` | Name, status | Status is `active`, `suspended` or `offboarded` |
| `location` | Restaurant, name, address, time zone, contact number, the LogicShades telephone number, the public code, tax rate in thousandths of a percent and tax method, one preparation time, the automatic acceptance limit in cents, status | Status is `active` or `inactive`. The LogicShades number may be empty, because no provider is selected, and is unique across the platform when present. Amounts and durations are not negative |
| `owner_account` | Restaurant, name, email, status | Status is `active` or `disabled` in M1. The alert number arrives in M2, with the alerts |
| `admin_account` | Name, email, status | No restaurant. Status is `active` or `disabled` in M1 |

**The public code** (the owner's decision 3)

- 3 to 40 characters: lowercase ASCII letters, digits and hyphens. A hyphen is never first or last. A check constraint enforces it.
- Unique across the platform.
- **It never changes once issued.** The database refuses an ordinary update that changes it, including one made by the migration role. This guards against a mistake. It is not a protection against the table's owner deliberately changing the schema, for example by removing the rule, and none is claimed.
- A public code never contains a period. Later credentials that begin with a public code use a period to separate it from their secret (the plan's section 2).

**Email** (the owner's decision 5)

- An email is stored in lowercase. A check constraint refuses any other form, and a unique key makes it unique across the platform, on `owner_account` and on `admin_account`.
- Administrator accounts and owner accounts stay two separate tables.
- So one email is one owner account, at one restaurant. An owner who runs several restaurants needs a different email for each. The approved account model is unchanged, and the data design records this for a later decision.

**Keys**

- `restaurant_id` on `location` and `owner_account`, as a declared foreign key to `restaurant`.
- A unique key on (`restaurant_id`, `id`) on `location` and on `owner_account`, which composite foreign keys can point at.

## Interface

None over HTTP. The interface of this task is the `db` module's functions.

## Acceptance criteria

Each refusal below is stated exactly, because a refusal for the wrong reason proves nothing.

| A statement by the application's role | The exact outcome |
|---|---|
| Reading another restaurant's rows, or reading with no restaurant set | No rows, and no error |
| Updating or deleting another restaurant's row | No row is changed. Read afterwards as the migration role, the row is as it was |
| Inserting a row for another restaurant, or with no restaurant set | An error with PostgreSQL's code `42501`, raised by the policy |
| Changing a row's `restaurant_id` to another restaurant's | The same error. A row cannot be moved |
| Any statement on a table it has no privilege on | An error with code `42501`, raised by the missing privilege |

**Isolation, on the real migrated policies**

- Every test in "Required isolation tests" of the data design that can exist before jobs and devices passes, as the application's real role, against populated data for two restaurants, one of which has a second location that is not active. They are named in the report: no restaurant set on a fresh connection; a connection reused after a commit; a connection reused after a rollback; two restaurants alternating on one connection; an invalid restaurant value; the wrong restaurant set; a row that refers to another restaurant's row; a table without a policy, or owned by the application's role; each of the two functions; the resolver's grants; and the resolver's policy.
- **Reading.** With restaurant A set, a statement on `restaurant` and on `location` with no filter of its own returns A's rows and none of B's. With B set, it returns B's and none of A's.
- **Writing, without widening what the application may do.** The application's role is granted no write on any table by this task's migrations. To exercise the migrated policies' write conditions, a test grants the application's role inserting, updating and deleting on `restaurant`, `location` and `owner_account` **inside its own copied test database only**, as the migration role. No migration and no shared database receives that grant.
  - Before that grant, each write is refused for lack of privilege.
  - After it, each row of the table above is shown, on each of the three tables.
- **Every refusal is paired with the same statement succeeding for the right restaurant,** in the same test: the same insert, update or delete, with restaurant A set and A's row. A test that only shows failures does not count.
- **A refusal by the policy is told apart from a missing privilege.** Where a write is refused by the policy, the test also shows that the application's role holds that privilege on that table at that moment.
- With no restaurant set, and with an empty one, every restaurant-owned table shows no rows and refuses writes as the table says. With an invalid value, a statement that examines or writes a row is an error, and nothing is read or written. This is shown on tables that hold rows, and on an insert.

**References between restaurants** (the owner's decision 7)

- The composite unique keys exist on `location` and `owner_account`.
- No table of this task refers to another restaurant-owned table, so the protection is proved on a fixture: a table created in the test's own database, with a composite foreign key to `location` on (`restaurant_id`, `id`). A row of restaurant A that names a location of restaurant B is refused by the key, with PostgreSQL's code `23503`. The same row naming A's own location is accepted.
- **Every later task that adds such a reference between real tables tests it on those tables.** M1-03 is the first.

**Connections and the pool**

All through the real `db` function that opens a restaurant's transaction, with a pool of one connection, so that the same database connection is reused. Each test shows that it was: the server's process identifier for the connection is the same before and after.

- After a commit, and after a rollback, the same connection has no restaurant set. A test inside `db` shows it: on that connection, with nothing set, nothing is visible.
- Two restaurants alternate on the one connection at least ten times each, running the same statement text each time, so that the statement is prepared once and reused. Each sees its own rows every time and never the other's.
- **A transaction fails halfway,** in three named ways. After each, the next transaction has no restaurant set until it sets its own, and another restaurant's transaction sees only its own rows.
  - A statement raises an error, and the transaction is rolled back.
  - The transaction is dropped without a commit or a rollback.
  - The request is cancelled while a statement is running.
- For the first of the three, the connection must be the same one. For the other two the pool may discard the connection and open another, and the test reports which happened.

**The catalogue test, which covers every table added later**

It inspects the database catalogue of a migrated database and fails when any of these is not so.

- **Every table in the application's schema is owned by the migration role.**
- **Every table has row-level security and the standard policy,** unless it is on the test's list of justified exemptions. That list is written in the test, with the reason for each entry, and holds `admin_account` and dbmate's table.
  - The standard policy is exactly one policy for the application's role, permissive, for every kind of statement, whose reading and writing conditions are both the standard condition on that table's restaurant column. For `restaurant` that column is `id`.
  - `restaurant` itself is checked. The check does not depend on a table having a column of any particular name.
  - The resolver's policies are a second written list in the test: one read-only policy for the resolver role, on `restaurant` and on `location`, and no other.
  - **Any policy that is on neither list fails the test,** whatever it permits. So does a policy that admits every row to the application's role, one that applies to everyone, and a second policy of any kind for the application's role.
- **The application's role's effective privileges are exactly the list in "Scope",** on every table and column, counting what it would get through any membership and through what is granted to everyone. It holds no truncation, references or trigger privilege anywhere, is a member of no role, and no privilege on any application table is granted to everyone.
- **The resolver's effective privileges are exactly its column list,** counted the same way. It holds no privilege on a whole table and no right to write. It may use the application's schema, which its functions need, and may not create in it or in the database. It cannot sign in, is not a superuser and cannot bypass row security.
- **The migration role's membership of the resolver role** has the option to act as it turned on, and inheritance and administration turned off. No other role is a member of the resolver role.
- **Every function in the application's schema is on the test's list,** with its expected owner, whose rights it runs with, its volatility and its search path. A security-definer function not owned by the resolver fails the test. The function that reads the restaurant is stable and runs with the caller's rights. Each lookup function's access list grants execution to the application's role and to no one else.

**The lookup functions**

- Each returns identifiers and, for the lookup by public code, an active flag, and nothing else.
- The lookup by public code matches exactly, returns at most one row, and returns nothing for an unknown value or for a value in another case.
- List active locations returns the active locations of active restaurants. It leaves out the test data's second location, which is not active.
- Called from inside a restaurant's transaction, each still returns only identifiers.
- Called directly, the application's role still cannot read a row of another restaurant, or any row with no restaurant set.

**The tables**

- A second active location for a restaurant is refused by the database, by an insert and by an update. A second location that is not active is accepted. Shown as the migration role.
- A public code is refused when it is too short, too long, has an upper-case letter or another character, or begins or ends with a hyphen. A second location with an existing code is refused, in another restaurant too. An ordinary update that changes a public code is refused for the migration role.
- An email that is not in lowercase is refused. A second account with an existing email is refused, in another restaurant too.

**The existing health tests** (M1-01)

Every copied test database now holds dbmate's table and real migrations. The two M1-01 tests that create that table themselves are adapted, and no assertion is removed or weakened.

- The three cases stay proven, each with the reason `migration_missing`: the table absent, where the fixture removes it; the table unreadable, where the fixture takes the grant away; and a known version missing beside a newer one.
- The test of the one health limit keeps both of its timed assertions.
- After `make migrate`, `/health` answers 200 with the real migrations. With the last one's record removed, it answers 503.
- The application's role can read dbmate's table and cannot insert into it, update it or delete from it.

**Migrations, the snapshot and the query metadata**

- Migrations apply from an empty database, in order. `make check` proves it each time it builds the template.
- `make migrate` regenerates `db/schema.sql`. Run twice, it leaves no difference.
- **`make prepare` is the one command that writes the query metadata** in `backend/.sqlx/`. It runs `cargo sqlx prepare` for the application and the tests, against the migrated working database. Run twice, it leaves no difference.
- **`make check` only verifies. It never writes `db/schema.sql` or anything in `backend/.sqlx/`,** so it cannot repair what it is about to check.
  - It fails when `db/schema.sql` differs from the schema of the freshly migrated template.
  - It fails when a checked query's stored metadata is missing, and when it is out of date.

## Failure and concurrency scenarios

- Two restaurants alternate on one connection, many times: each sees its own rows and never the other's.
- A transaction fails halfway, in each of the three ways above: the connection returns to the pool with no restaurant set, or is discarded.
- A lookup function is called from inside a restaurant's transaction: it still returns only identifiers.
- A table is added without a policy, with a policy that admits everything, or owned by the application's role: the catalogue test fails.

**Codex stops, reports exactly what PostgreSQL or the tool did, and proposes nothing further until Claude Code and the owner have decided, if:**

- the lookup functions cannot work under their owner's policies as the data design describes, which is the pending check of data design section 3; or
- the resolver cannot be made the owner of a function by the mechanism above; or
- any other check in the list below shows that a rule of this task cannot be met as written.

## Feasibility checks

Before implementing, Codex verifies each of these by running it, in disposable projects and isolated databases outside the repository, and reports what it found. None has been run. It removes what it created and says so.

1. Inside a security-definer function, the policies of the function's owner apply, and not the caller's.
2. The ownership mechanism works as PostgreSQL documents it: the membership with inheritance off, the right to create given and taken away in one transaction, and the function left owned by the resolver.
3. SQLx rolls a transaction back and leaves a clean connection after a dropped transaction and after a cancelled request, and what the pool does with such a connection.
4. Which database role the query check and `make prepare` must connect as, now that tables have policies and privileges. It is the application's role today. Reported before the first query is written.
5. dbmate creates its own table before it applies the first migration, so that the first migration can grant on it.
6. `db/schema.sql` is identical between two runs, and between the working database and the template, with the installed `pg_dump`.
7. With an invalid restaurant value, which statements are an error. A statement that examines no row may return nothing with no error. If so, the criterion above already says what is required.
8. `make run` and `make seed` still build when PostgreSQL is stopped, once checked queries exist. If a build would ask a database, it is made to compile from the committed metadata.

## Required tests

- Integration, as the application's role, in each test's own copied database: everything under "Isolation", "Connections and the pool" and "The lookup functions".
- Integration: the reference between restaurants, on its fixture.
- Integration: the catalogue test, with its lists of exemptions, privileges and functions.
- Integration: the guard, the public code and the email rules.
- Integration: the adapted health tests, and the application's rights on dbmate's table.
- Through `make check`: migrations from empty, the snapshot comparison and the query metadata check.

## Verification

`make db-up && make migrate && make prepare && make seed && make check`, then `make seed` a second time. The report includes the list of isolation tests and their results by name.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition, each of these is shown once, described in the report, and not committed:

- **The catalogue test fails** when a table is added without a policy, when a table is given a policy that admits every row, and when the application's role is granted truncation on a table.
- **A write test fails** when the policy's writing condition is removed from a table in the test's database.
- **The alternating test fails** when the function that reads the restaurant is declared immutable in the test's database.
- **`make check` fails, and leaves the files as they were,** in each of three cases: a query metadata file is removed; a checked query is changed without running `make prepare`; and `db/schema.sql` is changed by hand. After each, `git status` shows that `make check` wrote nothing.
- The report gives what each of the eight feasibility checks found.

## Completion

**Completed, and accepted by the owner, on 2026-12-22.** This section records the outcome. When the task was closed, nothing above it was changed except the status line and the one line added to the list of M1-01's files.

- **Implementation commit:** `e0a02b35349ce0f50f94142c30b5950ba49cd591`, "feat(backend): add restaurant isolation with row-level security (M1-02)", on the branch `task/M1-02-restaurant-isolation`. Twenty-five files.
- **Correction commit:** `2db97d8a65aa25a0dab56f615a6a9cdf917e612a`, "fix(backend): keep request and health logs once queries run (M1-02)". Two files. "The logging fault", below, explains it.
- **Independent review:** Claude Code's static reviews and rechecks, made on 2026-12-22 with the `architecture-reviewer`. One required finding was corrected: no test pinned what the two lookup functions return. Three optional findings were corrected at the owner's choice: the snapshot comparison included two version lines, several constraints had no test, and a failed copy of a test database ended the whole test program. The committed files are byte for byte the ones reviewed. The review report is not kept in the repository.
- **Runtime verification by Codex, 2026-12-22:** `make db-up`, `make migrate`, `make prepare`, `make seed` and `make check` passed, with 34 tests and none failed or ignored: 9 in the library, 12 in the foundation tests and 13 in the isolation tests. A second `make migrate`, `make prepare` and `make seed` left every file as it was, and the second seed said so.
- **Clean checkout, 2026-12-22:** the same commands passed in a fresh clone of the correction commit, with its own database, volume and ports and a build from nothing. With the built program running there, twelve requests each produced one `request` line with the response's own request identifier. Three failures with a migration record removed and one with the database stopped each logged `health_failed` once, with the right reason. The program answered 200 again after each, without a restart. No connection text, statement text or password appeared in the log.
- **No checkpoint** is assigned to this task.

### What the eight feasibility checks found

| # | Found |
|---|---|
| 1 | Inside a lookup function the resolver's policies apply. Called by the application's role with restaurant A set, the lookup by public code returned restaurant B's location, while a direct read still showed only A's rows |
| 2 | The ownership mechanism works as PostgreSQL documents it, on an empty database and on one that M1-01 made. The resolver is left owning both functions and unable to create in the schema |
| 3 | After a dropped transaction and after a cancelled request the pool kept the same connection, and it came back with no restaurant set. A replaced connection would also have been acceptable and was not seen |
| 4 | The query check and `make prepare` work as the application's role. No other role is needed |
| 5 | dbmate creates its own table before the first migration, so the first migration can grant on it |
| 6 | `db/schema.sql` is identical between runs, between the working database and the template, and on a separate empty cluster, with the installed `pg_dump` |
| 7 | With an invalid restaurant value, a read, an insert, an update and a delete on a table that holds rows are each an error with PostgreSQL's code `22P02`. A statement that examines no row is outside this guarantee, as the criterion allows |
| 8 | With PostgreSQL stopped, the application and the seed tool still build from the committed query metadata |

### The definition-of-done demonstrations

Each was shown once in a disposable copy and was not committed.

- **The catalogue test failed** for a table with no policy, for a policy that admits every row, for truncation granted to the application's role, and for a table owned by the application's role.
- **The write test failed** when a policy's writing condition was replaced by one that admits every row. Leaving the writing condition out would not have shown this, because PostgreSQL then uses the reading condition.
- **The alternating test failed** when the function that reads the restaurant was declared immutable: restaurant A's row was returned on restaurant B's turn.
- **`make check` failed, and wrote nothing,** when a query metadata file was removed, when a stored metadata file was made stale, when a checked query was changed without `make prepare`, and when a column was changed by hand in `db/schema.sql`.
- **The test of the built program's log failed** when the logger of the first commit was put back: it found 6 log lines where 13 were expected.

### The logging fault

The first commit was accepted on 2026-12-22 on a review that was wrong on one point, and the closure's clean-checkout verification then found the fault.

- **What happened.** From this task on, a build knows real migrations, so every health check runs a query. After each query the database library asks the logger whether a statement event is enabled, and emits none. With M1-01's filter, attached to the one output layer, that question left state behind and the next application log line on the same thread was dropped. A 200 on `/health` logged no `request` line, and a `migration_missing` failure logged no reason.
- **Why the tests passed.** They read the log through a logger installed for one test thread, where the fault does not occur. Only the logger that the built program installs showed it.
- **The correction.** The filter is applied globally, in `backend/src/http.rs`. A new test, `binary_logs_each_migrated_health_request`, starts the built program against a migrated copy and compares its standard output line by line.
- **Scope.** `backend/src/http.rs` was not among the M1-01 files this task could change. The owner approved the change on 2026-12-22, as the smallest correction of the fault.

### Observations carried forward

None of these changes this task's scope or its acceptance. The identifiers are those of the last review.

| Item | Observation | What happens with it |
|---|---|---|
| O2 | While the application reads dbmate's table, any error that PostgreSQL itself reports is logged as `migration_missing`. If the server ends the session during that read, the reason is wrong and the 503 is right | Deferred by the owner on 2026-12-22, until before the first deployed environment |
| O3 | The catalogue test looks at tables only. A view owned by the migration role would read past the policies, and the test would not notice. No view exists | Deferred by the owner on 2026-12-22, until the first task that introduces a view or a materialized view |
| Logging tests | A test that reads the log through a per-test logger cannot show a fault in the logger the built program installs | Recommended, and not yet decided by the owner: a later criterion about what the running program logs is tested on the built program |
| The test's own grant | The write test grants reading as well as inserting, updating and deleting, in its own copied database. It needs reading on `owner_account` | Accepted by the owner on 2026-12-22 |
| The snapshot comparison | `make check` compares `db/schema.sql` with the template's schema, leaving out the two header lines that record the PostgreSQL server and client versions | The plan's section 5 says so |
| `make prepare` | A build that starts while `make prepare` is rewriting the query metadata fails for lack of it. Seen once, in a disposable copy | `README.md` says not to run it beside another command |
| No account is seeded | The seed holds three restaurants and four locations. The application's role has no access to either account table yet | The first task that reads or writes an account adds its seed data |
| Cancellation | The cancelled-request test proves that the connection is clean before it is reused. It does not prove that PostgreSQL stops the statement at once | Nothing planned |
| Verified locally only | Everything here ran on the founder's computer. The resolver role, the ownership mechanism and the policies are still to be repeated on Cloud SQL, which may limit what roles can do | When a cloud database exists |
| A changed public code in a seed file | If a seed file's public code were changed, the database's rule would refuse it and the whole seed would stop | Nothing planned. A public code never changes |
