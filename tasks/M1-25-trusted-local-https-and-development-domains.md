# M1-25: Trusted local HTTPS and development domains

Status: Completed. Accepted by the owner on 2026-12-29, and merged into `main` that day. "Completion", at the end, records the outcome, and "Amendment: validation as built" the rules the owner accepted with it. What follows is the status as it was written before the closure. Approved by the owner on 2026-12-28, and authorized for implementation by Codex within this scope. Created that day, by the owner's decision after M1-06 stopped at its first feasibility check. It runs immediately before M1-06, which is paused until this task is implemented, verified and merged. Independently reviewed that day, and corrected. The owner approved the architecture, the dependencies, the values and the estimate, with refinements that are applied below. **Amended by the owner later on 2026-12-28,** after Codex's feasibility check V3 stopped and after rustls deprecated its `ring` provider: Vite gains one allowed host, and development and test TLS use AWS-LC in place of `ring`. "Amendment: Vite's allowed host, and AWS-LC" has both, and the task stays Approved. Codex is paused until it resumes the feasibility checks, and no branch exists. **Amended again on 2026-12-29,** after the implementation review: the owner approved a dedicated authority folder for each developer, `$HOME/.config/logicshades/mkcert`, as the implementation has it. "Amendment: a dedicated authority folder" has it, with what the review deferred. The task stays Approved. **The one-time setup of the owner's computer is not part of this approval.** The owner authorizes each of those steps separately, and nothing that needs them starts before then.

| | |
|---|---|
| Depends on | M1-19, completed and merged, whose local addresses and origin rules it amends. M1-05, completed and merged, for the baseline |
| Followed by | M1-06, which runs its first feasibility check again on what this task builds |
| Owner's decisions | The direction, and then decisions D1 to D6 with five refinements, on 2026-12-28. P-7 is approved for this task's dependencies, as amended later that day by A3 and A4, and P-8 for its values, with A1 |
| Checkpoint | None |
| Branch | `task/M1-25-trusted-local-https-and-development-domains` |
| Estimate | Approved by the owner on 2026-12-28, as planning figures: founder 8 hours, between 7 and 12, which includes the one-time setup of the owner's computer. Codex 11 to 16 hours of working time, which includes its browser verification. Review about 4 hours |

## Objective

Serve the local page and the local API over HTTPS that a browser trusts, on two host names of their own, so that the session cookie M1-06 approved works locally exactly as it will when deployed.

For a restaurant and its customers nothing changes: no production behaviour is touched. For the product, the cookie that protects every customer's session is tested on the founder's computer under the same rules a browser applies in production, in Chrome and in Safari, instead of under an exception that only one browser makes.

## Why this task exists

M1-06's first feasibility check ran on 2026-12-29 at 01:43 UTC, and stopped the work. The evidence is in the owner's verification folder, in `M1-06-V1-cookie-probe-20261229T0143Z.md`.

- **Safari 27.3 did not return the approved cookie.** The cookie has the `__Host-` prefix and `Secure`, and was set from `http://127.0.0.1:8080`. An ordinary cookie set beside it was returned, so the failure is the secure, prefixed cookie over plain HTTP.
- **Chrome 157 accepted it, and also sent it to port 5173.** Two ports on one host do not separate cookies, so the development server received the API's session cookie.
- M1-06's stop rule applied. The owner chose trusted local HTTPS with separate host names, over `localhost`, a single browser, or a weaker local cookie.

No implementation file was changed and no branch was made.

## References

- [ADR-0006](../docs/adr/0006-independently-deployable-frontend-and-backend.md), with its amendment of 2026-12-28
- [development and deployment architecture](../docs/infrastructure/development-and-deployment.md): sections 2 and 5
- [security design](../docs/security/security-and-operations.md): "Cookies" and "Cross-origin requests"
- [interface design](../docs/api/interface-design.md): "Fixed for cross-origin requests"
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): sections 5 and 6, and section 13, "M1-06 stopped at its cookie check, and M1-25 added, on 2026-12-28"
- `tasks/M1-19-independent-local-development.md`: every guarantee it made, which this task keeps
- `tasks/M1-06-ordering-session-cart-details.md`: "Amendment: trusted local HTTPS"
- `tasks/M1-22-development-tooling-modernization.md`: which carries this task's behaviour into the new tooling
- The merged code: `dev/local.sh`, `Makefile`, `frontend/vite.config.js`, `frontend/tests/dev-server.test.js`, `frontend/development/assets/config.json`, `frontend/src/api.ts`, `backend/src/config.rs`, `backend/src/lib.rs`, `backend/src/http.rs`, `backend/examples/`, `backend/Cargo.toml`

## What the documentation says

Read on 2026-12-28. Each line is what the task relies on.

| Source | What it says |
|---|---|
| RFC 6761, section 6.2 | Names under `.test` are reserved for testing. Software treats them as ordinary names, and a resolver gives no answer for them. So each name must be given an address on the developer's own computer |
| MDN, Secure Contexts | Only `127.0.0.0/8`, `::1`, `localhost` and names under `.localhost` are trustworthy without HTTPS. A name that merely resolves to the loopback address is not |
| MDN, `Set-Cookie` | A `__Host-` cookie must be set with `Secure` by a secure page, with `Path=/` and no `Domain` |
| web.dev, schemeful same-site | A site is the scheme and the registrable domain |
| Vite 8.4.6, server options | `server.https` takes a key and a certificate, and "a valid certificate is needed". The host check is skipped under HTTPS. Hot module replacement uses the same server unless told otherwise. No proxy exists unless one is configured |
| Vite, its source: `server/index.ts` and `server/ws.ts` | **The documentation's sentence covers ordinary requests only.** The middleware that checks a request's host is left out when HTTPS is on. The WebSocket that carries hot module replacement checks the host itself, against `server.allowedHosts`, and nothing there depends on HTTPS. By default only `localhost`, names under `.localhost` and addresses pass. So under another name the page loads and hot module replacement is refused. A name with no leading dot allows that name alone |
| mkcert, README and release notes | It makes a local certificate authority and certificates signed by it. `mkcert -install` adds the authority to the system trust store, and to Firefox's and Java's where they exist, unless `TRUST_STORES` limits it. The authority's key "gives complete power to intercept secure requests from your machine". The latest release is 1.4.4 |
| mkcert, its source: `cert.go`, `main.go`, `truststore_darwin.go` | **Asked for a certificate when its folder holds no authority, it creates one, silently,** and prints "Created a new local CA". With the authority's certificate present and its key missing, it stops with an error and creates nothing. `mkcert -CAROOT` only prints the folder. The folder is `$CAROOT` when that is set. Making a certificate never touches a trust store: it prints a note when the authority is not trusted. `mkcert -uninstall` removes the authority from the trust stores "but do not delete it". On macOS, trusting and removing run the system's `security` tool under `sudo`. A certificate lasts 2 years and 3 months, holds exactly the names it was asked for, and its key file is written readable by its owner alone. The authority lasts 10 years, has no limit on the names it can sign, and its key is written read-only to its owner |
| rustls 0.23.49 | TLS 1.2 and 1.3. Two built-in providers of cryptography: aws-lc-rs, on by default, and `ring`, by a feature. One process has one default provider, installed once |
| rustls, release notes of 0.23.48 and 0.23.49 | "`rustls::crypto::ring::default_provider()` is now deprecated, because ring does not support post-quantum algorithms." Nothing of aws-lc-rs is deprecated. From 0.23.49 the constructors that use the process's default provider without naming it are deprecated too, in favour of `builder_with_provider()` |
| `axum-server` 0.9.2, its features | `tls-rustls` turns on aws-lc-rs and TLS 1.2 in `rustls`, and nothing of `ring`. It does not depend on `rustls-pemfile` |
| `rcgen` 0.14.12, its features | Its defaults are `crypto`, `pem` and `ring`. With the defaults off, `aws_lc_rs` and `pem` are what making keys, signing and writing PEM need |
| AWS-LC, build requirements for Linux | The same as macOS for an ordinary build, on glibc and musl: a C compiler, and "CMake: Never required", no Go and no bindgen |
| aws-lc-rs 1.20.0 and aws-lc-sys 0.48.0 | Released on 2026-12-12, and maintained by AWS's cryptography team. aws-lc-rs is "licensed under the Apache-2.0 or the ISC License". aws-lc-sys points to AWS-LC's own licence, which was not read and which check V4 confirms |
| AWS-LC, build requirements for macOS | For an ordinary build: a C compiler is required, and "CMake: Never required". CMake is needed only for a FIPS build. So the sentence in rustls's own page, that aws-lc-rs has "additional build-time dependencies like cmake", does not hold on macOS. **The first Draft chose `ring` to avoid CMake. That reason was wrong, and is withdrawn** |
| reqwest 0.13.5, its source | With `rustls-no-provider`, building a client panics when no default provider has been installed in the process, with "No rustls crypto provider is configured". The TLS configuration is made when the client is built, whatever address it will call. With the plain `rustls` feature, reqwest brings aws-lc-rs and needs nothing installed |
| The `openssl` that macOS 27.3 ships | It is LibreSSL 3.3.6. Its `x509` command has `-checkend`, `-enddate`, `-subject`, `-text` and `-pubkey`. **It has no `-checkhost` and no `-ext`.** A certificate's names are therefore read from its text form |
| axum 0.8.9 | `axum::serve` "doesn't support any configuration" and says nothing of TLS. axum's own `tls-rustls` example uses the `axum-server` crate, and its `low-level-rustls` example uses `tokio-rustls` with a hand-written accept loop |
| RUSTSEC-2025-0134 | `rustls-pemfile` is unmaintained. Its replacement is the PEM support in `rustls-pki-types` |
| Cloud Run, container contract | "The container shouldn't implement any transport layer security directly." TLS is ended by Cloud Run, and requests reach the container without it |

