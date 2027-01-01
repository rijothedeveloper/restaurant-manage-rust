# Security and operations

Status: Phase 2D closed on 2026-12-21 under the owner's authorization. The owner decided all 23 of its decisions, S-1 to S-23, on 2026-12-20 and 2026-12-21: several provisionally or with conditions, as the decision register records. Nothing in this document has been provisioned, built, run or tested, and every check under "Outstanding verification" is carried forward. Phase 2E has not started and needs the owner's authorization.

## How to read this document

- It is the security and operational design for the one backend, its database and its providers. It follows the approved [system architecture](../architecture/system-architecture.md), ADR-0001 to ADR-0005, the [data design](../database/domain-and-data-design.md) and the [interface design](../api/interface-design.md), and does not repeat them.
- It contains no code, no infrastructure configuration and no task files. Nothing in it has been provisioned, built or run.
- Requirements are cited by identifier, for example A2, from [capabilities-and-requirements.md](../product/capabilities-and-requirements.md).

| Label | Meaning |
|---|---|
| **Approved** | Already decided by the owner |
| **Approved provisionally** | Decided by the owner, subject to a named check or safeguard |
| **Recommended** | A proposal in this document. Not approved until the owner says so |
| **Verified** | Read from official documentation on 2026-12-20. Sources are at the end |
| **Not stated** | Looked for in official documentation and not found |
| **Provisional** | A value or assumption to be confirmed by evidence |
| **Legal** | A question for a professional. The engineering default is stated, and is not advice |
| **Pending** | A test or check not yet performed |

Every number of minutes, hours, days and attempts in this document is provisional unless marked otherwise.

## A. Authentication

**The decision to make** (A-9): how restaurant owners and LogicShades administrators sign in. Customers have no accounts and never sign in. Staff have no accounts and use a paired device (A2).

### Comparison

| | Google Identity Platform | Our own |
|---|---|---|
| Implementation | Google's sign-in library in the console. The backend checks a signed token and issues its own session. **Verified:** there is no official SDK for Rust, so the token is checked with a general library against Google's published keys | Password hashing, sign-up, sign-in, reset, email verification, second factor and recovery codes, all written and tested by us |
| Password security and who holds credentials | Google stores the passwords. LogicShades holds none | LogicShades stores password hashes, and is responsible if they leak |
| Account recovery | **Verified:** it sends reset and verification emails itself, with a custom sending domain possible | Needs an email service, which is a new outside service, or recovery by the administrator by hand |
| Second factor | **Verified:** text message and authenticator app. "MFA requires email verification." Authenticator apps are switched on through the REST interface. Requiring a second factor is **not stated** as a server setting, so our backend enforces it | Built by us |
| Session revocation | Immediate for anything we do, because the session is ours. A change made at Google is seen by asking Google, at most five minutes later (section B) | Immediate |
| Lockout and abuse protection | **Verified:** a configurable password policy, protection against revealing which emails exist, on by default for new projects, and blocking of "unusual activity". No lockout threshold is stated | Ours to build and tune (X5) |
| Provider outage | **Verified:** a 99.95% objective for password sign-in and token refresh. During an outage nobody can newly sign in, and sensitive operations are refused. Open sessions keep ordinary use for a limited time (section B). The order screen and customer ordering are unaffected | No outside dependency |
| Development cost | **Verified:** a local emulator exists. It supports the text second factor, and authenticator apps are **not stated** | None |
| Production cost | See the table below | No provider charge. An email service if recovery is self-service |
| Maintenance | Google maintains the security of sign-in. We maintain the token check and our session | We maintain all of it, for as long as the product exists |
| Migration and dependency | **Verified:** users and password hashes can be exported. Our own account records, roles and sessions do not depend on Google | None |

### Cost

**Verified:** the first 50,000 monthly active users are free. A text message costs $0.01 in the United States, and "the first ten SMS that you send per day are not billed". A charge for authenticator apps is **not stated**. A charge for sending reset emails is **not stated**.

Assumptions: two owner accounts for each restaurant and two administrators; each signs in with a second factor eight times a month; sign-ins are spread evenly over the month; every message is sent to a US number.

| Restaurants | Accounts | Sign-in charge | If the second factor is a text message | If it is an authenticator app |
|---|---|---|---|---|
| 5 | 12 | $0 | $0.00. 96 messages, all inside the free ten a day | $0 in messages. Any other charge is not stated |
| 25 | 52 | $0 | $1.16. 416 messages, 116 of them billed | The same |
| 100 | 202 | $0 | $13.16. 1,616 messages, 1,316 billed | The same |
| 500 | 1,002 | $0 | $77.16. 8,016 messages, 7,716 billed | The same |

- The sign-in charge is separate from the message charge. Only the message charge grows.
- Building our own costs no provider fee. It costs the founder's time to build and to keep secure, and an email service if owners are to recover their own passwords. That service is not priced here, because none is chosen.

### Decision

**Approved provisionally** (S-1): Google Identity Platform for owners and administrators, with sessions managed by LogicShades. It stays provisional until the checks listed at the end of this section have been run.

- **Why.** Sign-in, password storage, recovery and the second factor are the security-sensitive parts least worth building and maintaining alone. The expected provider cost is zero for years. The dependency is limited, because our own session takes over the moment sign-in succeeds.
- **What stays in LogicShades,** whatever happens to this choice: restaurant membership and roles, isolation, device credentials, authorization, sessions and the audit trail.
- **When it is built.** M1 has no owner console, and its data is entered by hand. The "basic sign-in" the plan lists for M1 is device pairing, with a code issued by hand. Owner and administrator sign-in is built once, in M2.

**Second factor. Approved** (S-2): an authenticator app, with no text-message fallback. Required for the administrator at every sign-in, and for owners at every sign-in from M2, when real restaurant data first exists.

### What the documentation says

Read on 2026-12-20. Each line is either quoted or marked.

| Question | Finding |
|---|---|
| When did the user sign in? | **Verified.** The token's `auth_time` is "when the user initially logged in to this session", and "each ID token will have a different iat value, but the same auth_time value". So `auth_time` is the sign-in, and `iat` is only when this copy of the token was made. A refreshed token is new by `iat` and old by `auth_time` |
| Is the email verified? | **Verified.** The token carries `email_verified`, and so does the account lookup |
| Was a second factor used? | **Not stated in words.** The token's sign-in information lists a second-factor field in its type, with no description. The account lookup's `mfaInfo` says which factors are enrolled, not which was used. **Pending:** a test |
| What does enrolling an authenticator need? | **Verified.** "MFA requires email verification." The browser makes a secret, shows it as a code to scan, and the user proves it with one code. Up to five factors for a user |
| Where does Google's library keep its credential? | **Verified.** "The default for web browser and React Native apps is local", which survives closing the browser. The setting `none` means "the state will only be stored in memory and will be cleared when the window or activity is refreshed" |
| What does a password reset revoke? | **Verified.** Google's refresh tokens end when the user is deleted or disabled, or on "a major account change", which includes "password or email address updates". "Password resets also revoke a user's existing tokens." This is about Google's tokens. It does nothing to a session of ours |
| What can the backend read about an account? | **Verified.** `disabled`; `validSince`, the "oldest timestamp ... that an ID token should be considered valid"; `passwordUpdatedAt`; `emailVerified`; and `mfaInfo`. Whether a reset moves `validSince` is **not stated**, so `passwordUpdatedAt` is checked as well |
| What permission does reading need? | **Verified.** The lookup "requires the following IAM permission ...: firebaseauth.users.get". The viewer role gives "read-only access" and holds no permission to create, change or delete a user |
| Can self-registration be turned off? | **Verified.** User actions can be disabled, "which prevents account creation and deletion by end-users". With the setting on, "end users cannot sign up for a new account on the associated project through any of our API methods", and likewise cannot delete their account. Accounts are then "manually or programmatically created by an administrator". That administrator creation keeps working with the setting on is the plain reading, and is confirmed when it is set up |
| Can a lost factor be removed in Google's console? | **Not stated.** What is documented is an administrative operation that sets the enrolled factors to none |

### How sign-in works

1. The owner signs in at Google, in the console page, with a password and an authenticator code. Google's library is set to keep its state in memory only.
2. The page sends Google's signed token to the backend, once.
3. The backend accepts the token only if all of these hold:
   - it is signed by Google, for our project;
   - the email is verified;
   - `auth_time` is within the last five minutes. `auth_time` is used and not `iat`, so that a refreshed copy of an old sign-in is refused;
   - no session has already been issued for this user and this sign-in time. One sign-in gives one session.
4. The backend then reads the account from Google, with a read-only permission, and requires all of these:
   - the account is not disabled, and the token is not older than the account's valid-since time;
   - an authenticator is enrolled;
   - **the sign-in happened after that authenticator was enrolled,** so that a password-only sign-in from just before enrolment cannot be used;
   - the token's sign-in information names a second factor;
   - **the enrolled factors are exactly those recorded on our account.** There are two exceptions, and no others: a first factor on an account that has none recorded and whose enrolment window is open; and a change the owner has just made through the console's own request, described below, which records the new factors itself.
5. It finds our account by Google's identifier for the user, never by email, and issues our own session. It records on the session the sign-in time, the enrolled factors and the time of this check.
6. The page signs out at Google. From here on only our session is used.

- **Proof of the second factor.** The token must name a second factor, and the sign-in must be later than the factor's enrolment. **Pending:** the token's field has no description in the documentation, so a test in the development project must show it present for an authenticator sign-in and absent for a password-only one. If it is not there, S-1 cannot be built as described, and the choice returns to the owner.
- **Discarding Google's token does not end our session, and nothing here assumes it does.** Our session ends only by the rules in section B.
- **Authenticating again** for a sensitive action is a fresh sign-in at Google by the same user, checked by steps 3 and 4 at that moment.
- **Accounts are created only by the administrator.** Self-registration and self-deletion are turned off at Google. An unknown Google identity would in any case match no account of ours and get no session.
- **Customers are kept entirely apart.** A guest ordering by web or telephone has no account, never meets Google's sign-in, and Google's library is not loaded on any ordering or tracking page (section E). Nothing a customer can do creates an identity.
- **Where the reset link lands.** On Google's own page, never on an address of ours, so that the reset secret cannot enter our request log.
- **A separate host name for the console. Approved** (S-15): the console is served on its own host name by the same service. Owner and administrator sessions are never sent to the public ordering pages. From 2026-12-27 ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)) the console's pages are their own Hosting site on that host name, and its API has a host name of its own on the same load balancer and the same backend, so that an owner's cookie, which is host-only, is never sent with an ordering page's calls. S-15 itself is unchanged, and the detail is designed with the console.
- **How a session finds its restaurant.** The session credential begins with the public code of one of the restaurant's locations, like every credential we issue. No further exemption from row-level security is needed (data design D-7).
- **What the service may do at Google.** Read an account. Nothing else. It cannot create, change, disable or delete a user, or remove a factor. Those are done by the founder, signed in to Google Cloud as the project owner.

### Enrolment, loss and replacement

| Situation | What happens |
|---|---|
| First enrolment | The administrator creates the account. The owner sets a password through Google's email, which also proves the email. At onboarding, with the administrator on the call or present, the administrator opens an enrolment window of 30 minutes. The owner signs in with the password, scans the code and enters one authenticator code, then signs in again with both and gets a first session. The backend records the factor, and the window closes at that moment. The owner's alert number is sent a text saying that an authenticator was added |
| Before enrolment | An account with no authenticator can get no session at all. A first factor is accepted only while the enrolment window is open. A factor enrolled at Google at any other time matches nothing we recorded, so it opens no session and raises an urgent alert |
| A second authenticator | Offered at onboarding, on a second device, so that losing one phone does not need a recovery. It is added through the console's request below, in the owner's first session |
| A lost authenticator | Recovery through the administrator (section C). After verification, the founder removes the factor at Google as project owner and ends every session of the account. The owner then resets the password through Google's email, so that someone who knew the old password cannot enrol first. The window is opened during the verification call, and the owner enrols again as at first, on that call |
| Adding or replacing an authenticator that still works | In the console, on a session authenticated again within the last five minutes. The page enrols the new authenticator at Google and removes the old one if asked. The console then tells the backend, which reads the account from Google and records the new factors against that session. This is the only way a change of factors is accepted on an account that already has one |
| Any change to the enrolled factors | However it was made, every other session of the account ends, every owner of the restaurant is notified by text and email, and the 24-hour restriction starts (section C). A change that did not come through an open enrolment window or the console's request matches nothing we recorded: no session is issued, and the founder receives an urgent alert |

### No path around the restrictions

Each way of changing how an account signs in was checked against the 24-hour restriction and the sensitive-operation rules in section C.

| Path | Could it gain authority? | Why not |
|---|---|---|
| First enrolment | Open a session with a password only, or enrol first with a stolen email | No session without a factor, and a first factor is accepted only inside the 30-minute window the administrator opens on the call. Before the call ends the administrator confirms with the owner that the authenticator just recorded is the owner's. If it is not, the account is frozen |
| Enrolling directly at Google, outside a window | Add a factor the attacker controls | The factors no longer match our record. No session is issued, every session ends, and the founder is alerted |
| Replacing a factor | Shed the restriction, or avoid notice | Any change of factors ends sessions, notifies every owner and starts the restriction |
| A password reset | Clear the restriction, or keep an old session | The restriction is a time on our own record of the account, and a reset does not touch it. Old sessions end by check 2 |
| Assisted recovery | Refund or redirect money at once | The restriction starts at the recovered account's first session, and covers the indirect routes |
| Any of these, repeated | Shorten the wait | A new event during a restriction starts the 24 hours again. Nothing shortens it |

**Pending, before sign-in is built in M2,** in the emulator or the development project: the second-factor field in the token, which must be shown independently before S-1 is relied on; that `auth_time` does not move when a token is refreshed, as the documentation says; that a reset changes `passwordUpdatedAt` or `validSince`; that setting a password by email marks the email verified; authenticator enrolment end to end; how the founder removes a factor; any charge for authenticator apps; and that the administrator can still create an account with self-registration off.

## B. Sessions and credentials

Every secret value is long and random, is created by the backend or the provider and never by a user, and is stored only as a hash where the backend holds it. None appears in an address or a log (interface design, "Trust boundaries").

| Credential | Issued | Stored | Scope | Lifetime | Rotation | Revocation | Recovery |
|---|---|---|---|---|---|---|---|
| Owner session | After a checked Google sign-in from the last five minutes, with a second factor | A cookie the page cannot read, sent only to the console's host name. A hash in `console_session` | One owner, one restaurant | 8 hours without use. 7 days at most | A new one at each sign-in | See "Ending a session" below. Ours: immediate. Google's: within five minutes | Sign in again |
| Administrator session | The same, always with a second factor | The same | The platform. A restaurant only after recorded support access | 30 minutes without use. 12 hours at most | A new one at each sign-in | The same | Sign in again |
| Support access | When the administrator states a reason | A record in the audit trail | One restaurant, reading only by default | 60 minutes | A new reason each time | Ends at the time limit or when closed | State a reason again |
| Customer ordering session | When a customer starts an order | A cookie the page cannot read. A hash in the database | One session at one location | 2 hours without use. 24 hours at most | None | Only time ends it. Acceptance locks it against change, and it stays readable so that the page can show the outcome and a late allergy answer is still received | Start a new order |
| Private tracking link | With the session | Not stored. It is rebuilt from the session and a key the backend holds: the session's identifier, a period, and an HMAC-SHA-256 of the identifier (M1-06, approved on 2026-12-28). M1 has one key, the setting `PRIVATE_LINK_KEY`. In M1 changing that key ends every link at once, and no second key is honoured: the two keys of the next column are built before a deployed environment depends on them | Reading one order or checkout | Until the order is resolved, then 14 days. Longer while a payment correction is still open. Never more than 60 days after the order's business date | Changing the key ends every link. Two keys are honoured during a change | A session can be marked so that its link stops working | The customer contacts the restaurant |
| Device credential | When a pairing code is exchanged | A cookie the page cannot read. A hash in the database | One location, at the staff level | While in use. Ends after 30 days without contact | Pair again | The owner, from the console, with no need to authenticate again, because revoking only protects. Immediate | Pair again with a new code |
| Pairing code | By the owner's console, after the owner authenticates again | A hash in the database | Pairing one device to one location | 10 minutes. One use. Five attempts | A new code each time | Expiry, use, or the owner cancelling it | Issue a new code |
| Voice provider credentials | By the provider, or by us for the secret the provider sends with each operation | Secret Manager | One provider account | Until rotated | Once a year and on any suspicion. Two are valid during a change | Replace it in Secret Manager and at the provider | Issue a new one |
| Per-call value | When a call starts | A hash on the call record | The operations of one call | Until the call ends. Never more than 2 hours | None | The call ending | None. The caller calls again |
| Provider notification credentials | By each provider: Telnyx's public key, Helcim's verifier for each merchant account, OpenAI's signing secret | Secret Manager, except public keys | Checking that provider's notifications | Until rotated | A restaurant's Helcim credential: on suspicion, a change of owner, or offboarding. Others: when the provider changes them | Replace it | Read it again from the provider |
| Scheduled-operation credential | By Google, for each call | Not stored. Google signs a token for the scheduler's own service account | Running due work | Minutes | Automatic | Pause the scheduled job | None needed |
| Database passwords | At provisioning, one for the application's role and one for the migration role. Set by hand, never by the infrastructure tool | Secret Manager | One database role | Until rotated | Once a year, on any suspicion, and at every restore | Change it in the database and in Secret Manager | The same |

