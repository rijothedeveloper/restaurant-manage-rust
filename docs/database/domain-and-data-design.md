# Domain and data design

Status: Phase 2B closed on 2026-12-20 under the owner's authorization. This document holds all thirteen sections of the domain and data design. The owner approved all 28 of its decisions that day, some conditionally or provisionally. They are listed under "Decisions". Phase 2C and Phase 2D have since closed. Phase 2D, on 2026-12-21, added one table and the sign-in fields, by the owner's decision S-22: they are marked "2D" where they appear.

Nothing described here has been built or run. Every test and every provider question is listed under "Outstanding verification".

## How to read this document

- It is the logical design of the data: what is stored, who owns it, and the rules that keep it correct. It follows the approved [system architecture](../architecture/system-architecture.md) and ADR-0001 to ADR-0005.
- It contains no SQL, no migrations and no code. Names of tables and fields are proposals, written in the naming convention of section 2.
- Requirements are cited by identifier, for example C7, from [capabilities-and-requirements.md](../product/capabilities-and-requirements.md). "Plan" means the [MVP scope and delivery plan](../product/mvp-scope-and-delivery-plan.md).
- "Outstanding verification" lists every test and open question, with the milestone that settles it. None has been performed.
- Sections 1 to 6 are the foundation. Sections 7 to 13 cover consent and messaging, callbacks and catering, calls, payments, usage, reporting and administration. "All proposed tables" lists every table with its milestone.

| Label | Meaning |
|---|---|
| **Approved** | Already decided by the owner, in the requirements, the architecture or an ADR |
| **Recommended** | A proposal in this document. Its status is in the "Decisions" register, which is the authority on what is approved |
| **Provisional** | A value or assumption to be confirmed by measurement or evidence |
| **Verified** | Read from official documentation on 2026-12-20. Sources are at the end |
| **Pending** | Not yet run or tested. Nothing in this document has been verified at runtime |

Each section ends with the simplest reasonable alternative and the decisions it needs. All decisions are collected under "Decisions". Four independent reviews were done on 2026-12-20, and their findings are applied throughout. They are summarized under "Independent review".

## 1. Domain model and ownership

**Purpose.** To say what the main things are, which of them belong to a restaurant and which to one location, and which module is the only one allowed to change each.

**Business rules.**

- **Approved:** a restaurant is the tenant. No user or device of one restaurant can see or change another's data (A1).
- **Approved:** pilot restaurants have one location, and the distinction between restaurant and location is kept from M1 (architecture, "Restaurant isolation").
- **Approved:** three roles. The owner signs in individually. Staff have no accounts and work on an authorized shared device. The LogicShades administrator is a platform role (A2, A6).
- **Approved:** a device works for one restaurant and one location. A location has one primary alert device (A2, ER3).
- **Approved:** capabilities are sold individually, per location (A5). Channels are controlled independently by LogicShades and by the owner, and the most restrictive setting wins (A3).
- **Approved:** what a channel does at any moment is computed by the channel state rule (ER1). It is never stored.

```mermaid
erDiagram
    restaurant ||--o{ location : has
    restaurant ||--o{ owner_account : has
    location ||--o{ device : authorizes
    location ||--|| location_subscription : has
    location ||--o{ location_channel : configures
    location ||--|| location_ordering_state : has
    location ||--o{ ordering_pause : records
```

**Entities.**

| Entity | Belongs to | What it holds | Important constraints | First needed |
|---|---|---|---|---|
| `restaurant` | Itself: the tenant | Name, status (active, suspended, offboarded), and from M2 the messaging profile reference and registration status (section 7) | | M1 |
| `location` | Restaurant | Name, status (active, inactive in M1), address, time zone, contact number, the LogicShades telephone number that calls arrive on and texts are sent from, the verified staff number where one is used (D3), the public ordering address, which is also the location's public code (section 3), the tax rate and method (section 2), the preparation time for each rush level (C6), the automatic acceptance limit, the payment configuration and its two permissions (F3), the cash discount notice (F7), whether catering inquiries are taken (G4), and in M3 the Helcim business account and processing account references, the credential's secret name, and the no-show policy with its version (section 10) | The public code and the LogicShades number are each unique across the platform. The public code never changes once issued, because credentials, links and QR codes carry it. The database refuses an ordinary update that changes it, the migration role's included, which guards against a mistake and not against a deliberate change of the schema by the table's owner. It is 3 to 40 characters: lowercase ASCII letters, digits and hyphens, with no hyphen first or last (owner, 2026-12-21). At most one location of a restaurant is active, by a partial unique index, until location isolation exists (D-8) | M1 |
| `owner_account` | Restaurant | Name, email, the number for alerts, status (active, disabled, held after a restore, or frozen during a disputed recovery). From M2, for sign-in (2D): Google's identifier for the user, which is the sign-in identity; the time from which the account's sessions are valid; the enrolled second factors as last recorded; until when the account is restricted; until when an enrolment window is open; the hash of the recovery code; and when each contact detail last changed | Email stored in lowercase and unique across the platform (owner, 2026-12-21). One email is therefore one owner account at one restaurant, and an owner who runs several restaurants needs a different email for each. Letting one person own several restaurants under one sign-in would need a separate table joining accounts to restaurants, which is a later decision and is not designed. Google's identifier unique | M1 minimal |
| `admin_account` | The platform | The LogicShades administrator. No restaurant. From M2, the same sign-in fields as an owner account, without the recovery code and the restriction | Kept in a separate table from owners. Email stored in lowercase and unique. Status is active or disabled in M1 (owner, 2026-12-21) | M1 minimal |
| `console_session` | Restaurant for an owner's session. The platform for an administrator's | One signed-in session of an owner or of the administrator (2D, decision S-22): identifier; the hash of its secret; the owner account and its restaurant, or the administrator account; when it was created; last activity; latest possible expiry; the sign-in time at Google; the last successful verification at Google; the last fresh authentication; and when and why it ended | Exactly one principal: an owner account with its restaurant, or an administrator account with no restaurant. Never both and never neither. Several sessions may exist for one account. An ended session is never revived | M2 |
| `device` | Location | Name, credential (stored only as a hash), status (active, revoked; and pending, for a device that has been issued a pairing code and has not yet paired, with that code as a hash, its expiry and its count of failed attempts: 2E, decision P-3), whether it is the primary alert device, last contact, last confirmed refresh, the readiness check it last passed, and when the owner was alerted that it had gone quiet | At most one primary alert device for each location | M1 |
| `location_ordering_state` | Location | The single row that acceptance locks (section 5): the current rush level with the service period it was set in, the day's order counter with its business date, and the change counter read by the order screen | One for each location | M1 |
| `location_channel` | Location | One row for the web and QR channel and one for the telephone channel: the owner's mode (Disabled, Information only, Automated), and for the telephone the answering mode. A platform restriction is held in `platform_restriction` only (section 13) | One row for each channel at a location | M2. In M1 every channel is treated as open |
| `ordering_pause` | Location | One row for each pause or closure: its kind (routine, safety, emergency), when it took effect, when and by whom it was recorded, when it expires, when and by whom it was cleared | At most one open safety pause and one open emergency closure for a location | M2 |
| `location_subscription` | Location | Subscribed or not for each capability, the agreed price, the start date, included AI minutes, the spending limit | One for each location | M2 |
| `audit_event` | Restaurant | An append-only record of financial, permission and configuration changes: who or which device, when, what changed | Never updated or deleted | M1 |

- A pause is **open** while it has not been cleared and its expiry, if it has one, has not passed. This is read with the clock, so a timed pause ends without any job.
- Telephone numbers are stored in one international format everywhere, from M1.

**Restaurant or location.**

| Belongs to the restaurant | Belongs to one location |
|---|---|
| Owner accounts; text consent and opt-outs (C8) | Devices and readiness; capabilities, subscription and usage allowance (A5); channels; menu, prices, tax and hours; pauses; quotes and orders; call summaries |

Payment configuration belongs to the location (D-24, section 10).

**Which module owns what.** Only the owning module changes an entity. Other modules ask it.

| Module | Owns |
|---|---|
| Restaurants and locations | `restaurant`, `location`, `location_subscription`, `location_channel`, `device` |
| Sign-in and audit | `owner_account`, `admin_account`, `console_session`, `audit_event` |
| Menu, hours and availability | Everything in section 4 except the calculation |
| Pricing and tax | The calculation only. It owns no table |
| Ordering | `location_ordering_state`, `ordering_pause`, and everything in section 5 |
| Messaging and consent | `text_consent`, `text_consent_event`, `text_message` (section 7) |
| Callbacks and catering | `callback_request` (section 8) |
| Telephone and AI conversations | `call_record` (section 9) |
| Payments and refunds | `payment`, `payment_return`, `external_payment_entry`, `reconciliation_day` (section 10) |
| Reporting and usage | `usage_month`. It reads the other modules' tables and changes none (sections 11, 12) |
| Platform administration | `platform_restriction` (section 13) |
| Job runner | The `job` and `provider_event` tables (section 6) |

**Failure scenarios.**

| Scenario | Expected outcome |
|---|---|
| A second device is made primary while one already is | The change replaces the first in one transaction. Two primaries can never exist. The new one is not ready until it passes the readiness check (ER3) |
| A revoked device presents its credential | Refused. Its last contact no longer counts toward readiness |
| A restaurant is suspended | Channels compute to Disabled (ER1). Existing orders stay visible |

**Future native POS.** Restaurants, locations, devices and the audit trail are reusable as they are. Nothing is added for it.

**Simplest alternative.** One table for owners and administrators with a role field. Rejected: an administrator row would have no restaurant, which complicates every isolation rule for a saving of one table.

**Decisions.** D-1, D-2.

## 2. Database conventions

**Purpose.** One set of rules that every table follows, so that an AI coding agent produces consistent schema and one reviewer can check it.

### Identifiers

- **Approved** (D-3): every table's primary key is a version 7 UUID generated by the database. **Verified:** PostgreSQL 18 has a built-in function that "generates a version 7 (time-ordered) UUID".
  - It reveals no counts, it can be created anywhere without coordination, which keeps the future offline hub possible, and it stays roughly in time order, which is kind to indexes.
- **An identifier is never a credential.** Knowing an order's identifier or number gives access to nothing (E7).
- **Public values are separate fields:**

  | Value | Form |
  |---|---|
  | Order number, spoken and shown to staff | A short number from a counter kept for each location and business day |
  | Private tracking link | The session's identifier and a keyed hash of it, made with a key the backend holds. **Corrected on 2026-12-28:** nothing about the link is stored, as the security design's section B has it. This row had said that a hash of a random value was stored |
  | Device credential, session | Long random values. Only hashes are stored |
  | Public ordering address | A readable name chosen at onboarding |

### Keys and references

- **Recommended:** every restaurant-owned table carries `restaurant_id`. Every location-owned table also carries `location_id`.
- **Recommended:** a reference between restaurant-owned tables includes `restaurant_id` in the foreign key, and a reference between location-owned tables includes `location_id` as well. A row then cannot point at another restaurant's or another location's row, whatever the application does. **Verified:** PostgreSQL allows a foreign key to "constrain and reference a group of columns". This matters because foreign key checks "always bypass row security" (**Verified**), so row-level security alone does not stop such a reference.
- Every relationship is a declared foreign key, with one stated exception: a job names its subject by kind and identifier (section 6). Nothing cascades on delete.
- Uniqueness is declared in the database wherever a rule says "at most one", and is scoped to the restaurant or location.

### Time

- **Recommended:** every instant is stored with its time zone type, which PostgreSQL keeps as UTC (**Verified**). The database clock is the only clock used for deadlines. A time supplied by a browser or a provider is stored as information and never decides a deadline.
- **Deadlines use the time read after every lock is held.** **Verified:** PostgreSQL's usual time function gives the start of the transaction, while another "returns the actual current time". Acceptance waits for locks, so it reads the actual current time once the last lock is granted, and compares every deadline and the readiness rule with that. A request that waited cannot pass a deadline that expired while it waited.
- A location has a named time zone. Hours are stored as local times of day and are interpreted in that zone when they are evaluated, so daylight saving needs no stored adjustment.
- **The business day.** An overnight service period belongs to the day on which it began (Terms). **Recommended**, to cover the hours between service periods: a business day begins when the previous day's last service period ends, or at local midnight if there was none. A sold-out mark made before opening therefore belongs to the day about to open.
- The business day is stored as a plain date on each order, worked out once at acceptance.
- Every table has `created_at`. Tables whose rows change also have `updated_at`.

### Money, percentages and rounding

- **Approved:** money is never stored or calculated in floating point (AGENTS.md).
- **Recommended:** money is a whole number of cents. All amounts are US dollars, and no currency field is stored. A payment record later stores the currency the provider reports, to verify it (F5).
- **Recommended:** a tax rate is a whole number of thousandths of a percent, so 9.375% is stored as 9375. California's rates use three decimal places. Another state's precision is checked before a restaurant there is onboarded.
- **Recommended:** the way tax is calculated and rounded is a named setting on the location. The first and only method built is: tax on the order's taxable subtotal, rounded half up to the cent. A second method is added only when a pilot restaurant's POS is shown to calculate differently (B2, B3). Rounding must match the POS to the cent, so it cannot be left implicit.
- A line's amount is the base price plus the chosen options, times the quantity. The total is the food subtotal plus tax. A tip, in M3, is never part of the total and is never taxed (B3).
- **The calculation, exactly** (owner, 2026-12-26, task M1-05). The taxable subtotal is the sum of the line amounts of the items marked taxable, so an option is taxed as its item is. The tax is the taxable subtotal times the rate, plus 50000, divided by 100000, keeping the whole part: half up to the cent, once for the order, never for a line or a unit. Every addition and multiplication is checked, and a result that does not fit, or a negative amount or rate, is an error and never a total. The rate has no upper bound in M1. One is considered in M2, with the tax setting's editor. Whether a pilot restaurant's POS calculates and rounds the same way is still to be compared before the first pilot.
- Every calculated amount is stored where it was agreed. A quote and an order keep their line amounts, tax and total, with the rate and method used. They are never recalculated from the menu (B2).

### Deletion, retention and audit

Different kinds of record are kept for different reasons. Exact periods, and their legal verification, are left to 2D (Launch preconditions, I7).

| Kind of record | Examples | Rule |
|---|---|---|
| Financial and historical business records | Orders and their lines, order events, payments, returns, external payment entries, usage statements, audit events | Kept. **Approved:** amounts, outcomes and history are corrected only with new entries, never edited or deleted (AGENTS.md). The named personal fields on these rows are the one exception, below |
| Archived menu and configuration records | Menu items, modifier groups, hours, devices, pauses | Archived or ended, not deleted, while an order or audit record refers to them |
| Customer personal information | The pickup name and contact number on a session, order, callback or call record; free-text notes | Kept only as long as its purpose lasts (I2). It sits in few, named fields, so that it can be removed or made anonymous while the order's financial history stays. A deletion request can therefore be honoured without deleting an order (I7) |
| Consent and withdrawal evidence | Consent records and their history | Kept as evidence for as long as it may be needed to show that a text was permitted, and an opt-out is never forgotten while it is in force (C8). The period is a legal question for 2D |
| Temporary data | A verification code; a per-call credential; a session and its quotes when no order, payment, callback request or call refers to them | Deleted soon after they expire. A session or quote that anything refers to is business history and is kept |
| Operational jobs and technical logs | Finished jobs, provider event records, infrastructure logs | Deleted after a short period. They hold references only (section 6) |

- No retention or anonymization job is designed now. The design only makes sure that each kind can be treated separately.
- **Approved:** audit trails for financial, permission and configuration changes (AGENTS.md). They go to `audit_event`. What happens to an order goes to `order_event` (section 5).

### Naming

**Recommended.**

| Thing | Convention | Example |
|---|---|---|
| Tables | Singular, lower case with underscores | `menu_item` |
| References | The table name with `_id` | `location_id` |
| Instants | End in `_at` | `accepted_at` |
| Dates | End in `_date` | `business_date` |
| Money | End in `_cents` | `total_cents` |
| Yes or no | Start with `is_` or `has_` | `is_taxable` |
| A fixed set of values | Text with a check constraint, not a database enum type | `status` |

**Verified:** values of a database enum type "cannot be removed", and a new value "cannot be used until after the transaction has been committed". Text with a check constraint changes cleanly in an expand-then-contract migration.

### Migrations

- **Approved:** dbmate is the only way the schema changes, with a committed schema snapshot, and migrations stay compatible with the running version (AGENTS.md).
- **Recommended:**
  - One change for each migration file. **Verified:** files are named "`[version]_[description].sql`", and a migration runs "atomically inside a transaction".
  - Every file has a down section for local development. Shared environments only move forward.
  - A migration that creates a restaurant-owned table creates its row-level security policy in the same file.
  - Migrations run under the migration role, never the application's role.
  - The pipeline runs dbmate in strict mode. **Verified:** it will "fail if migrations would be applied out of order".

**Simplest alternative.** Ordinary numeric keys from a sequence, and `restaurant_id` only in the application's queries. Rejected: numeric keys leak counts and cannot be created offline, and without the composite reference one wrong identifier could link two restaurants' rows.

**Decisions.** D-3, D-4, D-5, D-6.

## 3. Multi-tenant isolation

**Purpose.** To make it impossible, in the database itself, for one restaurant's data to be read or changed under another's context.

**Approved rules** (ADR-0002): isolation in the application and in row-level security from M1; policies fail closed; the application's role does not own tables, is not a superuser and cannot bypass row security; migrations use a separate role; exemptions are stated and minimal; isolation tests run on populated data.

### Roles

| Role | Used by | Can do |
|---|---|---|
| Migration role | dbmate, in tests and at each release | Owns the tables. Creates and alters them. As the owner, it is not subject to the policies, which data corrections in migrations need |
| Application role | The backend | Reads and writes rows through policies. May execute the five functions below. Owns nothing, and has no superuser or bypass attribute. It cannot create a database, a role, a schema, a table or a temporary table (2E, task M1-01). Each migration grants it, table by table, only the reading, inserting, updating and deleting that a task needs. It is never granted everything at once, and never truncation, references or triggers, which row-level security does not govern. It is a member of no role (owner, 2026-12-21, task M1-02) |
| Resolver role | Nobody signs in as it. It only owns the five functions below | Has no superuser or bypass attribute, and no permission to write anything. It may read only the few columns those functions need, through a read-only policy of its own on four tables. The migration role is a member of it, able to act as it, without inheriting from it and without administering it, only so that a migration can make it the owner of a function. The application's role is never a member (owner, 2026-12-21, task M1-02) |

### The policy