**Not established by reading, and settled by the feasibility checks.**

- That Chrome and Safari count `order.logicshades.test` and `api.logicshades.test` as one site. The public suffix list's rule for a name it does not hold could not be fetched, and it decides this.
- That both browsers refuse the certificates once the authority is removed with `mkcert -uninstall`.
- What Vitest passes to the Vite configuration, which decides when a certificate is read.

## The owner's decision

Decided on 2026-12-28.

- Trusted local HTTPS, with separate host names for the frontend and the backend.
- Every production cookie protection stays: the `__Host-` prefix, `Secure`, `HttpOnly`, `SameSite=Strict`, `Path=/` and no `Domain`.
- A prerequisite task, this one, immediately before M1-06, which stays paused.
- Normal development commands never change the system trust store or the hosts file. Each of those needs the owner's separate approval.
- No certificate, private key or certificate authority is ever committed. The authority's key is never given to an application process.

**Decided on 2026-12-28, at the owner's approval.**

| # | Decision |
|---|---|
| D1 | The development-only dependencies are approved: mkcert 1.4.4; `axum-server` 0.9.2 with `tls-rustls-ring`; `rustls` 0.23 with `ring`; `rcgen` 0.14 for disposable test certificates; and `reqwest` 0.13 with `rustls-no-provider`, on condition that its compatibility is verified. Exact resolved versions, licences, maintenance and feature compatibility are confirmed by the feasibility checks. **Amended later that day:** AWS-LC replaces `ring` throughout. The amendment below has the set that now stands |
| D2 | The development-only example program ends TLS for the local backend. Cloud Run's ending of TLS in production is unchanged |
| D3 | mkcert, with an authority that belongs to each developer. A separate certificate and key for each host name. The folder `~/.config/logicshades/dev-tls/`. The authority's signing key stays outside the repository and apart from the servers' certificates. Keeping that key offline is documented as an option, with how to renew. An existing authority is never deleted or replaced automatically. **Amended on 2026-12-29:** the authority has a folder of its own, `$HOME/.config/logicshades/mkcert` |
| D4 | The estimate, and the milestone totals of 200, 272 and 397 founder hours |
| D5 | M1-06's amendment. M1-06 stays Approved and paused until this task is implemented, verified and merged |
| D6 | The setup of the owner's own computer is kept separate, and the owner authorizes those operations independently |

| | Refinement |
|---|---|
| 1 | **The authority is protected.** `make certs` needs an existing authority certificate and signing key, never creates or installs one, never changes the trust store, fails safely when either file is missing, keeps working certificates when a renewal fails, and protects the keys' permissions. All of it is tested with a disposable authority folder |
| 2 | **Each certificate holds only its own host name.** No wildcard and no shared certificate. The API's name on port 5173 and the page's name on port 8080 fail the certificate check, the API's cookie never reaches Vite, no check is turned off, both servers bind to loopback only, and Vite's skipped host check under HTTPS is accounted for. **Amended later that day:** the check is skipped for ordinary requests only, and A1 lists the one name for the WebSocket |
| 3 | **The cryptography provider is installed deliberately.** No existing test may panic when it builds a client, each is run alone in a fresh process as well as through the gate, none relies on another test having installed the provider, the resolved feature graph is checked, and the shipped program gains no dependency. The reason given for avoiding CMake is corrected. **Amended later that day:** with AWS-LC the provider may need no installing at all, which check V8 settles |
| 4 | **Setup and feasibility.** What macOS's own `openssl` can check is verified. The first browser checks use disposable HTTPS fixtures, before implementation, and are repeated afterwards through the real development commands. All 171 tests stay, with the one named frontend assertion. `make check` needs no mkcert, no trusted authority and no hosts entry |
| 5 | **The architecture is preserved:** direct calls from React to Rust, independent starts, the exact allowlist, no Vite proxy, the runtime configuration, hot reload, the five seconds, the production deployment and the cookie's attributes |

**Amendment: Vite's allowed host, and AWS-LC.** Decided by the owner later on 2026-12-28. Every acceptance criterion, failure scenario and stop condition of this task stands, except where this amendment names it.

| # | Decision |
|---|---|
| A1 | **Vite gains a sixth setting of its development server:** `allowedHosts: ['order.logicshades.test']`. Codex's check V3 stopped on its stop condition, hot reload failing over HTTPS. The owner reports that the page loaded and hot reload failed. Vite's source explains it, and V3's control, the same run without the allowed host, confirms it or stops the work. The inherited frontend assertion follows. Kept: the loopback address only, the strict port, Vite's cross-origin setting off, certificate checking, no API or WebSocket proxy, and the separation of the two host names |
| A2 | **Hot reload is proved by a change, not by a connection.** A source change must be seen arriving on the page through the secure WebSocket. A completed handshake is not evidence |
| A3 | **AWS-LC replaces `ring` for development and test TLS.** rustls 0.23.48 deprecated `ring`'s provider. The gate treats every warning as an error, so by the release notes the approved set would not pass it without a suppression. That is read, and not a build we observed. No warning is suppressed, rustls is not downgraded, and warnings stay errors |
| A4 | **The set that now stands:** `axum-server` 0.9.2 with `tls-rustls`; `rustls` 0.23 with `aws_lc_rs`; `rcgen` 0.14 with its default features off and `aws_lc_rs` and `pem`; and `reqwest` 0.13 with `rustls` in place of `rustls-no-provider`. mkcert is unchanged |
| A5 | **The provider function and its six calls are required only if check V8 shows they are still needed.** With `reqwest`'s `rustls` feature the documentation and the source say they are not |
| A6 | **Codex repeats checks V3, V4 and V8** with this amendment before anything is implemented. If AWS-LC brings a real incompatibility, the work stops and the evidence and the alternatives go to the owner |

**Amendment: a dedicated authority folder.** Decided by the owner on 2026-12-29, after the implementation review. It is finding R1 of that review, resolved by its option (a): the implementation is kept, and this task is brought into line with it. Every acceptance criterion, failure scenario and stop condition stands, except where this amendment names it.

| # | Decision |
|---|---|
| B1 | **Each developer's authority lives in `$HOME/.config/logicshades/mkcert`.** It is made for this project alone, and is not the authority mkcert would keep in its default folder. `make certs` sets that folder for every call to mkcert, whatever `CAROOT` the caller has, and uses no other |
| B2 | **Each developer uses an authority of their own.** One developer's authority, its key and its certificates are never given to another, and none is ever in the repository |
| B3 | **Nothing personal is in the repository:** no user name, no fingerprint of an authority or a certificate, no path that names a person, and no key. Every path is written from `$HOME` |
| B4 | **The setup is written out in `README.md`, whole and repeatable, for a fresh Mac:** installing mkcert, making the authority, trusting it, the hosts entry, making the certificates, renewing them, and undoing each step |

**Why a folder of its own is the better choice.** The authority is kept apart from any general one the developer has, so removing this project removes all of it and nothing else. The place is the same on every computer, so the instructions and the checks can name it. And because `make certs` sets the folder itself, a `CAROOT` left in a shell cannot send it to another authority, or make mkcert create one somewhere unexpected. The cost is that a developer who already uses mkcert makes and trusts a second authority.

**Amendment: validation as built.** Decided by the owner on 2026-12-29, at acceptance. The implementation checks more strictly than this task's text required. The owner accepted it as built, and the six rules below are part of this task from that day. Each one fails closed, and none weakens a protection. Every acceptance criterion, failure scenario and stop condition stands.

| # | Rule, as built | Where | What it refuses that the earlier text allowed |
|---|---|---|---|
| C1 | A key file's mode is exactly 600 | The check before a serving command and `make certs`, in `dev/local.sh`, and the development program | A key at mode 400, which only its owner can read and nobody can write. The earlier text said "readable by its owner alone". The message is "Protect the key for … with mode 600 or run make certs." |
| C2 | A certificate and a key are regular files, and never symbolic links | `dev/local.sh`, for both files. The development program, for the key | Certificates kept elsewhere and linked into the folder. A linked file is reported as missing |
| C3 | A key must belong to its certificate, checked before a serving command starts anything | `dev/local.sh`. The earlier text required it of the development program only, which still checks it | Nothing valid |
| C4 | The certificates' folder holds the four managed files and nothing else, hidden files included. Otherwise `make certs` stops with "Move unrelated files out of ~/.config/logicshades/dev-tls/ before renewal." and changes nothing | `make certs` | A folder in which Finder has left a `.DS_Store`. The README has the recovery. The serving commands do not look for other files, so they keep working |
| C5 | The certificates' folder is not a symbolic link | `make certs` | A folder kept elsewhere and linked |
| C6 | `make run` serves on port 8080 whatever `PORT` the settings file holds, with an empty allowlist, and checks for Node 26 before anything else | `dev/local.sh` | A port of the developer's own choosing for `make run`. It follows from the approved address, `https://api.logicshades.test:8080` |

**For M1-22's pre-implementation review,** by the owner's decision of the same day: whether a key at mode 400 should be accepted, and whether `.DS_Store` can safely be ignored. Neither is decided, and nothing here changes until it is.