**Cookies, decided by the owner on 2026-12-27** ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)). Sessions are not given one shared name. In production the API has its own host name and its calls do not pass through Firebase Hosting, so that platform's rule, that only a cookie named `__session` reaches a backend, does not apply. Each credential above that is a cookie has a cookie of its own name, for its one purpose. Each is set by the API host with no `Domain` attribute, so that no other host receives it; is `Secure`; cannot be read by the page; and is `SameSite=Strict` as the target. The web host and the API host must be the same site, or a browser treats the cookie as a third party's and blocks it. The page asks for credentials explicitly, only on the calls that need them, and the backend answers only an exact list of the site's own origins. A forged request is refused by four layers: `SameSite`, the required header `X-LS-Request`, the check of the request's origin against that list, and the browser's own preliminary request. Authorization is always decided on the server, from the credential, for every request. A cookie's name or path is never an authorization boundary. Expiry and revocation are as the table has them. The requirements, and what is still to be proved, are in the [development and deployment architecture](../infrastructure/development-and-deployment.md), section 5. M1-06 and M1-11 fix each cookie's name and attributes at their own reviews.

**The customer session's cookie, decided by the owner on 2026-12-28** (task [M1-06](../../tasks/M1-06-ordering-session-cart-details.md), which the owner approved that day and which holds the exact text).

- **One cookie for each location,** so that sessions at two restaurants are held together and starting one never ends another. Its name is `__Host-ls-o-` and the location's public code.
- **Its attributes are the same in every environment:** `Secure`, `HttpOnly`, `SameSite=Strict`, `Path=/`, no `Domain`, and a `Max-Age` of the session's longest life. The `__Host-` prefix makes a browser refuse it otherwise.
- **The secret** is 32 random bytes, and only its SHA-256 is stored. The path's public code opens the transaction, the credential's own code must equal it, and the session is found by restaurant, location and hash together.
- **Fixation.** The backend never adopts a value it is shown. Starting a session itself needs the forged-request check, so another site cannot start or replace one.
- **Cleanup.** The cookie expires with the session's longest life, and an answer of 401 to a request that presented it clears it. A browser holds one for each location visited in 24 hours.
- **Never in a log:** the cookie, the secret, its hash, the link's keyed hash and the link key.
- **Local development is not weakened to fit.** Whether Chrome and Safari on macOS accept this cookie from `http://127.0.0.1` is the task's first feasibility check. If either does not, the work stops and the owner is given the alternatives, local HTTPS among them. Production's attributes do not change.
- **The check ran on 2026-12-29 at 01:43 UTC, and stopped the work.** Safari did not return the cookie, and Chrome sent it to both local ports. The owner chose trusted local HTTPS on two host names, `order.logicshades.test` for the page and `api.logicshades.test` for the API, in task [M1-25](../../tasks/M1-25-trusted-local-https-and-development-domains.md), which the owner approved on 2026-12-28. The cookie's attributes are unchanged. Local development then has what only production had: separate hosts, so the API's cookie never reaches the development server.
- **What the local certificate authority is.** mkcert makes an authority on the developer's own computer, and the computer is told to trust it. Its key could sign a certificate for any name that computer would then accept. It therefore never leaves that computer, is never committed, is never given to the page's server or to the backend, and no development command reads it. Each server holds only the key for its own host name, in a certificate that names that host and nothing else. `make certs` needs an authority that already exists and never creates, installs, replaces or deletes one: mkcert itself would create one silently if asked for a certificate without it. A developer may keep the authority's key in secure offline storage and bring it back only to renew.

**The forged-request check, decided by the owner on 2026-12-28.** A changing request under the customer's addresses is processed only when it carries `X-LS-Request: 1` and exactly one `Origin` that is a trusted origin, compared as text. The trusted origins are the allowlist's entries and, in the `local` environment, the backend's own origin, built from its configuration and never from the request's `Host`. A missing, `null`, repeated, malformed or unlisted origin is refused with 403, and nothing is read or written. An empty allowlist never means the check is skipped. This is a separate protection from the cross-origin policy, which decides only what a page may read, and from authorization, which decides whose session it is.

**The cookie's authority and the link's are different, and neither stands in for the other** (owner, 2026-12-28; task M1-06 holds the table). The cookie allows everything on its one session, for 2 hours without use and 24 hours at most, and is held where the page cannot read it. The private link allows reading one order's status and nothing else, for the longer period the table above gives, so it outlives the cookie and still changes nothing. No request that changes or reads a session accepts a link, and a link never becomes or renews a cookie. Both are bound to one restaurant and one location through the path's code and a lookup by restaurant and location. The link is never in a path, a query, a log, an error or a `Referer`. It is in the browser's history, which is how a customer returns, and that is why its authority is read-only and limited in time. **A link whose session never led to an accepted order ends exactly 168 hours after the session was made** (owner, 2026-12-28). The server checks it on every read, from the session's making time, which is written once and which no use of the session or of the link can move. It does not depend on the cleanup of section F: until this decision such a link ended only when its session was deleted, and nothing checked the time when it was read. A link whose session led to an order ends by the table above, unchanged, and is also checked on every read. Task M1-27 builds both checks, since the owner split M1-10 on 2027-01-01. **For privacy review in M1-10:** a link can show the notice that an allergy was disclosed after acceptance, to whoever holds it. **Decided by the owner on 2027-01-01:** a link carries nothing that depends on an allergy. A neutral notice was decided first, and was replaced that day, because a notice that is present only when an allergy was disclosed still discloses it. The tracking view shows the same general guidance to contact the restaurant on every order. A link never shows an allergy reason, a customer's contact details or other personal information it does not need, and the complete warning stays in the customer's own session. Task [M1-27](../../tasks/M1-27-order-tracking-and-what-the-page-needs.md), which the owner approved on 2027-01-01, builds it. **The 60 days** are counted by the calendar of the location's time zone: a link is answered through the whole of the 60th day after the order's business date. **"Resolved, and 14 days more"** is built by M1-12, which adds the time an order was collected: until then the 60 days are the only limit on an order's link.

**The session's expiry, exactly** (owner, 2026-12-28). Only an accepted, credentialed request refreshes the idle time. A refused request, a preliminary request, a public read and a read through the link do not. `expires_at` is the earlier of the last use plus the idle time and the making plus the longest life. When a session was made is written once and the application's role cannot change it, and the cookie's own lifetime is sent once, so no activity extends the 24 hours.

**A 401 carries a challenge** (RFC 9110, section 15.5.2, read on 2026-12-28). The specification requires `WWW-Authenticate` on every 401, defines no scheme for a cookie, and its registry holds none. The challenge is `LS-Session realm="ordering"`: a custom application authentication scheme, with a realm and nothing else, which the owner approved on 2026-12-28. It is never `Basic`, it says nothing of how a credential is made or checked, and task M1-06 verifies in Chrome and Safari that it raises no sign-in prompt.

- **Replay of a notification** is refused in two ways: its time must be within five minutes, and its identifier must not have been seen (data design, `provider_event`).
- **A sensitive action needs the owner to authenticate again** (A2). The elevated state lasts for that one operation, or five minutes, whichever is shorter. See section C.

### Ending a session

A session of ours is a record of ours. It ends when one of two checks fails. Neither depends on the browser, on Google's token or on anyone signing in again.

**Check 1: ours, on every request.** Each account carries a time from which its sessions are valid. A session issued before that time is refused. Moving the time forward ends every session of the account at its next request.

**Check 2: Google's, at most five minutes old.** When a request arrives on an owner or administrator session whose last check is more than five minutes old, the backend reads the account from Google before it answers. It ends every session of the account if any of these is true:

- the account is disabled or gone;
- the password was changed, or the valid-since time moved, after the session's sign-in;
- the enrolled factors differ from those recorded at sign-in;
- the email changed or is no longer verified.

A sensitive operation never relies on a five-minute-old check. It needs a fresh sign-in and a lookup at that moment.

| Event | Where it happens | What ends the sessions | How soon |
|---|---|---|---|
| A password reset at Google | Google | Check 2 | Within five minutes of the next request. At once for a sensitive operation |
| The Google account is disabled or deleted | Google | Check 2 | The same |
| The account is disabled in LogicShades | Ours | Check 1 | The next request |
| Recovery of a compromised or locked-out account | Ours, then Google | Check 1 first, then the factor is removed at Google | The next request |
| A factor is replaced or removed | Google | Check 2, which then also sets check 1 | Within five minutes |
| A change of ownership | Ours | Check 1 for every owner account of the restaurant. Every device is revoked | The next request |
| The administrator ends an account's sessions | Ours | Check 1 | The next request |
| The owner chooses "end all my sessions" | Ours | Check 1 | The next request |
| A restore of the database | Ours | Check 1 for every account, before the service is connected (section G) | Before any request |

- **Cost of check 2.** One read for each active owner or administrator session every five minutes. **Verified:** Google's limit for this read is 500,000 a minute for a project. No charge for it is stated.
- **Every account is disabled in both places.** When the administrator disables an owner, the account is disabled in LogicShades, which is immediate, and by hand at Google. A restore of our database cannot then bring the sign-in back.

### If Google's identity service is unavailable

**Approved provisionally** (S-20).

| What | Behaviour |
|---|---|
| A new sign-in | Not possible. Google is the sign-in |
| A sensitive operation | Refused. It needs a fresh sign-in and a lookup at that moment |
| Ordinary console use on an open owner session | Allowed for up to 30 minutes, counted from the last successful verification of the account at Google. The 30 minutes is fixed at that verification. Using the console does not extend it |
| Actions that only protect | Allowed for up to 8 hours from the last successful verification, and never beyond the session's own lifetime |
| Administrator actions | Refused once the last successful verification is more than five minutes old |
| Anything we already know | A session ended by check 1, a disabled account, a platform restriction and the 24-hour restriction are all ours. They are applied first, on every request, and no outage allowance revives or relaxes any of them |
| Customer ordering, paired devices and telephone orders | Unaffected, wherever they were otherwise eligible. None of them signs in at Google |

- **The protective actions are a fixed list:** declare an emergency closure, pause ordering, mark an item sold out, revoke a device, end sessions, and freeze a recovery. Ending a closure, resuming ordering, creating a pairing code and anything else are not on it. One consequence: an emergency closure declared during an outage cannot be ended from the console once the 30 minutes have passed, until Google can be reached again.
- **The outage rules authorize no financial action.** A refund, a no-refund decision, a payment setting, the spending limit and the cancellation of an order paid online each need a fresh sign-in, so none is possible during an outage, from any session. An emergency closure does have one money effect, and it is the approved one: a payment in flight for an order that can no longer be accepted goes back to the customer's own card automatically (C1, F9). Nobody chooses it.
- **The trade-off.** For up to 30 minutes, an account that was disabled or reset at Google during the outage keeps ordinary console access. The founder can end its sessions at once on our side. The founder's own tools during an incident are Google Cloud's, which do not depend on this service.

### Where owner and administrator sessions are kept

**Approved** (S-22): one table, `console_session`, first needed in M2. It is the fortieth table of the data design, which holds its definition (data design sections 1, 3 and 13). An account may have several sessions at once, for example a phone and a laptop.

| Field | Purpose |
|---|---|
| Identifier | Names the session. It is in the credential, and is not secret |
| Hash of the secret | The secret itself is never stored |
| The owner account and its restaurant, **or** the administrator account | Exactly one principal. The database refuses a row with both or with neither |
| Created; last activity; latest possible expiry | The lifetimes in the table above |
| Sign-in time at Google | Compared by check 2 |
| Last successful verification at Google | The five-minute rule and the outage allowances |
| Last fresh authentication | Sensitive operations |
| Ended, with the reason | Revocation. An ended session is never revived |

**How a session is resolved before any restaurant is known.**

- **An owner's credential** begins with the public code of one of the restaurant's locations, then the session identifier, then the secret. The backend resolves the location with the existing public lookup, sets the restaurant for the transaction, and only then reads the session, as an ordinary query under that restaurant's policy. It compares the secret's hash, and checks that the session is not ended or expired and that the account is active and its sessions are still valid. A forged code or identifier finds nothing. No new exemption from row-level security is needed.
- **An administrator's credential** begins with a fixed marker in place of a code, and is accepted only on the administrator's own requests. The backend opens a platform transaction, which sets no restaurant, and reads the session there.
- **At sign-in,** before any credential of ours exists, an owner is found by Google's identifier for the user, through the one sign-in lookup the data design already allows. An administrator is found in the administrator table, which holds no restaurant's data.

**Isolation.**

- An owner's session row carries its restaurant, and is visible only inside that restaurant's context, like every restaurant-owned row.
- An administrator's session row carries no restaurant. It is visible only in a platform transaction, through a second policy on this one table. It can never be read in a restaurant's context, and an owner's row can never be read in a platform transaction.
- An administrator's session gives no access to a restaurant. That still needs recorded support access, authorized separately for every request (A6).
- **Pending:** the two policies on this table are added to the isolation tests of the first development step.

The alternative was two tables, one for each kind of principal, with no second policy. The owner decided on one.

## C. Authorization and restaurant isolation

Restaurant isolation is the approved design: the restaurant comes from the credential, every transaction is opened for it, and row-level security is the second barrier (ADR-0002, data design section 3). Its runtime tests are still **pending**, in the first development step. Nothing here replaces them.

### Permission matrix

"Own" means the caller's own restaurant or location only. Anything not in the table is refused, and a request for another restaurant's data is answered as if it did not exist.

**Customers, links and the voice AI.**

| Action | Guest | Link holder | Voice AI |
|---|---|---|---|
| See a location's public profile and menu | Yes | Yes | For its own call |
| Build a cart, give details and the allergy answer, confirm an order | Own session | | Own call |
| Ask for and check a verification code | Own session, M2 | | |
| Ask to be called, or send a catering inquiry | Own session, M2 | | Own call, M2 |
| Start an online payment | Own session, M3 | | |
| See an order's status, items, total and payment state | Own session | That one order, reading only | Status and pickup time only, after verification, M3 |
| See anyone's name or telephone number | | | |

**Restaurant, administrator and machines.**