- Row-level security is enabled on every restaurant-owned table. **Verified:** with security enabled and no policy, "a default-deny policy is used".
- Policies are not forced on the table owner (D-7). The application's role is never the owner, so it is always subject to them. A test confirms that it owns no table.
- One policy for each table, the same everywhere: a row is visible, and may be written, only when its `restaurant_id` equals the restaurant set for the current transaction. The policy covers both reading and writing. `restaurant` is the tenant itself, so its policy compares its own identifier.
- **One table has a second policy for the application's role:** `console_session` (2D, decision S-22). An owner's session row carries its restaurant and falls under the policy above. An administrator's session row carries no restaurant, so that policy never shows it. A second policy shows a row with no restaurant only inside a platform transaction, which the backend opens through one separate entry point that sets a platform marker for that transaction and never sets a restaurant. The second policy fails closed like the first: it applies only when the marker has exactly its one expected value and no restaurant is set. A marker that was never set, is empty, or has any other value shows nothing, and so does a marker together with a restaurant. So an administrator's session cannot be read in any restaurant's context, an owner's session cannot be read in a platform transaction, and with neither set nothing is visible. The owner chose one table for both kinds of session. Two tables would have needed no second policy.

### A missing, empty or invalid restaurant fails closed

- **Verified:** a setting that was never set on a connection reads as nothing, "in which case NULL is returned".
- **Verified, from the PostgreSQL mailing lists:** after a transaction-local value ends, the same connection no longer reads nothing. In Tom Lane's words: "Now it does exist, but its reset value is an empty string." The official documentation does not describe this, and he calls the wider practice "an undocumented, unsupported abuse" of a mechanism meant for extensions.
- The design therefore does not depend on which of the two a connection returns. Every policy reads the restaurant through one small function. It is declared stable, never immutable, because its result depends on a setting: an immutable function could be worked out once and kept in a stored query plan, and so carry one restaurant into another's transaction. Its outcomes:

  | The setting is | Result |
  |---|---|
  | Never set | No restaurant. No row is visible and no write passes |
  | Empty, on a reused connection | The same |
  | Not a valid identifier | An error. The transaction fails, and nothing is read or written |
  | A valid identifier | Only that restaurant's rows |

- **A risk, stated plainly.** Using a custom setting for the tenant is the common way to do this with PostgreSQL, and it rests on behaviour the project's maintainers do not document. The tests below run on every change and on every PostgreSQL upgrade. If the behaviour ever changed, they would fail before deployment.
- **Verified locally in M1-02, on 2026-12-22,** on PostgreSQL 18 with SQLx. A fresh connection reads nothing. A reused connection reads nothing after a commit, a rollback, a statement error, a dropped transaction and a cancelled request. An invalid value is an error on a read, an insert, an update and a delete. The tests run in `make check` on every change.

### The tenant context with SQLx

- Every unit of work is one short transaction. Its first statement sets the restaurant for that transaction only, with the value passed as a bound value and never written into the statement's text. **Verified:** with the local flag, "the new value will only apply during the current transaction".
- A commit or a rollback ends the setting. **Verified:** SQLx rolls a transaction back when it is dropped unfinished.
- Session-wide settings are never used.
- The backend has one way to open a tenant transaction, and it takes the restaurant and, for a device, the location. Business modules cannot reach the connection pool any other way. This is a rule for the code and for review.
- No provider call and no voice connection happens inside a transaction (ADR-0003).

### Location scope

**Approved conditionally** by the owner on 2026-12-20 (D-8).

- Restaurant isolation is enforced by row-level security and by application checks from M1.
- Location ownership and references are enforced from M1: every location-owned row carries its location, references include it (section 2), and a device's session reaches only its own location.
- **A second location cannot be activated** for any restaurant until location isolation exists in the database policies and its tests pass. Until then the guard refuses it.

### Justified exemptions

Some work must happen before the restaurant is known, or across restaurants. The first draft listed nine exemptions. Reviewed one by one, five are unnecessary, and one that was missing is added.

**How five were removed.** Every credential that LogicShades itself issues begins with the location's public code, followed by a long random secret. A period separates the code from what follows, and a public code never contains one (owner, 2026-12-21). The code is not secret. The backend reads the code, resolves the location with the one public lookup below, sets the restaurant, and only then looks the secret's hash up as an ordinary query under the policy. A forged code finds nothing.

| First-draft exemption | Verdict | Reason |
|---|---|---|
| Location by its public ordering address or code | **Kept** | A customer, a device or a link arrives with only this |
| Location by the number called | **Kept** | A call or a text arrives with only a telephone number |
| Owner account by sign-in identity | **Kept.** The identity is Google's identifier for the user (2D) | An owner signs in before any restaurant is known |
| Find due jobs | **Kept**, reduced to reading | The runner must find due work across restaurants. It no longer claims anything |
| List active locations | **Added** | Recurring work and the administrator's views must go through every restaurant |
| Find overdue confirmations | **Added** on 2026-12-31, with M1-09, and built by it | The scheduled call must make an expired confirmation final in every restaurant, when its job no longer can. It reads, and returns the quote's, the restaurant's and the location's identifiers and nothing else. It is the sixth function, built by M1-09, which the owner accepted on 2027-01-01. The text below was brought up to date at that task's closure |
| Session by its hash | Removed | The session credential carries the public code |
| Device by its credential hash | Removed | The same |
| Call session by the provider's call reference | Removed | The per-call value given to the provider carries the public code |
| Ordering session by its private link | Removed | The link is under the restaurant's public address |
| Provider event by the provider's identifier | Removed | The restaurant is resolved first, by number or address, and the duplicate check then runs under the policy |

**The six functions.** Each is owned by the resolver role.

| Function | Reads | Returns | Why it cannot be avoided |
|---|---|---|---|
| Location by public code | The code field of `location` | The location and restaurant identifiers, and whether the location is active | The first request from any browser carries nothing else |
| Location by number called | The number field of `location` | The location and restaurant identifiers | A provider sends only the number |
| Owner account by sign-in identity | The identity field of `owner_account`, which holds Google's identifier for the user | The account and restaurant identifiers, and whether the account is active | Sign-in comes before the context. It is used once, when Google's token is exchanged for a session. Every later request carries a session credential that begins with a public code, and needs no lookup of this kind |
| Find due jobs | The kind, due time, status and claim expiry of `job` | The identifier, kind and restaurant of each job that is due and unclaimed, or whose claim has expired. **Approved by the owner on 2026-12-30, with task M1-07:** it is given the kinds the calling build knows and returns only those, at most 100 at a call, oldest due first, so that a job of an unknown kind can never crowd out the others | Dispatch is across restaurants. It only finds candidates. The application then claims each one under that job's own restaurant (section 6) |
| List active locations | The status fields of `restaurant` and `location` | Location and restaurant identifiers | The once-a-minute check, daily reconciliation and the administrator's views (sections 6, 12, 13) each then work through one restaurant at a time, under its own context |
| Find overdue confirmations | The status and the first-confirmation time of `quote` | The quote's, the restaurant's and the location's identifiers, for quotes that hold a recorded confirmation, are still current and were first confirmed at least the given time ago: at most 100 at a call, in the order of the quote's identifier, after the identifier it is given | The expiry sweep of the scheduled call is across restaurants. It only finds candidates. The application then decides each one in a transaction of that quote's own restaurant and location, and can only record an expiry (section 5) |

Rules for all six:

- **Least privilege.** The resolver role is granted only the fields listed, and nothing else in the database. A mistake inside a function cannot read an order, a customer or a payment.
- **Explicit permission to execute.** **Verified:** a new function can be executed by everyone by default. Each migration that creates one removes that, and grants execution to the application's role only, in the same transaction.
- **A trusted search path,** fixed on each function. **Verified:** it must "exclude any schemas writable by untrusted users".
- **Least information.** Identifiers and an active flag only, and for find due jobs the job's kind, which is a name fixed in the code and no restaurant's data. The three lookups take an exact value and return at most one row. None searches. Find overdue confirmations returns three identifiers for each quote, and no time, status or customer's data.
- **How they work under row-level security, with no bypass attribute.**
  - The restaurant policy on every table is written for the application's role.
  - Five tables carry a second policy, written for the resolver role and for reading only: `location`, `restaurant`, `owner_account`, `job` and, from M1-09, `quote`. Each is created, with its column grants, by the migration that adds the first function needing it: `location` and `restaurant` in M1-02, `job` in M1-07, `quote` in M1-09, and `owner_account` in M2 with the sign-in lookup (owner, 2026-12-21). **Verified:** a policy can be limited to named roles and to one kind of command, and policies that apply to a query are "combined together using the Boolean OR operator".
  - The resolver role is granted reading on the named columns only. **Verified:** PostgreSQL grants reading and updating column by column.
  - Each function runs "with the privileges of the user that owns it" (**Verified**), which is the resolver role. So inside a function the resolver's read-only policy applies, and outside it the application's role sees only its own restaurant. That the policies of the owning role, not the caller, apply inside such a function is not stated outright in the documentation. It was **verified locally in M1-02,** on 2026-12-22: called by the application's role with restaurant A set, a lookup returned restaurant B's location, while a direct read still showed only A's rows.

  | Function | Table and columns read | Writes |
  |---|---|---|
  | Location by public code | `location`: identifier, restaurant, public code, status | None |
  | Location by number called | `location`: identifier, restaurant, LogicShades number, status | None |
  | Owner account by sign-in identity | `owner_account`: identifier, restaurant, sign-in identity, status | None |
  | Find due jobs | `job`: identifier, restaurant, kind, due time, status, claim expiry | None |
  | List active locations | `location` and `restaurant`: identifiers and status | None |
  | Find overdue confirmations | `quote`: identifier, restaurant, location, status, first-confirmation time | None |

- **How a function comes to be owned by the resolver** (owner, 2026-12-21, task M1-02). **Verified:** to change a function's owner, "you must be able to `SET ROLE` to the new owning role, and that role must have `CREATE` privilege on the function's schema". The migration role's membership of the resolver role gives the first. For the second, the migration that creates a function gives the resolver the right to create in the schema, changes the owner, and takes the right away again, inside its one transaction. Afterwards the resolver may use the schema, as every role may, and may not create in it. **Verified locally in M1-02,** on 2026-12-22, on an empty database and on one that M1-01 had made.
- **The resolver never writes.** The first version had its job function mark jobs as claimed, which needed permission to update across restaurants. That is removed. The function only finds candidates, and claiming is an ordinary update made by the application under one restaurant's policy.
- **What this does and does not allow.** It allows the application to learn which restaurant a request belongs to, which jobs are due, which locations exist, and which confirmations are overdue, by their identifiers alone. It does not allow any read of an order, a customer, a payment, a message or a menu across restaurants, and no write at all.
- **Pending:** all of this is tried on Cloud SQL itself, not only locally, because a managed database may limit what roles can do.
- **Where each incoming request gets its restaurant.** A browser, a device, a private link and a Helcim notification carry the public code. A call, an incoming text and a delivery report carry the location's number. The voice provider's later requests carry the per-call value, which begins with the public code. The scheduled call carries none and works through the list. An owner signing in uses the sign-in lookup, and an owner's later requests carry a session credential that begins with the public code of one of the restaurant's locations. An administrator's credential begins with a fixed marker and is read in a platform transaction. A device being paired is opened from the owner's signed-in console.
- **A new exemption needs review** and a line in this table.

Other points:

- **A job's contents are read only after its restaurant is set.** The find function returns no business data.
- **Tables with no restaurant:** `admin_account`, `platform_restriction` and dbmate's own table. They hold no restaurant's data. `console_session` holds both kinds of row, kept apart by its two policies.
- **Recurring work is not stored as jobs.** The once-a-minute call runs the quiet-screen check and, once a day, reconciliation, by going through the list of locations.
- **The administrator** works inside one restaurant's context at a time, set explicitly and recorded as support access (section 13).

### Required isolation tests

Automated, in the pipeline, as the application's real role, with populated data for two restaurants, one of which has two locations. **Implemented in M1-02,** on 2026-12-22, for every row that can exist before jobs and devices, and run by `make check`. **The background job and the two job claims were implemented in M1-07,** on 2026-12-31, with the find function and the resolver's policy on `job`. Still to come: the device session and the credential with another location's code (M1-11); the lookup by number called (M1-15); and the resolver's function, grants and policy on `owner_account` (M2). In M1-02 the functions are two and the resolver's policy is on two tables.

| Test | Expected |
|---|---|
| No restaurant set, on a fresh connection | Reads return nothing and writes are refused, on every restaurant-owned table |
| A connection reused after a commit | The same, with no error |
| A connection reused after a rollback | The same, with no error |
| Two restaurants alternating on one connection | Each transaction sees only its own restaurant |
| An invalid restaurant value | An error, and nothing read or written |
| The wrong restaurant set | The other restaurant's rows cannot be read, inserted, updated or deleted. Each refusal is paired with the same statement succeeding for the right restaurant, and a refusal by the policy is told apart from a missing privilege |
| A row that refers to another restaurant's or location's row | Refused by the composite reference |
| A device session at one location | Reaches nothing at the other location |
| A background job | Sees only its own restaurant's rows |
| A table without the standard policy, unless it is one of the listed tables with no restaurant; a policy that admits every row; or a table not owned by the migration role | The build fails. Every table is checked, `restaurant` included |
| The application's role's privileges | Exactly those granted by name. Truncation, references or a trigger privilege, any membership, or any privilege granted to everyone on an application table, fails the build |
| Each of the five functions | Returns identifiers only, and for find due jobs the job's kind, the lookups for an exact match only, and none can be executed by any role but the application's |
| The resolver role's grants | Reading of exactly the listed fields. Anything more, or any permission to write, fails the build |
| The resolver role's policy | Present on the four tables only, and for reading only |
| A job claimed under the wrong restaurant | The update changes nothing |
| A job whose claim has expired | Found again, and claimable by one worker only |
| A credential with another location's code | Finds nothing |

**Failure scenarios.**

| Scenario | Expected outcome |
|---|---|
| A query forgets its restaurant filter | It returns only the current restaurant's rows, because of the policy |
| A code path forgets to set the restaurant | It reads nothing and its writes fail. The fault is loud and harmless |
| A new table is added without a policy | The pipeline fails before deployment |

**Applicability.** M1. All of it is tried with SQLx and the pool in the first development step, before D-7 is relied on. That step is M1-02, completed on 2026-12-22 on the founder's computer. The repeat on Cloud SQL is still to come.

**Simplest alternative.** Leave the lookup tables outside row-level security and let the application read them directly. Rejected: they would be readable in full by any faulty query. Five small functions give the least access for little effort.

**Decisions.** D-7, D-8.

## 4. Menu, pricing and availability

**Purpose.** To hold one menu and one set of prices for each location (B1), and to produce totals that match the restaurant's POS to the cent (B2).

**Business rules.**

- **Approved:** prices, tax and totals come from the system. The AI never calculates them (B1).
- **Approved:** six minimum tax capabilities: a rate for each location; taxable and non-taxable items; modifiers taxed as their item; tax added to the price; mixed orders; rounding that matches the POS (B3).
- **Approved:** no service fees, packaging fees, convenience fees or surcharges, and no discounts calculated by LogicShades. A genuine cash discount is disclosed and applied by the restaurant at pickup (B2, F7).
- **Approved:** an item that cannot be priced or taxed reliably is marked as needing staff, and an order containing it is not accepted automatically (B3, ER2).
- **Approved:** staff mark an item sold out for the day, and it resets for the next business day (B5).
- **Approved:** an allergy is never handled by menu data. A dietary attribute is the restaurant's own statement and never a safety guarantee (B7).
- **Approved for M3:** category schedules and dated exceptions to the hours. Category schedules come earlier only if the pilot restaurant needs them (plan, release matrix).

```mermaid
erDiagram
    location ||--o{ menu_category : has
    menu_category ||--o{ menu_item : contains
    menu_item ||--o{ item_modifier_group : uses
    modifier_group ||--o{ item_modifier_group : "used by"
    modifier_group ||--o{ modifier_option : offers
    location ||--o{ service_period : opens
    location ||--o{ hours_exception : overrides
```

**Entities.** All belong to one location.

| Entity | What it holds | Important constraints | First needed |
|---|---|---|---|
| `menu_category` | Name, display order, archived | | M1 |
| `menu_item` | Category, name, other names a customer may say, description, display order, base price, taxable or not, needs staff or not, the restaurant's dietary labels, sold-out state and the business day it is for, archived | Price is zero or more. The business day is present exactly when the state is "sold out for a named business day" | M1 |
| `modifier_group` | Name, the least and the most options a customer may choose, and whether the group is an item's sizes | Least is zero or more. Most is one or more and not below least. A size group has a least and a most of one | M1 |
| `modifier_option` | Group, name, price added, display order, archived | Price added is zero or more | M1 |
| `item_modifier_group` | Which groups apply to which item, in what order, and a copy of the group's size mark | A group appears once for an item. The copied mark is part of the link's reference to its group, so the two cannot disagree, and it lets a partial unique index allow an item one size group | M1 |
| `service_period` | The weekday it begins on, and four counts of minutes after that day's local midnight: opening, closing, ordering start and ordering stop | Weekday is 1, Monday, to 7. Opening is from 0 to 1439. Closing is after opening and at most 24 hours after it, so it may pass midnight. Opening is not after ordering start, which is before ordering stop, which is not after closing. One period for a location, weekday and opening | M1 |
| `hours_exception` | A date that is closed, or has special hours | Takes precedence over the weekly hours | M3 |
| `category_schedule` | When a category is offered | | M3 |
| `knowledge_entry` | A question and answer approved by the owner (B6) | Never a source of prices, hours or availability | M2 |

The tax rate and method, and the preparation time for each rush level, are fields on `location` (section 1).

**Design choices.**

- **Sizes and portions are a modifier group.** **Approved** by the owner on 2026-12-20 (D-9): a size is a group from which exactly one option must be chosen, and each option adds to the base price. There is then one price calculation for every item, and no separate product variant system. Spice levels and paid add-ons are groups too.
  - **The experience stays natural.** The menu editor lets the owner type each size's full price and stores the difference. The customer, on the web and by telephone, is shown and told the full price of each size, never an addition.
  - **A known limit.** An add-on whose own price depends on the size chosen is not represented. No approved requirement asks for it. If a pilot menu needs it, it is raised then.