**Latitude.** The addresses, the acceptance criteria, the security rules, the approved dependencies, the feasibility checks and the stop conditions are fixed. Rust and shell names, the organisation of modules and tests, and equivalent techniques are Codex's to choose, and each equivalent technique is reported.

## Scope

### The local addresses

| | Address | Served by |
|---|---|---|
| The page, in development | `https://order.logicshades.test:5173` | Vite's development server, under `make dev` and `make dev-frontend` |
| The API, in development | `https://api.logicshades.test:8080` | The backend, under `make dev` and `make dev-backend` |
| The built page and its API | `https://api.logicshades.test:8080` | The backend, under `make run`. One origin, as today |
| Automated tests | `http://127.0.0.1` on a port the test chooses, as today | The backend, started by the tests |

- **Both names resolve to `127.0.0.1` and to nothing else,** and both servers still listen on `127.0.0.1` only. Nothing is reachable from another machine.
- **Two host names, so two cookie jars.** A cookie the API sets for `api.logicshades.test` is never sent to `order.logicshades.test`, whatever the port. That is the separation production has, and the one two ports could not give.
- **One site,** if the browsers count the two names so, which check V2 settles. `SameSite=Strict` then lets the page's own calls carry the cookie, as the web host and the API host will when deployed.
- **`make run` keeps one origin.** The backend serves the built page and the API at its own name, so a customer's sign-in is tested there with no cross-origin rule, as M1-04 accepted it.
- **Automated tests do not change.** They start the shipped program themselves, over plain HTTP, on the loopback address, with no certificate. `make check` needs no certificate authority, no host name and no mkcert.

### What stays exactly as M1-19 built it

Independent frontend and backend development. Direct calls from the page to the API. The backend's own cross-origin policy, with an exact allowlist. No API proxy and no WebSocket proxy in Vite, and Vite's own cross-origin setting off. One runtime configuration for the frontend, read as data. The production build and its deployment. Every JSON contract. Restaurant isolation. The request log, the limiter and the error shape.

**Two of M1-19's statements are amended, knowingly.** "No new package or tool is needed" becomes one new tool, mkcert, and the development crates below. And `make run` now serves HTTPS. `make check` is unchanged for a developer.

### Certificates

- **mkcert makes them.** It is the one new tool on a developer's computer. The checks before starting also use `openssl`, as macOS ships it.
- **One certificate and one key for each host name.** `order.logicshades.test` for Vite, and `api.logicshades.test` for the backend. No wildcard certificate: with two, each process holds a key that is good for its own name only, and a request sent to the wrong server fails its certificate check.
- **They are kept outside the repository,** in `~/.config/logicshades/dev-tls/`, which only its owner can read. The four files are `order.logicshades.test.pem`, `order.logicshades.test-key.pem`, `api.logicshades.test.pem` and `api.logicshades.test-key.pem`. A key file is readable by its owner alone.
- **The authority has a folder of its own,** `$HOME/.config/logicshades/mkcert`, by amendment B1. It holds the authority's certificate, `rootCA.pem`, and its signing key, `rootCA-key.pem`, and nothing else. It is beside the certificates' folder and separate from it. No command of this repository reads the authority's key, copies it, or passes its folder to Vite or to the backend. mkcert itself reads it, to sign, and nothing else does. The first Draft left the authority in mkcert's own default folder.
- **A new command, `make certs`, makes or replaces the two certificates,** and does nothing else.
  - **It needs an authority that already exists, whole.** Before it asks mkcert for anything, it sets `CAROOT` to the dedicated folder, replacing whatever the caller had, confirms with `mkcert -CAROOT`, which only prints, that mkcert will use that folder, and looks there for both files: the authority's certificate, `rootCA.pem`, and its signing key, `rootCA-key.pem`. If mkcert is not installed, or either file is missing, it stops with the setup steps and starts nothing. That order matters: asked for a certificate when the folder holds no authority, mkcert creates one silently.
  - It never creates, installs, replaces or deletes an authority, and never runs `mkcert -install` or `mkcert -uninstall`. Making a certificate does not touch a trust store, so `make certs` cannot change one.
  - It asks for one name at a time, so that each certificate holds exactly one name: its host's, with no address and no wildcard. It then reads each new certificate's names back, and stops if one holds anything else.
  - It makes all four files in a new folder beside the old one, and only then puts them in place together. A failure part way leaves every old file exactly as it was.
  - It prints each certificate's last day. It prints no key, and no path beyond the folder's name as written above.
- **Expiry and renewal.** A certificate lasts 2 years and 3 months. A development command says so when either has fewer than 30 days left, and names `make certs`. Running `make certs` again replaces both.
- **Removal.** Deleting the folder removes the certificates. Removing the authority from the trust store is the developer's own step, with `mkcert -uninstall` and the same `CAROOT`, which leaves the authority's files in place. Deleting those files is a further step of the developer's own. No command of this repository does either.
- **Keeping the authority's key offline, which is optional.** Trust needs only the authority's certificate, and the servers need only their own keys. So after `make certs` a developer may move `rootCA-key.pem` out of the authority's folder to storage that is encrypted and not on the computer, and everything keeps working. The README describes it with the setup.
  - **To renew,** the developer puts the key back in the authority's folder, runs `make certs`, and moves it away again. While the key is away, `make certs` stops with a message that says so, and the certificates in place keep working until they expire.
  - **If the key is lost,** the certificates work until they expire. A new authority is then the developer's own decision and steps: remove the old one from the trust store, make and trust a new one, and run `make certs`. Each of those needs the owner's approval on the owner's computer.

### One-time setup of a developer's computer

Done by the developer, by hand, once. No development command does any of it. On the owner's computer, steps 1 to 3 each need the owner's approval.

| # | Step | What it changes |
|---|---|---|
| 1 | Install mkcert, with the system's package manager | One program |
| 2 | Make the folder `$HOME/.config/logicshades/mkcert`, readable by its owner alone, and run `CAROOT="$HOME/.config/logicshades/mkcert" TRUST_STORES=system mkcert -install` | A new authority is made in that folder, and the system trust store gains it. No other store is touched. It asks for the user's password |
| 3 | Add one line to the hosts file: `127.0.0.1 order.logicshades.test api.logicshades.test` | The two names resolve, on this computer only |
| 4 | Run `make certs` | Four files in the developer's own folder |

- The repository's `README.md` gains these steps, and how to undo each, when the task is implemented.
- **Linux.** The same four steps. mkcert needs `certutil` for a browser's trust store there. The task is verified on macOS, and Linux joins M1-19's deferred item.
- **Safari and Chrome** on macOS both use the system trust store. Firefox is not required.

### What each command does

| Command | Change |
|---|---|
| `make dev-frontend` | Starts Vite over HTTPS, with the frontend's certificate. It still needs no Rust, no Docker, no database and no settings file |
| `make dev-backend` | Starts the development program over HTTPS, with the backend's certificate, allowing exactly `https://order.logicshades.test:5173`. It still needs no Node |
| `make dev` | Both, supervised as today |
| `make run` | Builds the page and starts the development program over HTTPS, serving the built page |
| `make check` | Unchanged. The same commands, in the same order. They now also lint and test the development program, as they already do `seed` and `probe` |
| `make certs` | New. Above |
| `make db-up`, `db-down`, `migrate`, `prepare`, `seed` | Unchanged |

**Before any of the four that serve HTTPS starts anything,** it checks, in this order, and stops at the first failure with one plain message that names what to do:

1. What it checks today: Node, where the command needs it, and the settings file, where the command needs it. Those messages are unchanged.
2. The certificate and the key it needs exist, and the key is readable by its owner alone.
3. The certificate can be read, names exactly the host it is for and nothing else, and has not expired.
4. Each host name it serves resolves to `127.0.0.1` and to nothing else.

- No message holds a key, a certificate's contents or a path. Guidance may name the folder as it is written above, with its `~`.
- `make dev-frontend` checks only the frontend's certificate and name, and `make dev-backend` only the backend's.
- Vite's environment stays what M1-19 gave it: the path and the home folder, and nothing else. The folder of certificates is found from the home folder.
- Hot module replacement, the strict port, the supervision of `make dev`, the five seconds for stopping, and a failed command leaving a port's earlier owner untouched, are all as M1-19 has them.

### The frontend

- Vite serves HTTPS with the frontend's certificate and key, read from the folder above, **only when it runs as the development server.** A build and a test run read no certificate, so `make check` and a production build never need one. The exact condition is fixed by check V3, and is one a test can state.
- The listening address stays `127.0.0.1`, the port 5173, strict. No proxy is added, and Vite's own cross-origin setting stays off.
- **`server.allowedHosts` is exactly `['order.logicshades.test']`,** by amendment A1. It is set always, and `https` only when Vite runs as the development server. So the server's settings are six when it serves and five otherwise. It has no leading dot, so it allows that one name and no name beneath it. It is never `true`, and never a pattern. Vite skips its host check for ordinary requests under HTTPS, where the certificate does that work. Its WebSocket for hot module replacement checks the host whatever the scheme, which is why the name must be listed.
- The development configuration names the API at `https://api.logicshades.test:8080`. `apiOrigin` already accepts any HTTPS origin, and is not changed.
- Hot module replacement uses Vite's own secure WebSocket on the same server. It is not the application's WebSocket.
- Vite prints the loopback address when it starts, which fails the certificate check by design. The command prints the right address after it.

### The backend