| Action | Staff device | Owner | Administrator |
|---|---|---|---|
| See active orders, with name, number, items and total | Own location | Own | With support access |
| See order history and search it | | Own | With support access |
| Acknowledge, set the pickup time, mark ready | Own location | Own. Acknowledging remotely needs kitchen confirmation (A2) | |
| Final action: collected, paid and collected, payment exception, not collected | Own location | Own | |
| Record that payment was collected, and correct a mistaken record | Own location | Own | |
| Correct an accidental status change | Own location | Own | |
| Cancel an order, with a reason | Own location, for the approved restaurant reasons | Own | Exceptionally, with the restaurant's authorization |
| Flag an allergy, and resolve a flag | Own location | Own | |
| Sold out, rush level, pause and resume, readiness check | Own location | Own | |
| Open a callback request and record its outcome | Own location | Own | |
| Emergency closure | | Own | |
| Resolve a pay-at-pickup payment exception | | Own | |
| Menu, hours, channels, knowledge | | Own | Menu only, with the owner's recorded authorization |
| Create a pairing code, change the primary device | | Own, authenticated again. Not while restricted | |
| Revoke a device | | Own | In an emergency, on the owner's verified request, audited, with every owner notified (S-7) |
| Refund, or decide that none is due | | Own, authenticated again. Not while restricted | |
| Settle a payment or a return that is unknown, or a transaction in need of review (data design section 10) | | | Yes, only on Helcim's own record of the outcome, which is recorded with the decision. Every owner is notified. A return is never marked as failed, which would allow another, without Helcim's record showing that it did not happen |
| Set or change which Helcim account, terminal and credential a location uses | | Asks for it in the console, authenticated again. Not while restricted | Not in the product. The founder sets it in Google Cloud, after the owner's request. Every owner is notified, and a change to an existing binding takes effect 24 hours later |
| Other payment settings, and the spending limit | | Own, authenticated again. Not while restricted | |
| Reports and the order export, which holds no customer details (J6) | | Own | Usage and exceptions, without customer details |
| The restaurant's full data export (I7), or any bulk copy with customer details | | Asks for it. Not while restricted | Prepares it, on an unrestricted owner's request |
| Create a restaurant, a location or an owner account; set a subscription; apply a restriction | | | Yes |
| Close a usage month and enter an adjustment | | | Yes |
| Release a temporary text suppression | | | Yes, with a recorded reason |
| Start an owner's recovery, and open an enrolment window | | | Yes, after verification. The factor itself is removed by the founder in Google Cloud, not by the product |
| Release the recovery hold | | | Not in the product. The founder changes the service's setting in Google Cloud (section G) |

| Machine | May |
|---|---|
| A provider | Deliver a signed notification for its own account. Nothing in it is trusted until the backend has looked for itself |
| The scheduler | Run due work. Nothing else |

- **A device cannot issue a refund at its own discretion.** One approved path does return money from a device: staff cancelling a prepaid order for a restaurant-related reason, which returns the payment automatically, after the consequences are shown, with the owner notified and the action audited (C11, F9). The money goes back to the customer's own card.

### Rules

- **Restaurant and location.** An owner reaches every location of the owner's restaurant. A device reaches one location. A second location cannot be activated until location isolation exists in the database (data design D-8).
- **Sensitive operations that need the owner to authenticate again:** a refund or a no-refund decision; payment account settings; the spending limit; creating a pairing code; and the standing permissions for an online-payment-only restaurant (F3). Revoking a device and declaring an emergency closure do not, because they only protect and must be immediate.
- **Where they are done.** In the owner's console, in the owner's own browser. The shared order screen offers none of them, so no owner ever authenticates on a shared device.
- **Refunds.** Only an owner, authenticated again, in the owner's own restaurant, within the refundable balance (F9, data design D-23). No administrator can issue one.
- **Owner accounts** are created and disabled only by the administrator. An owner cannot add another owner. A further owner account for a restaurant that already has one is asked for by an existing owner, starts restricted for 24 hours, and every owner is notified.
- **Administrative support access** (A6, interface decision I-12). The administrator states a reason, which is recorded before anything is shown. Access lasts 60 minutes, reads only by default, and is authorized on the server for every request, separately from the owner's permissions.
- **Exceptional actions on a restaurant's behalf.** Only two exist: cancelling an order, and changing the menu. Each needs the restaurant's authorization, recorded with the action, and is audited (A6). The administrator never acknowledges an order or marks one ready, and never decides that money moves. One consequence is stated plainly: cancelling an order that was paid online returns the payment to the customer's card, automatically and in full, by the approved rule (C11). The administrator cannot choose the amount or where it goes.
- **Telephone order status** (D4, M3). An order number with a contact number is a match, not an identity (interface design). It unlocks the status and pickup time of one active order and nothing else. Limits: three attempts in a call, five an hour for a calling number, and five an hour for a stated contact number. Past a limit, every answer is that it cannot be confirmed.
- **A forgotten password** is reset by the owner through Google's email. LogicShades never sets a password for anyone. The reset ends the account's sessions by check 2.

### Recovery through the administrator

**Approved with conditions** (S-5). This is how a lost authenticator, a locked-out owner, or a request for a further owner account is handled.

**Verifying who is asking** (S-19, approved with modifications). Only what was established before the request is used. A number or an email supplied with the request is never used.

| Established at onboarding | How |
|---|---|
| The owner's alert number and email | Each is proved during the onboarding session, by a call or text to the number and by Google's email to the address. They are the trusted channel from that moment |
| A recovery code | Generated by the product, long and random. Shown to the owner once and never again. Only its hash is stored. Nobody chooses it, and the administrator cannot read it. A code works once: after it has been used in a recovery it is dead, and a new one is shown once in the recovered account's first session |
| The owner of record | The person and the business named in the signed service agreement |

| Later change | Rule |
|---|---|
| The alert number or the email | Needs a fresh sign-in, and notifies both the old and the new value. For 30 days the old value remains the trusted channel, and the new one cannot be used for recovery |
| A lost recovery code | **Approved** (S-19). Replaced by the owner in the console while still able to sign in. It needs a fresh sign-in, which includes the enrolled authenticator, and also a one-time code sent to the trusted alert number, so that a stolen session cannot replace it. The previous code is dead from the moment the new one is issued. The new code is shown once. The event is recorded in the audit trail and every owner is notified. If the trusted channel cannot be used, the code is not replaced this way, and the assisted recovery procedure applies. Not possible while the account is restricted. The text is a check of the contact channel only. It is not a way to sign in, and no text fallback for sign-in exists |

**Is an outbound call enough? No.** A call to the number on file shows that someone controls that number today. A number can be moved to another SIM, forwarded, or answered by someone else, and the person who asked for the recovery is expecting the call. So two independent things are required:

1. an outbound call by the administrator to the trusted alert number, never to the restaurant's line; and
2. the recovery code, entered by the administrator as the owner reads it and checked by the product. After five wrong attempts the code is locked and treated as unavailable.

**If the code is unavailable.**

| Restaurant | What replaces the code |
|---|---|
| It has another owner | That owner signs in, authenticates again, and confirms the request in the console. The product records it. The administrator's word is not enough |
| It has one owner | Independent verification that the person owns the business, from sources other than the contact details on file. The founder checks a government photo identification of the person named in the service agreement, in person or on live video, and a current business record that names that person or business, such as the licence or permit displayed at the premises. For a pilot restaurant this is normally a visit. **Legal:** which records are acceptable |

**The 72-hour wait** is added whenever the code is unavailable. The product itself sends the notice to every contact on file and runs the 72 hours, and the administrator cannot shorten it or mark it as passed. It is a precaution that gives the real owner time to object. Silence proves nothing, so the wait never replaces the verification above and cannot establish ownership.

**Disputing or freezing a recovery.** From the moment a recovery is opened until its 24-hour restriction has ended:

- every notice says what was requested and how to stop it;
- any owner of the restaurant who can sign in freezes it with one action, which needs no further authentication because it only protects;
- a call to LogicShades freezes it once the administrator has called back the number on file, because the number a call appears to come from can be forged;
- a frozen recovery cannot proceed. If the account was already recovered, every session of it ends and it can open no new session while frozen;
- a freeze is lifted only after the independent verification of ownership described above. No request in the product lifts it. The founder lifts it directly, as project owner, and records what was verified;
- **the accepted cost:** a co-owner, or anyone able to answer the number on file, can freeze a genuine recovery and delay it until a visit. A freeze only protects, so the delay is preferred to the alternative.

**The first 30 days after onboarding.** The number and email proved at onboarding are the trusted channel from the first day, so the 30-day rule is already met for them. It applies only to a value changed later. A recovery in the first 30 days therefore needs the call to the onboarding number and the recovery code, exactly as afterwards. If a contact was changed in that time, the onboarding value is still the one used. If the code is unavailable as well, the table above applies.

**What happens at once.**

- Every session of the account ends, by check 1.
- Every owner of the restaurant is told, by text and by email, on the contacts on file.
- The founder receives an urgent alert, so that a recovery the founder did not perform is noticed.
- The action, the checks made and their results are audited.

**The 24-hour restriction.** It applies to a recovered account, to a further owner account added to a restaurant that already has one, and to any account whose enrolled factors changed. It runs for 24 hours from that account's first session afterwards, so that waiting does not shorten it. A restaurant's first owner account is not restricted for anything done before the restaurant's first location is activated, including adding a second authenticator, because there is nothing yet to protect.

| The restricted account cannot | Why |
|---|---|
| Issue a discretionary refund, or decide that none is due | The purpose of the restriction |
| Change payment configuration | It decides where money goes |
| Change the spending limit | |
| Create a pairing code, or change the primary device | A new device could cancel prepaid orders |
| Cancel an order that was paid online | Cancelling it returns the money, which would be a refund by another name |
| Change contact details, the recovery code, standing permissions (F3) or enrolled factors, ask for a further recovery, or confirm another owner's recovery | Otherwise the restriction could be removed from inside |
| Obtain the restaurant's full data export (I7), or any other bulk copy of records that carries customer details | **Approved** (S-17). A taken-over account should not leave with the restaurant's records. The administrator does not prepare an export on a restricted account's request. The ordinary order export holds no customer details and stays available (J6). Order history stays viewable a page at a time, with telephone numbers not shown while the account is restricted, so that paging through it is not a bulk download |

| Unaffected | |
|---|---|
| The restaurant's other owner accounts | They keep every permission, including refunds |
| Paired devices and staff | Every approved staff action, including cancelling an order for a restaurant-related reason (C11). Staff are in the restaurant, and stopping them would stop the business |
| Automatic financial corrections | The return of a duplicate charge, and of a payment for an order that could not be accepted, are made by the system and are not discretionary (F9) |
| The restricted account's ordinary work | Orders, the menu, hours, pausing, emergency closure, revoking a device, ending sessions |

- **The administrator cannot lift the restriction,** and cannot refund. An exceptional cancellation by the administrator of an order paid online is not available on the word of a restricted account.
- **An urgent, legitimate refund.** Another owner of the restaurant issues it. If there is none, it waits until the restriction ends, and the customer is told that the refund will be issued the next day. There is no early release, because an early release granted by the administrator is exactly what an impostor would ask for. A refund a day late can be put right. A fraudulent one may not be.
- **A lost authenticator when there is no hurry** is avoided by the second authenticator offered at onboarding.

### The founder's own access

**Approved provisionally** (S-16). The founder is the only administrator and the only operator. Losing that access, or having it taken, is the largest single risk in the pilot. The three kinds of access recover differently, and providers do not all offer the same thing.

| Access | Ordinary protection | If the second factor is lost | If the whole account is lost |
|---|---|---|---|
| The founder's Google account, owner of both cloud projects | Two-step verification. **Verified:** Google offers an authenticator app, passkeys and hardware keys, and a set of "10 backup codes", each of which "becomes inactive" after use | A backup code | The emergency account |
| The emergency Google account | A second Google account that is also an owner of both projects and an administrator of the billing account. Its own second factor and its own backup codes | Its own backup code | The primary account removes and replaces it |
| GitHub | Two second-factor methods, and the recovery codes. **Verified:** 16 codes, each usable once. "If you cannot use any recovery methods, you have permanently lost access to your account" | A recovery code or the other method | The account cannot be recovered. The repository exists in full on the founder's computer. A new repository is created, and its builds are pointed at the development project. Production keeps running meanwhile, and a release never depended on the GitHub account |
| The LogicShades administrator | An authenticator app at every sign-in | The founder, as project owner, removes the factor at Google and enrols again | The founder, as project owner, creates the administrator record again, directly in the database under the migration role. The same route creates the first administrator |
| The domain registrar, Telnyx, the voice provider, Helcim | A second factor on each. The mailbox each account depends on is recorded, and they do not all depend on the founder's primary Google account | **Not verified,** and not assumed to be the same anywhere. When each account is created, its second-factor and recovery options are recorded. Where there are no backup codes, two second factors are registered, or the provider's own recovery process is written down | The provider's own process |

**Safeguards for the emergency account.**

- **Strong authentication.** Its own second factor, not shared with the primary account.
- **Independent recovery material.** Its password is kept offline in one place, and its second factor and backup codes in another. Neither place holds the primary account's. It has no recovery telephone, and its recovery email is not the primary account's, so that losing one cannot lose both.
- **Restricted use.** It is used for nothing else and is signed in on no everyday device.
- **Visible use.** **Verified:** "Admin Activity audit logs are always written; you can't configure, exclude, or disable them", they are kept 400 days, and they are not charged. Any change made by the emergency account raises an urgent alert. These logs record changes, not reading. **Recommended, pending a check of its cost:** also record reads of secrets, and alert on a read by any person.
- **Periodic verification.** Every quarter, with the restore drill: sign in, confirm that it still owns both projects and can reach the billing account, confirm the backup codes are where they should be, and sign out. **Verified:** a Google account "that has not been used within a 2-year period" is treated as inactive and may be deleted, and signing in counts as use.
- **Pending:** the first verification, when the projects are created, including a rehearsal of recovering the primary account's access from the emergency account.

Having more than one owner of a project is this document's recommendation. Google's documentation does not state one. A second owner is also a second way in, which is why the safeguards above matter.

Hardware security keys would be stronger. Buying them needs the owner's separate authorization, so they are noted and not assumed.

## D. Device security

Staff use a shared device with no individual accounts (A2). This is kept. No requirement justifies staff accounts.

| Situation | What happens |
|---|---|
| First pairing | The owner authenticates again in the console and creates a pairing code for one location. The code is entered on the device within ten minutes, once. The device then holds its credential. The owner names the device and, if it is the alert device, marks it primary |
| A lost or stolen tablet | The owner revokes it from the console, on any phone. Its next request is refused. **Approved** (S-7): if the owner cannot, the administrator revokes it in an emergency, after verifying the owner through a contact on file. The action is audited and every owner is notified. It only protects, and the administrator cannot pair a device |
| What a stolen device can do before it is revoked | See and act on that location's current orders, at the staff level, including the names and numbers on them. It cannot issue a discretionary refund, change settings, see history beyond active orders, or reach another location. It could cancel a prepaid order, which returns the customer's money to the customer |
| The primary device is revoked or replaced | The location is not ready, so nothing new is accepted. A new device is paired, marked primary, and must pass the audible check before orders resume (ER3) |
| Reconnection after a network loss | The same credential works. Readiness returns after two polls. No pause is cleared (interface design) |
| Someone looks at the order screen | **Approved** (S-7): a customer's telephone number is not displayed until staff tap to show it. This is a display measure against a passing glance. It is not access control, because the device already holds the number, and the tap is not recorded. Names and items are shown, because staff need them |
| A device unused for 30 days | Its credential ends. It is paired again |
| The restaurant changes owner | Every device is revoked, every owner session ended and the old owner accounts disabled. The new owner is verified and given new accounts. Payment credentials are replaced by the new owner's. Past orders and financial records stay with the restaurant |
| The restaurant leaves | The documented offboarding checklist (A5): channels disabled, devices revoked, telephone forwarding removed, the data export given, payment credentials removed, and records kept or removed by the retention rules in section F |

