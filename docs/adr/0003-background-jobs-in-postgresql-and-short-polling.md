# ADR-0003: Background jobs in PostgreSQL and short polling for the order screen

- Date: 2026-12-20
- Status: Accepted
- Owner approval: Approved by the owner on 2026-12-20 (decisions A-6 and A-7)
- Supersedes: None
- Superseded by: None

## Context

Much happens after a delay or outside a request: escalation texts, reminders, checkout expiry, sending texts, checking payment outcomes. The order screen must show an accepted order within about five seconds, and the system must know when a screen has gone quiet. Some of this work protects customers, and some of it moves money.

## Decision drivers

- Nothing new to operate, and the same behaviour on a laptop as in production.
- An order and the work that follows from it must be saved together or not at all.
- A safety rule must hold even when background work is late.
- A text is sent at most once, and money is never corrected twice.

## Alternatives considered

- **Timers in memory.** The simplest. Rejected: a restart loses them.
- **Cloud Tasks, or a message broker.** Rejected: another service to run and to imitate locally, and no transaction shared with the order.
- **WebSockets or server-sent events for the order screen.** Rejected: connections are cut at the request timeout, and separate instances do not share them, so a publish and subscribe layer would be needed as soon as there are two instances.

## Decision

- **A job table in PostgreSQL.** A job is written in the same transaction as the change that causes it. The backend runs due jobs in-process.
- **Cloud Scheduler as a recovery mechanism.** One job calls the runner once a minute, so work resumes if the in-process loop has stopped, and the recurring checks run. The call is authenticated, and a repeated call is harmless.
- **Safety does not depend on jobs.** The safety pause, order screen readiness and checkout expiry are worked out from the data wherever they are needed, including when an order is accepted. Jobs carry only the consequences, such as texts.
- **Claims expire.** A job is claimed under a database lock. An interrupted or abandoned claim becomes available again after a set time. Every job reads the current state first, so a repeat does nothing.
- **Outside effects are never blindly retried.** For a text, a payment correction, a refund or a reversal, a unique operation reference and its attempt are committed, the provider is called with no transaction open, and the verified result is committed. An unknown outcome leads to asking the provider, or to a visible exception for a person.
- **A message is rechecked immediately before it is sent:** the order's state, its location, consent and any opt-out.
- **Short polling for the order screen.** The screen asks for changes every two seconds while in the foreground, a provisional interval. The same request is the device's heartbeat, and it reports the latest answer the screen applied. Readiness needs both, from the primary alert device only. After any change or reconnection the screen receives the full set of active orders. Synchronizing never acknowledges an order.

## Consequences and tradeoffs

- Every pending action can be inspected with a query.
- The service needs processor time outside requests, which the always-on instance provides.
- Polling is a steady trickle of small requests, and an order appears up to two seconds late.
- A late job delays a message. It never lets an order through.

## Risks

- Job volume could one day strain the database. That is far beyond the pilot.
- A browser slows timers on a hidden or idle page, which could make a healthy screen look disconnected. It is part of the planned device test.
- **Revisit when** screens number in the hundreds, a faster alert is needed, or job volume affects the database.

## Related documents

- [System architecture](../architecture/system-architecture.md), "Order screen", "Background work" and "Failure and recovery"
- [Capabilities and requirements](../product/capabilities-and-requirements.md), C7, C9, ER3, F5 and F6