- **The shipped program gains nothing.** `logicshades`, the program that is tested and deployed, keeps serving plain HTTP, and holds no TLS code and no TLS crate.
- **A development-only program ends TLS locally.** It is an example target of the backend's package, beside `seed` and `probe`, which the development commands and the tests already run that way. It calls the same library as the shipped program, with the same router, layers and settings, and differs in one thing: it accepts connections through TLS, with the backend's certificate.
- **Its crates are development dependencies.** Cargo never builds those into the shipped program, whatever features or flags a release uses.
- **The library gains one seam:** the function that starts the service is told by its caller how connections are accepted. The shipped program passes what it does today.
- **The development program reads two settings,** `TLS_CERT_FILE` and `TLS_KEY_FILE`, and needs both. The development commands set them from the folder above and remove any that a caller or the settings file set. The shipped program does not read them.
- **It refuses to start,** naming the setting and never its value, when: either is missing; a file is missing, unreadable or not a certificate or a key; the key does not belong to the certificate; or the key file is readable by others.
- **It listens for TLS only,** on `127.0.0.1` and its port, and offers HTTP/1.1, which is what the platform sends a deployed backend.
- **It names its cryptography provider itself.** It builds its TLS configuration with aws-lc-rs given explicitly, through the constructor that takes a provider, and does not depend on a default having been installed in the process. The constructors that leave the provider unnamed are deprecated from rustls 0.23.49, and are not used.
- **The allowlist's rule follows the program, not a setting.** The development program accepts only `https://order.logicshades.test:` and a port, written as a browser writes it: from 1 to 65535, with no leading zero, and not 443. The shipped program keeps M1-19's rule, `http://127.0.0.1:` and a port. Neither accepts the other's form, so the two are never mixed, and no environment setting can move the shipped program to the HTTPS rule. Every entry M1-19's tests refuse is still refused by both.
- **Everything above the connection is untouched:** the router, the request log and its start and stop events, the limiter and the address it counts, the error shape, the security headers of M1-04, the cross-origin layer, and stopping on a signal.

### Security

- **No certificate check is ever turned off.** No browser flag, no `--insecure`, no setting that accepts an untrusted certificate, in any command, test or document.
- **The authority's key** is never read by a command of this repository other than mkcert, and its folder is in no server's environment.
- **A residual risk, stated.** Once the authority is trusted, its key can make a certificate for any name that this computer's browsers will accept. The key is an ordinary file of the developer's, so any program that runs as the developer could read it, whatever the development commands do. That is true of every mkcert installation. It is why the key is never shared or committed, and why the owner decided, as D3, that a developer may keep it in secure offline storage.
- **A wrong name or port fails closed.** A browser that asks for `https://127.0.0.1:8080`, or for the API's name on the page's port, is refused by the certificate check before any request is made. Plain HTTP sent to either port gets no answer. So a page on another site cannot reach either server under a name of its own, which closes rebinding without a host check in the application.
- **What guards the development server's name.** For ordinary requests Vite's host check is off under HTTPS, and the certificate stands in its place: a browser will not send a request under another name, because the server's only certificate names `order.logicshades.test` and the browser checks it first. For the WebSocket of hot module replacement, Vite checks the host itself, against the one name that `server.allowedHosts` lists, and then, for a request that carries an `Origin`, as every browser's does, a token that only its own page holds. The server listens on the loopback address only, so no other machine can reach it under any name. A local program that ignores certificates could, and could already read the source files directly. `server.allowedHosts` is never `true`, never has a leading dot, and never holds a second name.
- **The three protections stay separate:** the cross-origin policy decides who may read an answer, the forged-request check of M1-06 decides whether a change is processed, and authorization decides whose session it is. HTTPS adds none of them and replaces none.
- **Nothing secret in a log:** no key, no certificate body, no path under a home folder.
- **Production is not changed.** The shipped program has no TLS code. The deployed backend still receives plain HTTP from the platform.

## Approved by the owner

Approved on 2026-12-28, as decisions D1 to D4 above, and amended later that day by A1 to A6. What follows is the set that stands. The feasibility checks confirm each before it is relied on.

### Dependencies

Versions read from the public registries on 2026-12-28. Exact versions are verified during implementation, and `Cargo.lock` is kept. Every crate here is a development dependency: none is built into the shipped program.

| Dependency | Version | For |
|---|---|---|
| mkcert | 1.4.4 | The local authority and the two certificates, on a developer's computer |
| `openssl`, as macOS ships it | Already present | Reading a certificate's name and last day, in the checks before starting. A new use, not a new tool |
| `axum-server`, with its `tls-rustls` feature | 0.9.2. Version 0.9.1 is yanked | Accepting TLS connections in the development program, and stopping gracefully. It is the feature axum's own TLS example uses. It brings `rustls` with aws-lc-rs, `tokio-rustls` and `rustls-pki-types`, and not `rustls-pemfile` |
| `rustls`, with no default features and `aws_lc_rs`, `std` and `tls12` | 0.23, resolved to 0.23.49 or later, never earlier | Naming the one cryptography provider, and reading the certificate and key |
| `rcgen`, with no default features and `aws_lc_rs` and `pem` | 0.14 | Making a throwaway authority and certificate inside a test, so that no test needs mkcert or a trusted authority. Its defaults would bring `ring` |
| `reqwest`, its `rustls` feature | 0.13, already used by the tests | Calling the development program over TLS, trusting only the throwaway authority. It brings aws-lc-rs and the platform's certificate verifier |
| aws-lc-rs and aws-lc-sys, through the four above | 1.20 and 0.48 today | The cryptography. They compile C code, with the C compiler the computer already has |

- **aws-lc-rs is the one provider,** by amendment A3. The set first approved used `ring`. rustls 0.23.48 then deprecated `ring`'s provider, "because ring does not support post-quantum algorithms", and the gate treats a deprecation as an error. Nothing of aws-lc-rs is deprecated.
  - **No warning is suppressed, rustls is not downgraded, and warnings stay errors.** No deprecation is suppressed anywhere for this task, in any form, and the resolved rustls is never older than 0.23.49.
  - **What it needs to build,** by AWS-LC's own requirements for macOS and for Linux: a C compiler, and nothing else. No CMake, no Go and no bindgen. Check V4 confirms it on the founder's computer, and stops if any other tool is needed.
  - **Exactly one provider.** Every crate above is given aws-lc-rs, and `ring` is turned on in none of them. Check V4 confirms that `rustls` is built with `aws_lc_rs` and without `ring`.
- **The tests' client.** With the `rustls` feature, `reqwest` brings aws-lc-rs itself and falls back to it when the process has no default provider. So building a client needs nothing installed first, by its source. Its other feature, `rustls-no-provider`, panics in that case, and is no longer used.
  - **The provider function and its six calls are therefore not required, once check V8 has shown it.** V8 builds each existing client with no provider installed, and runs every existing test that builds a client alone in a fresh process. If none panics, no existing test file changes for the provider.
  - **If one does,** the function is kept, installing aws-lc-rs, with a call before each of the six places that build a client: four in `backend/tests/foundation.rs`, one in `backend/tests/foundation/files.rs` and one in `backend/tests/support/mod.rs`. Those are changes to a test's setup, and no assertion changes.
  - **If AWS-LC cannot be made to work,** the work stops, and the evidence and the alternatives go to the owner.
- **`rustls-pemfile` is not used, directly or through another crate.** It is unmaintained. Check V4 stops if it appears.
- **The fallback, if `axum-server` fails check V5:** `tokio-rustls` 0.26 and `hyper-util`, in a hand-written accept loop in the development program, as axum's `low-level-rustls` example has it. It is more of our own code on a security boundary, which is why it is second. **It is not approved.** Decision D1 does not name its crates, so if check V5 fails the work stops and the owner is asked.

### The four ways considered

| | A development-only program. **Approved, as D2** | A Cargo feature in the shipped program's package, off by default | TLS in the shipped program, turned on by settings | A local program that ends TLS in front of both |
|---|---|---|---|---|
| New tools | mkcert | mkcert | mkcert | mkcert and a proxy, such as Caddy |
| Processes under `make dev` | Two, as today | Two | Two | Three or four, each to start, supervise and stop |
| The shipped program | Unchanged, by construction: Cargo does not build development dependencies into it | Unchanged while every release is built without the feature, which a release must then check | Gains TLS code and its crates, unused in production | Unchanged |
| The gate | The same commands as today | Two builds to lint, and a decision about which tests run on each | The same commands | The same commands |
| Likeness to production | The browser's view is the same. The backend's program ends TLS itself, which it does not do when deployed | The same | The same | Closest: the backend receives plain HTTP from something that ended TLS |
| Risk | Local development runs a second small program, not the shipped one. Both are thin, and call one library | Building with and without the feature writes one program to the same place, so `make dev` during `make check` could replace the program under test | A later environment could accept the settings by mistake, against Cloud Run's contract. Today the backend starts only as `local` | More moving parts in a script that M1-22 is about to replace, and a third program between the page and the API |

- **The owner approved the first,** as decision D2.
- **Why the first.** It keeps M1-19's two processes and its supervision, puts no program between the page and the API, leaves the shipped program and the gate's commands as they are, and cannot leak into a release. The repository already runs `seed` and tests `probe` as example targets.
- **If the seam in the library is not small,** check V5 stops the work, and the owner chooses between the first two columns.

### The authority's key

| | Option | Cost |
|---|---|---|
| 1 | Keep the key where mkcert put it, and state the risk | None. The risk under "Security" stands |
| 2 | **Approved by the owner, as decision D3.** As 1, and the setup describes an optional step: after `make certs`, the developer may move the key to secure offline storage | Renewal, in about 27 months, then needs the key back. "Certificates" above has the procedure |
| 3 | No general authority: one that is limited to these names, or two certificates trusted one by one | No mkcert. Unverified in both browsers, a further feasibility check, and a trust step at every renewal |