**The order screen's WebSocket, decided on 2026-12-27** ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)). From M1-13 a paired device also holds a WebSocket to the API, for notice of changes. Its requirements: a secure WebSocket in every deployed environment; the device credential checked when the connection is opened, as a cookie and never in the address; the request's origin checked by the backend against the exact allowlist, because a browser applies no cross-origin rule to a WebSocket and a firewall sees only its first request; the connection bound on the server to the one location the credential names; closed when the credential is revoked or ends, and checked again at a set interval; ceilings on connections for a device, a location, an address and an instance, on a message's size and on how often a connection is opened; anything unexpected from a client closes the connection; a notice carries the location's new counter and at most the kind of change, and never an order's details; and nothing sent on it is logged. A connection that names no origin is refused. The table above is unchanged for requests: a revoked device's next request is refused at once, its open connection is closed at the next check, and readiness still lapses after 60 seconds without a confirmed refresh. The design is in the [development and deployment architecture](../infrastructure/development-and-deployment.md), section 13.

## E. Application security and abuse prevention

Practical controls, inside the one application. No web application firewall and no separate security service is added. Limits that must be exact are counted in PostgreSQL, on the record they protect. Limits that only need to slow abuse are counted in memory, which is approximate when there are two instances and is good enough.

| Risk | Control | Milestone |
|---|---|---|
| Guessing a password | Google's own protection. Our backend also limits token checks for an address | M2 |
| Guessing a verification code | Six digits, valid ten minutes, five attempts, then a new code is needed. Three codes an hour for a number, and a limit for an address (E6). Counted on the session | M2 |
| Running up the cost of verification texts | Codes are sent to US numbers only. A daily limit on codes for each location, counted in PostgreSQL, because changing numbers and addresses defeats the other limits. Reaching it raises an exception | M2 |
| Guessing a pairing code | One use, ten minutes, five attempts. Counted on the code | M1 |
| Abuse of public ordering pages | A limit on requests for an address on each kind of request. A session must exist before a cart is priced | M1 |
| Automated or fraudulent orders | The approved rules: a verified number for an unpaid web order, the unpaid-order safeguard, the automatic acceptance limit (ER2, C12). A limit on confirmations for a number and for an address | M1 basic, M2 full |
| Callback and catering abuse | A limit for a session, a number and an address. One submission identifier at a time (interface decision I-15) | M2 |
| Telephone status lookups | The limits in section C | M3 |
| A forged voice operation | The provider's secret and the per-call value, both required. A finished call's value is refused | M1 |
| A forged or replayed notification | The provider's signature, a five-minute time limit, and the provider's identifier seen once | M1 for voice, M2 for texts, M3 for Helcim |
| A request forged from another site | Session cookies that browsers do not send across sites for changes; a required header that another site cannot set; and a check of where the request came from | M1 |
| Bad input | Everything is validated on the server: types, lengths, and that every identifier belongs to the caller's restaurant. Free text, such as a kitchen note or a name, is stored and shown as text and never interpreted (interface design) | M1 |
| Scripts or framing in the browser | A content policy that allows only our own scripts, plus Helcim's form on the payment page in M3 and Google's sign-in library on the console only. No other third-party script on any page, and none at all on the public ordering and tracking pages. Pages cannot be framed by other sites. Secure transport is enforced | M1 |
| Leaking that something exists | Another restaurant's data is answered as not found. Order status failures never say why (C12) | M1 |
| Leaking through an address | Nothing secret or personal is ever in an address (interface design) | M1 |

**The limit on public ordering pages in M1** (owner, 2026-12-22 and 2026-12-23; built in M1-18 and applied to the two routes in M1-03). One counter for an address covers the public profile and the menu together: 120 requests in a minute, counted in memory. Every request to those two paths is counted, whatever its method, so a method a path does not take is 404 within the limit and 429 past it (owner, 2026-12-23). Memory is bounded: at most a configured number of addresses is held, ended entries are removed when the table is full, and a new address is refused when the table is full of live ones. A request that arrives with no connection address is answered 500 and is never served uncounted. The address is the address of the connection itself. No forwarded header is read or trusted in M1, where the application listens only on the local machine. **Three deployment considerations, to be decided with the first deployed environment:** behind the load balancer every connection comes from the balancer, so the caller's address must then be taken from a header that only the balancer can set; a count held in memory is separate on each instance, so two instances allow twice the limit; and a table that is full of live addresses refuses every new address until an entry ends, so a caller with as many source addresses as the table holds could keep new visitors at 429 for a window (added by the owner on 2026-12-24, from M1-18's review; nothing changes in M1, where the application listens only on the local machine). An earlier consideration, requests left uncounted because of their method, was closed by the owner's decision of 2026-12-23. No Redis and no other shared store is introduced for this without a demonstrated need. **Decided on 2026-12-27** ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)): the backend stays behind the load balancer, on the API's own host name, and cannot be reached directly. The first consideration is then settled in principle: the caller's address is the entry the load balancer appends to `X-Forwarded-For`, the one before its own, and nothing a caller sends before it is trusted. The second is settled by layers: when a firewall policy is on, a rate rule at the load balancer, which every instance shares; this limiter, for each instance; and exact counts in PostgreSQL where a limit must be exact. Whether a policy is on from the first release is decided with the first deployed environment. Both are built with the first deployed environment, and are in the [development and deployment architecture](../infrastructure/development-and-deployment.md), section 4.

**The content policy in M1** (owner, 2026-12-24; built in M1-04). Every 200 answer of the ordering page and of its own files carries `Content-Security-Policy: default-src 'self'; frame-ancestors 'none'` and `X-Frame-Options: DENY`. The page loads scripts, styles and its icon from the application only, holds no inline script or style, and renders everything a restaurant supplied as text. The page and its files are outside the request limit in M1, because they read no database. The secure-transport header arrives with the first deployed environment. **A fourth deployment consideration, to be decided with the first deployed environment:** the application starts when its built pages are missing and answers them 404, so a deployment that lacks them would still report healthy, and the release check must then also fetch a page. Whether the page and its files stay outside the limit is reconsidered at the same time. **From 2026-12-27** ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)) the hosting platform serves the page in production, and sends the no-framing header and this policy on every address it serves, its 404 page included. The policy gains one thing there: connections are allowed to that environment's API origin, over HTTPS and over a secure WebSocket, and to nothing else. Scripts, styles, images and framing are unchanged. The policy then has two sources, the backend for local use and the hosting configuration, and the first deployed environment adds a check that they agree apart from that addition. The fourth consideration becomes the frontend's own smoke test, which fetches a page and its headers.

**Cross-origin requests** (owner, 2026-12-27; approved that day with task M1-19, which holds the contract). The page and the API are different origins when deployed, and from M1-19 in local development too, where the page on `http://127.0.0.1:5173` calls the backend on `http://127.0.0.1:8080` directly. The backend owns the policy: an exact allowlist of origins, compared as text, with no wildcard, no pattern, no `null` and never the request's own origin sent back. It decides only who may read an answer. It never decides whether a request is processed, and it replaces none of authentication, authorization, the restaurant's isolation, the forged-request checks, device and session validation or the limiter. An OPTIONS request is answered only when it is a permitted preliminary request, and is otherwise 404 as before. The development server's own cross-origin setting is off, so that it grants no other origin anything: that is separate from the backend's policy. Two ports on one host do not separate cookies, so local development is not evidence of cookie isolation. Only separate host names give that. `Vary: Origin` is added to every answer that depends on the request's origin, beside whatever `Vary` it already had. The frontend's runtime configuration is data that is parsed and checked, never script, and holds no secret, so the content policy does not change. M1-06 keeps three things apart: what this policy lets an origin read, the server's refusal of a forged request, and authorization. Whether a browser accepts a secure cookie from `http://127.0.0.1` is a required feasibility check of M1-06.

**Deferred until evidence justifies it:** a web application firewall. **Verified:** Cloud Armor's standard tier costs about $5 a month for a policy, $1 for each rule, and $0.75 for a million requests. **From 2026-12-27** ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)) the architecture keeps a place for one: a policy can be attached to the load balancer in front of the API. Whether it is switched on from the first production release is decided with the first deployed environment, against that charge for each request.

## F. Secrets, privacy and retention

### Secrets

- **Everything secret is in Google Secret Manager,** in the project of its own environment: database passwords, the key that private links are built from, provider keys, the secret the voice provider sends, and each restaurant's Helcim credential and verifier.
- **The repository, the logs, the handoff and the task files hold none** (AGENTS.md). The database holds only names of secrets, never values.
- **Rotation is done by hand.** Our own secrets once a year and on any suspicion. A restaurant's Helcim credential on suspicion, a change of owner, or offboarding. **Verified:** Secret Manager's rotation feature sends a reminder. It does not change the value. A new value is a new version under the same name, and the running service reads the latest.
- **Environments are separate projects** (ADR-0004). Development has its own secrets, its own provider test accounts and no production data.

### Personal information

| What | Kept where | Minimized how |
|---|---|---|
| A customer's pickup name and contact number | The session, the order, a callback request, a call record | Only what an order needs (I2). No customer profile, no address, no email |
| What a customer said about an allergy | The session's answer, and a flag on the order | The answer and the staff resolution. No lasting allergy profile |
| A caller's words | Nowhere | No recording and no transcript (X2). A structured call record only |
| Card details | Never | They go from the browser to Helcim (F2) |
| An owner's identity | The owner account, and Google | Name, email and an alert number |

### Logs

| Log | What is in it | Control |
|---|---|---|
| Application | A fixed list of fields: a request identifier, the restaurant, internal references, outcomes and timings | Bodies, numbers, names, codes and credentials are never written. A log line is built from named fields, not from free text |
| Application, events that matter after a restore | One line each for: an order accepted, with its number, location, total and channel; a payment or return changing state, with our reference and the provider's; a text handed to Telnyx, with our reference, Telnyx's identifier, its kind and its order; an opt-out or a deletion request recorded, with Telnyx's identifier for the message or our reference for the order; a device revoked; an account disabled; sessions ended | These lines are a second record, kept by Google outside the database. They carry identifiers and amounts, and no name, number or note. Section G uses them |
| Cloud Run request log | **Verified:** written automatically, with the full address including the query, and it cannot be turned off there | Nothing secret or personal is put in an address. It also holds the caller's network address, which is personal data, so its retention matters |
| Load balancer | Off | **Pending:** confirmed as off when it is provisioned, because the documentation is not clear on the default |
| Firebase Hosting, in the target of 2026-12-27 | **Not stated** in its documentation as read: what its request log records, where, and for how long | **Pending:** read and set when it is provisioned. It would be a further place that holds callers' addresses |
| Providers | Telnyx keeps tool responses. Helcim keeps payments | Tool responses carry no customer details. Recording and conversation retention are off, and proved with synthetic calls before any real call (interface design, ADR-0005) |

**Verified:** logs are kept 30 days by default, and the period can be changed. **Recommended:** keep 30 days.

### Order-screen polling and log volume

**Approved in principle:** routine successful order-screen polls are not stored as log entries. **From 2026-12-27** ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)) a WebSocket is the screen's primary means of updates, so the state read happens far less often: as a heartbeat, after a notice, and as a fallback. The exclusion still applies to those reads. The volumes below are for polling every 2 seconds, and are kept as the upper bound.

- **What is excluded.** Only request-log entries for the order-screen poll that succeeded. **Verified:** an entry that matches an exclusion "isn't routed", and a project "isn't charged" for an entry it does not store. Excluding a percentage is **not stated**, so all of them are excluded.
- **What is kept.** Every poll that did not succeed. Every other request. Every application line, including errors and the security events above. Google's own audit logs, which cannot be excluded.
- **How availability is still known.** **Verified:** Cloud Run's request count and latency are built-in metrics, "with no setup or configuration required". That they do not depend on stored log entries is an inference, **pending** a check when provisioned. The product also records each device's last contact, which is what tells an owner that a screen is unavailable (ER3).
- **Diagnosing a problem.** If polling itself needs study, the exclusion is switched off for as long as needed.

**Assumptions:** each restaurant is open 12 hours a day, 30 days a month; 1.5 paired devices for a restaurant, each polling every 2 seconds while open; a stored request entry of about 1 KiB; and about 0.2 GiB a month for a restaurant from everything else. The last two are estimates, to be measured in M1. **Verified:** "$0.50/GiB" after the "first 50 GiB/project/month".

One device makes 21,600 polls a day and 648,000 a month.

| Restaurants | Devices | Poll entries a month | Polls | Everything else | Total, polls stored | Charge, polls stored | Total, polls excluded | Charge, polls excluded |
|---|---|---|---|---|---|---|---|---|
| 5 | 7.5 | 4.9 million | 4.6 GiB | 1 GiB | 5.6 GiB | $0 | 1 GiB | $0 |
| 25 | 37.5 | 24.3 million | 23.2 GiB | 5 GiB | 28.2 GiB | $0 | 5 GiB | $0 |
| 100 | 150 | 97.2 million | 92.7 GiB | 20 GiB | 112.7 GiB | $31 | 20 GiB | $0 |
| 500 | 750 | 486 million | 463.5 GiB | 100 GiB | 563.5 GiB | $257 | 100 GiB | $25 |

With polls stored, the free allowance is passed at about 44 restaurants. With polls excluded, at about 250.

### Retention

**Approved provisionally** (S-9 and S-18): seven years for financial records, four years for consent evidence, and the limits for customer details below. Each is a provisional limit, subject to a demonstrated business need and to legal verification.

**These are limits, not targets.** Information is removed earlier when its purpose has ended.

Every period is an engineering proposal. **Legal:** each needs appropriate professional review before the first real order (Launch preconditions, I7).

**What must stay identifiable, and what need not.** An order has to stay a complete financial record. It does not have to stay tied to a person. Once the name, the number and the free text are removed, LogicShades can no longer say whose order it was. The restaurant and Helcim can still connect a paid order to a card through the payment's reference, which is what a dispute needs.

| Kind | What it is | Period | After that |
|---|---|---|---|
| Transaction and financial evidence | Orders and lines, amounts and tax, the order number, times, status history, payments, returns, pay-at-pickup entries, call records as the basis of usage, usage statements. Also the fact that an allergy was flagged, that the warning was shown, and who resolved it and when | 7 years | Removed. Never edited before then |
| Customer contact information | The pickup name and contact number on a session, an order and a callback request. The caller's number on a call record | At most 90 days after the business date for an ordinary order, including pay at pickup. At most 180 days after the payment for an order paid online | Removed from the record. The record stays |
| Kitchen notes | The customer's note for the kitchen, and special instructions | At most 30 days | Removed. A mark stays that a note existed |
| Allergy and sensitive free text | What the customer said, and what staff wrote when resolving a flag | At most 30 days in ordinary circumstances | The words are removed. The fact stays, in the first row |
| Consent evidence | That a number agreed to texts, how, when and in what words | While in force, then 4 years | Removed. The number must stay until then, because it is the evidence |
| An active opt-out, or a temporary suppression | The number, and that it must not be texted | For as long as it is in force. No time limit while the restaurant is with LogicShades. When a restaurant has left and its number can no longer send, the opt-out has nothing left to stop, and is kept as evidence for 4 years and then removed | Never removed by time while it can still stop a text |
| Anything unresolved | A record attached to an unknown payment, a return that is not final, a payment exception, an unmatched transaction, a failed daily comparison, or a recorded dispute | Held while it is unresolved, and only what resolving it needs. See "Holds" below | The ordinary limits then run from the resolution |
| Security audit records | Financial, permission and configuration changes; sign-ins; recoveries; support access; revocations. They name owners, administrators and devices, never customers | 7 years | Removed |
| Application and infrastructure logs | Section "Logs" | 30 days. Google's own Admin Activity audit log is kept 400 days, and that is not configurable | Removed by Google |
| Automated backups and recovery logs | Daily copies of the database, and the log that allows recovery to a point in time | 7 days each | A detail removed today can still be in one of these for up to 7 days |
| A final backup | Made only if the database instance itself is deleted | 30 days, then deleted | A detail can remain in it for up to 30 days after the instance is deleted. In ordinary running no final backup exists |
| Automated backups of a deleted instance | **Verified:** they "are deleted on a rolling basis, one backup per day, after the instance is deleted" | About 7 days after the deletion, since 7 are kept | Nothing to do. **Pending:** confirmed when provisioned |
| On-demand backups | A copy made by hand, before a risky change or for a drill. **Verified:** "On-demand backups remain indefinitely", until deleted | At most 7 days. Each is given a deletion date when it is made, and is deleted by hand | None is kept as an archive. Each is written in the runbook when it is made, and the quarterly drill checks that none is left |
| Restored copies | A database restored for a drill, or for a real recovery | A drill's copy is deleted the same day | In a real recovery the cleanup, the deletion requests and the suppressions are applied again before the service is connected, so a detail whose time has passed is never reachable through the product (section G) |
| Temporary data | Sessions and quotes that nothing refers to: 7 days. Verification codes, pairing codes and per-call values: one day after they expire. Finished jobs and provider events: 30 days | | Deleted |