- **A size group is marked** (owner, 2026-12-22, task M1-03). `modifier_group` carries a yes-or-no mark for "this group is an item's sizes". A rule read from the least and the most would not do: a spice level is also a group from which exactly one option must be chosen. A size group has a least and a most of one, and an item has at most one size group. Both are enforced by the database. The link between an item and a group carries a copy of the mark inside its reference to the group, so a link cannot be marked differently from its group, and a group's mark cannot be changed while an item uses it. The keys are listed in task M1-03.
- **How the prices combine,** with nothing counted twice (owner, 2026-12-22). Every option, a size included, is stored as what it adds to the item's base price. Every amount is whole cents.
  - **The price of one unit** is the base price, plus what each chosen option adds. That is the only calculation, and M1-05 owns it, with quantities and tax.
    - A regular item with no group: its base price.
    - An item with sizes: its base price plus the chosen size's addition.
    - A required group that is not a size, and each option chosen from an optional group: its addition is added, once each.
  - **What a customer is shown for a size** is the base price plus that size's addition, as one full price. The backend adds the two. The page shows the result and adds nothing to it.
  - **What a customer is shown for any other option** is what it adds.
  - **What an item with sizes shows as its own price** is the full price of its cheapest size that is not archived, marked as "from".
  - **An item with a required group that cannot be satisfied is not shown to a customer** (owner, 2026-12-22). A group is required when its least is one or more. It cannot be satisfied when it has fewer options that are not archived than its least. This holds for a size group and for any other required group. The rest of the menu is shown. An optional group with no option left is simply not shown, and its item is. The backend still knows every such item, group and option, so that an order is checked independently of what the page showed. **In a cart** (owner, 2026-12-26, task M1-05), such an item is answered with the problem `unavailable`, as an archived item and an item in an archived category are, and never with `choice_required`, because no valid choice exists. An archived option chosen on an item that can still be ordered is answered with `option_unavailable`. Whether an item can be ordered is one rule in `menu`, used by the public menu and by pricing.
  - **The server is the authority for every final price.** A shown price is for reading. A size's shown price is a full price and replaces the item's starting price. Every other option's shown price is an addition.

  | Masala Dosa, base price 899 | Stored addition | Shown |
  |---|---|---|
  | Size: Regular | 0 | `$8.99` |
  | Size: Large | 300 | `$11.99` |
  | Filling: Potato, from a required group | 0 | `+$0.00` |
  | Filling: Paneer, a required option that costs more | 150 | `+$1.50` |
  | Spice level: Hot, from a required group | 0 | `+$0.00` |
  | Extras: Extra sambar, from an optional group | 100 | `+$1.00` |
  | Extras: Ghee | 75 | `+$0.75` |
  | The item itself | | `$8.99`, from |

  | One unit | Calculation | Price |
  |---|---|---|
  | Masala Dosa, Large, Paneer, Hot, with Extra sambar and Ghee | 899 + 300 + 150 + 0 + 100 + 75 | 1524 |
  | Masala Dosa, Regular, Potato, Mild | 899 + 0 + 0 + 0 | 899 |
  | Masala Dosa, Regular, Paneer, Mild | 899 + 0 + 150 + 0 | 1049 |
  | Mango Lassi, base price 399, Large at an addition of 150 | 399 + 150 | 549 |
  | Plain Dosa, a regular item | 749 | 749 |

  The first is never 1199 + 300 + 150 + 100 + 75, because the 1199 shown for Large already holds the base price and the size's addition.
- **Groups are shared.** One "Spice level" group serves every item that uses it.
- **Structured preferences come first.** Preparation preferences are modifier options wherever practical (B7, E4). Free text is the exception, and on the web it sends the order to human review (section 5).
- **Sold out** is stored on the item as one of: available; sold out for a named business day; sold out until restored. "For the day" needs no job to reset it: when the business day changes, the stored day no longer matches.
  - An item is sold out at a moment when its state is "until restored", or when its state is "for a named business day" and that day is the business day of the moment. A day already past, or not yet reached, leaves it available. So an item marked for today is sold out at lunch, at dinner and in the hours after midnight that belong to today, and comes back when the next business day begins.