### Values

| Value | Approved |
|---|---|
| The frontend's origin | `https://order.logicshades.test:5173` |
| The backend's origin | `https://api.logicshades.test:8080` |
| The certificates' folder | `~/.config/logicshades/dev-tls/`, mode 700, with keys at mode 600 |
| The authority's folder. Approved on 2026-12-29 | `~/.config/logicshades/mkcert/`, readable by its owner alone |
| The warning before expiry | 30 days |
| The settings | `TLS_CERT_FILE` and `TLS_KEY_FILE`, read by the development program only |
| The new command | `make certs` |

## Files this task may change

| File | Change |
|---|---|
| `dev/local.sh`, `Makefile` | The checks before starting, the certificate settings, the development program in place of the shipped one for the three serving commands, and `make certs` |
| `frontend/vite.config.js` | HTTPS when it runs as the development server, from the folder, and the one allowed host |
| `frontend/tests/dev-server.test.js` | The one named assertion below, and tests of the new branch |
| `frontend/development/assets/config.json` | The API's origin |
| `backend/Cargo.toml`, `backend/Cargo.lock` | The development dependencies |
| `backend/examples/`, one new target | The development program |
| `backend/src/lib.rs`, `backend/src/http.rs`, `backend/src/config.rs` | The one seam, and the allowlist's rule chosen by the caller, with its unit tests |
| New test files under `backend/tests/`, a helper under `backend/tests/support/`, and one line in an existing test root | This task's tests, and the throwaway authority that M1-06 reuses. A test's setup may change. Its assertions may not |
| `backend/tests/foundation.rs`, `backend/tests/foundation/files.rs`, `backend/tests/support/mod.rs` | Only if check V8 shows the provider function is still needed: its call before each of the six places that build a client. No assertion changes. Otherwise these three files are not changed |

Nothing else. In particular: no file under `frontend/src/`, no migration, no change to `frontend/public/`, no workflow, no change to `.env.example`, and nothing of M1-06. `README.md` and the design documents are updated by Claude Code from Codex's report.

**One inherited assertion changes, and is named.** `frontend/tests/dev-server.test.js` compares the whole of the development server's settings with four values, so that a setting nobody approved fails it. Serving HTTPS adds a fifth, and amendment A1 a sixth. The comparison stays whole, and gains exactly two: `https`, with the key and the certificate the test puts in a folder of its own, and `allowedHosts`, equal to `['order.logicshades.test']`. A seventh setting, or any other value of these, fails it. No other assertion of the 171 changes.

## Out of scope

- Everything of M1-06: sessions, the cookie itself, the forged-request check, the backend's own origin, credentials across origins.
- A deployed environment, its certificates and its host names (M1-21).
- TLS in the shipped program, client certificates, HTTP/2 and HTTP/3 locally, and a strict-transport header.
- Installing mkcert, trusting its authority or editing the hosts file from any command.
- Firefox. A wildcard certificate. A third host name.
- Automated tests of the shell script's checks. They are shown by hand here, and automated by M1-22, which replaces the script and already requires tests of its tool.
- Replacing `dev/local.sh` (M1-22).

## Acceptance criteria

**The addresses**

1. Under `make dev`, in Chrome and in Safari, `https://order.logicshades.test:5173/o/all-hours` shows the restaurant with no certificate warning, and its two reads go to `https://api.logicshades.test:8080` and are read.
2. Under `make run`, in both browsers, `https://api.logicshades.test:8080/o/all-hours` shows the restaurant with no warning and an empty console, and the security headers of M1-04 are exactly what they are on `main`.
3. Each server listens on `127.0.0.1` only. A listing of listening sockets shows no other address for either port.
4. `make check` passes with the certificates' folder absent, mkcert off the path, and name lookups refused by a sandbox, as M1-19's criterion 18 was shown.

**Certificates and setup**

5. `make certs` with mkcert and an authority present writes the four files, with the folder at mode 700 and each key at 600. Each certificate's list of names, read from its text form, holds exactly one DNS name, its own host's, and no address and no wildcard.
6. **With a disposable home folder,** so that the authority's folder and the certificates' folder beneath it are disposable too and the real ones are never touched, and with a `CAROOT` of the caller's that names another folder, which `make certs` must not use: with no mkcert on the path; with the folder empty; with the authority's certificate and no key; and with the key and no certificate, `make certs` stops and writes nothing, the folder holds exactly what it held, and mkcert was never asked for a certificate. With the certificate and no key, its message says that the signing key is away and must be put back to renew. In the other cases it gives the setup steps. With both files present, it writes the four files. Every call to mkcert in these tests has `CAROOT` set to the disposable folder, `mkcert -install` is never run, and the throwaway authority is deleted with its folder. In every case the system's list of trust settings and the hosts file are the same before and after.
7. `make certs` run again replaces both certificates. With a stand-in for mkcert that fails on the second certificate, all four old files are byte for byte what they were.
8. No tracked file, and no untracked file that is not ignored, is a certificate or a key, after every command of this task has run.
9. By inspection of the script, and by printing each server's environment: no command but `make certs` starts mkcert; only `make certs` looks in the authority's folder, and only to see that the two files exist; nothing but mkcert reads the key; and neither server's environment names the folder.

**Starting, and refusing to start**

10. Each of `make dev`, `make dev-frontend`, `make dev-backend` and `make run` stops before starting anything, with its plain message, for each of: no certificate; no key; a key readable by others; a file that is not a certificate; a certificate for another name; a certificate that names its host and a second name as well; and an expired certificate. The expired and the wrong-named certificates are made for the test with `openssl`, and are never trusted.
11. The same four stop for a name that does not resolve and for one that resolves to more than `127.0.0.1`. Both are shown with a disposable copy of the script in which the name is changed, to one with no entry and to `localhost`. The hosts file is not edited to show it.
12. `make dev-frontend` starts with no backend certificate present, and `make dev-backend` with no frontend certificate present. On a computer with no settings file, `make dev-backend` still gives M1-19's `make db-up` message.
13. The development program, started directly, refuses each case of "It refuses to start", names the setting, and prints no path and no file content.
14. A certificate with fewer than 30 days left, made for the test with `openssl`, gives the warning. The check passes.
15. With `TLS_CERT_FILE` set by hand in the settings file to another path, `make dev-backend` uses the folder's certificate.

**The wrong name, port or scheme**

16. In a browser, `https://127.0.0.1:5173`, `https://127.0.0.1:8080`, `https://api.logicshades.test:5173` and `https://order.logicshades.test:8080` each fail the certificate check, and no page is shown.
17. Plain HTTP to either port gets no HTTP answer.
18. A TLS client that trusts the test's authority and asks for the API under the frontend's name is refused by its own certificate check.

**What M1-19 guaranteed**

19. `make dev-frontend` runs with no Rust toolchain, no Docker, no database and no settings file, and the development server's environment holds the path and the home folder and nothing else.
20. `make dev-backend` runs with Node absent from the path, and serves no page and no file.
21. A source change appears in the browser without a reload, over the secure connection, in both browsers. The changed text itself is seen on the page, and the record shows the update message arriving on the secure WebSocket. A completed handshake is not accepted as evidence.
22. With the backend stopped, the page shows its "cannot reach" state. When the backend returns, a reload shows the restaurant.
23. An interrupt to `make dev` stops both servers and every descendant within five seconds. A failure of either stops the other and says which ended.
24. A port already in use makes the command fail, and the process that held the port is still running.
25. `make check` and `make dev` run at the same time, started in either order, without disturbing each other. The development database, its volume and the settings file are untouched by every command.
26. In a browser, from a page at `https://order.logicshades.test:5174`, a read of the API is blocked. With an HTTP client, a preliminary request from the allowed origin is answered as M1-19's contract has it, and an answer to the allowed origin names it.
27. Vite has no proxy, its cross-origin setting is off, and a request to `https://order.logicshades.test:5173/api/v1/o/all-hours` does not reach the backend.

**The two programs**

28. The shipped program's own dependencies, leaving development dependencies out, name no TLS crate. No source file of the library or of the shipped program names one.
29. The development program, over TLS, with an authority made inside the test and trusted by the test's client alone: `/health`, the public profile and the menu answer as the shipped program's do over HTTP; the request log has its one line for each, and the start and stop events are unchanged; the limiter counts the client's address; and on a signal with a request in flight, the request completes, the program exits with success and its stop event, and idle connections are closed.
30. The development program refuses an allowlist entry of `http://127.0.0.1:5173`, and each of: no port; port 443; a leading zero; a trailing slash; capitals; `https://logicshades.test:5173`; a name with a further label; another domain; and a list that mixes the two forms. The shipped program refuses `https://order.logicshades.test:5173`, and every entry M1-19's tests refuse.
31. The whole of the development server's settings is compared, as on `main`: six when it serves, with `https` and `allowedHosts` added, and five otherwise, with `allowedHosts` alone. `allowedHosts` is exactly `['order.logicshades.test']` in both. A build and a test run read no certificate: with the folder absent, both succeed.

**The cookie, shown with a disposable probe before anything is built**