**Removed earlier, when the purpose has ended.**

| Case | Removed |
|---|---|
| A session that never became an order | After 7 days |
| An order that was not accepted, or was cancelled with nothing paid | Name and number after 30 days |
| A callback request or catering inquiry | Name and number 30 days after its outcome is recorded |
| A customer's deletion request | At once, subject to a hold |

**Holds.** An unresolved matter does not keep everything about an order, and does not keep it for ever.

- A hold keeps only what resolving that matter needs. For a payment question that is the name, the number and the order's facts. The kitchen note and the allergy wording still go at 30 days, unless the matter is about them.
- A hold that has lasted 12 months is put in front of a person, who either records why it must continue or ends it. It does not continue by default.
- An active opt-out, the financial record and the evidence of a legitimate dispute are never removed by this review.

**Why 90 days, and not 30 or 18 months.**

| Period | What it serves | What it fails |
|---|---|---|
| 30 days | The pickup itself. A complaint in the following days. Texts about the order | A restaurant questioning its monthly usage statement. The statement is prepared after the month ends, so a call or order can be 60 to 75 days old when it is questioned, and the number is how the restaurant recognizes it. A card dispute |
| 90 days | Everything above, and the monthly statement with time to question it | A card dispute on an order paid online, which can arrive later. Hence the longer period for those orders only |
| 18 months | Nothing that 180 days does not | It keeps every customer's name and number for a year longer than any stated purpose (I2) |

- **The 180 days for an order paid online is provisional.** It assumes a card dispute can be opened up to about 120 days after a payment and takes weeks to answer. That figure was not verified. **Pending:** Helcim's dispute periods, and whether the restaurant needs the name and number at all for a dispute, since Helcim holds the cardholder's details.
- **Pay at pickup in M2 needs only the 90-day rule.** The 180-day rule arrives with online payment in M3.

**Routine cleanup cannot remove an opt-out.**

- The cleanup works from a fixed list of named fields and tables. The consent records are not on that list.
- Removing a number from an order does not touch the consent record for that number. They are separate records.
- Consent evidence has its own rule, which removes only a record whose consent ended more than four years ago. A record that is an opt-out or a suppression in force never qualifies, however old it is.
- A test must show that no run of the cleanup, at any date, removes or alters an opt-out or a suppression in force. This is a required test when the cleanup is built.

**Other rules.**

- **A deletion request** from a customer goes to the restaurant, with LogicShades assisting (I7). The name, number and free text are removed from that customer's records at once, unless something unresolved holds them. The financial record stays. An opt-out and its evidence stay, because they are what stops the next text.
- **When a restaurant leaves,** it is given an export of its records. Its financial records are kept for their period, customer details are removed on the usual schedule, and its credentials are removed at once.
- **Cleaning up personal details never removes financial evidence.** The cleanup blanks the named personal fields on a record and leaves the record, its amounts, its history and its references in place.
- **Financial records are not kept without limit either.** They have their own approved schedule of 7 years, after which the record itself is removed. So two separate clocks run on an order: the personal fields go at 30, 90 or 180 days, and the record goes at 7 years. Nothing is kept indefinitely except an opt-out that can still stop a text, and a hold that a person has reviewed and renewed.
- **The cleanup is decided by dates on the records,** not by a list of what was removed. Run twice, or run again after a restore, it reaches the same result.
- **A restore brings removed details back.** The cleanup is run again before the hold is released (section G).
- No cleanup is designed in detail here. It is a small scheduled piece of work, built in M2 before real data accumulates. **Changed by the owner on 2026-12-28:** it is a task of its own, [M1-24](../../tasks/M1-24-customer-data-retention-and-deletion.md), Draft, for the tables M1 has, and it must be complete before any real customer's data is processed. It applies the limits of this section and adds none. Each M2 and M3 table joins its fixed list with the task that adds the table.

## G. Backups and disaster recovery

**Approved provisionally** (S-10): one region for the pilot, the objectives below, and a restore drill every quarter, subject to the safeguards in this section. No second region is run. Nothing found in this review is a material reason to reconsider that.

### What the documentation says

| Question | Finding |
|---|---|
| Backups | **Verified** for Cloud SQL Enterprise: automated daily backups, kept 7 days by default, "stored in the multi-region that is geographically closest" |
| Point-in-time recovery | **Verified:** up to 7 days of logs on this edition, and "the logs are stored in the same region as the primary instance". "A point-in-time recovery always creates a new instance" |
| Restoring a backup | **Verified:** onto an existing instance, "the restore operation overwrites all data on the target instance". It can instead go to a new instance, in another region or project. It brings "the source instance's settings, databases, and users". Whether passwords come with them is **not stated** |
| A regional outage | **Verified** for a zone: "You can use PITR to restore a Cloud SQL instance that isn't available". For a whole region it is **not stated**, and the logs are in the region. So the plan assumes the last daily backup, and nothing more recent |
| After the instance is deleted | **Verified:** "By default, Cloud SQL retains the final backup for 30 days", and point-in-time recovery is possible after deletion only if it and retained backups were enabled beforehand. "If you delete an instance without taking a final backup of the data, then no data recovery is possible" |
| Deletion protection | **Verified:** with it on, "an attempt to delete the instance fails". It is on when the instance is created in the console or with Terraform. It does not prevent deleting a backup |
| On-demand backups | **Verified:** "On-demand backups remain indefinitely. That is, they remain until they're deleted or the instance they belong to is deleted." After an instance is deleted they are kept until deleted by hand. So each needs a deletion date (section F) |

Settings that follow: point-in-time recovery on, retained backups on, a final backup on deletion, deletion protection on, and the infrastructure tool told never to destroy the database.

### Objectives

**Provisional until a restore drill has demonstrated them.** No time below has been measured. "Data lost" is the most that could be lost. "Back in service" is an estimate for one person.

| Event | Data lost | Back in service | How |
|---|---|---|---|
| The application restarts | None | About a minute | Cloud Run starts a new instance. Jobs resume (data design) |
| A failed deployment | None | Minutes | Traffic goes back to the previous version, which the schema still supports |
| The database connection is lost | None | Seconds to a minute | The application reconnects. Requests in flight are repeated safely |
| Cloud SQL fails over within the region | None committed | About a minute | Automatic (architecture) |
| Data changed or deleted by mistake | What was written after the mistake, until it is reconciled | 2 to 4 hours | Point-in-time recovery to just before the mistake, into a new instance, under the recovery hold |
| The database instance is lost or deleted | Minutes if the recovery logs survive. Up to a day if only the last backup does | 2 to 4 hours | The same |
| The region is unavailable | Up to a day | About a day | The last daily backup is restored into another region. The infrastructure state and the secrets are kept in more than one region. Where the application's log lines are stored is **pending**. The image is rebuilt from the repository |
| A credential is compromised | None | An hour | Replace it, end the sessions or devices it protects, and review the audit trail and logs |

### The recovery hold

A restored database has forgotten things that really happened, and remembers things that were since undone. Until that is put right, nothing may act on it.

**The guarantee is that nothing can reach the restored database, not that everything agrees to wait.** It rests on three facts, none of which is stored in the database.

| Lock | What it is | What it stops |
|---|---|---|
| 1. The hold is part of the deployed service | A setting of the running version, read when it starts. No value in any database can turn it off | A restored database switching the hold off |
| 2. The restored database is a new instance | It has a new address. Before anything is connected, the founder sets a new password for the application's role on it. The address and the password are given only to the hold version | Every other version, instance or job. None of them holds the address or the password |
| 3. The old world is stopped first | Before the restore begins: the scheduled job is paused; one hold version takes all traffic; every other version of the service is deleted, not merely left without traffic; and the application's password on the old database is changed, so that nothing can read or write it either. No release is made until the hold is released, and only the founder can make one | A previous deployment, a forgotten version, or the scheduler waking the job runner |

- **Restoring over the existing database is not done.** It is the one way the address would stay the same. Lock 3 still holds if it is ever unavoidable, because it comes first.
- **The job runner is inside the service,** so the hold covers it. The scheduled path also refuses while the hold is on.
- **What the hold version does.** Until it is connected to the restored database it has no database at all: it shows a notice, and answers every provider notification with an error. Helcim sends a notification again for hours. Telnyx does not: **verified,** after two attempts "the webhook is dropped and is not retried later". So nothing here relies on a notification arriving, and the runbook reads Telnyx's own records instead. Once connected, it shows the orders it has and changes no order, payment, text or setting. It does write the sign-in sessions and audit events of the people allowed to look, and it stores notifications without acting on them. At no point does it accept an order, start a payment, send a return or a text, run a job with an outside effect, or pair a device. Telephone callers reach the restaurant as in section "Manual fallback".
- **Releasing it** is a change to the service's setting, made by the founder in Google Cloud. It is not an action in the product, and needs no session of ours. Google's Admin Activity audit log records it, and the service writes an audit event when it starts without the hold.
- **The hold being on for four hours raises an urgent alert,** so that it is not forgotten.

### Access during recovery

Recovery never depends on a session of ours. Every session and every device credential is ended as part of it (S-21).

- **The founder** works in Google Cloud, with the founder's own account or the emergency account: the database through the migration role, the service's settings, and the logs.
- **Google's identity service is not part of the restore.** When the service is connected again, the administrator signs in as usual. If the administrator's record is missing from the restored database, the founder creates it directly, as in "The founder's own access".
- **Who can see the read-only view during the hold.** Only people who sign in again: the administrator, under recorded support access for the restaurant entered; and an owner whose account the founder has confirmed since the restore (step 6 below). Until then an owner account cannot sign in at all.
- **Devices show nothing** until they are paired again when their restaurant reopens. Staff work from their tickets, and by telephone.

### What outside records can and cannot show

**Helcim.** Read on 2026-12-21.

| Question | Finding |
|---|---|
| Listing transactions | **Verified:** by date and by invoice number, each with its identifier, type, amount, invoice number and batch. A payment that carries our reference can therefore be found |
| A refund's link to its payment | **Not stated.** The documented types are "purchase", "preauth" and "verify". No field links a refund to the original transaction, and a payment shows no refunded or refundable amount |
| Batch totals | **Verified:** a batch carries totals for refunds and reversals. They are totals, not per payment |

Whether Helcim shows one refund against one payment therefore remains the open M3 provider check that the interface design records. **This runbook does not assume it.** A batch total can show that nothing is missing. It can never say which payment a refund was for.

**Telnyx.** Read on 2026-12-21.

| Kind of information | Where it can be recovered from | Limits |
|---|---|---|
| That a message was sent or received, to or from which number, when, and its status | **Verified:** detail records, searched with the record type "messaging", by created time and by direction. Each carries the message's unique identifier | How long these records are kept, and how soon one appears, are **not stated**. One page lists the message text in such a record and another does not, so the text is treated as absent |
| What a message said | **Verified:** only by fetching the message by its identifier, and only for messages "no older than 10 days" | That a detail record's identifier can be used for this is an inference, **pending** a test |
| Opt-outs by keyword | **Verified:** Telnyx's opt-out list, filtered by created time, with the number and the keyword | |
| Opt-outs in ordinary words | Not on Telnyx's list. The inbound detail records name every number that wrote to us | The words need the fetch above |
| Evidence of consent | Only our own records. Telnyx holds none | Consent given in the lost window is lost, and the number is treated as not consenting |

- **A record that is missing does not mean a message was not sent.** A text stays possibly sent unless a record shows otherwise.
- **Verified:** "Events are logged regardless of webhook delivery." A message that arrived while the service was held is in Telnyx's records although we never received it.

### After a restore: the runbook

**The lost window** runs from the restore point until the hold is released. Whatever happened outside in that time, including while the service was held, is unknown to the restored database.

1. **Stop the old world** (lock 3). Record the time of the restore point.
2. **Restore into a new instance,** and set the new password (lock 2).
3. **Make the restored data safe, before any service is connected** and before anyone can reach it. The founder runs one reviewed script under the migration role. It is kept with the runbook and exercised at every drill.
   - **Customer information first.** The cleanup of old customer details is run again, each deletion request in the log lines is applied again, and every suppression rule below is set, so that nothing whose time has passed can be reached through the product.
   - Every return that is not final becomes unknown. An unknown return blocks any replacement until it is reconciled.
   - **Every payment becomes refund-restricted.** No return of any kind, by a person or by a rule, starts on a payment until it is cleared (step 9). When the hold is released the restriction is fixed at that time, judged by Helcim's own time for each transaction, and payments taken afterwards are free of it.
   - Every payment that is started, unknown, or succeeded without being settled becomes in need of review. Nothing is returned by machine for a payment whose order may have been taken and served in the lost window.
   - Every text that is not final becomes possibly sent. It is never sent again automatically.
   - Every number on an order that was unresolved at the restore point is put under temporary suppression, with the reason "recovery".
   - Every account's sessions are ended, and every customer session is locked.
   - **Every device credential is revoked.**
   - **Every owner account is held:** it cannot sign in until the founder has confirmed it (step 6). Every account disabled during the lost window, by the log lines, is disabled again.
   - **Every location is put under a platform restriction** (A3).
   - The order counters are moved past the highest number seen in the log lines.
4. **Connect the hold version** to the restored instance.
5. **Read the outside records** for the whole lost window:

   | Record | Held by | Used for |
   |---|---|---|
   | Transactions and batch totals, for each processing account | Helcim | Payments, and whether any refund is unaccounted for |
   | Messaging detail records, in both directions | Telnyx | Which numbers were texted, and which wrote to us |
   | The opt-out list | Telnyx | Opt-outs by keyword |
   | The application's log lines | Google, for 30 days | Orders accepted, returns started, texts handed over, accounts changed, deletion requests |
   | Accounts and their state | Google's identity service | Owner accounts |
   | Signed records of ownership changes and departures | The founder | Who owns each restaurant now |
   | Orders received and prepared | The restaurant | Orders |

   - Every number with an outbound record in the window has that message recorded as sent, marked as recovered.
   - **Every number with an inbound record in the window is put under temporary suppression,** until its message has been read and classified. If the message cannot be read, the number stays suppressed until the customer gives consent again. **Legal:** whether that is sufficient.
   - Consent that was in force at the restore point, for a number with no record either way, is left as it was.
   - **If the detail records cannot be searched reliably,** which is **pending** a check, every consent in force at the restore point is suspended for the affected restaurants, and each customer is asked again at the next order.
6. **Confirm who owns each restaurant,** before any owner can sign in. The restored ownership records may be out of date, so they are not trusted alone. For each restaurant the founder compares its owner accounts with three things the restore did not touch: Google's identity service, where a departed owner's account was disabled; the log lines of account changes in the window; and the founder's own signed records of any change of ownership. Only confirmed accounts are released from the hold placed in step 3. The founder releases each one directly, under the migration role, and notes the three sources checked. An account created in the lost window is created again from those records.
7. **Release the hold** only when all of these are true:
   - Telnyx's opt-out list and its inbound detail records for the whole window have been read again and applied, immediately before release, and every notification stored during the hold has been processed, before any text can be sent;
   - every number that wrote to us in the window is suppressed or classified;
   - every text marked possibly sent has either been settled from a record or been left as possibly sent for good. Neither kind is sent again;
   - every location is under a platform restriction, and every payment taken before release is refund-restricted.