- **Hours, exactly** (task M1-03, with the owner's decision of 2026-12-22 on daylight saving).
  - **Storage.** A service period is a weekday, 1 for Monday to 7 for Sunday, and four whole counts of minutes after local midnight of that weekday, on the location's wall clock: opening, closing, ordering start and ordering stop. A count of 1440 or more is on the next calendar day.
  - **Business hours** are opening to closing. **Ordering hours** are ordering start to ordering stop, inside them. They are separate answers: a location can be open and not taking orders.
  - **An occurrence** is one period on one local date whose weekday is the period's. Each of its four local times is the date at midnight plus the count of minutes, as wall-clock arithmetic, and PostgreSQL turns each into an instant with the location's named time zone. Every rule below compares instants.
  - **A period runs from its start up to, and not including, its end.** The location is open at a moment when the moment is at or after an occurrence's opening instant and before its closing instant. It can take an order when the same holds for the ordering instants. An occurrence whose end is not after its start is never open. An occurrence whose ordering stop is not after its ordering start, once PostgreSQL has resolved both, never makes the location able to take an order and is never a next ordering start (owner, 2026-12-24). This happens to an ordering window that lies wholly inside the hour a spring change skips.
  - **A period that passes midnight** has a closing count above 1440, and its occurrence runs into the next calendar day. Sunday's runs into Monday.
  - **A day may have several periods,** such as lunch and dinner, and may have none.
  - **Periods of one location are not meant to overlap.** The database does not check it in M1, where hours are seed data. It is checked when hours can be edited. Where occurrences overlap, the location is open if any one says so.
  - **The next ordering start** is the earliest ordering-start instant that is later than the moment, among the occurrences of the local dates from the day before the moment's to fourteen days after it whose ordering stop is after their ordering start. It is therefore always later than the moment. Fourteen days reach the same weekday of the following week, and the week after if that one is lost to a clock change. A location with no period has none.
  - **Daylight saving.** Nothing is adjusted in storage. PostgreSQL's conversion decides, and its documented rule is: a local time in an hour that a spring change skips is given the offset in force before the change, so it falls after the gap; a local time that an autumn change repeats is read as standard time, the later of the two instants. So on the night the clocks go back, a period that starts at 1:30 am starts once, at the second 1:30, and a period open across the change is open for one hour longer.
  - **Precision.** Instants are compared as the database holds them. An instant shown to a customer is in whole seconds, with the part of a second dropped.
- **The business day, exactly** (task M1-03), following section 2. For a moment whose local date is D:
  1. If the moment is inside the business hours of an occurrence, the business day is that occurrence's local date. Inside two that overlap, it is the earlier date.
  2. Otherwise, if D has an occurrence and every occurrence of D has closed by the moment, the business day is D + 1.
  3. Otherwise it is D.

  So a mark made after tonight's close is for tomorrow, a mark made between lunch and dinner is for today, the hours after midnight of a period that passed midnight belong to the day it began, and a location with no period changes day at local midnight. The business day never moves backwards as time passes.
- **The rush level** works the same way. It is stored with the service period it was set in, and reads as Normal once that period has ended (C6). No job resets it.
- **No price history table.** A price change is recorded in `audit_event` with who made it and when (B1). The prices a customer agreed to live on the quote and the order.
- **Not built:** discounts, fees, tax-inclusive pricing, item-level preparation times, and ingredient or allergen data. None is in the approved scope for M1 to M3.
- **Photographs are deferred to M3.** **Approved** by the owner on 2026-12-20 (D-11): optional item photographs and the optional restaurant cover image stay in the commercial MVP (B1, E2), and arrive in M3. Object storage is not introduced in M1 or M2 for them. Storing them needs a decision on object storage at M3. The data cost then is one field on the item and one on the location.

**Historical snapshots.** A quote line and an order line copy what was agreed: the item's name, quantity, base price, whether it was taxable, each chosen option with its name and price, and the line total. The order also keeps its food subtotal, tax, total, tax rate and method. A line keeps a reference to the menu item for reporting, and never reads a price from it. The chosen options are kept on the line as structured data, not in a table of their own, because they are only ever read with their line.

**Transaction boundaries.** A change to the menu, a price, the tax setting or the hours, a sold-out toggle and a rush-level change each run in one transaction that takes the location lock (section 5), makes the change and writes the audit record.

**Failure scenarios.**

| Scenario | Expected outcome |
|---|---|
| The owner changes a price while a customer is checking out | See section 5: the change wins if it commits first, and the customer reconfirms |
| An item is archived after orders were taken | Those orders are unchanged. They hold their own copy |
| An item sells out after an order was accepted | The order is not changed (B5). Staff handle it |
| An order contains an item marked as needing staff | It is not accepted automatically (ER2) |
| An item is free, or an order has only non-taxable items | The calculation gives zero for that part. No special case |

**Applicability.** M1 for the menu, modifiers, weekly hours, the tax setting and sold-out items. M2 for rush levels and restaurant knowledge. M3 for category schedules, dated exceptions and photographs.

**Future native POS.** The menu, the modifier model, the tax setting and the one calculation are exactly what a POS sale would reuse. Nothing is added for it.

**Simplest alternative.** A separate table of size variants, each with its own full price. It is closer to how a POS lists sizes, and it means two price calculations instead of one. Not recommended.

**Decisions.** D-9, D-10, D-11.

## 5. Quotes, checkout and order acceptance

**Purpose.** To turn what a customer confirmed into exactly one accepted order, or into none, with every race settled by rule.

**Approved rules** (architecture, "Ordering correctness"): a quote is issued and saved by the backend; a confirmation is bound to the quote's revision, restaurant, location and session; the allergy answer and the confirmation are separate prerequisites; a superseded quote cannot be accepted; a retry returns the first result; everything is recalculated at acceptance; a change committed first wins; the stops stay distinct; and orders and payments have independent lifecycles.

```mermaid
erDiagram
    location ||--o{ ordering_session : serves
    ordering_session ||--o{ quote : "revises into"
    quote ||--o{ quote_line : has
    quote ||--o| customer_order : becomes
    customer_order ||--o{ order_line : has
    customer_order ||--o{ order_event : records
    customer_order ||--o{ order_flag : carries
```

**Entities.** All belong to one location.

| Entity | What it holds | Important constraints | First needed |
|---|---|---|---|
| `ordering_session` | The channel (web, QR, telephone); the web session credential, as a hash, or the call reference; the pickup name and contact number; when the number was verified (E6); the allergy answer and when it was given; web special instructions; the payment choice (at pickup or online); the choice about texts for this order; a version of these details that rises with each change; the verification code as a hash, with its expiry and attempts (E6); status | The allergy answer is one of: not answered, no, yes, uncertain. It starts as not answered | M1 |
| `quote` | Session, revision number, status, subtotal, tax, total, the preparation commitment, the kitchen note where a telephone order has one, when the customer's confirmation was first received, and the details version it confirmed | One current quote for a session. Revision numbers do not repeat within a session | M1 |
| `quote_line` | The snapshot described in section 4, with chosen options | | M1 |
| `customer_order` | The quote it came from; order number and business date; channel; status; pickup name and contact number; the totals snapshot; payment mode; a version that rises with each change to it; the times it was accepted, acknowledged, made ready, collected or cancelled; the cancellation reason; the pickup time given; a kitchen note | **At most one order for a quote.** The order number is unique for a location and business date | M1 |
| `order_line` | The snapshot, copied from the quote | | M1 |
| `order_event` | An append-only history: each status change or correction, from and to, the action and what it set, the order's version afterwards, when, and by which device or owner, or by the customer's session for acceptance and for an allergy disclosed after acceptance | Never updated or deleted | M1 |
| `order_flag` | Something on an order that a person must deal with: an allergy or safety warning, which blocks Ready or collection until staff resolve it (B7), or a call staff must make to the customer (C9). It holds who raised it, what it is, and its explicit resolution | Never removed, only resolved | M2 |

- The order table is named `customer_order` because "order" is a reserved word in SQL.
- The private link belongs to the session, not the order, because the same page must show a checkout that never became an order (E7, F5). **Corrected on 2026-12-28:** the session's row above no longer lists a hash of the link. Nothing about the link is stored: it is rebuilt from the session's identifier and a key.
- **These three tables are built in stages** (owner, 2026-12-28: a column that only a later task needs is left to that task). The exact columns, types, constraints and grants are in the tasks. M1-06 was approved by the owner on 2026-12-28. M1-23 is Draft.
  - [M1-06](../../tasks/M1-06-ordering-session-cart-details.md) creates `ordering_session` with its restaurant and location, the credential's hash, when it was made and when it was last used. The application's role may select and insert, and update the last-used time alone.
  - [M1-23](../../tasks/M1-23-cart-management-and-customer-details.md) adds the pickup name, the contact number, the allergy answer and when it was given, the choice about texts and when it was made, and the details version. It creates `quote` and `quote_line`. A quote keeps its taxable subtotal, the tax rate and the method beside its subtotal, tax and total, as section 2 requires, and its preparation commitment and its list of problems. Its only statuses are current and superseded.
  - M1-08 adds the quote's other statuses, when a confirmation was first received, the details version it confirmed and the recorded outcome. **Changed on 2026-12-31, by the owner:** M1-08 adds the statuses accepted and not accepted with the recorded outcome, its reason and its time. M1-09 adds when a confirmation was first received, the details version it confirmed and the status confirmation expired. **Decided on 2026-12-31:** it also records the normalized contact number with the confirmation, for the limit on confirmations, and [M1-24](../../tasks/M1-24-customer-data-retention-and-deletion.md) carries its retention. "Sent to review" is M2. M1-15 adds the channel and the call's reference, and makes the credential's hash optional. The kitchen note arrives with M1-16, and the QR channel, verification and web special instructions in M2.
  - **The order's tables are built in stages too** (owner, 2026-12-31). [M1-08](../../tasks/M1-08-confirmation-and-acceptance.md), which the owner approved on 2026-12-31, creates `customer_order`, `order_line`, `order_event` and `location_ordering_state`: an order with its quote, number, business date, status, version, pickup name, contact number, amounts, and the times it was accepted and is to be picked up; an event with its action, statuses, resulting version and the customer's session as its actor. An order refers to its location's ordering-state row, which is created on the location's first use and never removed. A quote's recorded outcome keeps the normalized contact number it was recorded with, for the limit on confirmations. M1-12 adds the times an order was acknowledged, made ready and collected, and the device as an actor. M1-15 adds the channel, and M1-16 the kitchen note, on the quote and on the order. The payment mode arrives with its second value, in M3, and cancellation in M2.
  - No task gives the application's role a delete on any of the three. Removing an ended session's data is [M1-24](../../tasks/M1-24-customer-data-retention-and-deletion.md)'s, which is Draft and must be complete before any real customer's data is processed.

**Quote status.** Current, superseded, accepted, sent to review, not accepted, or confirmation expired.

**Design choices.**

- **The cart is the quote.** **Recommended:** pricing a cart issues a quote revision. Changing the cart issues the next revision and supersedes the last. There is no separate cart table.
- **A pending order is a confirmed quote, not an order.** **Recommended:** no row exists in `customer_order` until acceptance succeeds. A checkout awaiting payment in M3 is a quote with a payment attempt attached. Everything that reads `customer_order` can then assume an accepted order, in every milestone, and the kitchen cannot see a pending one (F5).
- **A cart does not expire by itself** (D-12). No requirement asks for it, and acceptance recalculates everything, so an old quote cannot be accepted on stale terms.
- **Four different lifetimes,** never confused with one another:

  | Lifetime | Length | What ends, and how |
  |---|---|---|
  | The cart, which is the quote | No limit of its own | Only a newer revision ends it. Browsing and building a cart are not timed (F5) |
  | A confirmation of an order that needs no online payment first, including pay at pickup | At most 120 seconds from when the backend first received it as valid, by the database clock. **Approved provisionally**, D-28 | At or beyond 120 seconds a confirmation that has not produced an order expires. See "The life of an unpaid confirmation" below. A checkout paid online is not governed by this: its periods are the payment's, in the last row |
  | The private link | While the order or checkout is unresolved, and for a set period afterwards, with an upper limit counted from the order's business date so that an order nobody ever closed does not keep its link for ever. Both periods are set in 2D | It only ever shows status, and nothing can be confirmed or paid through it. After the period the page shows nothing. A session that led to no order, payment or callback loses its link when the session is deleted. **From 2026-12-28, by the owner's decision, it also loses it exactly 168 hours after the session was made,** checked by the server on every read, whether or not the row has been deleted |
  | The payment form and checkout, M3 | Ten minutes for the form, then five for an unknown outcome (F5) | Two stored times on the payment (section 10). Acceptance of a paid checkout checks the second |

- The web session credential, which lets a customer change a cart, confirm and pay, is separate from the private link and much shorter. Its lifetime is set in 2D.
- **Idempotency comes from the data.** The rule "at most one order for a quote" is a database constraint, so a duplicate is impossible even if the code is wrong. No idempotency key is taken from a browser or the AI (C12).

**Customer confirmation.** A confirmation is valid only when the quote is current and the session already holds an explicit allergy answer of "no", a pickup name and a contact number. When a valid confirmation first arrives, one short transaction records its time on the quote and writes a job to accept that quote. A confirmation that is not valid records no time, so it can anchor no grace period. The time is taken from the database clock and is set once. A retry never changes it. The request then attempts acceptance at once. If the backend stops in between, the job completes it, so a confirmed order is still processed after a dropped call (C1), and a failure is still recorded and reported where a permitted channel exists (C4). **Clarified by the owner on 2026-12-31:** a valid confirmation also names the session's latest revision and its current details version, and its cart has at least one line and no problem the customer must change. An empty cart, such a problem, a missing detail, a stale revision and an allergy answer that is not "no" never start the 120 seconds. The recording and its job are built in M1-09, and M1-08 builds acceptance as one synchronous transaction.

**What removing quote expiry preserves.**

| Rule | How it is still enforced |
|---|---|
| A superseded quote is rejected | By its status, at step 2. Time plays no part |
| A material change needs explicit confirmation | Step 7 reprices every time. Any difference issues a new revision, which the customer must confirm |
| The telephone grace period | Measured from the first confirmation time, which retries cannot move |
| The M3 checkout expiry | Its own fields on the payment (section 10): the form at ten minutes, and five minutes for an unknown outcome. A payment cannot be started on a quote until the full acceptance checks pass, so an old quote cannot be charged |
| The unknown-payment resolution period | Has no limit, and is independent of the checkout (section 10) |
| An old confirmation cannot create an order later | An unpaid confirmation expires 120 seconds after it was first received (D-28). The job written beside it is judged by the same stored time. A paid checkout is bounded by its own expiry instead |
| An invalidated web checkout cannot come back | A web quote is refused if any pause or closure was set after that revision was issued, even one since cleared (step 6). Only a new revision, freshly confirmed, can proceed |
| A private link gives no lasting access | It is read-only and ends a set period after the order is resolved |

**Atomic acceptance.** **For M1, from 2026-12-31:** the order in which M1's checks are decided, and which wins when several apply, is the nine steps of [task M1-08](../../tasks/M1-08-confirmation-and-acceptance.md), which the owner approved that day. It keeps the locks and their order below, reads the time after the location's lock, and decides the checks that need only the session and the quote before it takes that lock. One transaction, kept short, with no provider call inside it. **Approved** by the owner on 2026-12-20 (D-13): one lock for each location serializes everything that must be ordered to guarantee correct acceptance, and locks are always taken in the same order: session, then quote, then the payment where there is one, then location. Recording a return locks only its payment, so it can never wait on these in the opposite order.

1. **Lock the session.** Anything that changes the session's answers takes this lock too: the allergy answer, special instructions, the pickup name and the contact number.
2. **Lock the quote.** If it already became an order, return that order to the owning session. If it is superseded, refuse.
3. **Lock the location's `location_ordering_state` row.** Then read the actual current time (section 2). Every deadline below uses it. An unpaid confirmation first received 120 seconds or more before that time has expired, and nothing is accepted (D-28).
4. **Check the prerequisites:** an explicit allergy answer of "no", an explicit confirmation of this revision and of the current details version, a pickup name, a contact number, and for an unpaid web order a verified number (ER2). A telephone kitchen note that mentions an allergy sends the order to staff, as a second net behind the allergy answer (B7). The session's payment choice must match: a session with any payment that is started or unknown cannot be accepted as pay at pickup. A paid checkout needs a payment verified as successful, and the checkout's expiry must not have passed (section 10).
5. **Check the channel state** (ER1): the subscription, any platform restriction, the restaurant's status, the owner's mode for the channel, ordering hours, and the telephone rule for an online-payment-only restaurant (F3). The spending limit is not checked here. It applies when a call starts, and a call in progress finishes (section 11).
6. **Check the stops from the data:** an open emergency closure; a safety pause, including one that the orders show is due but nobody has yet recorded (section 6); a routine pause; and order screen readiness. **A web quote is also refused if any pause or closure was set after that revision was issued,** even one that has since been cleared. This is how a pause expires an open web checkout without any job, and why it is never reactivated (A4, F5). The customer reviews the order again, which issues a new revision.
7. **Price the same cart again from the current menu,** with the current tax setting and preparation time. If the total, the contents or the preparation commitment differ from the quote, issue a new revision for reconfirmation and accept nothing (C1, C4).
8. **Recheck what depends on the time:** business hours at the expected pickup time, and sold-out state for the business day.
9. **Apply the remaining eligibility rules:** the automatic acceptance limit, items needing staff, catering, and the unpaid-order safeguard (ER2, C12). The limit is compared with the food subtotal before tax, on every channel (owner, 2026-12-31).
10. **Write the order:** take the next order number, write the order with its lines and first event, mark the quote accepted, write the jobs that follow, and commit.

**The telephone grace period.** **Approved provisionally** by the owner on 2026-12-20 (D-14), for telephone orders only (A4, C1).

- A routine pause, or the end of ordering hours, that took effect after a valid telephone confirmation was received does not stop that order, provided acceptance completes within two minutes of the confirmation. Two minutes is the maximum.
- The window is measured from the first, trusted confirmation time. A retry never extends it.
- It passes only a routine pause and the routine cutoff. It never passes a safety pause, an emergency closure, an order screen that is not ready, an allergy restriction, a changed price, an unavailable item or any other mandatory condition in steps 4 to 9.
- A retry of a confirmation that already produced an order returns that order to the owning session, at any time.
- A web checkout gets no such allowance: a pause expires it.

**The life of an unpaid confirmation.** **Approved provisionally** by the owner on 2026-12-20 (D-28), as an explicit clarification of the rule that processing continues after a dropped call (C1). It applies to every order that needs no online payment before acceptance, including pay at pickup.

- **A dropped call does not cancel processing.** The confirmation is already recorded, with a job to complete acceptance, with or without the caller.
- **The first recorded decision is final.** Acceptance ends in one recorded outcome for that confirmation: accepted, not accepted with the reason, or sent back for reconfirmation as a new revision. The job acts only when no outcome was recorded, which means the backend stopped before deciding. It never turns a recorded refusal into an order, so a customer who was told that no order was placed does not later receive one.
- **The limit is 120 seconds** from the first valid confirmation the backend received. The time is set once. A retry returns to the same stored time and cannot restart it.
- **The check uses the actual current time, read after the locks are held** (step 3). A request that waited for a lock is judged by when it is finally decided.
- **At or beyond 120 seconds, a confirmation that has not produced an order expires.** Nothing can accept it afterwards. The quote is marked "confirmation expired", with the time, and no order exists.
- **An order already accepted stays accepted.** A retry by the owning session, at any time, is given that existing order. Expiry never undoes an acceptance.
- **A fresh confirmation is always possible.** The customer reviews the order again, which reprices it and issues a new revision, and confirms that deliberately. It starts its own 120 seconds.
- **It never widens anything.** D-28 does not extend the telephone grace period in D-14, which is the same two minutes and no longer. Inside the 120 seconds every rule still applies: a safety pause, an emergency closure, an order screen that is not ready, the allergy rules, a changed price, an unavailable item and every other eligibility rule.
- **Online payment checkouts keep their own rules:** the form's ten minutes, the checkout expiry and the unlimited resolution of a payment (section 10).
- **The customer is told where that is possible.** The expiry is recorded, and a "failed order acceptance" text is attempted through a permitted channel (C4, C9). The private page shows that no order was placed. Where no channel is permitted or the text fails, nothing more can be promised: the outcome is on the private page, and staff are asked to call. Because no order exists to carry a flag, that request is a `callback_request` with the reason "failed acceptance", pointing at the quote revision (C9, section 8).
- **By milestone.** The limit itself is in M1, where it is tested. In M1 the failed confirmation is recorded on the quote, with its status and time, and the call staff would be asked to make is simulated: shown, and not created, like the texts in M1. The `callback_request` table and the real staff callback workflow arrive in M2, as allocated. No table moves.
- **When the job cannot finish** (owner, 2026-12-31). A confirmation is never left undecided for ever after its job has used its attempts: once the database and the runner recover, an expired confirmation is made final even if the customer never returns, with the five-attempt limit kept. [M1-09](../../tasks/M1-09-completing-a-confirmation.md), approved by the owner on 2026-12-31, has how: each scheduled call, after its pass over the jobs, finds the confirmations that are recorded, undecided and past the limit, and records each expiry in its own restaurant's transaction. That find reads across restaurants, so it is a sixth justified exemption in section 3, read-only and returning identifiers alone. The moment a confirmation can no longer be accepted, at 120 seconds, is not the moment its expiry is recorded: the time of the outcome is when it was decided.

**How races are settled.** PostgreSQL's default isolation level, Read Committed, with these explicit locks (D-13). Everything that can change whether an order is acceptable at a location takes the same location lock: acceptance; setting or clearing a pause or closure; a channel mode change; a change to the menu, a price, the tax setting or the hours; a sold-out toggle; and a rush-level change. Each therefore happens strictly before or strictly after any acceptance. **Verified:** a lock waits for the other transaction and then sees "the updated version of the row". Each lock is taken by its own statement, so that the statements after it read data committed before the lock was granted.

| Race | Outcome |
|---|---|
| Two confirmations of one quote | The second waits, then returns the first's order |
| "Confirm" and an allergy answer of "yes" arriving together | The session lock orders them. If the answer is first, nothing is accepted. If acceptance is first, the answer raises the warning for an allergy disclosed after acceptance (B7). In M1 that warning is an `order_event`, shown on the order screen, with no resolution and no block on Ready or collection (2E, decision P-4). The flag, with both, arrives with `order_flag` in M2 |
| A price, tax or rush-level change against acceptance | Whichever takes the location lock first is first. If the change is first, repricing differs and the customer reconfirms. If acceptance is first, the order keeps its terms |
| A pause, closure or mode change against acceptance | The same lock. One set first is seen. An order accepted first stands |
| Two orders from one number, both unpaid | Serialized by the location lock, so the second sees the first and goes to staff (C12) |

Two things are deliberately not under the lock. The readiness heartbeat is written often and is only read by acceptance. The passing of time is handled by reading the actual current time after the last lock is granted.

Acceptance is short, and a restaurant takes tens of orders an hour, so one lock for each location costs nothing noticeable.

**Pauses and closures.** Each is a row in `ordering_pause` (section 1). The current state is whatever rows are open. Clearing one never touches another (A4).

**Order lifecycle.**

| From | To | By | Notes |
|---|---|---|---|
| (acceptance) | Accepted | The system | |
| Accepted | Acknowledged | Staff, or the owner with explicit kitchen confirmation (A2) | The pickup time may be set in the same action |
| Acknowledged | Ready | Staff | |
| Ready | Collected | Staff | |
| Acknowledged | Collected | Staff | Direct collection. No ready time is created (C2) |
| Accepted, Acknowledged or Ready | Cancelled | Staff or the owner, with a reason | Final. Never reversed (C11) |
| Ready | Acknowledged | Staff | Correction of a mistake (C10) |
| Collected | Its actual previous status | Staff | Correction of a mistake (C10) |

- A change is applied only if the order is still at the version it was shown at. A status alone is not enough, because a correction can return an order to an earlier status. A repeated or competing action from a second device does nothing (A2).
- No order changes status by itself after acceptance (C2).
- An unresolved allergy or safety flag blocks Ready, or collection, until staff resolve it explicitly (B7).

**Independent payment lifecycle.** An order records only how it is to be paid: at pickup or online. Whether money was received is never an order status. The record that staff collected payment at pickup, a payment exception and its resolution (F4), online payments, refunds and reversals are all in section 10, as entries that are added and never edited. A refund never changes an order's status (C11).

`order_event` also records what happens to an order beside its status: a correction, a change of pickup time, and the owner's decision that no refund is due (section 10).

**Failure scenarios.**

| Scenario | Expected outcome |
|---|---|
| The response to a confirmation is lost, and the customer retries | The same order is returned |
| The call drops after the customer confirmed | The job written with the confirmation completes acceptance (C1) |
| The backend is down for ten minutes after a confirmation | The job finds the confirmation expired. No order is made. The expiry is recorded, and telling the customer is attempted through a permitted channel (C4, C9) |
| A retry arrives at 130 seconds for a confirmation already accepted at 20 seconds | The existing order is returned |
| A retry arrives at 130 seconds for a confirmation never accepted | Expired. The customer may review and confirm again |
| The allergy question was never answered | Nothing is accepted. Silence is not "no" (B7) |
| Web special instructions are present | The quote goes to review, and no order or charge is made (E4) |
| The owner set the channel to Information only a second before the confirmation | Nothing is accepted. The grace period covers only a routine pause and the end of ordering hours, not a change of mode |
| The safety pause became due ten seconds ago and nobody has recorded it | Acceptance sees it and refuses |
| Acceptance fails after confirmation | No order exists. Telling the customer is attempted through a permitted channel, and the private page says so (C4, C9) |

**Applicability.** M1 for sessions, quotes, orders, lines, events and acceptance, with the channel and pause checks finding nothing to stop. M2 adds channel modes, pauses, flags, number verification, the web review route and the unpaid-order safeguard. M3 adds payment in front of the same acceptance.

**Future native POS.** `customer_order`, its lines, events and lifecycle are not specific to web or telephone. A counter sale would be another channel value. Not designed.

**Simplest alternative.** The strictest isolation level, with automatic retries, instead of explicit locks. It needs no lock ordering, and it makes every transaction retryable, which is harder to reason about and to test. Not recommended.

**Decisions.** D-12, D-13, D-14, D-15, D-28.

## 6. Background jobs and reliability

**Purpose.** To make delayed work survive restarts, to keep an outside effect to one attempt, and to make sure a late job can never let an unsafe order through.

**Approved rules** (ADR-0003): a job table in PostgreSQL, written in the same transaction as its cause; claims that expire; outside effects never blindly retried; safety worked out from the data; Cloud Scheduler as a recovery mechanism only.

**Entities.**

| Entity | What it holds | Important constraints | First needed |
|---|---|---|---|
| `job` | Restaurant and location; kind; its subject, named by kind and identifier; when it is due; status (pending, done, failed); attempts and the limit; who claimed it and when the claim expires; a short error note | It holds references only, never personal data | M1 |
| `provider_event` | The provider, the provider's own identifier, when it arrived, its restaurant and location | The provider's identifier is unique for that provider and restaurant. The check runs under the policy, after the restaurant is resolved | M1 for voice |

- A job's subject is not a declared foreign key, because jobs point at many kinds of record and are short-lived. A job whose subject is gone does nothing.
- A job is not made unique. It is written once, with its cause, and a repeat is harmless because every job reads the current state first. The guarantee against a second text or a second refund is on those records themselves, below.
- Readiness and outages need no tables of their own. They are fields on `device` (section 1).

**Claiming and recovery.**

1. The find function (section 3) returns the identifier, kind and restaurant of jobs that are due and either unclaimed or held under a claim that has expired. It changes nothing.
2. For each one, the application opens a short transaction under that job's restaurant and claims it with one update that succeeds only if the job is still unclaimed, or its claim has expired. The claim carries an expiry a short time ahead: 60 seconds, by the owner's decision of 2026-12-30, where it was first a few minutes.
3. If the update changed nothing, another worker has the job, and this one moves on.
4. The job runs, under the same restaurant's context.
5. A short transaction marks it done, only if this worker still holds the claim.

A call to a provider is given a time limit shorter than the claim. A worker whose claim has expired stops before it records anything, so a second worker never acts on an operation the first is still carrying out.

**Made exact on 2026-12-30,** by the owner's decisions on task [M1-07](../../tasks/M1-07-durable-jobs.md), which holds the full rules. Nothing above is changed by them.

- **Each claim has an identifier of its own,** written by the claiming update. "Still holds the claim" means that identifier is still on the row and the claim has not expired by the database's clock. It is checked when a success is recorded and when a failure is.
- **The attempt is counted by the claiming update.** A run that never reports, because its process stopped, still used an attempt. A job at its limit whose claim has expired is marked failed and is not run again.
- **A reported failure releases the claim** and makes the job due again after 30 seconds for each attempt made. At the limit it is marked failed.
- **One run is bounded,** by a limit shorter than the claim, and the runner cancels a run that passes it. One job runs at a time on an instance.
- **A job's function is given its own restaurant's transactions and nothing wider.**
- **Every job belongs to a restaurant and a location.**
- **A claim lasts 60 seconds.** It was first five minutes, which is longer than the 120 seconds a confirmation may take (section 5), so a job whose worker stopped could not be taken again in time. The shorter claim improves the chance of recovery and does not guarantee it.
- **A job may run again after an interruption,** and running it again never produces a second order, message or financial operation: that guarantee is on those records, as above.

| Situation | Outcome |
|---|---|
| The backend restarts in the middle | The claim expires, and the job is claimed again |
| Two instances | Both may find the same job. Only one claim succeeds |
| A job runs twice | It reads the current state first, and does nothing if the work is done |
| A job keeps failing | After its limit it is marked failed and shows as an exception (J8) |
| The scheduled call arrives twice | The second finds nothing unclaimed |

**Outside effects.** A text, a payment correction, a refund and a reversal each belong to a record of their own: `text_message` (section 7) and `payment_return` (section 10). **Recommended:** there is no general "operation" table. Each of those records carries the same five facts:

| Fact | Meaning |
|---|---|
| Our reference | A unique value created before the attempt and sent to the provider |
| State | Recorded, attempted, confirmed, failed, or unknown |
| When it was attempted | Committed before the provider is called |
| The provider's reference | Stored when the provider answers |
| When it was verified | Set only from the provider's own answer or records |

**What guarantees that a business operation happens once.** Jobs are not unique, so the guarantee does not come from them. It comes from the record of the operation itself.

| Risk | What prevents a second effect |
|---|---|
| The same job is created twice | Both jobs point at the same record. The record's uniqueness rule means there is only one: one text of a kind for an order and occurrence (C9), and one automatic correction for a payment (F5). The second job finds the work done |
| Two workers attempt the same operation | Each must first move the record from "recorded" to "attempted", in a statement that succeeds only if it is still "recorded". One succeeds. The other changes nothing and stops |
| A worker stops after the provider acted | The record is left in "attempted". It is never moved back to "recorded", so nothing sends it again |
| A claim expires with the outcome unknown | The next worker sees "attempted", and does not call the provider to act. It asks the provider what happened, using our reference. If the provider confirms, the record becomes confirmed. If the provider cannot say, it becomes "unknown" and shows as an exception for a person (J8) |

- Only a person, or the provider's own confirmed answer, moves a record out of "unknown". There is no automatic re-send from any state after "recorded".
- Whether each provider can be asked by our reference is a verification item for 2C.

**Safety pause without jobs.** **Approved** by the owner on 2026-12-20 (D-19): a safety pause cannot be cleared while any overdue unacknowledged order remains unresolved, and resumption is always explicit and authorized.

A location is safety-paused when either of these is true:

1. a safety pause row is open; or
2. an order reached its two-minute mark, which is two minutes after its acceptance, without being acknowledged or cancelled, and that mark falls after the last safety pause was cleared. It does not matter whether the order has been acknowledged since.

- The second test uses only times stored on `customer_order` and the clearing time of the last **safety** pause. Clearing a routine pause changes nothing here.
- The test looks at the two-minute mark, not the acceptance time. An order accepted before a pause was cleared, and still inside its two minutes at that moment, is therefore still watched afterwards.
- The pause row stores the moment it took effect, which is the overdue order's two-minute mark, as well as the moment it was recorded. The pilot's measures of pause duration use the first (C7).
- It is asked at acceptance, when the order screen polls, when a call starts, and when an order is acknowledged or cancelled. Whichever asks first records the pause row. The uniqueness rule on open safety pauses makes two askers at once harmless.
- The job that texts the owner is a consequence, not the gate (C7).

**The scenario, with no job and no checkout at 6:02.**

| Time | Event | State |
|---|---|---|
| 6:00 | An order is accepted | Open |
| 6:02 | The order is still unacknowledged. The job runner is down, the screen is not polling, and nobody tries to order | Nothing has recorded a pause yet. The second test is already true |
| 6:03 | Staff acknowledge the order | The acknowledgement asks the question. The order went three minutes, so the pause row is recorded now |
| 6:04 | Another checkout attempts acceptance | Refused: a safety pause is open. Had 6:03 somehow recorded nothing, acceptance would ask the same question and reach the same answer |
| Later | An authorized person resumes ordering explicitly | The pause is cleared. From now on, only two-minute marks that fall after this moment count |

| Variation | Outcome |
|---|---|
| The order is cancelled at 6:03 instead | The same. A late cancellation, like a late acknowledgement, records the pause |
| The order screen reconnects at 6:03 | Its first poll asks the question and records the pause. Reconnecting clears nothing |
| A second device takes over | The same. A takeover never resumes ordering (A2) |
| Three orders are overdue | One pause row. It cannot be cleared until every one of them has been acknowledged or cancelled |
| Staff try to resume with one still overdue and unacknowledged | Refused, with the order shown |
| A second order was accepted 30 seconds before the pause, and staff resume while it is 70 seconds old | Allowed: it is not overdue. If it then passes its own two-minute mark unacknowledged, a new pause is recorded |
| An order is cancelled at 1:59 | No pause. It was resolved before its mark |
| A test order | Treated like any order. Staff acknowledge or cancel it |

**Order screen readiness and acknowledgement.**

- A poll from the primary device updates its last contact. The poll also carries the last change counter the screen applied. A poll **confirms a refresh** when that counter equals the location's current counter, which is also true of an idle screen on which nothing has changed. A confirming poll updates the last confirmed refresh. The counter lives on `location_ordering_state` and rises with every change to anything the order screen shows: an order, a flag, a callback request, a pause or the ordering state.
- **The readiness check** (ER3) is stored on the device as the time staff confirmed hearing the alert, and the start of the service period it was done for. A check done before opening counts for the period about to open.
- **Readiness** is read from the data at acceptance: the primary device's last confirmed refresh is within 60 seconds, and its readiness check is for the current service period.
- **One alert for an outage.** When the once-a-minute check finds the primary device quiet during ordering hours, it alerts the owner and stores that time on the device. It does not alert again until the device has returned and gone quiet again (ER3). This is one field, not device monitoring.
- **Device contact is written at most every ten seconds** (D-18, provisional). The ten-second condition is applied to each of the two stored times separately: a poll updates last contact only if that stored value is more than ten seconds old, and a confirming poll updates last confirmed refresh only if that stored value is more than ten seconds old. Each is a conditional update, so no instance needs to remember when it last wrote.
  - **It cannot make a working device look unavailable.** Readiness reads the confirmed refresh. A working device confirms on every two-second poll, so that stored time is never more than about twelve seconds old: ten for the write interval and two for the poll. The rule needs sixty. Two application instances change nothing, because the condition is on the stored value. A slow write delays one update by its own duration.
  - **The discrepancy is one-sided.** The stored time is never later than the truth, and at most ten seconds earlier. So after a device really stops, readiness lapses between 50 and 60 seconds later. It can lapse up to ten seconds early, and never late.
  - **Recovery.** A returning device's first poll finds a stored time older than ten seconds and writes at once. Readiness needs a confirmed refresh, which the second poll supplies, so the location is ready again about four seconds after the device returns. Nothing is resumed by this: a safety pause still needs explicit resumption. **Amended on 2026-12-27** ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)). A WebSocket is now the order screen's primary means of live updates, and the request described here as the poll is its state read: on a fixed timer of 20 seconds while the WebSocket is healthy, a provisional figure, at once after a notice, twice after a reconnection, and every two seconds only as the fallback. The reasoning above was made for a two-second poll, and holds with other numbers: a working device's confirmed refresh is never more than about thirty seconds old, ten for the write interval and twenty for the timer, which is still inside the sixty-second rule; and a returning device is ready again after its two reads, in a few seconds. The ten-second write interval, D-18, is unchanged.
  - The three facts stay separate. The write interval applies to contact and to confirmed refresh. It has nothing to do with acknowledgement.
- **Acknowledgement** is only the status change in section 5. No contact and no refresh ever sets it.
- A newly designated primary device has no readiness check, so it is not ready until staff complete one.

**Transaction boundaries.** Claiming, running and completing a job are three separate short transactions. An outside effect is three as well: record, call with no transaction open, record the result.

**Failure scenarios.**

| Scenario | Expected outcome |
|---|---|
| A text was sent, and the backend stopped before recording it | The record stays "attempted". It is reconciled, not re-sent |
| The job runner is down for ten minutes | No unsafe order is accepted. Texts go late |
| A routine pause is cleared while an order is 90 seconds unacknowledged | At two minutes the safety pause still applies, because only a cleared safety pause moves the starting point |
| An order is acknowledged at three minutes, and nothing asked in between | The next asker records the safety pause, which then needs explicit resumption |
| A reminder falls due after the order was collected | The job rechecks the order, consent and opt-out, and sends nothing |
| The primary screen's requests arrive but its display is frozen | Its confirmed refresh stops advancing, and readiness lapses in 60 seconds |
| A duplicate provider notification arrives | The unique identifier rejects it, and no second job is made |

**Applicability.** The job table, claiming and `provider_event` are M1. The readiness check, the safety pause, outage alerts and real texts are M2. Payment corrections are M3.

**Simplest alternative.** One shared table for every outside effect. It looks tidy, and it would hold texts and refunds in one shape with loose references to their subjects. Not recommended: a refund deserves its own exact record.

**Decisions.** D-16, D-17, D-18, D-19.

## 7. Consent and messaging

**Purpose.** To send a text only when the customer has permitted it, to send each one once, and to keep evidence of consent and of every withdrawal.

**Business rules.**

- **Approved:** consent for order texts is held separately for each restaurant. Ongoing consent is the preferred direction, and asking on each order is the pilot fallback. There is one mechanism, not two (C8).
- **Approved:** declining texts for one order is different from withdrawing ongoing consent. An opt-out takes effect immediately, and only a re-subscription started by the customer restores it (C8, D5).
- **Approved:** verifying a number is never consent, and caller ID never proves identity (C8).
- **Approved:** the only customer notifications are the ten in C9. Each is sent at most once for an order, except a pickup delay.
- **Approved:** replies are limited to four cases, and there is no staff inbox (D5).
- **Provisional:** the conditions for reusing a stored consent, the wording, and what the provider handles itself all wait for provider and legal verification (C8). Nothing here assumes them.

```mermaid
erDiagram
    restaurant ||--o{ text_consent : holds
    text_consent ||--o{ text_consent_event : "history of"
    customer_order ||--o{ text_message : notifies
```

**Entities.**

| Entity | Belongs to | What it holds | Important constraints | First needed |
|---|---|---|---|---|
| `text_consent` | Restaurant | The telephone number; the current status (granted, opted out, lapsed, or temporarily suppressed after an ambiguous provider error, which is not an opt-out and is released only by the administrator with a recorded reason); its scope (one order, or ongoing); when it was given; the channel; the wording version | One for a restaurant and number | M2 |
| `text_consent_event` | Restaurant | Append-only history: granted, declined, opted out, re-subscribed or lapsed; the scope of what was granted; how it happened; the wording version; when | Never updated or deleted. This is the evidence (C8) | M2 |
| `text_message` | Location | The kind of message; who it is for; its subject, named by kind and identifier; the occurrence; the template version; the five facts of an outside effect; the provider's delivery report | **One message of a kind for a subject and occurrence** | M1, shown and not sent. M2, sent |

The customer's choice for the current order is held on the `ordering_session`: texts wanted, not wanted, or not asked. So is the verification code, as a hash with its expiry and attempts (E6). Neither needs a table of its own.

**The subject of each kind of text,** which is what makes it once-only:

| Kind | Subject | Occurrence |
|---|---|---|
| The order notifications in C9 | The order | One, except a delay, which counts up |
| Failed acceptance, and a payment outcome with no order | The ordering session | One for each outcome |
| Verification code | The ordering session | Each code issued, within the limit on attempts |
| Consent confirmation | The consent event | One |
| Reply to an unsupported message | The incoming provider event | One |
| Owner alert for an unacknowledged order or callback | The order or the request | One |
| Owner alert for a quiet order screen | The device | The time the outage began |
| Usage notice | The location | The month and the threshold |
| Catering notice to the owner | The request | One |

**Design choices.**

- **Whether an order text may be sent is decided at the moment of sending** (section 6): no opt-out is in force for that number at that restaurant, and the customer permitted texts for this order. A stored consent is reused only when its recorded scope is ongoing, and only under conditions that verification approves. Until then the customer is asked on each order, and each grant is recorded with the scope of one order, so that it can never later be read as ongoing.
- **Other kinds have their own rule.** A verification code is a separate purpose, never implies consent, and never passes an opt-out (C8, E6). Whether one may be sent at all after an opt-out is a legal question still open. A text to the owner rests on the owner's own agreement with LogicShades, and goes to the alert number held on the owner's account.
- **A text is sent from the location's own number,** so a reply or a delivery report arrives with a number that identifies the restaurant (section 3).
- **The private link and the code are never read back from the database.** It holds a hash of the code, and nothing of the link. A verification code is sent within the request that creates it. The private link is rebuilt when needed from the session and a key the backend holds. The exact construction is set in 2D.
- **The message body is not stored** (D-20). What is kept for every text: its kind; its template version; its subject; the provider's identifier for the message; and the delivery outcome the provider reports. A template version is immutable: a change of wording is a new version, and every version that was ever sent is retained with the application. Consent evidence is kept with its scope (above). A verification code is never stored in a message.
- **Owner alerts are text messages too:** the escalation at two minutes, usage notices and catering notices. The same once-only rule applies, and a failed alert never counts as acknowledgement (C7).
- **An incoming reply is classified and not kept.** It becomes an opt-out or re-subscription event, a single help or contact response, or, for the word CANCEL, a flag on the active order for staff (D5). The text of the reply is not stored.
- **When a text is not permitted or fails,** the cases in C9 that need a person become a flag on the order (section 5), so that the call staff must make is visible and is never cleared silently.
- **Messaging registration** is held as a few fields on `restaurant`: the provider's profile reference and the registration status. **Provisional:** one profile and one registration for each restaurant (plan J2).

**Transaction boundaries.** The event that causes a text writes the `text_message` row and its job in the same transaction. Sending follows the three steps for an outside effect. A verification code is the exception: its row is written and it is sent in the same request, with no job. An opt-out is recorded in one transaction as soon as it is learned, including when the provider refuses a send.

**Failure scenarios.**

| Scenario | Expected outcome |
|---|---|
| The customer opts out between acceptance and Ready | The Ready text is not sent. The check is made at sending |
| A text is sent, and the backend stops before recording it | It stays "attempted" and is reconciled, not re-sent |
| Two delays of five minutes each | No text for the first. One text when the total reaches ten minutes over the last estimate given (C9) |
| The provider refuses a send | No further text goes to that number. An opt-out event is recorded as the customer's only when the provider's own list of opt-outs confirms it. An error code alone is not proof (interface design, section 6) |
| A verbal yes from a number with an opt-out in force | Consent is not restored (C8) |
| A consent is twelve months without an order | It lapses, read from the dates. **Provisional** policy |

**Simplest alternative.** A yes-or-no field on each order and nothing else. It cannot hold ongoing consent, an opt-out that outlives the order, or the evidence. Not sufficient for C8.

**Decisions.** D-20.

## 8. Callback requests and catering inquiries

**Purpose.** To record that a customer wants to be called, to make sure staff see it, and to keep it visibly different from an order.

**Business rules.**

- **Approved:** a callback request is never an order and creates no financial commitment (C5).
- **Approved:** a request that may be a food order, or that concerns an existing order, alerts like an order: at once, again at one minute, and the owner at two minutes if nobody has opened it. It never sets a safety pause (C5).
- **Approved:** opening a request marks it seen. Seen and resolved are separate (C5).
- **Approved:** staff record one outcome: Contacted, Converted, Unreachable, Duplicate or No longer required. A conversion is never an order in LogicShades (C5).
- **Approved:** a catering inquiry is a callback request with that reason, with its own details, and stays visible until resolved (G1 to G5).

**Entities.**

| Entity | Belongs to | What it holds | Important constraints | First needed |
|---|---|---|---|---|
| `callback_request` | Location | The reason; the source (telephone or web); the submission identifier, issued by the backend and unique across the restaurant, which is what makes a repeat return the same request; a fingerprint of the submission's content, used to compare a repeat and to mark possible duplicates, never as the identity (interface decision I-15); the customer's name and number; notes; the requested items and timing as the customer gave them, where no quote exists; the quote revision that holds the unconfirmed items, where there is one; the call it came from, where there is one; the existing order it concerns, where identified; the business date; when it was opened; the outcome, who recorded it and when; the value of a converted order, if staff enter it; and, for catering, the event date and time, guests, preferences, pickup or delivery preference, budget, special requirements and preferred callback time | An outcome is one of the five. Catering fields are empty for other reasons | M2 |

**Design choices.**

- **One table.** Catering details are optional fields on the request, not a second table. The inquiry and the callback share one list, one alert rule and one outcome (G5).
- **The unconfirmed items are a quote revision where one exists.** A customer whose web order was stopped by an allergy answer already has a priced cart in a quote (E4). The request points at that revision. Nothing is copied, and nothing becomes an order. A telephone callback often has no quote, so what the customer asked for is then kept as text on the request (C5).
- **Alerts come from the data,** as for orders: the time the request was created and whether it has been opened. No job is the gate.
- **A safety report about an existing order** also raises a flag on that order when the order is identified (B7, section 5).

**Transaction boundaries.** Creating a request, opening it and recording its outcome are each one short transaction.

**Failure scenarios.**

| Scenario | Expected outcome |
|---|---|
| A request arrives while ordering is paused | It is recorded and alerts as usual. A pause does not stop it (C5) |
| Nobody opens a food-order request for two minutes | The owner is alerted. No safety pause is set |
| A request is opened and then left | It stays in the list, marked unresolved at the end of the service period (C10) |
| The owner's catering text fails | The inquiry remains in the list (G5) |
| Staff convert a callback into a sale | The outcome is Converted. No order is created, and reports count it as a converted inquiry (J1) |

**Simplest alternative.** Free text only, with no outcome. It could not support the alerts, the unresolved list or the reports. Not sufficient.

**Decisions.** D-21.

## 9. Telephone calls and conversation summaries

**Purpose.** To keep one structured record of each call: enough to bind the call to its restaurant, to bill usage, and to report outcomes, with no audio and no transcript.

**Business rules.**

- **Approved:** a structured summary only. No recordings and no full transcripts by default (X2).
- **Approved:** a call has one outcome, chosen by a fixed precedence (X2).
- **Approved:** a billable AI minute is actual AI-connected seconds. Failures, tests and calls under five seconds are not billed, and the reason is recorded (commercial H8).
- **Approved:** which restaurant a call belongs to comes from the number called, never from the AI (ADR-0005).

**Entities.**

| Entity | Belongs to | What it holds | Important constraints | First needed |
|---|---|---|---|---|
| `call_record` | Location | The billing month, fixed when the call starts; the provider's call reference; the per-call credential, as a hash; when the call started, was answered by the AI and ended; AI-connected seconds; the seconds the provider reports, for comparison; the answering mode; the outcome; whether a transfer was attempted and its result; whether it is billable and, if not, why; the caller's number where needed; the business date | The provider's call reference is unique for a location. The outcome is one of the nine in X2. Its duration and whether it is billable are not changed once its month is closed (section 11) | M1 for voice testing. M2 in full |

**Design choices.**

- **A call is not an ordering session.** Many calls are questions. A call that orders has one `ordering_session`, which points at the call. A callback request made on a call points at it too. The call record points at neither, so a call that produces both an order and a callback needs no special case. The quote, the allergy answer and the confirmation live on the session, exactly as for a web order (section 5).
- **The summary is these fields.** What was ordered and what was quoted are read from the session's quote. Nothing said in the conversation is stored beyond that (X2).
- **Usage comes from this table.** Billable seconds are the sum of AI-connected seconds over billable calls (section 11). The provider's own figure is stored beside ours, so that the two can be compared to within two seconds (plan I2).
- **Durations for billing are taken from the provider's records,** not only from a call-end notification that may never arrive (architecture, "Failure and recovery").

**Transaction boundaries.** The record is created when the call starts, in one transaction that also resolves the restaurant. It is completed when the call ends, or by a later check against the provider's records.

**Failure scenarios.**

| Scenario | Expected outcome |
|---|---|
| The call-end notification never arrives | A later check with the provider completes the record |
| The number called matches no location | No record and no ordering operations. The approved unavailable behaviour applies (D3) |
| An ordering operation arrives with another call's credential | Refused |
| The call drops after the customer confirmed | The session's confirmation is already recorded, and acceptance completes (section 5) |
| A platform failure cuts the call short | Recorded as not billable, with the reason |

**Simplest alternative.** Put the call fields on `ordering_session`. Rejected: most calls would then need an ordering session they never use.

**Decisions.** D-22.

## 10. Payments, corrections, reversals and refunds

**Purpose.** To keep LogicShades' own exact record of every payment and of every amount returned, independent of the order, so that money is never taken twice, returned twice or lost from view.

**Business rules.**

- **Approved:** orders and payments have independent lifecycles. A refund never changes an order's status (AGENTS.md, C11).
- **Approved:** a pending order and a payment reference exist before payment starts. A payment is verified by LogicShades asking Helcim, never from the browser or a notification alone (F5).
- **Approved:** one successful payment for an accepted order. A second is corrected automatically. A transaction is never corrected twice (F5).
- **Approved:** an unknown outcome is never treated as failed, and nothing is corrected until the outcome is established (F5).
- **Approved:** a reversal and a refund are distinguished, and which is possible is established with Helcim at the time (F9).
- **Approved:** only the owner authorizes a discretionary refund. It never exceeds the refundable balance established with Helcim (F9).
- **Approved:** for pay at pickup, staff record collection, and a payment exception is resolved by the owner. None of it is a Helcim payment (F4).
- **Provisional:** Helcim's behaviour wherever its documentation is silent (F15).

```mermaid
erDiagram
    quote ||--o{ payment : "is paid by"
    customer_order ||--o{ payment : "is settled by"
    payment ||--o{ payment_return : "is returned by"
    customer_order ||--o{ external_payment_entry : records
```

**Entities.**

| Entity | Belongs to | What it holds | Important constraints | First needed |
|---|---|---|---|---|
| `payment` | Location | The session and the quote revision it pays for; the order, once accepted; the Helcim business account and processing account it was made on, and the name of the credential used, all fixed when it starts; our reference for this payment attempt, created before Helcim is called and sent to Helcim with the checkout; whether we started it or it was found at Helcim; the amount the customer approved, as the order total and the tip held separately; the state; Helcim's transaction reference; what Helcim reported for merchant, type, amount and currency; when the form was opened; the form expiry and the checkout expiry; when the outcome was verified; the business date of verification | Helcim's transaction reference is unique. Our reference is unique among the payments we started. A further transaction found carrying the same reference is recorded as a row of its own, marked as found. At most one payment for a session is in the started or unknown state, whatever the revision. At most one successful payment is applied to an order | M3 |
| `payment_return` | Location | The payment; the request reference, issued by the backend when the refund form is opened; the method (reversal or refund); the reason kind (automatic correction, restaurant cancellation, no-show policy, discretionary); the amount; who authorized it; the five facts of an outside effect; when it becomes eligible, if pending; whether it was made here or found at Helcim; the business date of verification | **The request reference is unique across the restaurant. At most one return for a payment is unresolved at a time.** At most one automatic correction for a payment, not counting an attempt verified as failed. The amount is above zero | M3 |
| `external_payment_entry` | Location | For a pay-at-pickup order: collected, exception raised, exception resolved as paid, exception resolved as unpaid, or a correction of a mistaken entry; the amount; who or which device; the reason; the business date | Append-only. Never updated or deleted | M2 |
| `reconciliation_day` | Location | The business date; when the daily comparison with Helcim ran; whether it was clean, and the number of differences | One for a location and date | M3 |

**Payment states.** Started, succeeded, declined, unknown, lapsed without payment, in need of review, or dismissed. "Unknown" has no time limit.

**After a restore of the database** (2D, decision S-21). A location carries one time before which its payments are refund-restricted. It is empty in ordinary running. While it is set, no return of any kind starts on a payment taken before it, until that payment is cleared as the [security and operations design](../security/security-and-operations.md) describes. An automatic return that becomes due on such a payment waits as pending. A payment cleared individually carries the time it was cleared.

**Return states.** Pending, which means owed and not yet submitted; withdrawn, which means replaced before anything was sent; then the states of any outside effect: attempted, confirmed, failed or unknown. Pending, attempted and unknown are the unresolved states.

**Payment transitions.**

| From | To | On |
|---|---|---|
| (none) | Started | The acceptance checks pass and the payment is recorded, before Helcim is called |
| Started | Succeeded | Helcim, asked by the backend, reports an approved transaction that carries this payment's own reference, on this payment's account, and agrees in type, amount and currency |
| Started | Declined | Helcim reports a decline. The customer may start a new payment |
| Started | Lapsed without payment | The form's ten minutes pass, the browser reported no attempt, and Helcim, asked, has no transaction. Recording this ends the checkout: its expiry is set to that moment |
| Started | Unknown | Helcim cannot yet say or cannot be reached; or the browser reported an attempt and Helcim has no transaction yet; or the only transaction found disagrees and is under review |
| Unknown | Succeeded or declined | Helcim's later answer. There is no time limit |
| Unknown | Lapsed without payment | Helcim still has no transaction after its own checkout token can no longer be used. This is safe, because a lapsed payment can still become succeeded. **Provisional** (F15) |
| Unknown | Any other state | A person, with a recorded reason, after establishing the outcome with Helcim |
| Lapsed without payment | Succeeded | Helcim later reports an approved transaction carrying this payment's reference, for example one paid from a page left open. The checkout expired when the payment lapsed, so settling refuses the order and records the return |
| (none) | Succeeded, marked as found | A further approved transaction carries a reference already used, on the right account, and agrees in type, amount and currency. It is a row of its own, and is settled like any success |
| (none) | In need of review | A transaction carries one of our references and disagrees in account, type, amount or currency. Or it carries one of our references and was made on an unexpected terminal. Or, with no reference of ours, it was made on the dedicated terminal. Or its terminal cannot be established. A row with no reference of ours has no session or quote |
| Started | Lapsed without payment | The call to Helcim that starts the checkout was lost before any form could open. The attempt is closed, which ends its checkout at that moment, and a new one starts with a new reference |
| In need of review | Succeeded | A person confirms which payment attempt it belongs to. It is then settled like any success |
| In need of review | Dismissed | A person establishes that it is not a payment for a LogicShades checkout, with a recorded reason |

No transition leaves Succeeded, Declined or Dismissed. A later approval after a decline is a further transaction, and so a row of its own. Money going back is a `payment_return`, never a change to the payment.

The job that checks a payment's outcome keeps asking Helcim until Helcim's own checkout token can no longer be used. **Verified:** it "expires after 60 minutes". After that the daily comparison remains.

**Return transitions.**

| From | To | On |
|---|---|---|
| (none) | Pending | A return is owed: an automatic correction, a cancellation, the no-show policy, or the owner's request |
| Pending | Attempted | Committed immediately before Helcim is called, after the refundable balance has been established |
| Pending | Failed | The balance established with Helcim does not cover it. Nothing was sent |
| Pending | Withdrawn | A larger return replaces it before it was sent, for example when the order is cancelled while a partial refund is waiting |
| Attempted | Confirmed | Helcim confirms |
| Attempted | Failed | Helcim's answer establishes that the return was not executed: a positive refusal, for example a reversal after the batch closed, or a definite rejection of the request. A new return may then follow. An answer that leaves execution uncertain is never treated this way |
| Attempted | Unknown | The backend stopped, or Helcim cannot say |
| Unknown | Confirmed or failed | Helcim's positive answer, or a person |
| Pending, attempted or unknown | Confirmed | The daily comparison finds, at Helcim, a refund of the same amount against the same payment |
| (none) | Confirmed | A refund made directly at Helcim is found by the daily comparison, and matches no unresolved return |

Nothing moves back to Pending, and nothing is sent from any state but Pending.

**Design choices.**

- **A transaction is attached to a payment by identity, never by resemblance.** Each payment attempt has its own reference, created before Helcim is called and sent with the checkout. The attempt already fixes the session, the confirmed quote revision and the Helcim account. A transaction Helcim reports is attached to an attempt only when it carries that attempt's reference and was made on that attempt's account. The type, amount and currency are then checked as well. Agreeing on merchant, amount, currency and type alone is never enough.
  - **Two customers, the same amount, the same restaurant.** Each has a different session, so a different payment attempt and a different reference. Helcim's two transactions carry different references, and each can attach only to its own attempt. Neither can settle the other's order.
  - **An ambiguous match stays visible.** A transaction that carries one of our references and disagrees in account, type, amount or currency is recorded as in need of review. It is never attached or settled automatically, and it shows as a financial exception until a person resolves it (J8).
  - **A further transaction on the same reference is not ambiguous.** It belongs to that checkout. It is recorded as a payment of its own and settled like any success. Since its checkout already has an order, or has expired, that means an automatic return (F5).
  - **A transaction with none of our references,** amended by interface decision I-8 on 2026-12-20: on the Helcim terminal dedicated to LogicShades online orders, it is unexplained, is recorded as in need of review, and makes that day's comparison not clean until a person resolves it. Where its terminal cannot be established it is also recorded for review. On any other terminal of the restaurant's account it is the restaurant's own business and is ignored (F5). Nothing is ever attached, settled or returned on amount, currency and timing.
  - **Provisional:** that our reference can be read back on every transaction, for example as the invoice number, is the candidate mechanism and is not yet verified (F11, F15).
- **The pending order is the quote** (section 5). A payment first points at the quote, and at the order only when acceptance succeeds. If acceptance cannot succeed, the payment is still there to be returned, and no order row was ever created.
- **A payment starts only on a checkout that could be accepted.** Starting one runs acceptance's checks, steps 1 to 9, without writing an order (F5). A stale quote, a pause or an unanswered allergy question stops it before anything is charged.
- **One open payment for a checkout.** A payment can be started only when no payment for that session is started or unknown. The check is made under the session lock. Changing the cart while a payment is unknown therefore cannot start a second charge (F5).
- **After a decline the customer may try again.** The declined payment is finished, so a new one may start. In configuration B the customer may instead choose pay at pickup, but only when no payment for that session is started or unknown. Choosing it issues a new revision, which the customer confirms afresh, so it has its own 120 seconds (D-28).
- **One unresolved return at a time.** A second return for the same payment cannot be created while one is pending, attempted or unknown. This stops two concurrent refunds. It does not by itself stop a replay after the first has succeeded, which the next rule covers.
- **Every refund request has a durable identity.** When the owner opens the refund form, the backend issues a request reference. The return is recorded with it, and it is unique across the restaurant, for as long as the record exists. A reference can therefore never be reused against a different payment.
  - **An identical replay returns the first result.** The same reference arriving again with the same payment, amount, method and reason, a second later or a year later, finds the existing return and reports its outcome. No second return is created. This holds while the first is still being sent, and after it has failed.
  - **A replay that differs is rejected.** The same reference arriving with a different amount, or a different payment, method or reason, is refused as an error. Nothing is created and nothing is sent, and the first return is unaffected.
  - **An intentional second refund is a new request.** Opening the form again issues a new reference, and that refund proceeds if the balance covers it.
  - A key derived from our reference is also sent to Helcim as its idempotency key, as extra protection only. **Verified:** Helcim's keys "are cleared after 5 minutes", so they cannot be the guarantee. Helcim requires a key of 25 to 36 characters on its refund and reverse requests.
- **The refundable balance is enforced under a lock.** Creating a return locks the payment row, then checks three things in that one transaction: the request reference is new; no other return is unresolved; and the amount is no more than the payment less every confirmed return, including any found at Helcim. Two requests at once are therefore taken one after the other.
- **The balance is also established with Helcim before sending** (F9). **Verified:** Helcim's refund response reports no remaining refundable amount, so the balance is worked out from the transactions Helcim lists against the original. How reliably that list shows refunds made outside LogicShades is **provisional** (F15).

  | Step, on a $50 payment | Result |
  |---|---|
  | The owner requests a $10 refund | A return is recorded with reference A, sent, and confirmed. $40 remains |
  | The same request is replayed ten minutes later | Reference A already exists. The first result is returned. Nothing is sent, and $40 remains |
  | The owner later opens the form again and requests $10 | Reference B. The balance covers it. A second return is recorded, sent and confirmed. $30 remains |
  | The owner then requests $45 | Refused: only $30 remains |
- **A rejected reversal does not block the refund that follows.** When Helcim definitively refuses a reversal, for example because the batch has closed, the reversal is recorded as failed, and a refund is then recorded as a new return. For an automatic correction the refund is automatic too: the rule of one automatic correction for a payment does not count an attempt that Helcim positively refused. The new return has its own request reference, and the balance checks apply to it as to any other. If Helcim positively refuses the refund as well, nothing further is attempted automatically, and it is an open financial exception for a person.
- **An unknown outcome blocks any replacement.** While a reversal or refund is attempted or unknown, no other return for that payment can be created, automatic or not. A replacement is possible only after Helcim's positive answer, or a person, has established what happened to the first.
- **"Not found" is not "failed".** When Helcim is asked about an attempted return or an unknown payment and has no record yet, the state stays unknown. Only Helcim's positive answer, or a person, ends it.
- **A refund found at Helcim is first matched to our own.** When the daily comparison finds a refund against one of our payments, it looks for that payment's unresolved return of the same amount. If there is one, that return is confirmed, and no new row is made. Only when none matches is it recorded as a return found at Helcim, already confirmed, with no reference of ours (F9). A refund of ours whose answer was lost is therefore never counted twice.
- **Three periods** (F5). The payment stores two times. The **form expiry** is ten minutes after the form was opened. The **checkout expiry** is five minutes after the browser reports that payment was attempted, and never later than five minutes after the form expiry. Helcim gives no documented signal that a payment was submitted, so the browser's report can only bring the expiry forward, never extend it. **Provisional** (F15). The third period, resolution of the payment, has no limit. Helcim's own token lifetime is separate from all three.
- **A late success never makes an order.** Settling a payment that became Succeeded from Started, Unknown or Lapsed always checks the checkout expiry, using the actual current time after the locks are held (section 5, step 4). After that deadline no order is created, whatever state the payment came from. The verified charge stays recorded as Succeeded, and an automatic return is recorded for it. If that return fails or is unknown, it is an open financial exception.
- **An earlier attempt that succeeds after another attempt was accepted.** A first attempt lapses, a second succeeds and its order is accepted, and Helcim later reports an approval on the first attempt's reference. The same applies after a decline, where the later approval is a further transaction on that reference. Settling the first finds that its session already has an accepted order settled by another payment. It does not attach to that order. It is recorded as Succeeded and returned in full by the one automatic correction (F5). The order and its payment are untouched.
- **Two different deadlines.** The checkout expiry is the application's own deadline for creating an order. It is at most fifteen minutes after the form opened. Helcim's checkout token, which lasts 60 minutes, decides nothing about orders. It only tells the backend how long it must keep asking Helcim whether money was taken.
- **A transaction LogicShades did not expect** may still be found by the outcome job or the daily comparison, carrying one of our references. It is recorded as a `payment` marked as found. If it agrees in account, type, amount and currency it is settled like any success, which returns it when its checkout already has an order or has expired. Otherwise it is in need of review.
- **The tip** is its own amount on the payment. It is never part of the order's total and is never taxed (F8). **Provisional:** tipping is on only after Helcim's support is verified.
- **The four payment situations** on an order (F4) are read from these records, never stored: due at pickup; collected externally; collected online; needing investigation.
- **The no-show policy.** The location holds the restaurant's disclosed policy and its version (F10). When staff close a prepaid order as Not collected, an order event records the version applied and what it requires. If it requires a refund, a pending return is recorded, and the obligation stays open until that return is verified. If it requires none, the event is the financial resolution.
- **The owner's decision that no refund is due** is recorded the same way, as an order event with the reason (F9).
- **A cancelled prepaid order is financially resolved** only when its confirmed returns cover what is owed, or one of those two events says that nothing is. Until then it is an open financial exception. The existence of some return is not enough.
- **A cancellation always goes through,** whatever returns exist (C2, C11). What it owes depends on its reason.
  - **A restaurant-related cancellation owes the whole remaining balance** (C11, F9). If a return is waiting as pending, it is withdrawn and one return for the whole remaining balance is recorded in its place. If a return is attempted or unknown, no new one can be recorded yet. The order is cancelled, it shows as an open financial exception, and the transaction that later records the outcome of that earlier return also records the return for the rest.
  - **Any other cancellation owes only what the policy or the owner decides** (F9, F10). A customer's own cancellation, or an order closed as Not collected, records no return by itself, and a partial refund already pending is left as it is.
- **Payment configuration belongs to the location** (D-24). Four things are kept distinct. **Verified** from Helcim's own description of its accounts:

  | Thing | What it is | Where it is held |
  |---|---|---|
  | Location | LogicShades' own record of one site | `location` |
  | Helcim business account | Helcim's account for a business. Helcim says a new one is needed for "a different physical business location" | Its reference, on the location |
  | Processing account | "A sub-account that lives inside your main Helcim account". A business account can have more than one, for a different currency, bank account, reporting or batch | The identifier of its terminal, on the location. **Approved provisionally** (interface decision I-14): a processing account dedicated to LogicShades online orders |
  | Payment credential | The token the backend uses to call Helcim | In Secret Manager. Only the secret's name is on the location, never the credential |

  The location also holds whether the account is approved and tested (F12), and whether tipping is on.
- **History keeps its original account.** A payment records the business account and the processing account it was made on, and the name of that account's secret. They never change. A return always goes through its payment's own account, whatever the location is configured with later.
- **Rotating a credential does not touch history.** Each Helcim account has one secret with a stable name. A new or replaced token is a new version under the same name, so a leaked token can be replaced at once and every older payment still resolves to a working credential. An account's secret is kept for as long as any payment on it could still be returned.
- **The daily comparison covers every account in use,** not only the one the location is configured with today: every account named by a payment that could still be returned or is unresolved. A day is clean only when all of them were compared and agreed.
- **Provisional:** how a credential is scoped to a processing account, and how a software partner is given access to a merchant's account, are not stated in the documentation read. Neither is assumed (F15).
- **Helcim's notifications** are sent to an address that carries the location's public code, so the restaurant is known before anything is looked up (section 3). **Provisional:** that the notification address can be set for each account is assumed (F15).

**Transaction boundaries.**

- **Starting a payment:** one transaction runs the acceptance checks and records the payment with our reference, together with a job to check its outcome. Helcim is then called with no transaction open. A third step stores what Helcim returned.
- **Verifying:** Helcim is asked, with no transaction open. One transaction then records the verified result on the payment and, for a success, writes a job to settle it. A successful payment is recorded durably before anything else is decided.
- **Settling a successful payment:** one transaction, which is acceptance itself (section 5) with the payment locked first. It ends in exactly one of two ways, saved together with the payment's link: the order is accepted, or a pending return is recorded with its job. It first checks whether the payment already has an order or a return, and does nothing if so.
- **Returning money:** one transaction locks the payment and records the return as pending. The balance is then established with Helcim, with no transaction open. A second transaction moves the return to attempted, or to failed if the balance does not cover it. Helcim is then called, again with no transaction open. A last transaction records the result.
- **A restaurant-related cancellation of a prepaid order:** one transaction cancels the order and, where no earlier return is attempted or unknown, records the `payment_return` and its job. The order is cancelled whether or not a return can be recorded yet and whether or not it later succeeds, and what is owed stays visible until it is verified (C11).

**A successful payment whose order cannot be accepted.** Helcim has taken the money, and a safety pause, a closure, an expired checkout or another eligibility rule stops acceptance.

| Point | What is durably recorded | What happens next |
|---|---|---|
| Helcim reports success | The payment is Succeeded, with a job to settle it | |
| Settling: acceptance passes | The order, linked to the payment | The kitchen receives it |
| Settling: acceptance refuses | A pending automatic return, linked to the payment. No order row | The return is sent. The customer is told no order was placed and the charge is being returned (F5) |
| The return is confirmed | The return is Confirmed | Closed |
| The return fails or is unknown | The return is Failed or Unknown | An open financial exception, visible to the owner and to LogicShades until resolved (F9, J8) |

| What goes wrong | Why nothing is charged or returned twice |
|---|---|
| The backend stops after recording the success, before settling | The settle job runs later. A payment that is Succeeded with neither an order nor a return is also found by the once-a-minute check |
| The backend stops in the middle of settling | The transaction rolls back. The payment is still Succeeded, and settling runs again |
| Settling runs twice | The second finds an order or a return already linked and does nothing. One automatic correction for a payment is also a database rule |
| The notification from Helcim arrives twice | A notification only prompts a check. The payment changes state once, from Started or Unknown |
| The notification never arrives | The job written when the payment started asks Helcim itself. The daily comparison is the last net |
| The backend stops after sending the return | The return stays Attempted. Helcim is asked. It is never sent again |

**Failure scenarios.**

| Scenario | Expected outcome |
|---|---|
| The payment succeeds and the restaurant has just closed | The payment is recorded as succeeded. Acceptance refuses. An automatic return is recorded. No order exists |
| The outcome is unknown at five minutes | The checkout expires. The payment stays unknown and under reconciliation. No retry is offered on that checkout |
| The payment is found successful an hour later | An automatic return. The customer is told through the permitted channel and the private page |
| Two successes for one checkout | The first settles the order. The second gets the one automatic correction allowed for it |
| The return is sent, and the backend stops | It stays "attempted". Helcim is asked. It is never sent again blindly |
| A partial refund is not yet possible | It is recorded as pending, shown to the owner, and checked again before it is submitted (F9) |
| The owner asks to refund more than remains | Refused, from the balance Helcim reports |
| Staff hand over an unpaid order | "Payment exception": the order is Collected, and an exception entry stays open until the owner resolves it (F4) |
| The owner presses refund twice | The second carries the same request reference and the same details, and is shown the first's result |
| A refund reference is replayed with a different amount | Rejected. No return is created |
| A reversal is refused because the batch closed | It is recorded as failed, and a refund follows as a new return |
| A reversal's outcome is unknown | No refund can be recorded until Helcim, or a person, establishes the outcome |
| A first attempt is reported approved after the second attempt's order was accepted | The first is recorded as Succeeded and returned in full. The order is unchanged |
| Two customers pay the same amount at the same moment | Each transaction carries its own attempt's reference and settles only its own order |
| A prepaid order is closed as Not collected under a policy that keeps the payment | The policy version is recorded on the order's history. Nothing is owed, and no exception stays open |
| A notification arrives for a transaction with none of our references | On the dedicated terminal, or where its terminal cannot be established: recorded for review. On any other terminal: ignored (F5, interface decision I-8) |

**Applicability.** M2: `external_payment_entry` only. M3: everything else, in the approved order: full returns and corrections first, then partial refunds.

**Future native POS.** `payment` and `payment_return` are not tied to web checkout. Not designed further.

**Simplest alternative.** Payment fields on the order. Rejected by the approved rule that the two lifecycles are independent: a payment can exist with no order, and an order can have a second payment.

**Decisions.** D-23, D-24.

## 11. Usage, subscriptions and spending limits

**Purpose.** To know, for each location and month, what was used and what is owed, and to stop AI answering at the limit the owner agreed to.

**Business rules.**

- **Approved:** capabilities are sold for each location. Billing is manual and outside the product. Usage is tracked from the first day (A5).
- **Approved:** a billable minute is actual AI-connected seconds, added up over the billing period and rounded up once at its end (commercial H8).
- **Approved:** the owner is notified at 80% and 100% of included minutes and of the additional spending limit. At 100% of the limit AI answering of new calls stops, but only where a verified telephone fallback exists. Raising the limit needs the owner's recorded authorization (commercial H9).
- **Approved:** cost and margin are kept in a spreadsheet, not in the product (J7).

**Entities.**

| Entity | Belongs to | What it holds | Important constraints | First needed |
|---|---|---|---|---|
| `location_subscription` | Location | The capabilities subscribed; the agreed monthly price; the start date; included AI minutes; the price of an additional minute; the additional spending limit; whether a telephone fallback has been verified; status | One for a location (section 1) | M2 |
| `usage_month` | Location | The month; billable seconds and the minutes they round up to; included and additional minutes; the additional charge; counts of calls, short unbilled calls, texts and orders; when it was closed and by whom | One for a location and month. Not changed after it is closed | M2 |

`usage_month` also holds the adjustments carried in from earlier, closed months, as a short structured list on the row: for each, the seconds, the charge, the month it belongs to, the reason and who entered it. The row for the open month is created when its first adjustment is entered, or when the month is closed, whichever comes first. It is frozen only at closing.

**Design choices.**

- **Usage during the month is a sum, not a stored total.** Billable seconds are added up from `call_record` whenever they are needed. A location has a few hundred calls a month, so this costs nothing, and there is no running counter to drift.
- **The limit is enforced from that sum,** where the channel state is worked out (ER1): at the limit, with a verified fallback, the telephone channel stops answering new calls. A call in progress finishes. Web ordering is unaffected.
- **The four notices are text messages** (section 7), each unique for the location, the month and the threshold. That rule is what sends each one once. No other table is needed.
- **A call belongs to the month in which it began,** in the location's time zone, and the whole call counts there. A call that starts at 11:58 pm on the last day and ends at 12:04 am is six minutes in the month that was ending. It is never split. This follows the approved rules that calls are counted when they begin (J3) and that seconds are added up over the period and rounded once (commercial H8). **The billing month is stored on the call record when the call starts,** and never worked out again. A later change to the location's time zone therefore cannot move a call from one month to another. The business date used by reports is stored the same way, and is a separate thing: billing uses calendar months, and reports use business days.
- **A month is closed into `usage_month`** when the administrator prepares that month's invoice. No job is involved. It can be closed only when every call that began in it has its final duration. A call still missing its end is first completed from the provider's records, or marked not billable with the reason.
- **A closed month is frozen.** Its row is never changed, and the billing fields of the calls in it, their duration and whether they are billable, are no longer changed either. The invoice can therefore be reproduced exactly, at any later time, from the row and from the calls.
- **A late record or correction goes forward, not back.** If the provider later reports a different duration for a call in a closed month, the provider's figure is stored beside ours for comparison, and nothing invoiced changes. If money is owed either way, the administrator enters an adjustment on the next open month, naming the month it relates to and the reason. The next invoice shows it as its own line. Its charge is worked out against the allowance of the month it relates to, not the open month's, so a late call from a month that was under its allowance costs nothing. An adjustment is never merged into the open month's own seconds, and it does not count toward that month's usage notices or its spending limit, which are worked out from that month's calls only (commercial H8, H9).
- **A call first learned of after its month was closed** is recorded as not billable, with the reason "found after close", so that the closed month still adds up to what was invoiced. Its seconds are entered as an adjustment on the open month.
- **Closing, adjusting and correcting cannot overlap.** Closing a month, entering an adjustment, and any change to a call's billing fields all first lock that location's subscription row.
- **Calls in progress are not in the sum.** Several calls at once can therefore carry usage slightly past the limit before the next call is refused. The approved rule allows this: a call in progress is always completed (commercial H9).
- **The billing period is the calendar month in the location's time zone** (D-25).
- **A change to the subscription or the limit** is an `audit_event`, with who authorized it.

**Transaction boundaries.** Closing a month is one transaction that reads the calls and freezes the month's row. Entering an adjustment is one transaction on the open month's row.

**Failure scenarios.**

| Scenario | Expected outcome |
|---|---|
| A call ends, and the notice job is late | The limit is still enforced on the next call, from the sum. The notice goes late |
| The limit is reached and no fallback is verified | AI answering continues, and the owner is notified. The limit never leaves a restaurant unanswered |
| The provider later corrects a call's duration | In an open month, the sum changes. In a closed month, nothing invoiced changes, and an adjustment is entered on the next open month |
| A call spans midnight on the last day of the month | All of it counts in the month it began |
| A month is closed while a call has no end time | Refused, until that call is completed or marked not billable |
| The owner raises the limit | An audit event records it, and answering resumes |

**Applicability.** M2.

**Simplest alternative.** No `usage_month`, with invoices worked out from the calls each time. It works until a call record is corrected after an invoice has gone out. One small table removes the doubt.

**Decisions.** D-25.

## 12. Reporting and reconciliation

**Purpose.** To produce the approved reports from the records that already exist, with figures that do not change after the fact.

**Business rules.**

- **Approved:** reports use existing operational records, the restaurant's local time and its business days. No data warehouse and no reporting infrastructure (J1).
- **Approved:** order value, payment volume, restaurant sales and subscription revenue are four different things and are never presented as one another (J1).
- **Approved:** a financial event is counted in the period in which its outcome is verified, and earlier periods are never silently restated (J3).
- **Approved:** the CSV export has one row for an order and holds no customer names, numbers, allergy details or private links (J6).
- **Approved:** the exceptions view shows unresolved payments, failed corrections, unresolved refunds, unacknowledged orders, unexpectedly unavailable locations and material notification failures (J8).

**Design choices.**

- **No reporting tables.** **Recommended:** every report, the CSV export and both administrator views are queries over the tables in sections 5 to 11.
- **Each countable record stores its own business date,** worked out when it is written: on `customer_order` for acceptance; on each `order_event` for collection, cancellation and corrections; on `payment` and `payment_return` for verification; on `external_payment_entry`; on `call_record`; and on `callback_request` for its creation and its outcome. If the restaurant later changes its hours, past figures do not move. This is what keeps a period from being restated.
- **Every figure in J2 has one source.**

  | Figure | Read from |
  |---|---|
  | Accepted, collected, cancelled and uncollected order value | `customer_order` and `order_event`, on the food subtotal |
  | Gross online payments and online tips | `payment`, verified as successful |
  | Refunds and reversals | `payment_return`, confirmed, by method |
  | Payments collected externally, and external exceptions | `external_payment_entry` |
  | Taxes calculated | `customer_order`, collected |
  | Unresolved financial exceptions | `payment` that is unknown, in need of review, or succeeded with neither an order nor a return; `payment_return` that is pending or unknown, or failed with no later return that made it good; and a cancelled prepaid order whose returns do not cover what is owed |
  | Telephone performance | `call_record` |
  | Callbacks and catering | `callback_request` |

- **Exceptions are states, not rows.** An exception is a record in a state that needs attention. The view lists them. Nothing is copied into an exceptions table, so nothing can be resolved in one place and remain open in another.
- **Daily reconciliation** (F11) compares our payments and returns with Helcim's list for the day. A difference becomes a `payment` or a `payment_return`, as it applies, attached where it can be and otherwise in need of review. `reconciliation_day` records that the comparison ran and whether it was clean, which is what the 14 clean days before wider payment rollout are counted from (plan I5).
- **A telephone-number figure is labelled an approximation** (I8). No customer table is created for it.

**Failure scenarios.**

| Scenario | Expected outcome |
|---|---|
| A refund is confirmed three days after the payment | It appears in the period it was confirmed, shown with the original order's date (J3) |
| An order is collected directly from Acknowledged | It is counted as collected. No figure depends on a ready time (C2) |
| The owner changes the hours after a busy month | That month's figures are unchanged |
| The comparison with Helcim cannot run | No `reconciliation_day` row is written for that day, so the day is not counted as clean |

**Applicability.** M2: the daily summary, actionable exceptions, telephone performance and usage figures. M3: the four complete reports, the CSV export and reconciliation.

**Simplest alternative.** This is it. A summary table for each report would be faster to read and would be a second copy of every figure to keep right.

**Decisions.** D-26.

## 13. Administration and audit records

**Purpose.** To let the LogicShades administrator set up and support restaurants, with every such action recorded and no general authority over a restaurant's orders or money.

**Business rules.**

- **Approved:** the administrator can create a restaurant, set entitlements, apply or lift platform restrictions, and see usage and exceptions. The administrator never acknowledges an order, and cancels one only exceptionally, with the restaurant's authorization and a recorded reason (A6).
- **Approved:** administrator access is limited to what support needs, and every use of a support view is recorded (A6, X2).
- **Approved:** audit trails for financial, permission and configuration changes (AGENTS.md).
- **Approved:** no onboarding management system is built. Onboarding follows a documented checklist (A1).

**Entities.**

| Entity | Belongs to | What it holds | Important constraints | First needed |
|---|---|---|---|---|
| `admin_account` | The platform | The administrator's name, email and status (section 1) | | M1 minimal |
| `console_session` | Restaurant, or the platform | A signed-in session of an owner or the administrator (section 1). How it is issued, checked and ended is in the [security and operations design](../security/security-and-operations.md) | Exactly one principal | M2 |
| `platform_restriction` | The platform | A restriction on a channel or capability, for one location or for every location; who set it, why and when; who lifted it and when | | M2 |
| `audit_event` | Restaurant | Append-only: the actor (owner, device, administrator or system); the action; what it concerned; a short before and after; the reason where one is required; when | Never updated or deleted (section 1) | M1 |

**Design choices.**

- **Support access is an audit event.** When the administrator enters a restaurant's context, an `audit_event` records who, which restaurant, and the stated reason. No separate table.
- **What must be audited,** as a list for implementation: prices, tax settings and hours; channel modes and platform restrictions; devices authorized, revoked or made primary; pauses set and cleared; the subscription and the spending limit; the owner's confirmation of the price and tax comparison (B2); refunds authorized and financial decisions; an administrator's cancellation; and support access.
- **Order history is not duplicated.** What happened to an order is in `order_event`, and is not repeated in `audit_event`.
- **Platform-wide changes** have no restaurant, so they cannot sit in `audit_event`. The only one in the MVP is a platform restriction, and its own row records who set and lifted it.
- **No onboarding tables.** The checklist is a document. Its recorded results are ordinary data: the menu, the tax setting, the verified staff number, the owner's confirmations as audit events, and the device's readiness check.
- **A restaurant's export and its offboarding** are procedures (A5, I7). They need no tables beyond the restaurant's status.
- **Sessions and credentials** for owners and administrators were designed in 2D (A-9): `console_session` above, and the [security and operations design](../security/security-and-operations.md).

**Failure scenarios.**

| Scenario | Expected outcome |
|---|---|
| The administrator opens a restaurant's orders | An audit event is written first. Without it the context is not set |
| The administrator tries to mark an order ready | Refused. That action does not exist for the role (A6) |
| A restriction is applied to every location | One row. Every location's channel state computes to Disabled (ER1) |
| Someone tries to change an audit event | Refused by the database. The application's role may only add rows |

**Applicability.** `audit_event` and a minimal `admin_account` from M1. Restrictions, support access and the administrator's views from M2.

**Simplest alternative.** Write audit information to the application log. Rejected: logs are deleted after a short period and are not a business record.

**Decisions.** D-27.

## All proposed tables

Forty tables: 23 first needed in M1, 12 in M2 and 5 in M3. The fortieth, `console_session`, was added by the owner's decision S-22 on 2026-12-21. "Scope" says whether a row belongs to the platform, a restaurant or one location.

| Table | Purpose | Scope | Section | First needed |
|---|---|---|---|---|
| `restaurant` | The tenant | Restaurant | 1 | M1 |
| `location` | One site, with its settings | Location | 1 | M1 |
| `owner_account` | A restaurant owner who signs in | Restaurant | 1 | M1 minimal |
| `admin_account` | The LogicShades administrator | Platform | 1, 13 | M1 minimal |
| `device` | An authorized order screen, with its readiness | Location | 1, 6 | M1 |
| `location_ordering_state` | The row acceptance locks; rush level, order counter, change counter | Location | 1, 5 | M1 |
| `audit_event` | Append-only record of financial, permission and configuration changes | Restaurant | 1, 13 | M1 |
| `menu_category` | A group of items | Location | 4 | M1 |
| `menu_item` | An item, its price and tax treatment | Location | 4 | M1 |
| `modifier_group` | A set of choices, such as size or spice level | Location | 4 | M1 |
| `modifier_option` | One choice and what it adds to the price | Location | 4 | M1 |
| `item_modifier_group` | Which groups apply to which item | Location | 4 | M1 |
| `service_period` | Weekly opening and ordering hours | Location | 4 | M1 |
| `ordering_session` | One web checkout or one ordering call | Location | 5 | M1 |
| `quote` | A priced cart, by revision | Location | 5 | M1 |
| `quote_line` | What was quoted, as a snapshot | Location | 5 | M1 |
| `customer_order` | An accepted order | Location | 5 | M1 |
| `order_line` | What was ordered, as a snapshot | Location | 5 | M1 |
| `order_event` | Append-only history of an order | Location | 5 | M1 |
| `job` | Delayed and repeated work | Location | 6 | M1 |
| `provider_event` | Provider notifications already seen | Location | 6 | M1 for voice |
| `call_record` | The structured summary of one call | Location | 9 | M1 for voice |
| `text_message` | One text, sent at most once | Location | 7 | M1, shown and not sent |
| `location_channel` | The owner's mode for a channel | Location | 1 | M2 |
| `ordering_pause` | A routine pause, safety pause or emergency closure | Location | 1, 6 | M2 |
| `location_subscription` | What a location subscribes to, and its limits | Location | 1, 11 | M2 |
| `order_flag` | A warning or a call staff must make, on an order | Location | 5 | M2 |
| `knowledge_entry` | An approved question and answer | Location | 4 | M2 |
| `text_consent` | Current consent for a number at a restaurant | Restaurant | 7 | M2 |
| `text_consent_event` | Append-only consent history | Restaurant | 7 | M2 |
| `callback_request` | A request to be called, including catering | Location | 8 | M2 |
| `external_payment_entry` | Pay-at-pickup collection and exceptions | Location | 10 | M2 |
| `usage_month` | A month's usage statement for a location, frozen when closed | Location | 11 | M2 |
| `platform_restriction` | A restriction set by LogicShades | Platform | 13 | M2 |
| `console_session` | A signed-in session of an owner or the administrator | Restaurant, or the platform | 1, 3, 13 | M2 |
| `payment` | One online payment | Location | 10 | M3 |
| `payment_return` | One reversal or refund | Location | 10 | M3 |
| `reconciliation_day` | That a day's comparison with Helcim ran | Location | 10, 12 | M3 |
| `hours_exception` | A dated closure or special hours | Location | 4 | M3 |
| `category_schedule` | When a category is offered | Location | 4 | M3 |

Sessions for owners and administrators were added in 2D, as `console_session` above.

## Outstanding verification

None of these has been performed. Each is a proposed test or an open question, assigned to the phase or milestone that must settle it. They add to the list in the [system architecture](../architecture/system-architecture.md), which stays in force.

| Item | Kind | Settled in |
|---|---|---|
| Row-level security: no restaurant on a fresh connection; reuse after a commit and after a rollback; two restaurants alternating on one connection; a missing and an invalid restaurant; reads, inserts, updates and deletes across restaurants; references across restaurants and locations; background jobs | Runtime test | Done locally in M1-02, on 2026-12-22, except references between locations (M1-03) and background jobs (M1-07) |
| The two policies on `console_session`: an administrator's session unreadable in any restaurant's context; an owner's session unreadable in a platform transaction and in another restaurant's context; nothing readable with neither set, with an empty or wrong marker, or with a marker and a restaurant both set; a connection reused after a platform transaction; a row with both principals or with neither refused | Runtime test | M2, before sign-in is built |
| The connection pool with SQLx: that a transaction-local setting never survives into the next use of a connection | Runtime test | Done locally in M1-02, on 2026-12-22 |
| The resolver role: read-only, the listed columns only, a policy on four tables only, and that its policies apply inside the five functions | Runtime test, on Cloud SQL itself | Done locally in M1-02, on 2026-12-22, for the two functions and the two tables that existed, and in M1-07, on 2026-12-31, for the find function and `job`: three functions and three tables exist. Repeated on Cloud SQL when the development database is provisioned |
| Job claiming: two workers, an expired claim, and a worker that lost its claim | Runtime test | Done locally in M1-07, on 2026-12-31. A real stop of the process is evaluated in M1-09, with the first real kind of job |
| Acceptance: concurrent confirmations, a superseded quote, a change racing acceptance, the lock order, and deadlines judged after the locks | Runtime test | M1 |
| The 120-second confirmation limit and the telephone grace period | Runtime test | M1 for the limit, with the resulting staff callback simulated. M2 for the grace period and the real callback request |
| The order screen: the two-second poll, the five-second display objective, and the ten-second write interval against the sixty-second rule | Runtime test, on the real device | M1. From 2026-12-27 the objective is measured over the WebSocket, and again on the two-second fallback |
| The order screen device while locked, hidden, muted, offline and reconnected | Hardware test | M1 device test (plan J2) |
| The safety pause worked out from the orders, with the job runner stopped | Runtime test | M2 |
| The private link's construction and lifetime; session lifetimes; how long logs are kept; retention periods and their legal basis | Security and legal design | 2D |
| Sign-in for owners and administrators (A-9), and the sign-in lookup's exact form | Security design | 2D |
| Whether each provider can be asked about an operation by our own reference | Provider documentation | 2C |
| Telnyx: the time limit on a synchronous tool, binding of an operation to its call, privacy settings proved with synthetic calls, retries of voice notifications | Provider documentation, then test | 2C for documentation. M1 voice evaluation, when authorized, for tests |
| OpenAI: connection loss, the three-second replay, instance replacement and recovery | Provider test | M1 voice evaluation, when authorized |
| Texts: consent wording, reuse of a stored consent, what the provider handles itself, registration for each restaurant | Provider and legal verification | Before the first real text, M2 (plan I7) |
| Helcim payment identification: that our reference can be read back on every transaction, and that a credential is tied to the intended processing account | Provider verification | M3, developer testing, before the first real payment |
| Helcim late payment: whether a payment can complete after our form is removed, and after a decline on the same checkout | Provider verification | M3, developer testing |
| Helcim refunds and reversals: partial refunds, the open and closed batch rule, how the refundable balance is established, and how a refund made outside LogicShades appears | Provider verification | M3, developer testing, before refunds are enabled |
| Helcim reconciliation: listing a day's transactions for an account, and the notification address for each account | Provider verification | M3, developer testing |
| Helcim: whether any signal shows that a payment was submitted; whether one checkout token can take more than one transaction; for how long a payment can still be returned | Provider verification | M3, developer testing |
| Whether to release a checkout early when a customer abandons the payment form, so that the cart can be changed sooner | Design question | M3 |
| Helcim partner access, and tips | Provider verification | Before payment activation, M3 (F15) |
| Whether a verification code may be sent after an opt-out | Legal verification | Before the first real text, M2 |
| That call durations can be taken from the provider's records, for usage and for closing a month | Provider verification | M2, before the first invoice |
| Tax rate precision outside California | Check at onboarding | Before a restaurant in another state |

## Decisions

Recorded on 2026-12-20. "Approved" means approved by the owner as proposed.

| # | Decision | Status |
|---|---|---|
| D-1 | Separate tables for restaurant owners and LogicShades administrators | **Approved** |
| D-2 | Pauses and closures as rows, with one state row for each location that acceptance locks | **Approved** |
| D-3 | Version 7 UUID primary keys, with separate public values that are never credentials | **Approved** |
| D-4 | `restaurant_id`, and `location_id` where it applies, in every reference between tenant-owned tables | **Approved** |
| D-5 | Money as whole cents in US dollars only; tax rates in thousandths of a percent; a named tax calculation method, with one method built | **Approved** |
| D-6 | Text with check constraints for fixed sets of values; the six retention classes; the naming and migration conventions; the rule for when a business day begins; a business date stored on every countable record | **Approved** |
| D-7 | Five exemptions from row-level security, each a read-only function owned by a resolver role with least privilege and no bypass attribute; credentials that carry the location's public code; a policy that fails closed on a missing, empty or invalid restaurant | **Approved conditionally:** subject to the runtime tests and the permission checks in section 3, all pending implementation |
| D-8 | Restaurant isolation by row-level security and application checks from M1. Location ownership and references enforced from M1. A second location cannot be activated until database-level location isolation and its tests are complete | **Approved conditionally** |
| D-9 | Sizes as required choose-one modifier groups, with a natural customer and menu editor experience, and no separate product variant system unless an approved requirement needs one | **Approved.** On 2026-12-22 the owner added that a size group is marked explicitly on `modifier_group`, and that an item has at most one (section 4) |
| D-10 | Hours as service periods with an ordering window. Dated exceptions follow in M3 | **Approved** |
| D-11 | Item photographs and the restaurant cover image stay in the commercial MVP and are deferred to M3. No object storage in M1 or M2 for them | **Approved with clarification** |
| D-12 | The cart is the quote, with no generic expiry; a pending order is a confirmed quote and never a row in the order table; the private link belongs to the session | **Approved,** subject to the quote-validity rules in section 5 |
| D-13 | One location-level lock for what must be serialized, a consistent lock order, short transactions, and no lock held during a provider call | **Approved** |
| D-14 | A maximum two-minute grace period for a valid telephone confirmation received before a routine pause or cutoff. The first confirmation time is preserved, retries never extend it, and it never passes a mandatory condition | **Approved provisionally** |
| D-15 | Order numbers from a counter for each location and business day | **Approved** |
| D-16 | Jobs claimed with an expiring claim, and not made unique | **Approved** |
| D-17 | No general table for outside effects. Each text and each return carries the five facts, and its own uniqueness rule is what prevents a second effect | **Approved** |
| D-18 | Device contact written at most every ten seconds | **Approved,** as a provisional value. Unchanged on 2026-12-27, when the two-second poll became the fallback beneath a WebSocket. The amended reasoning is in section 6 |
| D-19 | A safety pause cannot be cleared while any overdue unacknowledged order remains unresolved. Resumption is explicit and authorized | **Approved** |
| D-20 | Consent as one current record for a restaurant and number, with its scope and an append-only history. Message bodies are not stored. Immutable template versions, scoped consent evidence, provider identifiers and delivery outcomes are preserved | **Approved** |
| D-21 | Callback requests and catering inquiries in one table | **Approved** |
| D-22 | One `call_record` for each call, separate from the ordering session | **Approved** |
| D-23 | `payment`, `payment_return` and `external_payment_entry` as three separate records. A provider transaction is attached to a payment attempt only by that attempt's own reference and account, and an ambiguous match stays visible for a person. One open payment for a checkout, started only after the acceptance checks. A successful payment is recorded before it is settled into exactly one of an order or a return, and a success after the checkout's deadline, or after another attempt's order, is returned and never makes an order. Every refund has a durable request reference: an identical replay returns the first result, and a differing one is rejected. The refundable balance is enforced under a lock on the payment. One unresolved return at a time: a rejected reversal may be followed by a refund, and an unknown outcome blocks any replacement | **Approved** by the owner on 2026-12-20, subject to the final consistency checks, which are applied in section 10 |
| D-24 | Payment configuration belongs to the location, with the original account kept on every payment | **Approved** |
| D-25 | Usage summed from call records; a `usage_month` closed when the invoice is prepared; the billing period is the calendar month in the location's time zone | **Approved,** subject to the billing rules in section 11 |
| D-26 | No reporting tables. Exceptions are states of existing records. One `reconciliation_day` record | **Approved** |
| D-27 | Support access as an audit event; `platform_restriction` as its own record; no onboarding tables | **Approved** |
| D-28 | A confirmation of an order that needs no online payment first, including pay at pickup, lasts at most 120 seconds from the first valid confirmation the backend received. A dropped call does not cancel processing. A retry cannot restart the time. The actual current time is read after the locks are held. At or beyond 120 seconds an unaccepted confirmation expires, the expiry is recorded, and telling the customer is attempted through a permitted channel, with no guarantee where none exists. An accepted order stays accepted. A fresh, deliberate confirmation after revalidation is permitted. It never extends D-14 and never overrides a safety, eligibility or emergency closure rule. Online payment checkouts keep their own rules | **Approved provisionally** by the owner on 2026-12-20, as an explicit clarification of the dropped-call rule in C1 |

The owner also decided on 2026-12-20 to keep all 39 proposed tables and their milestone allocation, and not to apply the optional simplifications. On 2026-12-21, in Phase 2D, the owner added one table for owner and administrator sessions (decision S-22 in the [security and operations design](../security/security-and-operations.md)). The allocation is now 40 tables: 23 in M1, 12 in M2 and 5 in M3.

## Independent review

Four reviews by the `architecture-reviewer`, on 2026-12-20, without web access.

**First review, of sections 1 to 6.** Verdict: not overengineered overall, and a sound basis once its findings were resolved. All held, and all are applied.

| Finding | Severity | Resolution |
|---|---|---|
| An allergy "yes" could arrive beside a confirmation and be missed | High | Acceptance locks the session first. A late "yes" raises a flag for an allergy disclosed after acceptance |
| Forcing policies on the table owner would blind the lookup functions | High | Policies are not forced. The application's role never owns a table, and a test proves it |
| The channel state (ER1) was missing from the acceptance steps | High | Added as its own step |
| The safety-pause rule could be defeated by clearing a routine pause, and could resume over an unseen order | Medium | Only a cleared safety pause moves the starting point. D-19, since approved |
| A menu revision counter departed from "everything is recalculated", and missed rush-level changes | Medium | Removed. Acceptance always reprices. Rush levels and their preparation times have a home |
| The confirmation time could be reused after a pause, applied to web orders, and was lost if the backend stopped | Medium | Telephone only, bounded at two minutes, with a job written beside the confirmation |
| The readiness check pointed at a weekly template | Medium | Stored on the device with the service period's start |
| The private link was on the order, which M3 would have had to move | Medium | Moved to the session |
| Recording payment at pickup as a field could not hold an exception or a correction | Medium | Now `external_payment_entry` (section 10) |
| Item photographs were dropped although approved | Medium | Restored, and since deferred to M3 by the owner |
| Jobs: uniqueness blocked recurring work; the subject is not a foreign key; claiming is a write; two lookups were missing | Low | Uniqueness removed; the exception stated; the exemptions reviewed again |
| The business day between service periods, the clock, lock statements, location in references, and three milestone labels | Low | All corrected |
| Simplifications: other names as a field, tax as fields on the location, no outage table, one telephone format | Advisory | All taken |

**Second review, of the whole document.** Verdict: not overengineered, with no framework and no structure for a future capability, and a sound basis for Phase 2C once its findings were resolved. Each was checked against the requirements. All held, and all are applied.

| Finding | Severity | Resolution |
|---|---|---|
| An order accepted shortly before a safety pause was cleared was no longer watched | High | The rule now uses each order's two-minute mark, not its acceptance time. This stays within D-19 |
| M3 checkout validity: no check before a payment started; a pause set and cleared could revive a checkout; nothing stopped pay-at-pickup acceptance beside an open payment | High | A payment starts only after the acceptance checks. A web quote is refused if any pause was set after it was issued. The payment choice is on the session |
| Returns were once-only only for automatic corrections; our reference could not be unique; a failed reversal blocked the refund; "not found" could be read as failed | High | One unresolved return for a payment. Helcim's transaction reference is the unique key. Failed attempts are excluded. "Not found" stays unknown |
| Recurring and platform-wide work had no way to go through every restaurant | Medium | A fifth function, "list active locations" |
| Consent had no scope, so a per-order grant could later be read as ongoing | Medium | Scope added to the consent and its history. Separate rules for codes and owner alerts |
| `text_message` could not carry every kind of text, and a job could not rebuild a link from a hash | Medium | A subject for every kind. Codes are sent within the request. The link is rebuilt from a key, with the construction left to 2D |
| The retention table contradicted four sections | Medium | Only sessions and quotes that nothing refers to are temporary. Amounts are immutable, and named personal fields are removable |
| The grace period was applied to a change of mode, and anchored on a confirmation that might not be valid | Medium | Limited exactly to D-14. A time is recorded only for a valid confirmation |
| The resolver role relied on an attribute a managed database may not grant | Medium | No bypass attribute. A policy of its own. To be tried on Cloud SQL |
| The no-show policy had no home, and two states were missing from the lists | Medium | The policy and its version on the location, its application as an order event, and the states listed |
| A telephone callback may have no quote, and the call record lacked the transfer result | Low | Requested items kept as text. The transfer result added. The call no longer points forward |
| Business dates, the module table, a restriction held in two places, and several missing fields | Low | All corrected |
| Simplifications: the verification code and the payment account as fields; the month closed by the administrator, not a job | Advisory | All taken. Two tables removed |

**Third review, of seven targeted areas.** Verdict: no Critical or High finding, not overengineered, and no material blocker to closing Phase 2B. Ten findings, all applied.

| Finding | Severity | Resolution |
|---|---|---|
| The one-unresolved-return rule could block the return owed by a cancellation | Medium | A cancellation always goes through. A pending return is withdrawn and replaced. An attempted or unknown one leaves an open exception until it resolves |
| "Lapsed" was final, though Helcim's token lives 60 minutes | Medium | Lapsed can become succeeded on Helcim's answer, and the outcome job runs for the token's lifetime |
| One open payment was enforced for a quote, not for the checkout | Medium | Enforced for the session, under the session lock |
| A refund of ours with a lost answer could be counted twice | Medium | The daily comparison matches an unresolved return before recording a found one |
| Billing: the month was derived, adjustments had no home, a late call broke reproduction, and closing could race a correction | Medium | The month is stored on the call. Adjustments are a list on the open month. A late call is not billable plus an adjustment. One common lock |
| Rotating a credential, or moving account, broke history | Medium | One stable secret name for an account, rotated by version. The comparison covers every account in use |
| D-28 read as applying to paid checkouts; the checkout expiry had no check or anchor; a link on an unclosed order never ended | Low | "Unpaid" stated everywhere. Two stored times and a check at step 4. An upper limit on the link |
| The readiness bounds were argued for contact, not confirmed refresh | Low | The condition applies to each stored time. A poll confirms when its counter is current, including on an idle screen |
| The find function omitted expired claims | Low | Included. Completion requires still holding the claim. Provider time limits are shorter than the claim |
| Smaller inconsistencies, and Helcim facts without sources | Low | Corrected, and the sources added |

**Fourth review, the final consistency check.** It covered the ten corrections above and the owner's clarifications to D-23 and D-28. Verdict: no Critical or High finding, not overengineered, and no unresolved material blocker to closing Phase 2B once its findings were corrected in the text. All are applied. None added a table.

| Finding | Severity | Resolution |
|---|---|---|
| A lapsed payment approved shortly afterwards could still pass the checkout expiry | Medium | Recording a lapse ends the checkout at that moment, as F5 requires |
| The withdraw-and-replace rule applied to every cancellation, including a no-show under a policy that keeps the payment | Medium | Limited to restaurant-related cancellations, which owe the whole balance |
| The payment transitions disagreed with the prose, and three states had no way out | Medium | A further transaction on a used reference is a row of its own, settled automatically as F5 requires. A person can resolve Unknown and In need of review. "Not found" after the token's lifetime becomes Lapsed |
| Nothing made a refusal final within the 120 seconds, so a job could accept an order the customer had been told was not placed | Medium | The first recorded decision is final. The job acts only when none was recorded |
| The staff flag for an expired confirmation had no order to sit on | Medium | It is a callback request with the reason "failed acceptance" |
| A request reference unique for a payment could not reject a replay naming a different payment | Low | Unique across the restaurant |
| Returns: a missing transition, an over-broad exception list, and no bound after a refused refund | Low | Added, narrowed and bounded |
| Billing: adjustments outside the lock, and a late call charged though its month was under its allowance | Low | Under the lock. An adjustment is charged against its own month's allowance and kept out of the open month's seconds |
| Stale and unconditional wording | Low | Corrected |
| A customer who opens the form and then edits the cart must wait for the form to lapse | Advisory | Recorded as an M3 design question |

Nothing in any review was verified at runtime. The assumptions about managed PostgreSQL and about Helcim are marked pending or provisional where they occur.

## Sources

Read on 2026-12-20.

- PostgreSQL 18: [UUID functions](https://www.postgresql.org/docs/18/functions-uuid.html), [configuration functions](https://www.postgresql.org/docs/18/functions-admin.html), [row security](https://www.postgresql.org/docs/18/ddl-rowsecurity.html), [constraints](https://www.postgresql.org/docs/18/ddl-constraints.html), [locking in SELECT](https://www.postgresql.org/docs/18/sql-select.html), [transaction isolation](https://www.postgresql.org/docs/18/transaction-iso.html), [functions and security](https://www.postgresql.org/docs/18/sql-createfunction.html), [enumerated types](https://www.postgresql.org/docs/18/datatype-enum.html), [date and time types](https://www.postgresql.org/docs/18/datatype-datetime.html), [date and time functions](https://www.postgresql.org/docs/18/functions-datetime.html), [SET](https://www.postgresql.org/docs/18/sql-set.html), [customized options](https://www.postgresql.org/docs/18/runtime-config-custom.html), [GRANT](https://www.postgresql.org/docs/18/sql-grant.html).
- PostgreSQL mailing lists: Tom Lane, [2024-10-19](https://www.postgresql.org/message-id/1095764.1729350466%40sss.pgh.pa.us), on a custom setting's empty reset value; Joe Conway and Tom Lane, [2015-12-30](https://www.postgresql.org/message-id/56842412.5000005%40joeconway.com), on a transaction-local setting after a rollback.
- PostgreSQL 18, continued: [CREATE POLICY](https://www.postgresql.org/docs/18/sql-createpolicy.html).
- PostgreSQL 18, read on 2026-12-21 for M1-02: [ALTER FUNCTION](https://www.postgresql.org/docs/18/sql-alterfunction.html), on changing a function's owner; [function volatility categories](https://www.postgresql.org/docs/18/xfunc-volatility.html), on a function whose result depends on a setting.
- Helcim: [understanding your Helcim account and processing accounts](https://learn.helcim.com/docs/about-merchant-accounts), [idempotency](https://devdocs.helcim.com/docs/idempotency), [refund](https://devdocs.helcim.com/reference/refund), [reverse](https://devdocs.helcim.com/reference/reverse), [starting a checkout](https://devdocs.helcim.com/docs/initialize-helcimpayjs).
- Tools: [dbmate](https://github.com/amacneil/dbmate), [SQLx transactions](https://docs.rs/sqlx/latest/sqlx/struct.Transaction.html), [SQLx pool](https://docs.rs/sqlx/latest/sqlx/struct.Pool.html).