32. In Chrome and in Safari, a response from `https://api.logicshades.test:8080` sets a cookie with M1-06's exact name form and attributes, and a credentialed call from the page at `https://order.logicshades.test:5173` returns it to the API.
33. In both browsers, no request to `https://order.logicshades.test:5173` carries that cookie.
34. In both browsers, a script on the page cannot read the cookie, and a cookie of that name which a script sets on the page's host is never sent to the API.
35. In both browsers, a form on a page at `https://order.logicshades.test:5174` that posts to the API carries the cookie, because it is the same site. The record says so: that request is what M1-06's forged-request check refuses.

**Earlier work**

36. All 112 backend tests and all 59 frontend tests that pass on `main` are present by name and pass, with no assertion changed but the one named.
37. `frontend/src/` is unchanged, and the built page is byte for byte what `main` builds.
38. No log line of any command holds a key, a certificate body or a path under a home folder.
39. **No test depends on another for its provider.** Every existing backend test that builds an HTTP client passes when it is run alone, in a process of its own, one after another, as well as through `make check`. None panics when it builds its client. The record lists each by name. If the provider function is kept, the six places that build a client are also read, one by one, because two of them are always reached after another has run.
40. **The shipped program's dependencies are what they are on `main`.** The resolved list of its own dependencies, each with its features, development dependencies left out, is identical before and after this task. Exactly one cryptography provider is in the development build: aws-lc-rs. `rustls` is built without its `ring` feature, and the build prints no deprecation. No deprecation is suppressed in any form, whether an `allow`, an `expect`, a `[lints]` entry or a compiler flag, which is shown by a search of every file this task changes. The gate's lint command still ends `-- -D warnings`.
41. **After implementation, through the real commands.** Criteria 1, 2, 16 and 21 are shown with `make dev` and `make run` themselves. Criteria 32 to 35 are shown again with `make dev-frontend` running and a disposable listener on the API's name that uses the backend's certificate from `make certs`. The call is made from the browser's console on the real page, because no file of the page changes, and the page on port 5174 is a disposable listener too. No session exists yet to set the cookie, which is M1-06's.
42. **Loopback only, and no check turned off.** Neither server accepts a connection on any address but `127.0.0.1`. No command, test, script or document of this task holds a flag or a setting that accepts an untrusted certificate.

## Failure scenarios

1. **A browser does not trust the certificate,** or counts the two names as different sites. The work stops at V1 or V2.
2. **A certificate is missing, expired, unreadable or for another name.** The command refuses to start and says what to do. Criterion 10. A browser refuses it too. Criterion 16.
3. **A name resolves somewhere else.** The command refuses, and the certificate check fails as well, because no other machine holds the key. Criterion 11.
4. **The authority's key is copied, committed or given to a server.** Criteria 8 and 9.
5. **A command changes the trust store or the hosts file.** Criterion 6.
6. **The gate comes to need a trusted authority.** Criteria 4 and 31.
7. **The shipped program gains TLS.** Criterion 28.
8. **HTTPS breaks hot reload, supervision or the five seconds.** Criteria 21 and 23.
9. **A request is sent under the wrong name or port.** Criteria 16 to 18.
10. **The backend is down, then returns.** Criterion 22.
11. **`make certs` fails part way.** Criterion 7.
12. **An existing test or the built page changes.** Criteria 36 and 37.

## Feasibility checks

Codex runs these before implementing. Each is disposable: nothing it makes is kept, and every program it starts is stopped. A check that meets its stop condition stops the work and is reported.

- **What each needs of the owner's computer.** V4, V5, V6 and V8 need nothing: they use an authority made inside a test. So do the parts of V3 and V7 that open no trusted page and look up neither of the two names. V9 needs mkcert installed, and nothing else. V1, V2, V10 and the browser part of V3 need the whole setup. The owner authorizes each setup step separately, and a check waits for what it needs.
- **V1 and V2 are the first that need the setup, and nothing is implemented before they pass.** Their certificates are made by mkcert directly, with `CAROOT` set to the dedicated folder of amendment B1, one name each, in a temporary folder, from the trusted authority there, and are deleted with their keys when the check ends.
- **The mkcert hazard.** Once mkcert is installed, a call that asks it for a certificate, or `mkcert -install`, creates an authority silently when the folder it uses holds none, and without `CAROOT` that folder is mkcert's own default one. `mkcert -version` and `mkcert -CAROOT` only print, and create nothing. Until the owner has made and trusted an authority, every call to mkcert in a check sets `CAROOT` to a disposable folder. `make certs` always sets `CAROOT` itself, to the dedicated folder under the home folder it is given.

| # | Check | Expected | Stop if |
|---|---|---|---|
| V1 | Two disposable HTTPS listeners, on the two names and ports, each with its own mkcert certificate, opened in Chrome and in Safari on macOS. After check V2, the authority is removed from the trust store with `mkcert -uninstall`, given `CAROOT` as the dedicated folder of amendment B1, which leaves its files in place, the same pages are opened again, and the authority is then trusted once more. Removing and trusting again are changes to the trust store, and each is the owner's to authorize, beside the setup | No warning in either. After removal, both refuse. Unverified | Either browser warns, or needs a setting changed to trust the authority, or the authority cannot be removed by mkcert's own command |
| V2 | M1-06's cookie, set by the API's name and read back through a credentialed call from the page's name, in both browsers. Then whether the page's host receives it, whether a script can read or plant it, and what a same-site page on port 5174 sends | Stored, returned to the API, never sent to the page's host, unreadable, and sent by the same-site form. Unverified | Either browser does not return it to the API, or sends it to the page's host. The alternatives then go to the owner: other names, or names under `localhost` |
| V3 | **Stopped once, and repeated with amendment A1.** Vite 8 with `server.https` and `allowedHosts: ['order.logicshades.test']`, on `127.0.0.1:5173`, opened by name: the page, and a source change that is seen on the page after arriving over the secure WebSocket. The same without the allowed host, to record what Vite refuses. Then what Vitest and a build pass to the configuration, and a key that does not match its certificate | With the allowed host, the change arrives and is shown. Without it, the WebSocket is refused. A build and a test run read no certificate, by a condition a test can state. A mismatched key stops Vite, which never falls back to plain HTTP | A source change does not arrive over HTTPS with the one name allowed; or it arrives without the allowed host, which would mean the cause was something else and the sixth setting is not shown to be needed; or a build or a test run needs a certificate; or it works only with `allowedHosts` wider than the one name |
| V4 | **Repeated with amendment A4.** The development crates: what each brings, its licence, its last release, any open advisory, and a build from nothing on the founder's computer, with every warning an error | The exact resolved version of each. `rustls` at 0.23.49 or later, built with `aws_lc_rs` and without `ring`. Exactly one cryptography provider, aws-lc-rs. No deprecation printed, and none allowed. Permissive licences, AWS-LC's own among them. No build tool beyond the C compiler already present, on macOS, and by AWS-LC's requirements the same on Linux. No `rustls-pemfile`. The shipped program's own dependencies and their features identical to `main`'s | Any tool but the C compiler is needed, two providers are in the build, a deprecation can be removed only by an `allow` or an older rustls, a licence is not permissive, an unmaintained crate arrives, or the shipped program's dependencies or features change |
| V5 | The seam, and `axum-server` serving the existing router over TLS from an example target, with a TLS configuration the program builds itself with aws-lc-rs named explicitly, and hands over: the client's address reaches the limiter, a signal stops it as criterion 29 has it, a slow handshake does not delay other connections, HTTP/1.1 is what a browser is given, and the request layer's behaviour is unchanged | All hold, and the seam is a few lines that leave the shipped program's path as it is | The seam is not small, or `axum-server` fails one. The work stops and the owner is asked. The fallback below is not approved |
| V6 | A key that does not belong to its certificate, a file that is not PEM, and an unreadable file, given to the development program | Each refused at the start, with the setting's name | One is accepted, or the program starts and fails on the first connection |
| V7 | The checks before starting, in POSIX shell on macOS, with LibreSSL 3.3.6 as shipped: a key's permissions; a certificate's last day, with `-checkend`; its names, read from its text form, because that `openssl` has no `-checkhost`; and a name's addresses, with the system's own lookup tool. And making an expired, a nearly expired and a wrongly named certificate for the tests | Each works with what macOS provides, and a certificate with a second name is refused | One needs a tool that is not on a fresh macOS, or a certificate's names cannot be read reliably from its text |
| V8 | The tests' client over TLS: it trusts only an authority made in the test, reaches the program by name with no hosts entry, and builds with no new system tool. And every existing test's client | **Repeated with amendment A4.** With `reqwest`'s `rustls` feature and no provider installed: every existing client builds without a panic. Every existing test that builds a client passes alone in a fresh process, and all 171 pass through `make check`. The new client trusts only the test's authority. If so, the provider function is dropped and no existing test file changes for the provider | It needs the system trust store, a hosts entry or a new tool; a client panics and the provider function cannot prevent it; or any assertion would have to change. The evidence and the alternatives then go to the owner |
| V9 | `make certs` with a disposable authority folder: empty; with only the certificate; with only the key; and whole but not trusted. And mkcert itself, asked for a certificate in an empty disposable folder | `make certs` stops in the first three and asks mkcert for nothing. In the fourth it makes the certificates, and passes on mkcert's note that the authority is not trusted. mkcert alone creates an authority in the empty folder, which confirms why `make certs` looks first | `make certs` cannot tell the cases apart before it calls mkcert |
| V10 | `curl` on macOS against the API's name | It trusts the authority through the system store. If not, the README names the authority's public certificate, never its key | It can only be used with certificate checking off |

## Required tests

