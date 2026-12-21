# ADR-0002: Restaurant isolation in the application and in PostgreSQL row-level security

- Date: 2026-12-20
- Status: Accepted
- Owner approval: Approved by the owner on 2026-12-20 (decision A-5)
- Supersedes: None
- Superseded by: None

## Context

All restaurants share one database. `AGENTS.md` makes cross-restaurant access a critical defect, and one forgotten filter in one query is enough to cause it. Much of the code is written by an AI agent and reviewed by one person.

## Decision drivers

- A single mistake must not expose another restaurant's data.
- The protection must be testable automatically.
- It must be in place before data and code are built on top of it.

## Alternatives considered

- **Filtering in the application only.** The simplest. Rejected as the only barrier: it fails silently the first time a filter is missed.
- **A separate schema or database for each restaurant.** Rejected: migrations, connections and cost multiply with every restaurant, and the scope plan rules it out.

## Decision

Two barriers, from M1.

- **In the application:** the restaurant comes from the authenticated session, the device credential or the call session, and never from a request.
- **In the database:** a row-level security policy on every restaurant-owned table, keyed to a value set for each transaction. Policies fail closed: with no value set, reads return nothing and writes are refused. The application's database role does not own the tables, is not a superuser and cannot bypass row security. Migrations run under a separate role.
- **Stated exemptions only.** The lookups that must run before the restaurant is known, and the job runner's reading of the job queue, are listed in the data design and given the least access that does the job. A job's restaurant is established before its contents are processed. The administrator's cross-restaurant path is audited.
- **Restaurant and location.** Every restaurant-owned row carries its restaurant. Rows specific to a location also carry the location, and a device credential is bound to one location.
- **Isolation tests** run in the delivery pipeline with the application's real database role and populated data for two restaurants. They cover no restaurant set; the wrong restaurant and the wrong location; reads, inserts, updates and deletes; a row that refers to another restaurant's row; a pooled connection reused after a commit and after a rollback; and background jobs. A new table without a policy fails the build.

## Consequences and tradeoffs

- Every request runs in short transactions that set its restaurant. No provider call or voice connection is held inside one. This is discipline in every database operation, and the one choice in the architecture with a lasting cost.
- Cross-restaurant work, for administration and reporting, needs deliberate, audited paths.
- A missed filter in application code returns nothing instead of another restaurant's data.

## Risks

- The mechanism depends on how the connection pool and transactions interact. It is tried with SQLx in the first development step, before anything is built on it.
- An exemption that is too broad would defeat the second barrier. The list is kept short and reviewed.
- **Revisit when** it obstructs legitimate cross-restaurant work more than it protects.

## Related documents

- [System architecture](../architecture/system-architecture.md), "Restaurant isolation"
- [Capabilities and requirements](../product/capabilities-and-requirements.md), A1 and A2
- `AGENTS.md`, "Security and tenant isolation"