8. **Reopen each restaurant separately.** Its restriction is lifted when a confirmed owner has signed in, been told which orders the system no longer knows, confirmed whether it is closed or paused, confirmed its menu, prices and sold-out items, confirmed its payment account, and paired its devices again. Pairing is possible only for a confirmed owner of that restaurant. The primary device must pass the audible check (ER3).
   - **Reopening does not override the 24-hour restriction.** An account restricted after an assisted recovery or a change of factors still cannot create a pairing code. Another confirmed owner who is not restricted pairs the devices, or the restaurant waits until the restriction ends. Nobody, including the administrator, pairs on a restricted account's behalf.
   - **A restore never shortens or removes a restriction.** A restriction in force at the restore point is still in the restored record. A recovery or a change of factors made in the lost window is not, but then the factors at Google no longer match the restored record, so the account opens no session until the founder records it again in step 6 as the recovery it was. Its 24 hours then start from its first new session.
9. **Clear the refund restriction,** which does not delay reopening. A restaurant takes orders and payments, and refunds new payments, while older payments stay restricted. A restricted payment is cleared in one of three ways:
   - **For a whole processing account, by totals.** Only batches that Helcim has closed are compared. On our side only returns that Helcim has positively confirmed are counted. A return that is unknown is not counted, and while that account has any unknown return it cannot be cleared this way at all. If, for every closed batch covering the lost window, Helcim's refund and reversal totals then equal ours, nothing is missing, and all that account's payments are cleared together.
   - **For one payment, from our log line.** The line names a return on that payment and Helcim's identifier for it. If that transaction can be fetched, which is **pending** the M3 check, the return is recorded as a new, confirmed entry, marked as recovered, and the payment is marked as cleared.
   - **For one payment, on Helcim's own record,** shown by the owner or by Helcim's support. The administrator settles it on that record, and every owner is notified (section C).

   If the totals do not agree and the refund cannot be tied to a payment, the exception stays open and that account's older payments stay restricted. A payment whose refund history cannot be conclusively established stays restricted until it is reconciled, however long that takes. Nothing is guessed, and no second refund is possible. Payments taken after the release are untouched: they can be refunded, and the automatic corrections on them run as usual. An automatic correction that falls due on a restricted payment waits, and runs when the payment is cleared.
10. **Afterwards,** the day's reports for the lost window are marked incomplete.

### The cases

| Case | In the restored database | What the runbook does | Result |
|---|---|---|---|
| A refund completed after the restore point | The payment shows as succeeded, with no return, or with a return still in progress | A return in progress becomes unknown and blocks another. The payment is refund-restricted like every older payment. It is cleared from our log line and Helcim's transaction, or on Helcim's own record. If neither exists, it stays restricted and the exception stays open | No second refund, whether or not the first can be identified. The restaurant is open meanwhile |
| A text delivered after the restore point | No record of it. The order has gone back to an earlier status | The number is already suppressed for that order. Telnyx's detail record shows a message to that number, which is recorded as sent, marked as recovered | Repeating "ready" does not text the customer twice. Staff telephone if needed |
| A text handed to Telnyx with no record found | Possibly sent | It stays possibly sent for good. A missing record is not taken as proof | No second text |
| An opt-out received after the restore point, or while the service was held | The number still shows as consenting | No text can be sent during the hold. A keyword opt-out is on Telnyx's list, applied immediately before release. Any other number that wrote to us is suppressed until its message is read | The customer is not texted |
| A pay-at-pickup order accepted after the restore point | No order. No provider holds one | The log lines give its number, location, total and time. The restaurant is told which order numbers the system no longer knows, and prepares them from its own tickets. Each is entered on a recovery record for that day. It is not rebuilt as an order, because its items are in no outside record | The restaurant serves the customer. The system is honest that it lost the order |
| A device revoked after the restore point | The device's credential works again | Every device is revoked in step 3, before any service is connected | A stolen tablet does not come back |
| An owner account disabled after the restore point | The account is active again | Every owner account is held in step 3. This one is not confirmed in step 6, and it was disabled at Google, which the restore did not touch | The account cannot sign in |
| The restaurant changed owner after the restore point | The previous owner's accounts and payment account | The previous owner's accounts are not confirmed. The new owner's are created again from the signed records. The location stays restricted until the new owner confirms the payment account | The previous owner cannot sign in or pair a device, and money does not go to the previous owner's account |
| A payment taken after the restore point, for an order the database no longer has | No order and no payment | Helcim's list shows a payment carrying our reference. It goes to the unmatched-transaction review (interface decision I-8). The founder asks the restaurant. If the order was prepared, the payment is recorded against a recovery record. If it was not, it is returned as a paid order that could not be accepted (F9), once the payment has been cleared | Nobody pays for food they did not get, and no prepared order is refunded by a machine |
| A checkout open at the restore point, paid and served afterwards | A payment started, with no order | The script has marked it in need of review, so the ordinary rule that returns a late payment does not fire. The founder asks the restaurant, as above | The same |
| Settings changed after the restore point: an emergency closure, a pause, sold-out items, prices or hours | The earlier settings | The location is under a platform restriction until its owner has confirmed each of them | Ordering does not reopen on stale settings |
| A customer's details removed after the restore point | The details are back | The cleanup and the logged deletion requests are applied in step 3, before anyone can reach the data | They are not visible again |

**What cannot be recovered.**

- The contents of an order accepted in the lost window, when it was not paid online. This is what "data lost" means in the objectives table.
- Consent given in the lost window. The customer is asked again.
- The words of a message that can no longer be fetched. Its number stays suppressed.

### Testing

- **Before the first real order** (plan I2): a full drill. Restore to a new instance, apply the three locks, run the script, connect a hold version, and work through every case above with invented data. The times measured replace the estimates in the objectives table. The test service runs under an identity that cannot read any provider credential, because the restored copy holds real data. **Pending.**
- **Every quarter after that,** the same drill, together with the check of the emergency account. The cost is an extra database instance for a few hours.
- **The runbook** is one short document, written with the first provisioning, covering each row of the objectives table.

### Manual fallback for the pilot

If LogicShades cannot take orders, the restaurant must still be able to.

- **Telephone.** In Staff-first the restaurant's own telephone rings first, so it keeps working. The restaurant is given the steps to turn its call forwarding off, tested at onboarding (D3).
- **Web.** The ordering page says that online ordering is unavailable and gives the restaurant's telephone number. If the service itself is down, the page cannot be shown at all, and the customer telephones the restaurant.
- **Orders in progress.** Staff see the active orders as long as the service is reachable. If it is not, they work from what the kitchen already has, and the founder contacts the restaurant.
- **The founder** is the only responder. The pilot's terms already say that support is not continuous (commercial model).

## H. Monitoring and operations

Designed for one person who is not watching a screen. An urgent alert reaches the founder's phone. Everything else is one daily review.

**Verified:** uptime checks are free for the first million executions a month for a project. Email, text, mobile app and other notification channels are supported. Alerting is free today, and Google says it "will begin charging for alerting" no sooner than 1 September 2027, at $0.35 a month for each metric in a policy.

| Condition | Urgent | Daily review |
|---|---|---|
| The service does not answer, from outside | Yes | |
| Errors rise sharply | Yes | |
| The database is down, or connections are nearly used up | Yes | |
| The job runner has stopped | Yes, after five minutes. A stopped runner cannot report itself, so the uptime check asks the health path, `GET /health`, which fails when the runner has not run | |
| The recovery hold has been on for more than four hours | Yes | Shown whenever it is on |
| A backup failed | Yes | |
| A payment or return has been unknown for an hour, or a return failed | Yes, from M3 | |
| The voice provider is failing calls | Yes, from M2 | |
| Spending passes a budget threshold | Yes | |
| A recovery, a new owner account, or a change of factors outside an enrolment window | Yes | |
| Any change made by the emergency Google account | Yes | |
| A production deployment was made | Yes | |
| An order is unacknowledged and a safety pause is set | The restaurant's owner is alerted by the product (C7) | Counted for LogicShades |
| An order screen is unavailable in ordering hours | The owner is alerted by the product (ER3) | Counted |
| Texts are failing, or a number is under temporary suppression | | Yes |
| Helcim is throttling | | Yes, as a count. Urgent only if payments are affected |
| The daily comparison with Helcim is not clean | | Yes, from M3 |
| Financial and operational exceptions | | The exceptions view (J8) |
| Usage against each location's allowance | | Yes |

- **Urgent alerts come from two places.** Google Cloud Monitoring watches the outside: the uptime check, the service and the database. For conditions only the application knows, it writes one clearly marked log line, and an alert on that line notifies the founder. No monitoring product is added.
- **A budget alert is not a limit.** **Verified:** it "doesn't automatically cap" spending. The thresholds are a warning.
- **The daily review** is the administrator's exceptions and usage views, which the product already has (J7, J8).
- **Restaurant-facing alerts are the product's own:** the order screen, and the owner's text. They do not depend on LogicShades noticing anything.

## I. Hosting and deployment

### Environments

| Environment | Purpose | Data | Providers |
|---|---|---|---|
| Local | Development on the founder's computer | Invented | Simulated |
| Development, in the cloud | Testing against real provider test accounts, when authorized | Invented | Test accounts only |
| Production | Real restaurants | Real | Real |

Each cloud environment is its own Google Cloud project, with its own database, secrets and service accounts (ADR-0004).

### Configuration

| Part | Setting |
|---|---|
| Cloud Run service | One container. 1 vCPU and 1 GiB. One instance always on, with processor time outside requests. Reachable only through the load balancer: **Verified**, with that setting "direct requests to the run.app URL from the internet are not allowed". **Confirmed on 2026-12-27** ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)): the owner kept this rule. Firebase Hosting's own rewrites to Cloud Run, which need the opposite setting, are not used. The load balancer serves the API's own host name, through a serverless NEG |
| Instances | A minimum of one and a maximum of two. The maximum of two for the M3 online payment rollout is **approved provisionally**. **Verified:** the maximum "can be exceeded for a brief period", so the application stays safe above it (interface design) |
| Cloud SQL | PostgreSQL 18, Enterprise edition, 1 vCPU and 3.75 GiB, high availability, in us-west1. Daily backups, 7 days of recovery logs, deletion protection, and a maintenance window outside ordering hours |
| Connection pool | Ten connections for each application instance. **Verified:** a Cloud Run instance may hold at most 100. The database's own limit for this size is **not stated**, and is read when it is provisioned. **Verified on 2026-12-27:** the database's default limit at this size is 100 connections. From M1-13 each instance also holds one connection that listens for notices |
| Network | The database accepts connections only through Google's authenticated connection from the service. No address is opened to the internet. Private networking stays deferred (architecture) |
| Scheduler | Calls the service through the load balancer once a minute, with Google's signed token, which the application checks. **Changed on 2026-12-27** ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)): the scheduler calls the service's own address directly, with the signed token, and not through the load balancer. **Verified:** the restricted ingress allows Cloud Scheduler in the same project, on the service's default address. That the call follows the same traffic split is expected, and is proved in the prototype |

**When the Helcim limit moves into PostgreSQL.** The in-memory limit stays while the service has at most two instances and 429 answers are rare. It is replaced by one small row for each merchant account in the existing database when more than two instances are needed, or when 429s appear in normal running (interface design). Nothing else is added.

### Permissions

Each identity has only what it needs.

| Identity | May | May read these secrets |
|---|---|---|
| The service | Connect to its database, write logs, and read an account at Google's identity service. **Verified:** Google recommends a dedicated service account, because the default one may hold broad rights | Its own: the application's database password, provider keys, the link key, and each restaurant's Helcim credential |
| GitHub Actions | Run checks, build the image, store it in the development project's registry, and deploy to development | Development's own. Nothing in production |
| The founder, releasing | Copy the selected image into production's registry, run migrations, deploy and move traffic, signed in to Google Cloud | The migration role's password, for the length of the release |
| The scheduler | Call the service's scheduled path | None |
| The founder, and the emergency account | Administer the projects | All, as project owner |

GitHub has no identity in the production project. Neither it nor the service can read or write the infrastructure state.

**Whoever can deploy to production can reach every production secret,** because deployed code runs as the service and the migration role is outside row-level security. Deployment to production is the most powerful permission in the system, and only the founder holds it.

### Who can deploy to production

**Approved** (S-12) by the owner on 2026-12-21: the isolated, founder-controlled release in Google Cloud. GitHub Actions runs automated checks and builds the container without any production credential. The founder selects the reviewed commit on the main branch and its image digest, and authorizes the production release in Google Cloud under the founder's own authenticated identity. GitHub and coding agents have no route to production credentials and no deployment authority of their own. The tests at the end of this section are still owed when production is first set up.

Nothing in this phase changes the repository's visibility or any GitHub setting.

**What the documentation says.**

| Question | Finding |
|---|---|
| Required reviewers for a deployment | **Verified:** "If you are on a GitHub Free, GitHub Pro, or GitHub Team plan, required reviewers are only available for public repositories." For a private repository they need GitHub Enterprise, listed at $21 a user a month |
| Who can start a workflow | **Verified:** "Anyone with write access to a repository can run actions." Starting one by hand is not an owner-only control |
| Who can approve | **Verified:** a required reviewer, including through GitHub's interface for programs with a token of that reviewer's |
| A workflow's identity for Google | **Verified:** "The job or workflow must grant the id-token: write permission". The permission belongs to a whole job. That every step in the job can then ask for the token is an inference |
| A private repository on the free plan | **Verified** on 2026-12-21: "$12 USD" of workflow usage a month is included, "expressed as a monetary amount, not a fixed number of minutes". A standard 2-core Linux runner costs "$0.006" a minute, which makes 2,000 minutes, and a 1-core Linux runner "$0.002". Usage in public repositories on standard runners is free. Branch protection and repository rules are listed for private repositories only from GitHub Pro. Build attestations for private repositories are listed only for Enterprise |
| Deploying an exact image | **Verified:** Cloud Run accepts an image "with an exact digest" |
| Moving an image between projects | **Verified:** "You can use the gcrane tool to copy images between Docker repositories in Artifact Registry", across projects |
| Cloud Shell | **Verified:** "an ephemeral Compute Engine virtual machine", with a weekly allowance of 50 hours, able to connect to a Cloud SQL instance. It is part of Google Cloud's console, not a deployed service |
| Cloud Build | **Verified:** it can hold a build "as pending until approved", with 2,500 build-minutes a month included. It is not in use, and would need a new decision |

**Did the single approved job give build scripts production privileges? Yes.** In the previous version one approved job built the image, migrated and released. A job's identity is available to the whole job, so the compiler's build scripts and every dependency's install script would have run in a job able to obtain the production identity, and with it the migration password. Building needs none of that. The two are now apart in both designs below.

**The release process.**

| Stage | Where | With what authority |
|---|---|---|
| 1. Check and build | GitHub Actions, on every change. Only a build of the main branch produces an image that may be released | No production credential of any kind. Its only cloud identity belongs to the development project |
| 2. Select | The founder | The founder chooses a reviewed commit on the main branch, after reading what has changed since the last release, and takes the image's digest from the output of that commit's own build run on the main branch. It is never looked up by a label, which any branch's build could have written |
| 3. Release | Google Cloud, in the founder's own signed-in session with a second factor | The founder copies that exact image into production's registry, runs that commit's migrations under the migration role, deploys the image by digest with no traffic, checks that it starts, and moves traffic |
| 4. Record | Google's Admin Activity audit log, and the release log | For every release the founder records: the reviewed commit; the build run it came from; the image digest; the migrations applied; the result of the check before traffic moved; and the rollback target, which is the previous version and its digest |