- **Backend, automated:** the allowlist's rule for each program; the development program's refusals; the development program over TLS with a throwaway authority; the shipped program's dependencies.
- **Frontend, automated:** the development server's whole settings, and that a build and a test run read no certificate.
- **A real browser, recorded, in Chrome and Safari:** criteria 1, 2, 16, 21, 22, the first sentence of 26, and 32 to 35.
- **By hand, recorded:** `make certs` and the checks before starting, supervision and the listening addresses. The setup steps and their undoing are the owner's, each authorized separately, and are recorded as the owner ran them.

## Verification

`make certs`, then `make db-up`, `make migrate`, `make check`, and each of the four serving commands. Then each criterion as it describes. The report gives the commands and their real output, the result of each feasibility check, the browsers and their versions, each equivalent technique, the count of tests by program, and the exact setup steps the owner ran.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition, each fault below is shown, in a disposable copy with that one change, to fail the test or check named beside it, with a passing control. None is committed.

1. One wildcard certificate in place of two. Criterion 5.
2. A certificate or a key written inside the repository. Criterion 8.
3. The authority's folder passed to a server's environment. Criterion 9.
4. `make certs` creating an authority. Running `mkcert -install`. Criterion 6.
5. A development command editing the hosts file. Criterion 6.
6. A missing certificate ignored, with the server starting over plain HTTP. Criterion 10.
7. An expired certificate accepted by the check before starting. Criterion 10.
8. A name that resolves to another address accepted. Criterion 11.
9. The key's permissions not checked. Criteria 10 and 13.
10. The development program listening on every address. Criterion 3.
11. A TLS crate among the shipped program's own dependencies. Criterion 28.
12. A plain HTTP allowlist entry accepted by the development program. An HTTPS one by the shipped program. Criterion 30.
13. A certificate check turned off in a test's client. Criterion 18.
14. Vite reading a certificate during a build or a test run. Criterion 31.
15. A proxy added to Vite. Vite's cross-origin setting turned on. `allowedHosts` set to `true`, given a leading dot, or given a second name. Criteria 27 and 31.
16. The frontend's key given to the backend, or the backend's to Vite. Criterion 16.
17. A key's path written to a log line. Criterion 38.
18. Stopping `make dev` leaving the TLS port held. Criterion 23.
19. `make certs` replacing one certificate and failing on the other, leaving a new certificate beside an old key. Criterion 7.
20. `make certs` calling mkcert without looking for the authority's two files first. Criterion 6.

Faults 4, 5 and 20 are shown with a stand-in for mkcert that records what it was asked, and with the hosts file's path pointed at a temporary file. The real `mkcert -install` is never run to show a fault, and the real hosts file and trust store are never written.

21. A certificate that also names the other host accepted by `make certs` and by the check before starting. Criteria 5 and 10.
22. If the provider function is kept: a place that builds a client without installing the provider first, shown at a place that is reached before any other. If it is dropped: `reqwest` moved back to `rustls-no-provider`. Criterion 39.
23. A TLS crate moved from the development dependencies to the ordinary ones. Criterion 40.
24. `ring` turned on in `rustls`, or a deprecation silenced with an `allow`. Criterion 40.
25. `allowedHosts` removed, so that the page loads and a source change never arrives. Criterion 21.

## Pending after this task

- **M1-06** runs its own first feasibility check again, against what this task built, before its checks V2 to V9. Its business decisions and its production security requirements do not change. What does change is in its "Amendment: trusted local HTTPS". It adds the backend's own origin, which nothing here needs.
- **M1-07** adds the scheduler's local stand-in, which calls the backend. Locally that call is now HTTPS. It trusts the certificate through the system's store or the authority's public certificate, and never turns the check off.
- **M1-22** carries every behaviour of this task into the new tool, and automates the checks before starting. How the tool reads a certificate's last day may need a crate, which its own review decides against its stop rule.
- **A proposal for M1-22's pre-implementation review,** recorded by the owner on 2026-12-29 from the implementation review's finding O4: a read-only command, `make doctor`, that reports which tools are present, whether the authority exists and is whole, whether the two names resolve to the loopback address, and whether the certificates are valid, and that changes nothing. It is new scope for M1-22, and its review decides it. A `make setup` that installed mkcert, trusted an authority or edited the hosts file is not proposed: no command does those.
- **Recorded for M1-22 at this task's closure, on 2026-12-29,** by the owner: subjects for an architecture reassessment at M1-22's pre-implementation review, and smaller points for the same review. They are listed in [M1-22](M1-22-development-tooling-modernization.md), under "For the pre-implementation review". Nothing is approved, and the sequence does not change.
- **Deferred from the implementation review of 2026-12-29,** by the owner's decision. Each is recorded in `reviews/M1-25-review.md`, and none blocks this task.

  | Finding | What it is | Returns |
  |---|---|---|
  | O1 | A kill or a power loss between the two renames of a renewal leaves the certificates' folder absent and the working set in `~/.config/logicshades/dev-tls.renew/old`. The old files are intact, and no message names the folder to restore. The README describes the recovery | When M1-22 rewrites `make certs` in the new tool, which names the folder in its message. Sooner if a renewal is ever interrupted in practice |
  | O2 | `Config::load()` in `backend/src/config.rs` has no caller left. The service reaches its configuration through the function that takes the origin rule | When the configuration is next changed, in M1-06, which removes it or gives it a caller |
  | O3 | One case of the new backend test expects a file of mode 000 to be refused, which is not so for root | When M1-22 runs the tests in its Linux container, and before the checks workflow first runs. If either runs as root, the case is skipped there or run as an ordinary user |
- **M1-13** opens the order screen's secure WebSocket to the API's name, and checks its origin there.
- **M1-21** still verifies in a deployed environment what a local authority cannot show: real host names, a public certificate, the secure-transport header and the load balancer. Its release build is of the shipped program alone.
- **Linux and `dash`** stay with M1-19's deferred item.

## How this task moves

**The owner approved this task on 2026-12-28.** The owner authorizes the setup of the owner's own computer separately: installing mkcert, making and trusting its authority in the dedicated folder, and the hosts entry. Until then Codex may run only what needs none of them: checks V4, V6 and V8, and the parts of V3 and V7 that need no trusted certificate. **After the amendment of 2026-12-28, Codex first repeats V3, V4 and V8,** with the allowed host and the AWS-LC set, and reports before it goes further. Before the setup, V3 is repeated in the part that needs no trusted page: a client under the page's name, trusting an authority made for the check, receives the update message after a source change, with the allowed host and not without it. The browser part of V3 waits for the setup, and criterion 21 is shown there. A result without a browser is not that criterion's evidence. Check V9 needs mkcert installed, and uses only a disposable authority folder. Checks V1 and V2 need the whole setup, and nothing is implemented before they pass. Codex then implements on the branch above, and reports. Claude Code reviews the changes and the evidence. The owner accepts. With the owner's authorization the branch is pushed, a pull request is opened and merged into `main`, and the task is closed. M1-06 then resumes, from `main` once it holds this task.

## Completion

**Completed, and accepted by the owner, on 2026-12-29,** on the acceptance review's verdict, "ready with minor issues". This section records the outcome. When the task was closed, the text above this section was changed in five places and nowhere else: the status line; the branch's row; the new "Amendment: validation as built"; the three sentences that finding O5 of the review corrected, in the feasibility checks' note on V1 and V2, in "The mkcert hazard" and in V1's row; and one new bullet under "Pending after this task".

- **Specification commits:** `68793e79618bb4a267b0a3e91163a45ea0dc0e97`, "docs: approve trusted local HTTPS and development domains before ordering sessions (M1-25)", and `15da7f4f14d75ad0c3d0c2b310df1b4b034cb4e4`, "docs: amend M1-25 with Vite allowed host and AWS-LC for development TLS". Beneath them is `4e556d6dee1463b40f2e9163c49aaa049a3c4628`, which approves M1-06 and adds M1-23 and M1-24. All three were local on `main`, and are published with this task's branch.
- **Implementation commit:** `a20e71c1ba7c53673489b43cf21806e051a72034`, "feat: add trusted local HTTPS with separate development host names (M1-25)", on the branch `task/M1-25-trusted-local-https-and-development-domains`. Twelve paths: 3 new files and 9 changed files. This is the commit that was verified.
- **What was built.**
  - `dev/local.sh` gains `make certs` and the checks before a serving command: the certificate's and the key's files, the key's mode, the certificate's one name, its last day, that the key belongs to it, and that the name resolves to `127.0.0.1` alone. `make dev`, `make dev-frontend`, `make dev-backend` and `make run` serve HTTPS at the two names. The `Makefile` gains the `certs` target.
  - `backend/examples/development.rs`, 57 lines, is the development-only program. It reads its certificate and key from two settings, builds its TLS configuration with aws-lc-rs named explicitly, offers HTTP/1.1, and serves the same router through `axum-server`. The library gains `OriginRule`, which the executable chooses and no setting can change, and `start_with`, the seam that hands the listener and the router to whichever program serves them. The shipped program's path through `start` is as it was.
  - `backend/tests/development.rs` holds six tests, and `backend/tests/support/tls.rs` makes a throwaway authority and certificates for them. `backend/Cargo.toml` gains four development dependencies and no ordinary one, and `backend/Cargo.lock` follows.
  - `frontend/vite.config.js` reads the page's certificate only when Vite serves, sets `allowedHosts` to the one name, and prints the address to open. `frontend/tests/dev-server.test.js` compares the six settings when Vite serves and the five otherwise. `frontend/development/assets/config.json` names `https://api.logicshades.test:8080`.
  - No migration, seed, query metadata, source file of the page, or file of the shipped program's own dependency set changed.
