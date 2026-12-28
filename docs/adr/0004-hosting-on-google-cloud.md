# ADR-0004: Hosting on Google Cloud with Cloud Run and Cloud SQL

- Date: 2026-12-20
- Status: Accepted
- Owner approval: Approved by the owner on 2026-12-20 (decisions A-10, A-12 and A-13). The owner approved the clarifications the same day: us-west1, Cloud SQL Enterprise edition with high availability, PostgreSQL 18, and separate development and production projects
- Supersedes: None
- Superseded by: In part, by [ADR-0006](0006-independently-deployable-frontend-and-backend.md), on 2026-12-27: what the container image holds, and what the load balancer is the entry for. Every other decision here stands. The cost baseline below is recalculated in the [deployment document](../infrastructure/development-and-deployment.md), section 12

## Context

The pilot needs dependable hosting that one person can run, against an approved planning baseline of about $196 a month. Nothing is provisioned, and provisioning needs separate authorization.

## Decision drivers

- No servers to patch, and recovery from a zone failure without action.
- The cost stays at the baseline.
- Background work needs processor time outside requests.
- Sensitive data stays out of logs.

## Alternatives considered

- **A single virtual machine.** The cheapest. Rejected: patching, failover and recovery fall to the founder.
- **Kubernetes.** Rejected: operational weight with no requirement behind it.
- **Request-billed serverless in production.** Rejected: background work would run only when the scheduled ping arrives.
- **A single-zone database.** $53 a month cheaper. Rejected once real orders flow: a zone failure would mean an evening without ordering.
- **Cloud SQL Enterprise Plus.** Rejected for the pilot: it offers no machine as small as the pilot needs, and costs several times as much.

## Decision

- **Google Cloud, region us-west1 (Oregon),** defined with Terraform. Separate projects for development and production.
- **One Cloud Run service,** one instance always on, running one container image that holds the backend and the built web pages.
  - Note, 2026-12-27: [ADR-0006](0006-independently-deployable-frontend-and-backend.md) takes the built web pages out of the image. They are released separately, to Firebase Hosting.
- **Cloud SQL for PostgreSQL 18, Enterprise edition, with high availability,** automated backups and point-in-time recovery. The edition is chosen explicitly, because new instances of recent PostgreSQL versions default to Enterprise Plus.
- **One global load balancer** for the custom domain.
  - Note, 2026-12-27: this stands. By [ADR-0006](0006-independently-deployable-frontend-and-backend.md) it is the public entry for the API's own host name, reaching Cloud Run through a serverless NEG, with Cloud Run closed to direct access. The web pages have their own host name on Firebase Hosting.
- **Secret Manager** for every secret. **One Cloud Scheduler job** in each environment, authenticated.
- **GitHub Actions** builds the image, runs migrations with dbmate and deploys.
  - Note, 2026-12-21: Phase 2D (decision S-12, approved provisionally) narrows this for production. GitHub Actions checks, builds and deploys to development only, and holds no production credential. In production the founder runs the migrations and the deployment in Google Cloud. See the [security and operations design](../security/security-and-operations.md), section I. One Cloud Storage bucket holds Terraform state only (decision S-11).
- **Structured logs and Google Cloud's built-in monitoring.** Tracing is deferred while there is one service.

Cost, calculated for us-west1 and Enterprise edition on 2026-12-20: about $179 a month for production and $16 for development. The planning baseline stays at about $196 a month. The itemized figures and the free-allowance assumptions are in the system architecture. No provisioning or expenditure is authorized.

## Consequences and tradeoffs

- A database failover takes about a minute. A deployment needs no downtime.
- Enterprise edition gives a 99.95% availability agreement that excludes maintenance, and up to seven days of recovery logs. The maintenance window is set outside ordering hours.
- Cloud Run writes a request log that cannot be turned off there, so no secret may appear in an address.
- A restore to an earlier point in time creates a new database instance and loses recent records. The application is connected to it only with a recovery hold switched on in the service's configuration, until the administrator has reconciled them and releases the hold.

## Risks

- A single always-on instance. Cloud Run replaces a failed one, jobs wait in the database, and safety rules do not depend on jobs.
- One voice candidate needs a connection held for each call, which a stopped instance would break. This is decided on evidence from the voice evaluation.
- Published prices change. They are rechecked for the region when provisioning is authorized.
- **Revisit when** load needs a second instance, or the availability terms of Enterprise edition prove insufficient.

## Related documents

- [System architecture](../architecture/system-architecture.md), "Deployment and cost", "Failure and recovery" and "Logs and sensitive data"
- [Commercial model](../product/commercial-model-and-unit-economics.md), F1 and F4