- **GitHub has no way into production.** There is no trust between GitHub and the production project, so no workflow, token, agent or compromised dependency in a build can obtain a production credential. What a build produces is still the image that is later released, which is why the next point matters. There is nothing to approve in GitHub and nothing to bypass.
- **The authorization is the founder's own act,** in Google Cloud. It cannot be given by a token held elsewhere.
- **What the digest proves.** That what runs in production is exactly the image selected. It does not prove that the image was built from the reviewed commit. That rests on the build run for that commit, whose workflow is itself part of what the founder reviewed, and which a token limited to code cannot alter afterwards. Building the image inside the release would close this fully. It needs Cloud Build, which is not approved, so it is recorded as a later option.
- **Migrations travel with the image. Recommended:** the migrations for a commit are carried inside its image, so that the schema and the code released together cannot differ. The detail belongs to the implementation plan.
- **The same process serves a public or a private repository.**

**Coding agents.** No production credential and no release authority is ever present where a coding agent runs.

- Agents run under their own operating-system account, or in a container. It has no Google Cloud configuration, no access to the founder's browser profile or stored passwords, and only the token below.
- Agents work with a fine-grained token limited to this repository's code and pull requests.
- The founder releases from the browser, in Cloud Shell, which is not on that account.

**Comparison.**

| | Approval inside GitHub | Isolated release in Google Cloud |
|---|---|---|
| Works with a private repository | No, without GitHub Enterprise | Yes |
| A production credential reachable from GitHub | Yes, once approved | None exists |
| Build scripts and production authority | Apart only if the workflow keeps them in separate jobs | Apart by construction |
| The human authorization | A GitHub approval, which a token of the founder's can also give | The founder's Google sign-in with a second factor |
| Effort for each release | One click | A few commands, about ten minutes |
| Mistakes made by hand | Fewer | More likely. Reduced by a short reviewed script, and by deploying with no traffic first |
| New services or subscriptions | None | None |

**Decided:** the isolated release. It is the only one of the two that fits a private repository, and it removes the standing route from GitHub into production. Its cost is the founder's time at each release.

**The alternative not chosen,** approval inside GitHub, would be possible only while the repository is public, and would need: building is a separate job with no identity; Google's trust requires the protected production environment, as well as the repository's and owner's numeric identifiers, the main branch and the workflow's path; the founder is the only required reviewer; and administrator bypass is off.

**Tests when it is set up. Pending.** S-12 is not proven until all have been run, in development first. **Extended by the owner on 2026-12-27** ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)): S-12 covers the frontend's release as well as the backend's. Each has its own pipeline, one immutable artifact, promotion to production without rebuilding, the commit and the artifact's digest recorded, the founder's authorization, an audit history, a smoke test after the release, and its own rollback. The controls are in the [development and deployment architecture](../infrastructure/development-and-deployment.md), section 6. Their tests are added to the list below when the first deployed environment is specified for approval.

| Test | Expected |
|---|---|
| The founder releases a legitimate change end to end, then rolls it back | **Succeeds.** This is the positive test |
| A workflow, on any branch, tries to reach the production project | Refused. No trust exists |
| The agent's token, and the agent's operating-system account, try to reach Google Cloud or to release | Refused |
| A release is attempted with an image named by a label and not by a digest | Refused by the release script |
| The agent's token tries to change a workflow file | Refused |
| A coding agent's account tries to read a production secret or the infrastructure state | Refused |

**Deployment decisions that remain open.** Neither blocks this design.

1. **Whether the repository becomes private.** The owner's preferred direction is a private repository. Changing its visibility, or any GitHub setting, needs the owner's separate authorization and has not been done. This design does not depend on it. A private repository on the free plan has included workflow usage of $12 a month and no branch rules. GitHub Pro adds them and is not required.
2. **Automating stage 3 with Cloud Build and its approval step,** later. It is a new service and is not recommended now.

**While the repository is public, run logs are public.** The build prints no configuration and no secret.

### Release rules

- **Order.** A migration only adds, and always comes before the code that needs it. Removing something happens in a later release, after no running version uses it (AGENTS.md).
- **Rollback** is moving traffic back to the previous version, which is kept. It is safe because the schema still supports it. From 2026-12-27 ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)) the web pages are released and rolled back separately, by releasing an earlier version of the files. A Hosting release is never tied to a Cloud Run revision. The two pipelines, the frontend's equivalent of release by digest under S-12, and the compatibility rules are in the [development and deployment architecture](../infrastructure/development-and-deployment.md), section 6.

### Background jobs during a release

The job runner is inside the service (ADR-0003), so every running instance of every version has one. Deploying a version with no customer traffic does not by itself keep its runner idle. One rule does.

**An instance runs due work only while it holds a recent call from the scheduler.** The scheduler calls through the load balancer once a minute, and the load balancer sends that call only to a version that receives traffic. An instance whose last such call is more than five minutes old runs nothing. This adds one condition to the in-process loop of ADR-0003 and changes nothing else. In local development and in tests there is no scheduler, and the same call is made by the test or by the developer's start command. **Changed on 2026-12-27** ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)): the scheduler calls the service's own address directly. That address is expected to follow the same traffic split as the load balancer, so that the rule holds unchanged. The prototype, M1-20, proves it.

| Situation | What the job runner does |
|---|---|
| A new version is deployed with no traffic | Nothing. It has received no scheduler call. The old version keeps the traffic, the scheduler's calls and the work. The migrations already applied only add, so the old version is unaffected |
| The new version is checked before traffic moves | Nothing. The check reads the health path, `GET /health`, which confirms that the version started, reached the database and found the schema it expects. The check creates no order and sends nothing |
| Traffic moves, and both versions run for a short time | Both may hold a recent call for up to five minutes, exactly as two instances of one version do. This is safe for the reasons below. A version leaves alone any kind of job it does not know |
| Rollback | Traffic and the scheduler's calls return to the previous version. The newer version's runner stops within five minutes. A job it had claimed and not finished is recovered when its claim expires, by the ordinary rules. A kind of job only the newer version knows waits, and the alert for old unclaimed work shows it |
| The recovery hold | The runner is off by the service's setting, the scheduled path refuses, and the scheduled job is paused (section G) |

| Could a release cause | Why not |
|---|---|
| A second order | Acceptance is one transaction under the session's lock, whether it runs in the customer's own request or in the job that completes a confirmation. The database allows one order for a quote, and the first recorded decision is final (data design section 5) |
| A second text | A text is recorded before it is handed over, and a job is claimed by one runner through a conditional update. A text whose outcome is uncertain is never sent again (data design section 6) |
| A second payment | A payment is started only by a customer's request, with its own reference. A job only asks Helcim what happened |
| A second refund | One unresolved return for a payment. An unknown return is asked about and never sent again |
- **Protection against accidental deletion.** Two separate settings, both on: the database's own deletion protection, and a mark that makes the infrastructure tool refuse to destroy the database, the secrets and the state bucket. **Pending:** both are confirmed when it is provisioned.

### Infrastructure state

**Approved** (S-11): one Cloud Storage bucket, for Terraform state only. `AGENTS.md` records the exception. It is not application storage, and it changes nothing about when menu images arrive.

| Concern | Design |
|---|---|
| Who runs the infrastructure tool | The founder only, signed in to the founder's own Google account, in Cloud Shell, where no coding agent runs. Infrastructure changes are rare in the pilot |
| Access | The founder and the emergency account. Not GitHub, no service account and no agent. Access is granted on the bucket as a whole. **Verified:** with uniform access, "only bucket-level Identity and Access Management (IAM) permissions grant access" |
| Public access | Prevention enforced. **Verified:** then "no one can make data in applicable buckets public through IAM policies or ACLs" |
| Versions | Kept. **Verified:** Terraform says "it is highly recommended that you enable Object Versioning", and Google that "you can effectively restore a noncurrent object version" |
| Locking | **Verified:** "This backend supports state locking." Two runs cannot change the state at once |
| Environments | One bucket, with a separate path and a separate configuration for development and for production. A run for one cannot change the other's state |
| Recovery from a mistake | Every change is read as a plan before it is applied. A bad state is replaced by its previous version. **Verified:** deleted objects are also kept for "a default retention duration of 7 days". The database, the secrets and the bucket are marked never to be destroyed |
| Sensitive content | **Verified:** state "can contain sensitive values, such as initial database passwords or API tokens", so it is treated as a secret. To keep it thin, no secret value passes through the tool: it creates the empty secrets and the database, and the founder sets secret values and database passwords by hand |
| Encryption | Google's default. A key of our own is not added. **Verified:** "state data encrypted with a lost or deleted key is not recoverable" |
| Location | More than one region, so that a regional recovery can read it |
| Cost | **Verified:** about $0.026 a GiB a month. A state file is far below one GiB |

## J. Cost

**The approved budget is unchanged: about $196 a month** ($179.26 for production and $16.37 for development, from the architecture). This section does not raise it. The revised estimate is shown separately. **Recalculated on 2026-12-27** ([ADR-0006](../adr/0006-independently-deployable-frontend-and-backend.md)): about $215 a month for the architecture of that day, because development gains a load balancer. It is in the [development and deployment architecture](../infrastructure/development-and-deployment.md), section 12, with estimates for 10, 100 and 1,000 restaurants, and becomes the planning baseline when the owner accepts it.

### Reconciliation with the first version

The first version of this document gave "about $1 a month" of new cost. Two of its three parts were already in the baseline.

| Item | First version | Corrected |
|---|---|---|
| Secret Manager versions | Counted as new, $0.60 | Already in the baseline's line for "egress, secrets, registry, DNS and the domain", $5.60 |
| The state bucket | Counted as new, under $0.10 | Already in the baseline, which allowed for object storage that was not then used |
| Restore drills | "A few dollars a test" | The only new item. Occasional |

### Revised operating estimate, for the pilot

| Item | In the baseline | Monthly |
|---|---|---|
| Cloud Run, Cloud SQL, the load balancer, the scheduler, secrets, the registry, DNS, the domain, the development environment | Yes | $196 |
| Google Identity Platform, with an authenticator app | No | $0. No text messages are sent. A charge for authenticator apps is not stated |
| GitHub | No | $0 while the repository is public. If it becomes private, $12 of workflow usage a month is included, and usage beyond it is charged by the minute: $0.006 on a standard 2-core Linux runner. There is no fixed ceiling. See the examples below |
| Cloud Shell, for releases and infrastructure changes | No | No charge is stated |
| Logs | Yes, at $0 | $0, with or without excluding polls, at pilot size |
| Uptime check and Google's audit logs | No | $0 |
| The emergency Google account | No | $0 |
| Restore drill, each quarter | No | An estimate of a few dollars a drill, about $1 a month averaged. Not verified |
| **Revised estimate** | | **About $197,** with the repository public. With a private repository, add whatever build usage exceeds the included $12 |

**Build usage for a private repository** is an estimate that depends on how often and how long builds run. It is not a maximum. The build time of this project is not known until it exists.

| Workflow minutes a month, on a 2-core Linux runner | Charge beyond the included $12 |
|---|---|
| 2,000 | $0 |
| 3,000 | $6 |
| 5,000 | $18 |
| 10,000 | $48 |

### What changes with size

| Item | 5 restaurants | 25 | 100 | 500 |
|---|---|---|---|---|
| Logs, polls excluded | $0 | $0 | $0 | $25 |
| Logs, polls stored | $0 | $0 | $31 | $257 |
| Helcim credentials in Secret Manager, from M3, two for a restaurant at $0.06 each | $0.60 | $3 | $12 | $60 |
| Identity Platform | $0 | $0 | $0 | $0 |

### Later, and optional

- **Alerting.** **Verified:** free today. Google "will begin charging for alerting" no sooner than 1 September 2027, at $0.35 a month for each metric in a policy. About $4 a month for a dozen conditions.
- **Already known:** voice testing at about $1.75 a day, and a temporary second instance at about $0.07 an hour (architecture).
- **Optional:** a web application firewall at about $6 a month plus requests; GitHub Enterprise at $21 a month, not recommended and not introduced without the owner's approval; Cloud Build, inside its free allowance at this size; hardware security keys, a one-time purchase needing separate authorization; a larger database; a second region.

Nothing is provisioned, and no expenditure is authorized.

## Decision register

All 23 decisions, as the owner decided them on 2026-12-20 and 2026-12-21. A provisional approval stays provisional until its named check has been made.

| # | Decision | Status |
|---|---|---|
| S-1 | Google Identity Platform for owner and administrator sign-in, with sessions managed by LogicShades. Resolves A-9 | **Approved provisionally,** subject to the sign-in checks in section A, including an independent test of the second-factor field |
| S-2 | A second factor by authenticator app, with no text-message fallback. Required for the administrator always, and for owners from M2 | **Approved** |
| S-3 | The credential and session lifetimes in section B | **Approved provisionally,** subject to the revocation mechanism in "Ending a session" |
| S-4 | Authenticating again for sensitive actions | **Approved** |
| S-5 | Recovery through the administrator, with a 24-hour restriction | **Approved with conditions,** set out in "Recovery through the administrator" |
| S-6 | Support access: a recorded reason, a time limit, reading only by default | **Approved** |
| S-7 | Device rules, and emergency revocation by the administrator after a verified owner request, audited, with the owners notified | **Approved** |
| S-8 | Abuse protection inside the application. A web application firewall deferred until justified | **Approved**. **On 2026-12-27** the owner required that Cloud Armor can be attached to the API's load balancer. Switching a policy on is decided with the first deployed environment (ADR-0006) |
| S-9 | Retention: 7 years for financial records and 4 years for consent evidence | **Approved provisionally,** pending legal verification |
| S-10 | One region for the pilot, the recovery objectives, and a restore drill every quarter | **Approved provisionally,** subject to the safeguards in section G and to a drill |
| S-11 | One Cloud Storage bucket for Terraform state only | **Approved.** `AGENTS.md` records it. **On 2026-12-27** the owner made Terraform the standard for all supported infrastructure, with a separate state for each environment, reviewed plans and drift detection (ADR-0006) |
| S-12 | Production release: isolated and founder-controlled, in Google Cloud. GitHub Actions checks and builds with no production credential. The founder selects the reviewed main-branch commit and its image digest, and releases under the founder's own identity. GitHub and coding agents have no route to production credentials or to deployment | **Approved** on 2026-12-21. The setup tests in section I are still owed. **Extended on 2026-12-27** to the frontend's release, with the same controls (ADR-0006) |
| S-13 | Urgent alerts to the founder's phone, and a daily review | **Approved** |
| S-14 | Telephone order-status limits | **Approved provisionally** |
| S-15 | A separate host name for the console | **Approved** |
| S-16 | Backup codes and emergency administrator access | **Approved provisionally,** subject to the safeguards in "The founder's own access" |
| S-17 | During the 24-hour restriction, no full data export, and no other bulk copy of records with customer details | **Approved** |
| S-18 | Customer details: at most 90 days for a name and number on an ordinary order, including pay at pickup; at most 180 days when the order was paid online; at most 30 days for kitchen notes, and for allergy and sensitive free text in ordinary circumstances. Removed earlier when the purpose has ended. Opt-outs, financial evidence, legitimate dispute holds and unresolved exceptions preserved, without holding everything indefinitely | **Approved provisionally,** subject to demonstrated business need and legal verification |
| S-19 | Recovery uses the trusted contact channel and a generated recovery code, stored only as a hash. Replacing the code needs fresh authentication including the authenticator, and verification through the trusted channel; the old code dies when the new one is issued; the event is recorded and the owners notified; without the trusted channel, assisted recovery applies. Without the code: another verified owner, or independent verification of business ownership for a single owner. A 72-hour wait is an added precaution only. A recovery can be disputed or frozen. The first 30 days are defined. No text fallback for sign-in | **Approved** on 2026-12-21 |
| S-20 | During an outage of Google's identity service: ordinary owner use for at most 30 minutes from the last successful verification, not extended by activity; no new sign-in and no sensitive operation; administrator access stops after five minutes; protective actions for at most 8 hours; known revocation and restriction always first | **Approved provisionally** |
| S-21 | After a restore: every device revoked, every location restricted, restaurants reopened one at a time, and ownership confirmed independently of the restored records before any pairing | **Approved** |
| S-22 | One table for owner and administrator sessions, in M2, allowing several sessions for an account. 40 tables: 23 in M1, 12 in M2, 5 in M3 | **Approved** |
| S-23 | The sign-in statement in `AGENTS.md` updated at closure | **Approved,** and applied |