- **Feasibility checks.** All ten passed. V3 stopped once, before amendment A1, and passed when repeated with the allowed host. V4 and V8 were repeated with the AWS-LC set of amendment A4, and the provider function was dropped because V8 showed it was not needed. V1 and V2 passed in Chrome and Safari on disposable listeners before anything was implemented.
- **The owner's computer.** By Codex's feasibility record, which this section does not verify: the owner separately authorized installing mkcert 1.4.4, making and trusting one authority in the dedicated folder, and the hosts entry, and each was done on 2026-12-29. The record holds the commands and how each is undone. No step of the closure changed the authority, the trust store, the certificates or the hosts file.
- **Independent review:** Claude Code's static review with the `architecture-reviewer`, on 2026-12-29. Its verdict was FAIL, with nothing Critical or High: R1, Medium, `make certs` forced a dedicated authority folder that this task did not describe; R2, Low, two checks before starting depended on the caller's path; R3, Low, the new backend test started its servers with no port retry and no time limit. The owner decided R1 by keeping the code, as "Amendment: a dedicated authority folder" records. Codex corrected R2, with absolute paths to the system's `stat` and `dscacheutil`, and R3, with a retry over five ports and bounded waits. The recheck found no required finding. O1, O2 and O3 are deferred, O4 is a proposal for M1-22, and O5 was four leftovers in the documents, corrected at closure. The owner accepted R2 as resolved by inspection on condition that its regression was shown at runtime, which it was. The committed files are byte for byte the ones reviewed. The review report is not kept in the repository.
- **Runtime verification by Codex,** on 2026-12-29 from 18:54 to 19:16 UTC, on a copy of the reviewed files with its own database. All 42 acceptance criteria, the 12 failure scenarios, the 10 feasibility checks and the 25 deliberate faults were shown, three of the faults with the limits the owner accepted, below.
  - **The gate.** `make check` passed three times, each with 118 backend tests (39 in the library, 6 in the development tests, 44 in the foundation tests, 13 in the isolation tests and 16 in the menu tests) and 60 frontend tests, none failed, ignored, skipped or filtered. The counted run had an empty home folder, no mkcert on its path and both names failing to resolve. The other two ran while `make dev` was running, once started before it and once after.
  - **Inherited tests.** A control gate on `main` passed 112 and 59. All 171 are present by name. One named frontend assertion changed, as approved, and no other.
  - **What ships.** The shipped program's dependency tree, with features, is identical to `main`'s, and so is the built page. That the shipped binary is byte for byte the same was not shown and is not claimed.
  - **R1, R2 and R3.** With a disposable home and the caller's `CAROOT` pointing at another folder, `make certs` refused the four incomplete cases without asking mkcert for a certificate, issued two single-name certificates from the dedicated folder, renewed both, kept all four files when the second issuance was made to fail, and never touched the caller's folder. With a stand-in for `stat`, and then for `dscacheutil`, placed first on the path and shown to run when called by name, `make dev-backend` started and never called it. The new tests retried an occupied port, gave up after five, and stopped a silent child at their time limit, with every child gone.
  - **Chrome and Safari.** The six browser groups are the owner's own observations in private windows, with the servers' request logs beside them: the page and the menu with no warning; a source change shown without a reload over the secure WebSocket; warnings on the loopback address and on each name at the other's port; the session cookie of M1-06 set, returned with credentials, absent without them and never sent to the page's host; and a same-site form on port 5174 refused with 403.
- **Steps that failed, or were set aside, in that run.** Each is explained, and none is a defect of the task.
  - A script of the verification harness passed one argument too many and stopped after the R2 demonstration. It was corrected in the scratch copy and run again.
  - Safari's first hot-reload connection received a full reload queued by the instrumentation, and was left out of the measurement.
  - **Four unmatched 404 answers** appeared in the log of `make run` at 19:06:23 UTC. The router logs no finer route, so their source is not known and no cause is claimed. The owner confirmed an empty console separately. Recorded as an observation.
- **Clean checkout by Claude Code, on 2026-12-29:** in an export of the implementation commit, with its own database project, volume, network and port, a cleared environment and a build from nothing.
  - **Inputs.** All 153 exported files were compared with the commit first. The twelve changed files had the reviewed fingerprints, and the other 141 were those of the commit beneath.
  - **The gate.** `make db-up`, `make migrate`, `make seed` twice and `make check` passed. The seed wrote 105 rows and then changed nothing. `make check` ran offline with an empty home folder, and passed with the same 118 backend and 60 frontend tests by name as Codex's gate. The schema snapshot and the twelve query metadata files were byte for byte the same afterwards, and so was every other exported file. The built page had the same five fingerprints as in Codex's run.
  - **`make dev`,** reading the owner's existing certificates and changing nothing: both servers listened on `127.0.0.1` only. Health, the profile and the menu answered over HTTPS with the certificate checked. The loopback address and the other name were refused with a certificate error, on both ports. A plain HTTP request to port 8080 failed. The page's origin was granted and its preliminary request answered 204; the origins on port 5174, on plain HTTP and of the API itself were granted nothing. A page or a file on port 8080 was 404. Vite served the page and the configuration that names the API. An interrupt freed both ports in about a second and left no process.
  - **`make run`:** the built page, its configuration and the API were served at the API's name, with no origin granted, the wrong names refused, and the port freed on interrupt.
  - **`make certs` with an empty disposable home** stopped with the setup message, with mkcert on the path and without it, and made no authority, certificate or key. The caller's `CAROOT` folder stayed empty.
  - **Observed there.** mkcert asks Homebrew for a path each time it starts on macOS. With mkcert on the path, Homebrew therefore wrote its own cache under the disposable home and fetched its public index. It is mkcert's behaviour and not the script's: with mkcert off the path, nothing was written. It matters only to someone who runs `make certs` offline or expects it to touch nothing but its two folders.
  - **Afterwards** only the checkout's own container, volume and network were removed. The containers, volumes and networks that existed before, the hosts file, the certificates' folder and the authority's folder were unchanged.
- **Not repeated in the clean checkout, by the owner's decision,** because the committed inputs are identical to the ones verified: the 25 deliberate faults, the browser groups, and every demonstration that changes the system's trust.
- **The owner's decisions at acceptance, on 2026-12-29.**
  - **Fault 10 is accepted as an equivalent demonstration.** The loopback constant was changed to every address in a disposable copy, and a disposable test of the address handed to the binder failed. No listener was opened on every address. The limit, recorded: that detector is not a retained test. The shared address function is covered by an inherited assertion for the shipped program, and nothing committed would notice a development program that bound a socket of its own.
  - **Fault 13 is accepted as an equivalent demonstration** that the assertion detects a connection that succeeds when it should not: the test's destination was changed to the valid name, and the assertion failed on a 200. Turning certificate verification off was itself not demonstrated.
  - **Fault 24 is accepted on its `ring` mutation,** which was detected, and on the completed search for a suppression, which found none. A suppression inserted to show the search failing was not demonstrated.
  - **No further demonstration is required.**
  - **The validation is accepted as built,** as "Amendment: validation as built" records.
  - **O2, O3 and O4 stay** as "Pending after this task" has them. O5 is corrected.
- **The regression baseline for later tasks,** by the owner's decision: 118 backend and 60 frontend tests, 178 in all. Criterion 36 above names the 112 and 59 that this task inherited.
- **Limitations.** Verified on macOS, on the founder's computer, only. No second computer and no fresh installation of the system's trust was tried, so the setup in `README.md` is shown on a disposable home and inferred for a new computer. Linux stays deferred. The browser results rest on the owner's own observations.
- **Publication.** On 2026-12-29 the owner authorized pushing this branch, with the three documentation commits beneath it, and opening a pull request into `main`. The merge is the owner's separate decision, and had not been made when this was written.
- **Merged on 2026-12-29.** The owner merged pull request 6 into `main` as merge commit `8268fbc1523ca4f58fed42999d0cd7f1edeedd66`, whose parents are `0cd854debd2734a252952527f6e77d0d5e0a65d5` and the verified head, `532816c36d2bd14309e5bc5d8faa96c27768df8c`. Its content is that of the verified head: the two trees are the same. No workflow ran and no tag was added. With the owner's authorization the local `main` was brought up to it by fast-forward. This bullet, and the words about the merge in the status line, were added after the merge.
- **After the merge, on 2026-12-29,** the owner lifted M1-06's pause, and decided, after an early reassessment of M1-22, to keep the local architecture as this task built it. Docker Compose for the applications, and Caddy, were evaluated and not adopted. The plan's section 13 records it.

### What later tasks rely on

- **The local addresses:** `https://order.logicshades.test:5173` for the page and `https://api.logicshades.test:8080` for the API, each with its own certificate. `make run` serves both at the API's name.
- **The origin rule belongs to the program.** The shipped program accepts plain HTTP loopback origins, the development program accepts HTTPS origins at the page's name, and no setting chooses between them. M1-06 adds the backend's own origin through this rule.
- **The shipped program has no TLS code,** and a test fails if a TLS crate enters its own dependencies.
- **The automated gate needs no developer certificate, no installed authority and no hosts entry.** Its tests use plain HTTP on `127.0.0.1`, and the TLS cases use certificates made inside the test and discarded.
- **M1-06** runs its first feasibility check again on these addresses. **M1-07**'s local stand-in calls the backend over HTTPS and never turns certificate checking off. **M1-22** carries every behaviour here into its tool.