### What this added to the data and interface designs

Applied at closure, as the owner authorized.

- **Data design:** the table `console_session`, with its two policies, and the fields this document needs on an owner or administrator account: Google's identifier for the user; the time from which sessions are valid; the enrolled factors as last recorded; until when the account is restricted; until when an enrolment window is open; the hash of the recovery code; when each contact detail last changed; and whether the account is held after a restore or frozen. From M3, on a location: the time before which payments are refund-restricted; and on a payment: when it was cleared.
- **Interface design:** the sign-in and account-security requests for owners and the administrator, and the credential rules that had been left to this phase.

## Outstanding verification

None has been performed. Reading documentation is not a test. Every item here is carried forward, and none is closed by the closure of Phase 2D.

| Item | Kind | Settled in |
|---|---|---|
| Row-level security and connection-pool tests, now including the two policies on `console_session`; resolver permissions on Cloud SQL | Runtime | M1, first development step |
| Sign-in: the second-factor field in the token, tested independently; `auth_time` on a refreshed token; what a reset changes on the account; that a password set by email verifies the email; authenticator enrolment end to end; how the founder removes a factor; any charge for authenticator apps; that the administrator can create an account with self-registration off | Provider | M2, before sign-in is built |
| Release: the positive test and the refusal tests in section I | Runtime | When production is first set up |
| The emergency account: recovery of access rehearsed; billing access confirmed; the alert on its use; the cost of recording reads of secrets | Provider | When the projects are created, then every quarter |
| Recovery options of the registrar, Telnyx, the voice provider and Helcim | Provider | When each account is created |
| A full restore drill, with the three locks, the script and every case; the measured times | Runtime | Before the first real order, M2 |
| Telnyx: that messaging detail records can be searched for a window in both directions; how long they are kept and how soon they appear; that a detail record's identifier fetches the message; whether a record carries the text | Provider | Before the first real text, M2 |
| Helcim: whether one refund can be seen against one payment; that batch totals can be read for a window; card dispute periods, and what a restaurant needs to answer a dispute | Provider | M3 developer testing |
| Whether recovery logs can be used when the instance or the region is lost; whether a restore carries passwords; that both deletion protections are on; where the log lines are stored | Provider | When provisioned |
| The database's connection limit at this size; that load balancer logging is off by default; that built-in metrics do not depend on stored request entries; the real size of a request entry | Provider | When provisioned, and M1 |
| Provider privacy settings, proved with synthetic calls | Provider | M1 testing, and before the first real call |
| Every retention limit; the privacy roles of the restaurant and LogicShades; consent evidence; whether allergy wording must ever be kept longer; what proves business ownership; whether a suppressed number may be texted again after a new consent | Legal | Before the first real order |
| Device behaviour when locked, hidden, muted or offline | Hardware | M1 device test |
| Helcim credentials for each account, their rotation, and throttling above two instances | Provider | M3 developer testing |

## Independent review

### First review

The `architecture-reviewer` read the first draft on 2026-12-20, without web access. Its verdict: not overengineered, with one new component correctly put to the owner, and a sound basis once six guarantees were given a mechanism. Each finding was checked against the requirements. All held, and all are applied in this version. Where a finding rested on the reviewer's own knowledge of a provider, it is recorded here as pending verification, not as fact.

| Finding | Severity | Resolution |
|---|---|---|
| Any valid Google token could open a session, so a stolen browser credential would work for ever and would pass "authenticate again" | High | Only a sign-in from the last five minutes is accepted, once, judged by `auth_time`, and the page discards Google's credential |
| "A changed password ends every session" had no mechanism | High | First fix: at the owner's next sign-in. Replaced in this version by the two checks in "Ending a session", which need no sign-in |
| Recovery by the administrator was an indirect route to refunds | High | First fix: a call, notices and a 24-hour block. Strengthened in this version: two independent checks, and a restriction on the account that covers the indirect routes |
| The deployment pipeline was effectively production root, trusted by repository only | High | First fix: the main branch, started by the founder. Then four enforced conditions and a required approval. Replaced after the third review by a release in which GitHub has no production identity at all |
| After a restore, unfinished returns and texts, and revived sessions and devices, were not made safe | High | First fix: runbook steps, one of which wrongly marked texts as not sent. Corrected in this version: possibly sent, three locks, release conditions and worked cases |
| The founder's own access was a single point of failure | High | An emergency account with safeguards, and a separate recovery path for each kind of access |
| The permission matrix was incomplete, and contradicted itself on owner accounts and on what a link shows | Medium | Rewritten against A2 and A6 |
| A customer session "ended" at acceptance, against the interface design | Medium | Acceptance locks it. Only time ends it |
| Five items the architecture assigned to this phase were unsettled | Medium | The reset link, the console host name, re-authentication on a shared device, how a session finds its restaurant, and how accounts are keyed |
| Verification texts had no cost ceiling | Medium | US numbers only, and a daily cap for each location |
| Free text about a customer had no retention row | Medium | Removed with the name and number |
| Smaller points on the restore test, the regional row, the hidden number, log volume and alerts | Low | Applied |
| Simplifications: authenticator app only, no identity-administration right in the service, no re-authentication to revoke a device, yearly rotation | Advisory | Taken |

### Second review

The same reviewer read this version on 2026-12-21, focused on the eight areas the owner named. It found no ordering in which anything reaches restored data before the hold, and judged the design not overengineered. It found one High and nine Medium defects, all in wording or runbook steps. Each was checked against the documents. All held, and all are applied above. The corrections have not themselves been reviewed.

| Finding | Severity | Resolution |
|---|---|---|
| The image was built with a production identity before the approval | High | First fix: one approved job, which still gave build scripts that identity. Closed by the isolated release: building has no production identity |
| Keeping the founder's credentials away from agents had no mechanism on a shared computer | Medium | A separate operating-system account or container for agents, with stated contents, and two more refusal tests |
| A checkout open at the restore point, then paid and served, would have been returned by machine | Medium | The script marks such payments in need of review. A case was added |
| Settings that go back in time were not covered, including a payment account after a change of owner | Medium | Every location is restricted until its owner confirms |
| Reconciling texts assumed a way of listing Telnyx's messages that the interface design says does not exist | Medium | The log line carries Telnyx's identifier. Numbers on open orders are suppressed. A text that cannot be settled stays possibly sent for good |
| An opt-out in ordinary words during the lost window was lost | Medium | Its log line carries Telnyx's identifier. What remains is listed as not recoverable |
| The lost window ended when the hold began, though notifications kept arriving | Medium | It runs until release. The hold version answers providers with an error until it has a database |
| Sign-in recorded the enrolled factors and never compared them. Enrolment after recovery was password-only | Medium | The comparison is part of sign-in. A reset comes first, and the window is 30 minutes, on the call |
| Three financial actions had no assigned role | Medium | Rows added for manual settlement and for the Helcim binding. The administrator's cancellation is described honestly |
| "Any action" by the emergency account was more than the audit log records | Medium | Narrowed to changes, with reads as a pending recommendation |
| Trusting log lines for revoked devices; the 72-hour wait resting on the administrator's word | Low | Every device is revoked. The product runs the wait |
| Smaller points on the second-factor proof, replay, deletion requests, the emergency account and the export | Low and advisory | Applied |

The reviewer also suggested that a release in which GitHub only builds and the founder releases by hand is simpler. After the owner's direction of 2026-12-21 that became the recorded design under S-12.

### Third review

The same reviewer read the final version on 2026-12-21, with the changed parts of the data design, the interface design, the architecture, ADR-0004 and `AGENTS.md`. It found no Critical or High defect, no material blocker to closing the phase, and nothing overengineered. It judged its earlier High finding closed, and all nine earlier Medium findings closed. It found eight Medium and several Low defects, all in wording or runbook steps. Each was checked. All held, and all are applied. These last corrections have not themselves been reviewed.

| Finding | Severity | Resolution |
|---|---|---|
| Clearing refunds by batch totals could be fooled by a return that never happened | Medium | Only confirmed returns and closed batches are counted. Any unknown return blocks clearance by totals |
| No accepted way to add or replace an authenticator | Medium | One console request, on a freshly authenticated session, records the new factors |
| A freeze had no stated way to be lifted, and a frozen account's state was undefined | Medium | A frozen account opens no session. The founder lifts it outside the product, after verification. A call is confirmed by calling back |
| A recovery code stayed valid after being read aloud | Medium | It works once |
| Pairing was blocked by the restriction that pairing was needed to lift | Medium | Pairing is limited to confirmed owners instead |
| Earlier documents still described the hold, refund matching and deployment as before | Medium | Corrected in the interface design and the architecture |
| The second policy on the session table was not fail-closed as written | Medium | It requires the exact marker and no restaurant. Tests added |
| The source of the released image's digest was not stated | Medium | From the main-branch build run, never from a label |
| Smaller points on clearance, the restriction time, release conditions, enrolment, backups and departed restaurants' opt-outs | Low | Applied |

The reviewer named two points as needing the owner's confirmation. The owner confirmed both on 2026-12-21 (S-12 and S-19): that the isolated release is recorded as the S-12 design on the strength of the owner's request and stated preference; and that replacing a recovery code was read as needing the trusted channel as well as a fresh sign-in, which is now how it is written.

## Sources

Read on 2026-12-20.

- Identity Platform: [disabling user actions](https://firebase.google.com/docs/auth/users), [project configuration](https://docs.cloud.google.com/identity-platform/docs/reference/rest/v2/Config), [token claims](https://firebase.google.com/docs/reference/admin/node/firebase-admin.auth.decodedidtoken), [browser persistence](https://firebase.google.com/docs/auth/web/auth-state-persistence), [account fields](https://docs.cloud.google.com/identity-platform/docs/reference/rest/v1/UserInfo), [account lookup](https://docs.cloud.google.com/identity-platform/docs/reference/rest/v1/projects.accounts/lookup), [roles](https://docs.cloud.google.com/iam/docs/roles-permissions/firebaseauth), [quotas](https://docs.cloud.google.com/identity-platform/quotas), [pricing](https://cloud.google.com/identity-platform/pricing), [second factor](https://docs.cloud.google.com/identity-platform/docs/web/mfa), [authenticator apps](https://docs.cloud.google.com/identity-platform/docs/admin/enabling-totp-mfa), [managing second factors](https://docs.cloud.google.com/identity-platform/docs/admin/manage-mfa-users), [password policy](https://docs.cloud.google.com/identity-platform/docs/password-policy), [email enumeration protection](https://docs.cloud.google.com/identity-platform/docs/admin/email-enumeration-protection), [service level](https://cloud.google.com/identity-platform/sla), [sessions](https://firebase.google.com/docs/auth/admin/manage-sessions), [verifying tokens](https://firebase.google.com/docs/auth/admin/verify-id-tokens), [emulator](https://firebase.google.com/docs/emulator-suite/connect_auth), [export](https://firebase.google.com/docs/auth/import-export-users-cli).
- Google Cloud: [Cloud Run maximum instances](https://docs.cloud.google.com/run/docs/configuring/max-instances), [service identity](https://docs.cloud.google.com/run/docs/securing/service-identity), [ingress](https://docs.cloud.google.com/run/docs/securing/ingress), [Cloud SQL quotas](https://docs.cloud.google.com/sql/docs/postgres/quotas), [backups](https://docs.cloud.google.com/sql/docs/postgres/backup-recovery/backups), [deletion protection](https://docs.cloud.google.com/sql/docs/postgres/deletion-protection), [workload identity federation](https://docs.cloud.google.com/iam/docs/workload-identity-federation), [monitoring and logging prices](https://cloud.google.com/stackdriver/pricing), [notification channels](https://docs.cloud.google.com/monitoring/support/notification-options), [budgets](https://docs.cloud.google.com/billing/docs/how-to/budgets), [log routing](https://docs.cloud.google.com/logging/docs/routing/overview), [Secret Manager](https://docs.cloud.google.com/secret-manager/docs/overview), [Secret Manager pricing](https://cloud.google.com/secret-manager/pricing), [Cloud Armor pricing](https://cloud.google.com/armor/pricing).
- Google Cloud, recovery and logging: [point-in-time recovery](https://docs.cloud.google.com/sql/docs/postgres/backup-recovery/pitr), [restoring](https://docs.cloud.google.com/sql/docs/postgres/backup-recovery/restore), [audit logs](https://docs.cloud.google.com/logging/docs/audit), [Cloud Run monitoring](https://docs.cloud.google.com/run/docs/monitoring), [deployment pipelines](https://docs.cloud.google.com/iam/docs/workload-identity-federation-with-deployment-pipelines), [public access prevention](https://docs.cloud.google.com/storage/docs/public-access-prevention), [uniform access](https://docs.cloud.google.com/storage/docs/uniform-bucket-level-access), [object versions](https://docs.cloud.google.com/storage/docs/object-versioning), [soft delete](https://docs.cloud.google.com/storage/docs/soft-delete), [storage pricing](https://cloud.google.com/storage/pricing).
- Terraform: [Cloud Storage backend](https://developer.hashicorp.com/terraform/language/backend/gcs), [sensitive data in state](https://developer.hashicorp.com/terraform/language/state/sensitive-data).
- GitHub: [plans](https://docs.github.com/en/get-started/learning-about-github/githubs-plans), [pricing](https://github.com/pricing), [environments](https://docs.github.com/en/actions/reference/deployments-and-environments), [managing environments](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments), [workflow billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions), [token claims](https://docs.github.com/en/actions/reference/security/oidc), [approving a deployment](https://docs.github.com/en/rest/actions/workflow-runs), [token permissions](https://docs.github.com/en/rest/authentication/permissions-required-for-fine-grained-personal-access-tokens), [recovery codes](https://docs.github.com/en/authentication/securing-your-account-with-two-factor-authentication-2fa/configuring-two-factor-authentication-recovery-methods), [losing a second factor](https://docs.github.com/en/authentication/securing-your-account-with-two-factor-authentication-2fa/recovering-your-account-if-you-lose-your-2fa-credentials).
- Google accounts: [backup codes](https://support.google.com/accounts/answer/1187538), [two-step verification](https://support.google.com/accounts/answer/185839), [inactive accounts](https://support.google.com/accounts/answer/12418290).
- Read on 2026-12-21. Telnyx: [detail records](https://developers.telnyx.com/api/detail-records/search-detail-records), [retrieving a message](https://developers.telnyx.com/api-reference/messages/retrieve-a-message), [opt-out list](https://developers.telnyx.com/api-reference/opt-out-management/list-opt-outs), [opt-out keywords](https://developers.telnyx.com/docs/messaging/messages/advanced-opt-in-out), [receiving webhooks](https://developers.telnyx.com/docs/messaging/messages/receiving-webhooks). Helcim: [listing card transactions](https://devdocs.helcim.com/reference/getcardtransactions), [one card transaction](https://devdocs.helcim.com/reference/getcardtransaction), [refund](https://devdocs.helcim.com/reference/refund), [payments](https://devdocs.helcim.com/docs/payments). Google Cloud: [Cloud Shell](https://docs.cloud.google.com/shell/docs/how-cloud-shell-works), [Cloud Shell limits](https://docs.cloud.google.com/shell/docs/quotas-limits), [Cloud Build approvals](https://docs.cloud.google.com/build/docs/securing-builds/gate-builds-on-approval), [Cloud Build pricing](https://cloud.google.com/build/pricing), [deploying to Cloud Run](https://docs.cloud.google.com/run/docs/deploying), [copying images](https://docs.cloud.google.com/artifact-registry/docs/docker/copy-images).
